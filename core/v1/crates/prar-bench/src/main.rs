//! P-RAR v0.1 rev 2 vs rev 3 side-by-side synthetic benchmark.
//!
//! Usage: prar-bench --dev | --test
//! --dev  = seeds 1..=40   (development data; bug detection only, never rule adjustment)
//! --test = seeds 101..=140 (reserved test data; single final side-by-side run)
//!
//! Both engines run on the identical synthetic logs, default settings only, fixed UTC+1,
//! separate day-ahead and conditional walk-forward, and the same skip rule.

mod diagnostics;
mod generator;
mod scoring;

use std::fmt::Write as _;
use std::fs;

use diagnostics::{h5_slope_fit, H5SlopeFit};
use generator::{
    generate_log, synthetic_companion, synthetic_person, synthetic_target, tau_for_day,
    ALL_SCENARIOS, COMPANION_CENTER_MIN, COMPANION_JITTER_MIN, EVAL_END, EVAL_START, N_DAYS,
    TARGET_OFFSET_MIN, TARGET_SLOPE,
};
use prar_core as rev3;
use prar_core_rev2 as rev2;
use prar_core::time::d_circ;
use scoring::{
    induction_by_selected_timing, predictions, score_days, self_forecast_metrics, CandidatePred,
    DaySample, Metrics, Prediction, SelfForecastMetrics, METHODS, SELECTED_CANDIDATE_LABELS,
};

const DEV_SEEDS: [u64; 40] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
];
const TEST_SEEDS: [u64; 40] = [
    101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119,
    120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137,
    138, 139, 140,
];
const TASKS: [rev3::types::ForecastTask; 2] = [
    rev3::types::ForecastTask::DayAhead,
    rev3::types::ForecastTask::Conditional,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EngineVersion {
    Rev2,
    Rev3,
}

impl EngineVersion {
    fn label(self) -> &'static str {
        match self {
            EngineVersion::Rev2 => "rev2",
            EngineVersion::Rev3 => "rev3",
        }
    }
    fn spec_version(self) -> &'static str {
        match self {
            EngineVersion::Rev2 => "prar-v0.1-draft-rev2",
            EngineVersion::Rev3 => "prar-v0.1-draft-rev3",
        }
    }
}

#[derive(Debug, Clone)]
struct SeedResult {
    seed: u64,
    eligible_days: usize,
    eligible_occurred_days: usize,
    skipped_days: usize,
    metrics: [Metrics; 7],
    paired_induction_h5: Metrics,
    self_forecast: [SelfForecastMetrics; 7],
    by_selected: [SelfForecastMetrics; 6],
    h5_slope: Option<H5SlopeFit>,
}

#[derive(Debug, Clone, Copy, Default)]
struct PairedTiming {
    days: usize,
    sum_new_minus_old: f64,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
struct Agg {
    mean: f64,
    sd: f64,
    min: f64,
    max: f64,
    seeds: usize,
    days: usize,
}

fn task_name(task: rev3::types::ForecastTask) -> &'static str {
    match task {
        rev3::types::ForecastTask::DayAhead => "DayAhead",
        rev3::types::ForecastTask::Conditional => "Conditional",
    }
}

fn fmt_agg(a: Option<Agg>) -> String {
    match a {
        Some(a) => format!("{:.3} ± {:.3} [{:.3}..{:.3}]", a.mean, a.sd, a.min, a.max),
        None => "n/a".to_string(),
    }
}
fn fmt_opt(v: Option<f64>) -> String {
    v.map(|x| format!("{:.3}", x)).unwrap_or_else(|| "n/a".into())
}
fn fmt_ratio(num: usize, den: usize) -> String {
    if den == 0 {
        "n/a".into()
    } else {
        format!("{:.4} ({}/{})", num as f64 / den as f64, num, den)
    }
}

fn aggregate(values: &[(f64, usize)]) -> Option<Agg> {
    if values.is_empty() {
        return None;
    }
    let n = values.len() as f64;
    let mean = values.iter().map(|(v, _)| *v).sum::<f64>() / n;
    let variance = values.iter().map(|(v, _)| (v - mean) * (v - mean)).sum::<f64>() / n;
    let min = values.iter().map(|(v, _)| *v).fold(f64::INFINITY, f64::min);
    let max = values.iter().map(|(v, _)| *v).fold(f64::NEG_INFINITY, f64::max);
    Some(Agg {
        mean,
        sd: variance.sqrt(),
        min,
        max,
        seeds: values.len(),
        days: values.iter().map(|(_, d)| *d).sum(),
    })
}

fn to_preds_old(record: &rev2::types::ForecastRecord) -> Vec<CandidatePred> {
    record
        .candidates
        .iter()
        .map(|c| CandidatePred {
            id: c.candidate.number(),
            prob: c.occurrence_probability,
            minute: c.predicted_minute,
            interval_low: c.interval_low_minute,
            interval_high: c.interval_high_minute,
        })
        .collect()
}
fn to_preds_new(record: &rev3::types::ForecastRecord) -> Vec<CandidatePred> {
    record
        .candidates
        .iter()
        .map(|c| CandidatePred {
            id: c.candidate.number(),
            prob: c.occurrence_probability,
            minute: c.predicted_minute,
            interval_low: c.interval_low_minute,
            interval_high: c.interval_high_minute,
        })
        .collect()
}

fn to_old_event(e: &rev3::types::EventRecord) -> rev2::types::EventRecord {
    rev2::types::EventRecord {
        record_id: rev2::types::RecordId(e.record_id.0),
        person: rev2::types::PersonId(e.person.0.clone()),
        behavior: rev2::types::BehaviorId(e.behavior.0.clone()),
        local_date: rev2::types::LocalDate { days_since_epoch: e.local_date.days_since_epoch },
        status: match e.status {
            rev3::types::Status::Occurred => rev2::types::Status::Occurred,
            rev3::types::Status::DidNotOccur => rev2::types::Status::DidNotOccur,
            rev3::types::Status::Unobserved => rev2::types::Status::Unobserved,
        },
        local_minute: e.local_minute,
        occurred_at_utc: e.occurred_at_utc.map(|v| rev2::types::UtcMillis(v.0)),
        timezone: e.timezone.clone(),
        recorded_at: rev2::types::UtcMillis(e.recorded_at.0),
        source: match e.source {
            rev3::types::Source::SelfReport => rev2::types::Source::SelfReport,
            rev3::types::Source::Correction => rev2::types::Source::Correction,
            rev3::types::Source::Synthetic => rev2::types::Source::Synthetic,
        },
    }
}

/// Both engines on one (scenario, task, seed), sharing the exact event log, τ, and skip rule.
fn run_pair(
    scenario: generator::Scenario,
    task: rev3::types::ForecastTask,
    seed: u64,
) -> (SeedResult, SeedResult, PairedTiming) {
    let events = generate_log(scenario, seed);
    let old_config = rev2::types::PrarConfig::default();
    let new_config = rev3::types::PrarConfig::default();
    let mut old_eng = rev2::retention::Engine::new();
    let mut new_eng = rev3::retention::Engine::new();
    for e in &events {
        old_eng.store.append_event(to_old_event(e)).unwrap();
        new_eng.store.append_event(e.clone()).unwrap();
    }
    let person = synthetic_person();
    let target = synthetic_target();
    let companion = synthetic_companion();

    let mut old_state = rev2::assimilation::InductionState::new();
    let mut new_state = rev3::assimilation::InductionState::new();
    let mut old_samples: Vec<DaySample> = Vec::new();
    let mut new_samples: Vec<DaySample> = Vec::new();
    let mut skipped_days = 0usize;
    let mut h5_slope = None;
    let mut paired = PairedTiming::default();

    for day in EVAL_START..EVAL_END {
        let target_date = rev3::types::LocalDate::from_days_since_epoch(day);
        let tau = tau_for_day(task, new_eng.store.events(), day);
        let score_tau = tau_for_day(task, new_eng.store.events(), day + 1);
        let old_req = rev2::types::ForecastRequest {
            person: rev2::types::PersonId(person.0.clone()),
            behavior: rev2::types::BehaviorId(target.0.clone()),
            target_date: rev2::types::LocalDate { days_since_epoch: day },
            task: match task {
                rev3::types::ForecastTask::DayAhead => rev2::types::ForecastTask::DayAhead,
                rev3::types::ForecastTask::Conditional => rev2::types::ForecastTask::Conditional,
            },
            tau: rev2::types::UtcMillis(tau.0),
            companion_behavior: Some(rev2::types::BehaviorId(companion.0.clone())),
        };
        let new_req = rev3::types::ForecastRequest {
            person: person.clone(),
            behavior: target.clone(),
            target_date,
            task,
            tau,
            companion_behavior: Some(companion.clone()),
        };
        let old_rec = old_eng.forecast_with_state(&old_req, &old_config, &old_state).unwrap();
        let new_rec = new_eng.forecast_with_state(&new_req, &new_config, &new_state).unwrap();

        // Outcome visible at the next issue time (spec §7 step 3).
        let outcome = old_eng.store.day_outcome(
            &rev2::types::PersonId(person.0.clone()),
            &rev2::types::BehaviorId(target.0.clone()),
            rev2::types::LocalDate { days_since_epoch: day },
            rev2::types::UtcMillis(score_tau.0),
            &old_config,
        );
        let (actual_occurred, actual_minute) = match &outcome {
            Some(r) if r.status == rev2::types::Status::Occurred => (Some(true), r.local_minute.map(|m| m as f64)),
            Some(r) if r.status == rev2::types::Status::DidNotOccur => (Some(false), None),
            _ => (None, None),
        };
        // Skip rule: target occurred before tau_d => exclude from scoring and loss updates.
        let skipped = matches!(&outcome, Some(r)
            if r.status == rev2::types::Status::Occurred
                && r.occurred_at_utc.map(|at| at.0 < tau.0).unwrap_or(false));

        if skipped {
            skipped_days += 1;
        } else if actual_occurred.is_some() {
            let old_cands = to_preds_old(&old_rec);
            let new_cands = to_preds_new(&new_rec);
            let old_preds: [Prediction; 7] = predictions(&old_cands, Prediction {
                prob: old_rec.occurrence_probability,
                minute: old_rec.predicted_minute,
                interval_low: old_rec.interval_low_minute,
                interval_high: old_rec.interval_high_minute,
            });
            let new_preds: [Prediction; 7] = predictions(&new_cands, Prediction {
                prob: new_rec.occurrence_probability,
                minute: new_rec.predicted_minute,
                interval_low: new_rec.interval_low_minute,
                interval_high: new_rec.interval_high_minute,
            });
            old_samples.push(DaySample {
                preds: old_preds,
                selected_timing: old_rec.selected_timing.map(|c| c.number()),
                outcome: actual_occurred,
                actual_minute,
            });
            new_samples.push(DaySample {
                preds: new_preds,
                selected_timing: new_rec.selected_timing.map(|c| c.number()),
                outcome: actual_occurred,
                actual_minute,
            });
            if actual_occurred == Some(true) {
                if let Some(actual) = actual_minute {
                    if let (Some(o), Some(n)) = (old_preds[0].minute, new_preds[0].minute) {
                        paired.days += 1;
                        paired.sum_new_minus_old += d_circ(n, actual) - d_circ(o, actual);
                    }
                }
            }
        }

        if scenario == generator::Scenario::CompanionDependence
            && task == rev3::types::ForecastTask::Conditional
            && !skipped
        {
            h5_slope = Some(h5_slope_fit(
                &old_eng.store,
                &old_req,
                &old_config,
                COMPANION_CENTER_MIN,
            ));
        }

        if !skipped {
            let old_occ_w = rev2::assimilation::weights_for(&old_rec.candidates, &old_state, &old_config, false);
            let old_time_w = rev2::assimilation::weights_for(&old_rec.candidates, &old_state, &old_config, true);
            let new_occ_w = rev3::assimilation::weights_for(&new_rec.candidates, &new_state, &new_config, false);
            let new_time_w = rev3::assimilation::weights_for(&new_rec.candidates, &new_state, &new_config, true);
            if actual_occurred.is_some() {
                rev2::assimilation::update_losses(&mut old_state, &old_rec.candidates, &old_occ_w, actual_occurred, actual_minute, false);
                rev3::assimilation::update_losses(&mut new_state, &new_rec.candidates, &new_occ_w, actual_occurred, actual_minute, false);
            }
            if actual_occurred == Some(true) && actual_minute.is_some() {
                rev2::assimilation::update_losses(&mut old_state, &old_rec.candidates, &old_time_w, actual_occurred, actual_minute, true);
                rev3::assimilation::update_losses(&mut new_state, &new_rec.candidates, &new_time_w, actual_occurred, actual_minute, true);
            }
        }
    }

    let mk = |seed: u64, samples: Vec<DaySample>, slope: Option<H5SlopeFit>| -> SeedResult {
        let (metrics, paired_induction_h5) = score_days(&samples);
        SeedResult {
            seed,
            eligible_days: samples.len(),
            eligible_occurred_days: samples.iter().filter(|s| s.outcome == Some(true) && s.actual_minute.is_some()).count(),
            skipped_days,
            metrics,
            paired_induction_h5,
            self_forecast: self_forecast_metrics(&samples),
            by_selected: induction_by_selected_timing(&samples),
            h5_slope: slope,
        }
    };
    (
        mk(seed, old_samples, h5_slope),
        mk(seed, new_samples, None),
        paired,
    )
}

fn pooled_mean_brier(results: &[SeedResult], idx: usize, common: bool) -> Option<(f64, usize)> {
    let mut sum = 0.0;
    let mut days = 0;
    for r in results {
        let (m, d) = if common {
            (r.metrics[idx].brier, r.metrics[idx].brier_days)
        } else {
            (r.self_forecast[idx].prob_brier, r.self_forecast[idx].prob_days)
        };
        if let Some(v) = m {
            sum += v * d as f64;
            days += d;
        }
    }
    if days == 0 { None } else { Some((sum / days as f64, days)) }
}

fn pooled_coverage(results: &[SeedResult], idx: usize, common: bool) -> Option<(f64, usize)> {
    let mut hits = 0usize;
    let mut days = 0usize;
    for r in results {
        let (cov, d) = if common {
            (r.metrics[idx].coverage, r.metrics[idx].coverage_days)
        } else {
            (r.self_forecast[idx].coverage, r.self_forecast[idx].coverage_days)
        };
        if let Some(v) = cov {
            hits += (v * d as f64).round() as usize;
            days += d;
        }
    }
    if days == 0 { None } else { Some((hits as f64 / days as f64, days)) }
}

fn common_answered_shares(results: &[SeedResult], idx: usize) -> (usize, usize, usize, usize) {
    let eligible: usize = results.iter().map(|r| r.eligible_days).sum();
    let prob: usize = results.iter().map(|r| (1.0 - r.metrics[idx].prob_abstention) * r.eligible_days as f64).sum::<f64>().round() as usize;
    let time: usize = results.iter().map(|r| (1.0 - r.metrics[idx].timing_abstention) * r.eligible_days as f64).sum::<f64>().round() as usize;
    let joint: usize = results.iter().map(|r| (1.0 - r.metrics[idx].joint_abstention) * r.eligible_days as f64).sum::<f64>().round() as usize;
    (prob, time, joint, eligible)
}

fn self_forecast_table(results: &[(SeedResult, SeedResult)]) -> String {
    let mut s = String::new();
    writeln!(&mut s, "| Engine | Method | Timing err mean min | Timing err median min | Brier (own prob days) | Coverage | Width min | Answer prob share | Answer time share | Joint answered share | Timing days | Coverage days | Prob days | Eligible days |").unwrap();
    writeln!(&mut s, "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |").unwrap();
    for (mi, method) in METHODS.iter().enumerate() {
        for ver in [EngineVersion::Rev2, EngineVersion::Rev3] {
            let eligible: usize = results.iter().map(|r| if ver == EngineVersion::Rev2 { r.0.eligible_days } else { r.1.eligible_days }).sum();
            let a = aggregate_self(results, ver, mi);
            let (t_days, c_days) = results.iter().map(|r| {
                let m = if ver == EngineVersion::Rev2 { &r.0.self_forecast[mi] } else { &r.1.self_forecast[mi] };
                (m.timing_days, m.coverage_days)
            }).fold((0, 0), |(t, c), (x, y)| (t + x, c + y));
            let (prob_days, prob_ans, time_ans, joint_ans) = results.iter().map(|r| {
                let m = if ver == EngineVersion::Rev2 { &r.0.self_forecast[mi] } else { &r.1.self_forecast[mi] };
                (m.prob_days, m.answered_prob_days, m.answered_time_days, m.answered_joint_days)
            }).fold((0, 0, 0, 0), |(a, b, c, d), (w, x, y, z)| (a + w, b + x, c + y, d + z));
            let brier_vals: Vec<(f64, usize)> = results.iter().filter_map(|r| {
                let m = if ver == EngineVersion::Rev2 { &r.0.self_forecast[mi] } else { &r.1.self_forecast[mi] };
                m.prob_brier.map(|v| (v, m.prob_days))
            }).collect();
            let brier_agg = aggregate(&brier_vals);
            writeln!(
                &mut s,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                ver.label(), method.name(), fmt_agg(a[0]), fmt_agg(a[1]), fmt_agg(brier_agg),
                fmt_agg(a[2]), fmt_agg(a[3]),
                fmt_ratio(prob_ans, eligible),
                fmt_ratio(time_ans, eligible),
                fmt_ratio(joint_ans, eligible),
                t_days, c_days, prob_days, eligible
            ).unwrap();
        }
    }
    s
}

fn aggregate_self(results: &[(SeedResult, SeedResult)], ver: EngineVersion, mi: usize) -> [Option<Agg>; 4] {
    let mut slots = [Vec::<(f64, usize)>::new(), Vec::new(), Vec::new(), Vec::new()];
    for r in results {
        let m = if ver == EngineVersion::Rev2 { &r.0.self_forecast[mi] } else { &r.1.self_forecast[mi] };
        for (slot, v) in slots.iter_mut().zip([
            m.timing_error.map(|v| (v, m.timing_days)),
            m.timing_median.map(|v| (v, m.timing_days)),
            m.coverage.map(|v| (v, m.coverage_days)),
            m.interval_width.map(|v| (v, m.coverage_days)),
        ]) {
            if let Some(pair) = v { slot.push(pair); }
        }
    }
    slots.map(|v| aggregate(&v))
}

fn common_day_table(results: &[(SeedResult, SeedResult)]) -> String {
    let mut s = String::new();
    writeln!(&mut s, "| Engine | Method | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Answer prob share | Answer time share | Joint answered share | Timing days | Brier days | Coverage days |").unwrap();
    writeln!(&mut s, "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |").unwrap();
    for mi in 0..METHODS.len() {
        for ver in [EngineVersion::Rev2, EngineVersion::Rev3] {
            let rs: Vec<SeedResult> = results.iter().map(|(o, n)| if ver == EngineVersion::Rev2 { o.clone() } else { n.clone() }).collect();
            let vals: Vec<(f64, usize)> = rs.iter().filter_map(|r| r.metrics[mi].timing_error.map(|v| (v, r.metrics[mi].timing_days))).collect();
            let med: Vec<(f64, usize)> = rs.iter().filter_map(|r| r.metrics[mi].timing_median.map(|v| (v, r.metrics[mi].timing_days))).collect();
            let cov: Vec<(f64, usize)> = rs.iter().filter_map(|r| r.metrics[mi].coverage.map(|v| (v, r.metrics[mi].coverage_days))).collect();
            let wid: Vec<(f64, usize)> = rs.iter().filter_map(|r| r.metrics[mi].interval_width.map(|v| (v, r.metrics[mi].coverage_days))).collect();
            let (prob_ans, time_ans, joint_ans, elig) = common_answered_shares(&rs, mi);
            let timing_days: usize = rs.iter().map(|r| r.metrics[mi].timing_days).sum();
            let brier_days: usize = rs.iter().map(|r| r.metrics[mi].brier_days).sum();
            let coverage_days: usize = rs.iter().map(|r| r.metrics[mi].coverage_days).sum();
            writeln!(
                &mut s,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                ver.label(), METHODS[mi].name(), fmt_agg(aggregate(&vals)), fmt_agg(aggregate(&med)),
                fmt_agg(aggregate(&rs.iter().filter_map(|r| r.metrics[mi].brier.map(|v| (v, r.metrics[mi].brier_days))).collect::<Vec<_>>())),
                fmt_agg(aggregate(&cov)), fmt_agg(aggregate(&wid)),
                fmt_ratio(prob_ans, elig), fmt_ratio(time_ans, elig), fmt_ratio(joint_ans, elig),
                timing_days, brier_days, coverage_days
            ).unwrap();
        }
    }
    s
}

fn selected_candidate_table(results: &[SeedResult]) -> String {
    let mut s = String::new();
    writeln!(&mut s, "| Selected timing candidate | Timing err mean min | Coverage | Timing days | Coverage days |").unwrap();
    writeln!(&mut s, "| --- | --- | --- | --- | --- |").unwrap();
    for (ci, label) in SELECTED_CANDIDATE_LABELS.iter().enumerate() {
        let errs: Vec<(f64, usize)> = results.iter().filter_map(|r| r.by_selected[ci].timing_error.map(|v| (v, r.by_selected[ci].timing_days))).collect();
        let covs: Vec<(f64, usize)> = results.iter().filter_map(|r| r.by_selected[ci].coverage.map(|v| (v, r.by_selected[ci].coverage_days))).collect();
        let timing_days: usize = results.iter().map(|r| r.by_selected[ci].timing_days).sum();
        let coverage_days: usize = results.iter().map(|r| r.by_selected[ci].coverage_days).sum();
        writeln!(&mut s, "| {} | {} | {} | {} | {} |", label, fmt_agg(aggregate(&errs)), fmt_agg(aggregate(&covs)), timing_days, coverage_days).unwrap();
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (seeds, mode) = match args.get(1).map(|s| s.as_str()) {
        Some("--dev") => (DEV_SEEDS, "dev"),
        Some("--test") => (TEST_SEEDS, "test"),
        _ => panic!("usage: prar-bench --dev | --test"),
    };
    let tag = format!("rev2_vs_rev3_{}", mode);
    let old_config = rev2::types::PrarConfig::default();
    let new_config = rev3::types::PrarConfig::default();

    let mut report = String::new();
    let mut csv = String::from("scenario,task,seed,engine,method,day_set,timing_error_mean,timing_error_median,brier,coverage,mean_width,prob_answered_share,time_answered_share,joint_answered_share,timing_days,brier_days,coverage_days,prob_days,eligible_days\n");
    let mut crit_csv = String::from("criterion,scenario,task,status,detail\n");
    let mut slope_csv = String::from(
        "scenario,task,seed,true_slope,true_offset_min,companion_center_min,companion_jitter_min,lambda,training_rows,slope_penalized,slope_unpenalized,shrinkage_ratio,pct_reduction,pred_at_center_penalized,pred_at_center_unpenalized\n",
    );
    let mut misses: Vec<String> = Vec::new();

    writeln!(&mut report, "# P-RAR v0.1 — Revision 2 vs Revision 3 Side-by-Side Synthetic Benchmark ({})", mode).unwrap();
    writeln!(&mut report, "").unwrap();
    writeln!(&mut report, "- Engines: `{}` (frozen rev 2 crate `prar_core_rev2`, λ={}) and `{}` (rev 3 `prar-core`, λ={}); draft, not frozen, not validated, not novel.", EngineVersion::Rev2.spec_version(), old_config.lambda, EngineVersion::Rev3.spec_version(), new_config.lambda).unwrap();
    writeln!(&mut report, "- Seeds: {} fixed {} seeds ({}..={}) per scenario and task; {} evaluation days per seed (days {}..{} of {}).", seeds.len(), mode, seeds[0], seeds[seeds.len() - 1], EVAL_END - EVAL_START, EVAL_START, EVAL_END - 1, N_DAYS).unwrap();
    writeln!(&mut report, "- Data: synthetic only, fixed UTC+1 offset (Africa/Lagos), no timezone dependency, no participants; `PrarConfig::default()` only for each version, no settings tuned on test days.").unwrap();
    writeln!(&mut report, "- Tasks run separately, walk-forward: candidates for day d use only V(τ_d); scoring uses outcomes visible at τ_(d+1). Skip rule: target occurred before τ_d ⇒ excluded from scoring and loss updates even if logged later; engine does not abstain from invisible records.").unwrap();
    writeln!(&mut report, "- **Common-day convention:** for Brier, all six universal methods (Induction, H1, H2, H3/7-day window, H4, equal weights) must emit a probability; for timing error, all six must emit a time on an occurred day with known minute; coverage/width additionally require all six intervals. H5 (conditional-only) is scored on its own active subset of those exact days with Induction re-scored on the identical paired subset; H5 abstentions are over all eligible days.").unwrap();
    writeln!(&mut report, "- **Own-forecast convention:** each method is scored on all occurred days with a known minute where that method itself emitted a time (coverage/width where it emitted an interval), with no cross-method filter; Brier is over all eligible days where that method emitted a probability. Day counts are printed for every row.").unwrap();
    writeln!(&mut report, "- **Share of days answered:** answered days / eligible scored days (not skipped, outcome known), for probability, time, and both jointly; abstention columns in the CSV are the complements.").unwrap();
    writeln!(&mut report, "- Metrics: timing error = mean/median circular distance d(pred, actual) in minutes; Brier = mean (q−o)²; coverage = share of actual times inside the circular interval; interval width = 2·d(center, low) in minutes (symmetric; saturates at 1440 min).").unwrap();
    writeln!(&mut report, "- Compared methods (7): Induction, H1 Usual, H2 Day type, 7-day window (engine H3: last 7 known days / 7 occurrence times, not 7 calendar days), H4 Smoothed, H5 After companion, equal-weight average (benchmark-side: mean active occurrence probabilities, circular mean active timing candidates, mean candidate interval half-width; rev 3 Induction itself does not average times).").unwrap();
    writeln!(&mut report, "- Spread format: mean ± population sd [min..max] across seeds; Days columns = summed comparable days. Success criteria (spec §8.1) pool all comparable days across seeds, per scenario and task.").unwrap();
    writeln!(&mut report, "").unwrap();

    let mut total_runs = 0usize;
    let mut blocks: Vec<(
        generator::Scenario,
        rev3::types::ForecastTask,
        Vec<(SeedResult, SeedResult)>,
        Vec<PairedTiming>,
    )> = Vec::new();

    for &scenario in &ALL_SCENARIOS {
        for &task in &TASKS {
            let mut rs = Vec::new();
            let mut paired_all = Vec::new();
            for &seed in seeds.iter() {
                let (old_r, new_r, paired) = run_pair(scenario, task, seed);
                total_runs += 2;
                for (ver, r) in [(EngineVersion::Rev2, &old_r), (EngineVersion::Rev3, &new_r)] {
                    for mi in 0..METHODS.len() {
                        let (prob_ans, time_ans, joint_ans, elig) = common_answered_shares(std::slice::from_ref(r), mi);
                        let sf = r.self_forecast[mi];
                        writeln!(
                            &mut csv,
                            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                            scenario.name(), task_name(task), seed, ver.label(), METHODS[mi].name(), "common",
                            fmt_opt(r.metrics[mi].timing_error), fmt_opt(r.metrics[mi].timing_median),
                            fmt_opt(r.metrics[mi].brier), fmt_opt(r.metrics[mi].coverage), fmt_opt(r.metrics[mi].interval_width),
                            prob_ans as f64 / elig as f64, time_ans as f64 / elig as f64, joint_ans as f64 / elig as f64,
                            r.metrics[mi].timing_days, r.metrics[mi].brier_days, r.metrics[mi].coverage_days,
                            prob_ans, elig
                        ).unwrap();
                        writeln!(
                            &mut csv,
                            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                            scenario.name(), task_name(task), seed, ver.label(), METHODS[mi].name(), "own",
                            fmt_opt(sf.timing_error), fmt_opt(sf.timing_median),
                            fmt_opt(sf.prob_brier), fmt_opt(sf.coverage), fmt_opt(sf.interval_width),
                            sf.prob_answered_share, sf.time_answered_share, sf.joint_answered_share,
                            sf.timing_days, sf.prob_days, sf.coverage_days, sf.answered_prob_days, elig
                        ).unwrap();
                    }
                }
                if scenario == generator::Scenario::CompanionDependence && task == rev3::types::ForecastTask::Conditional {
                    if let Some(x) = &old_r.h5_slope {
                        let ratio = match (x.slope_penalized, x.slope_unpenalized) {
                            (Some(p), Some(u)) if u.abs() > 1e-12 => Some(p / u),
                            _ => None,
                        };
                        let reduction = ratio.map(|q| 1.0 - q);
                        writeln!(
                            &mut slope_csv,
                            "{},{},{},{:.3},{:.0},{:.0},{:.0},{:.1},{},{},{},{},{},{},{}",
                            scenario.name(), task_name(task), seed, TARGET_SLOPE, TARGET_OFFSET_MIN,
                            COMPANION_CENTER_MIN, COMPANION_JITTER_MIN, old_config.lambda, x.training_rows,
                            x.slope_penalized.map(|v| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into()),
                            x.slope_unpenalized.map(|v| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into()),
                            ratio.map(|v| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into()),
                            reduction.map(|v| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into()),
                            x.predicted_at_center_penalized.map(|v| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into()),
                            x.predicted_at_center_unpenalized.map(|v| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into()),
                        ).unwrap();
                    }
                }
                rs.push((old_r, new_r));
                paired_all.push(paired);
            }
            blocks.push((scenario, task, rs, paired_all));
        }
    }

    for (scenario, task, rs, paired_all) in &blocks {
        let olds: Vec<SeedResult> = rs.iter().map(|(o, _)| o.clone()).collect();
        let news: Vec<SeedResult> = rs.iter().map(|(_, n)| n.clone()).collect();
        let eligible_old: usize = olds.iter().map(|r| r.eligible_days).sum();
        let eligible_new: usize = news.iter().map(|r| r.eligible_days).sum();
        debug_assert_eq!(eligible_old, eligible_new);
        let skipped: usize = olds.iter().map(|r| r.skipped_days).sum();
        let paired_days: usize = paired_all.iter().map(|p| p.days).sum();
        let paired_diff: f64 = if paired_days == 0 {
            0.0
        } else {
            paired_all.iter().map(|p| p.sum_new_minus_old).sum::<f64>() / paired_days as f64
        };

        writeln!(&mut report, "## {} — {}", scenario.name(), task_name(*task)).unwrap();
        writeln!(&mut report, "Eligible scored days (sum over {} seeds, identical for both engines): {}; skipped pre-τ days: {}; paired timing days (both engines emitted a time): {}.", seeds.len(), eligible_new, skipped, paired_days).unwrap();
        writeln!(&mut report, "").unwrap();
        writeln!(&mut report, "### Common-day comparison (rev 2 vs rev 3, 7 methods)").unwrap();
        writeln!(&mut report, "").unwrap();
        write!(&mut report, "{}", common_day_table(rs)).unwrap();
        writeln!(&mut report, "").unwrap();
        writeln!(&mut report, "### Own-forecast days comparison (rev 2 vs rev 3, 7 methods, with share of days answered)").unwrap();
        writeln!(&mut report, "").unwrap();
        write!(&mut report, "{}", self_forecast_table(rs)).unwrap();
        writeln!(&mut report, "").unwrap();
        writeln!(&mut report, "### Rev 3 Induction timing by selected candidate (`ForecastRecord.selected_timing`)").unwrap();
        writeln!(&mut report, "").unwrap();
        write!(&mut report, "{}", selected_candidate_table(&news)).unwrap();
        writeln!(&mut report, "").unwrap();
        writeln!(&mut report, "Paired-days timing difference (rev3 − rev2 mean circular error): {:+.3} min over {} days.", paired_diff, paired_days).unwrap();
        writeln!(&mut report, "").unwrap();

        // ---- Success criteria (spec §8.1) ----
        let s = scenario.name();
        let tn = task_name(*task);

        // Criterion 1: no_pattern timing answered share < 0.10 (rev 3, eligible days).
        if scenario == &generator::Scenario::NoPattern {
            let (_, time_ans, _, elig) = common_answered_shares(&news, 0);
            let share = time_ans as f64 / elig as f64;
            let ok = share < 0.10;
            let detail = format!("rev3 timing answered share {:.4} ({}/{}) < 0.10", share, time_ans, elig);
            writeln!(&mut crit_csv, "1_no_pattern_time_under_10pct,{},{},{},{}", s, tn, if ok { "PASS" } else { "MISS" }, detail).unwrap();
            if !ok {
                misses.push(format!("C1 ({}/{}) {}", s, tn, detail));
            }
        }

        // Criterion 2: coverage 75-85% on rev3 Induction own-forecast occurred days.
        if matches!(scenario, generator::Scenario::StableRoutine | generator::Scenario::SuddenShift | generator::Scenario::GradualDrift) {
            let cov_own = pooled_coverage(&news, 0, false);
            let cov_common = pooled_coverage(&news, 0, true);
            let ok = match cov_own {
                Some((v, _)) => (0.75..=0.85).contains(&v),
                None => false,
            };
            let detail = format!("rev3 own-forecast coverage {} (common-day {}); required [0.75,0.85]",
                cov_own.map(|(v, d)| format!("{:.4} ({} days)", v, d)).unwrap_or_else(|| "n/a".into()),
                cov_common.map(|(v, d)| format!("{:.4} ({} days)", v, d)).unwrap_or_else(|| "n/a".into()));
            writeln!(&mut crit_csv, "2_coverage_75_85,{},{},{},{}", s, tn, if ok { "PASS" } else { "MISS" }, detail).unwrap();
            if !ok {
                misses.push(format!("C2 ({}/{}) {}", s, tn, detail));
            }
        }

        // Criterion 3: rev3 Induction common-day Brier <= rev3 H1 common-day Brier + 0.001.
        let ind_brier = pooled_mean_brier(&news, 0, true);
        let h1_brier = pooled_mean_brier(&news, 1, true);
        let (ok, detail) = match (ind_brier, h1_brier) {
            (Some((i, di)), Some((h, dh))) => {
                let ok = i <= h + 0.001;
                let own_i = pooled_mean_brier(&news, 0, false).map(|(v, _)| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into());
                let own_h = pooled_mean_brier(&news, 1, false).map(|(v, _)| format!("{:.6}", v)).unwrap_or_else(|| "n/a".into());
                (ok, format!("rev3 common Brier Induction {:.6} ({}d) vs H1 {:.6} ({}d), Δ {:+.6}; own-forecast Induction {} vs H1 {}; allowed Δ <= +0.001", i, di, h, dh, i - h, own_i, own_h))
            }
            _ => (false, "missing common-day Brier for Induction or H1".to_string()),
        };
        writeln!(&mut crit_csv, "3_brier_within_0p001_of_H1,{},{},{},{}", s, tn, if ok { "PASS" } else { "MISS" }, detail).unwrap();
        if !ok {
            misses.push(format!("C3 ({}/{}) {}", s, tn, detail));
        }

        // Criterion 4: weekend, shift, drift paired timing <= +2 min worse and >= 95% of rev2 answered days.
        if matches!(scenario, generator::Scenario::WeekdayWeekend | generator::Scenario::SuddenShift | generator::Scenario::GradualDrift) {
            let (_, old_time, _, old_elig) = common_answered_shares(&olds, 0);
            let (_, new_time, _, new_elig) = common_answered_shares(&news, 0);
            debug_assert_eq!(old_elig, new_elig);
            let share_ratio = if old_time == 0 { 0.0 } else { new_time as f64 / old_time as f64 };
            let ok_timing = paired_diff <= 2.0;
            let ok_days = share_ratio >= 0.95;
            let detail = format!("paired timing Δ {:+.3} min (<= +2.0), answered days rev3 {} / rev2 {} = {:.4} (>= 0.95)", paired_diff, new_time, old_time, share_ratio);
            writeln!(&mut crit_csv, "4a_timing_no_worse_than_2min,{},{},{},{}", s, tn, if ok_timing { "PASS" } else { "MISS" }, detail).unwrap();
            writeln!(&mut crit_csv, "4b_answered_days_at_least_95pct,{},{},{},{}", s, tn, if ok_days { "PASS" } else { "MISS" }, detail).unwrap();
            if !ok_timing {
                misses.push(format!("C4a ({}/{}) {}", s, tn, detail));
            }
            if !ok_days {
                misses.push(format!("C4b ({}/{}) {}", s, tn, detail));
            }
        }
    }

    writeln!(&mut report, "## Success criteria (spec §8.1) — every miss").unwrap();
    writeln!(&mut report, "").unwrap();
    if misses.is_empty() {
        writeln!(&mut report, "None: all applicable criteria pass on {} seeds.", mode).unwrap();
    } else {
        writeln!(&mut report, "{} misses:", misses.len()).unwrap();
        writeln!(&mut report, "").unwrap();
        for m in &misses {
            writeln!(&mut report, "- {}", m).unwrap();
        }
    }
    writeln!(&mut report, "").unwrap();
    writeln!(&mut report, "Per-seed data: `side_by_side_{}_per_seed.csv`; criteria: `success_criteria_{}.csv`; rev 2 H5 slope diagnostic: `h5_slope_{}_per_seed.csv`.", tag, tag, tag).unwrap();

    let dir = env!("CARGO_MANIFEST_DIR");
    fs::write(format!("{}/REPORT_{}.md", dir, tag), &report).unwrap();
    fs::write(format!("{}/side_by_side_{}_per_seed.csv", dir, tag), &csv).unwrap();
    fs::write(format!("{}/success_criteria_{}.csv", dir, tag), &crit_csv).unwrap();
    fs::write(format!("{}/h5_slope_{}_per_seed.csv", dir, tag), &slope_csv).unwrap();

    println!("Ran {} walk-forward forecasts ({} scenario/task/seed pairs × 2 engines, {} seeds).", total_runs, blocks.iter().map(|(s, t, rs, _)| (s.name(), task_name(*t), rs.len())).count() * seeds.len(), seeds.len());
    println!("Success-criteria misses: {}", misses.len());
    println!("Report: {}/REPORT_{}.md", dir, tag);
}
