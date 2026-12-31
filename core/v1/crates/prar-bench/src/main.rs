//! P-RAR v0.1 Phase 3 benchmark: seeded synthetic §8 scenarios, walk-forward,
//! default settings only, no tuning, fixed UTC+1 (Africa/Lagos).

mod generator;
mod scoring;

use std::fmt::Write as _;
use std::fs;

use generator::{generate_log, synthetic_companion, synthetic_person, synthetic_target, tau_for_day, ALL_SCENARIOS, EVAL_END, EVAL_START};
use prar_core::assimilation::{update_losses, weights_for, InductionState};
use prar_core::retention::Engine;
use prar_core::types::{
    ForecastRequest, ForecastTask, LocalDate, PrarConfig, Status,
};
use scoring::{score_days, DaySample, Metrics, Prediction, METHODS};

const SEEDS: [u64; 40] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
];
const TASKS: [ForecastTask; 2] = [ForecastTask::DayAhead, ForecastTask::Conditional];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MetricKind {
    TimingError,
    TimingMedian,
    Brier,
    Coverage,
    Abstention,
}

impl MetricKind {
    fn name(self) -> &'static str {
        match self {
            MetricKind::TimingError => "timing error (mean min)",
            MetricKind::TimingMedian => "timing error (median min)",
            MetricKind::Brier => "Brier score",
            MetricKind::Coverage => "interval coverage",
            MetricKind::Abstention => "abstention rate",
        }
    }

    fn lower_is_better(self) -> bool {
        !matches!(self, MetricKind::Coverage)
    }
}

const METRICS: [MetricKind; 5] = [
    MetricKind::TimingError,
    MetricKind::TimingMedian,
    MetricKind::Brier,
    MetricKind::Coverage,
    MetricKind::Abstention,
];

#[derive(Debug, Clone)]
struct SeedResult {
    seed: u64,
    eligible_days: usize,
    skipped_days: usize,
    metrics: [Metrics; 5],
}

#[derive(Debug, Clone, Copy)]
struct Agg {
    mean: f64,
    sd: f64,
    min: f64,
    max: f64,
    seeds: usize,
    days: usize,
}

fn metric_value(m: &Metrics, eligible_days: usize, kind: MetricKind) -> Option<(f64, usize)> {
    match kind {
        MetricKind::TimingError => m.timing_error.map(|v| (v, m.timing_days)),
        MetricKind::TimingMedian => m.timing_median.map(|v| (v, m.timing_days)),
        MetricKind::Brier => m.brier.map(|v| (v, m.brier_days)),
        MetricKind::Coverage => m.coverage.map(|v| (v, m.coverage_days)),
        MetricKind::Abstention => {
            if eligible_days > 0 {
                Some((m.abstention, eligible_days))
            } else {
                None
            }
        }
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

fn run_seed(scenario: generator::Scenario, task: ForecastTask, seed: u64, config: &PrarConfig) -> SeedResult {
    let events = generate_log(scenario, seed);
    let mut eng = Engine::new();
    for e in events {
        eng.store.append_event(e).unwrap();
    }
    let person = synthetic_person();
    let target = synthetic_target();
    let companion = synthetic_companion();

    let mut state = InductionState::new();
    let mut samples: Vec<DaySample> = Vec::new();
    let mut skipped_days = 0usize;

    for day in EVAL_START..EVAL_END {
        let target_date = LocalDate::from_days_since_epoch(day);
        let tau = tau_for_day(task, eng.store.events(), day);
        let score_tau = tau_for_day(task, eng.store.events(), day + 1);
        let req = ForecastRequest {
            person: person.clone(),
            behavior: target.clone(),
            target_date,
            task,
            tau,
            companion_behavior: Some(companion.clone()),
        };
        // Forecast built strictly from V(tau) using the current (walk-forward) induction state.
        let record = eng.forecast_with_state(&req, config, &state).unwrap();

        // Outcome visible at the next issue time (spec §7 step 3).
        let outcome = eng.store.day_outcome(&person, &target, target_date, score_tau, config);
        let (actual_occurred, actual_minute) = match &outcome {
            Some(r) if r.status == Status::Occurred => (Some(true), r.local_minute.map(|m| m as f64)),
            Some(r) if r.status == Status::DidNotOccur => (Some(false), None),
            _ => (None, None),
        };
        // Skip rule (spec §7 step 3): if the target occurred before this day's τ,
        // exclude it from scoring and induction updates even if logged later.
        let skipped = matches!(&outcome, Some(r)
            if r.status == Status::Occurred
                && r.occurred_at_utc.map(|at| at.0 < tau.0).unwrap_or(false));

        if skipped {
            skipped_days += 1;
        } else if actual_occurred.is_some() {
            let preds: [Prediction; 5] = scoring::predictions(&record);
            samples.push(DaySample {
                preds,
                outcome: actual_occurred,
                actual_minute,
            });
        }

        // Induction loss update using candidates built at τ and outcome visible at score_tau.
        if !skipped {
            let occ_weights = weights_for(&record.candidates, &state, config, false);
            let time_weights = weights_for(&record.candidates, &state, config, true);
            if actual_occurred.is_some() {
                update_losses(&mut state, &record.candidates, &occ_weights, actual_occurred, actual_minute, false);
            }
            if actual_occurred == Some(true) && actual_minute.is_some() {
                update_losses(&mut state, &record.candidates, &time_weights, actual_occurred, actual_minute, true);
            }
        }
    }

    SeedResult {
        seed,
        eligible_days: samples.len(),
        skipped_days,
        metrics: score_days(&samples),
    }
}

fn task_name(task: ForecastTask) -> &'static str {
    match task {
        ForecastTask::DayAhead => "DayAhead",
        ForecastTask::Conditional => "Conditional",
    }
}

fn fmt_agg(a: Option<Agg>) -> String {
    match a {
        Some(a) => format!("{:.3} ± {:.3} [{:.3}..{:.3}]", a.mean, a.sd, a.min, a.max),
        None => "n/a".to_string(),
    }
}

fn worse(ind: f64, other: f64, kind: MetricKind) -> bool {
    if kind.lower_is_better() {
        ind > other + 1e-12
    } else {
        ind < other - 1e-12
    }
}

fn main() {
    let config = PrarConfig::default();
    let mut report = String::new();
    let mut csv = String::from("scenario,task,seed,method,metric,value,days\n");

    writeln!(&mut report, "# P-RAR v0.1 Phase 3 — Synthetic Benchmark Report").unwrap();
    writeln!(&mut report, "").unwrap();
    writeln!(&mut report, "- Specification: `prar-v0.1-draft-rev2` (draft, not frozen, not validated).").unwrap();
    writeln!(&mut report, "- Settings: `PrarConfig::default()` only (η={}, λ={}, α={}, a=b={}/{}); no tuning.", config.eta, config.lambda, config.alpha, config.beta_a, config.beta_b).unwrap();
    writeln!(&mut report, "- Data: synthetic only, fixed UTC+1 offset (Africa/Lagos), no timezone dependency.").unwrap();
    writeln!(&mut report, "- Seeds: {} fixed seeds (1..={}) per scenario and task; {} evaluation days per seed (days {}..{} of {}).", SEEDS.len(), SEEDS.len(), EVAL_END - EVAL_START, EVAL_START, EVAL_END - 1, generator::N_DAYS).unwrap();
    writeln!(&mut report, "- Tasks run separately, walk-forward: candidates for day d use only V(τ_d); scoring uses outcomes visible at τ_(d+1).").unwrap();
    writeln!(&mut report, "- Skip rule: a day whose target occurred before τ_d is excluded from scoring and loss updates, even if logged later.").unwrap();
    writeln!(&mut report, "- Baselines on identical day sets: H1 Usual, 7-day window (engine H3: last 7 known days / 7 occurrence times, not 7 calendar days), H4 alone, and equal-weight average (benchmark-side: mean of active occurrence probabilities, circular mean of active timing candidates, mean candidate interval half-width; Induction itself does not average times).").unwrap();
    writeln!(&mut report, "- Metrics: timing error = mean/median circular distance in minutes when occurred; Brier = mean (q-o)^2; interval coverage = share of actual times within the method's circular interval; abstention = share of eligible scored days with neither probability nor time.").unwrap();
    writeln!(&mut report, "- Spread format: mean ± population sd [min..max] across seeds. Days column = summed comparable days across seeds.").unwrap();
    writeln!(&mut report, "").unwrap();

    // Collected worse-case lines and primary H1 seed counts.
    let mut worse_lines: Vec<String> = Vec::new();
    let mut primary_lines: Vec<String> = Vec::new();
    let mut total_runs = 0usize;

    for &scenario in &ALL_SCENARIOS {
        for &task in &TASKS {
            let results: Vec<SeedResult> = SEEDS
                .iter()
                .map(|&seed| run_seed(scenario, task, seed, &config))
                .collect();
            total_runs += results.len();

            let eligible_total: usize = results.iter().map(|r| r.eligible_days).sum();
            let skipped_total: usize = results.iter().map(|r| r.skipped_days).sum();

            writeln!(&mut report, "## {} — {}", scenario.name(), task_name(task)).unwrap();
            writeln!(&mut report, "Eligible scored days (sum over seeds): {}; skipped pre-τ days: {}.", eligible_total, skipped_total).unwrap();
            writeln!(&mut report, "").unwrap();
            writeln!(&mut report, "| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |").unwrap();
            writeln!(&mut report, "| --- | --- | --- | --- | --- | --- | --- | --- | --- |").unwrap();

            let mut aggs = [[None::<Agg>; METRICS.len()]; METHODS.len()];
            for (mi, _) in METHODS.iter().enumerate() {
                for (ki, &kind) in METRICS.iter().enumerate() {
                    let vals: Vec<(u64, f64, usize)> = results
                        .iter()
                        .filter_map(|r| {
                            metric_value(&r.metrics[mi], r.eligible_days, kind)
                                .map(|(v, d)| (r.seed, v, d))
                        })
                        .collect();
                    let pairs: Vec<(f64, usize)> = vals.iter().map(|&(_, v, d)| (v, d)).collect();
                    aggs[mi][ki] = aggregate(&pairs);
                    for &(seed, v, d) in &vals {
                        writeln!(
                            &mut csv,
                            "{},{},{},{},{},{:.6},{}",
                            scenario.name(),
                            task_name(task),
                            seed,
                            METHODS[mi].name(),
                            kind.name(),
                            v,
                            d
                        )
                        .unwrap();
                    }
                }
            }

            for (mi, method) in METHODS.iter().enumerate() {
                let timing_days: usize = results.iter().map(|r| r.metrics[mi].timing_days).sum();
                let brier_days: usize = results.iter().map(|r| r.metrics[mi].brier_days).sum();
                let coverage_days: usize = results.iter().map(|r| r.metrics[mi].coverage_days).sum();
                writeln!(
                    &mut report,
                    "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                    method.name(),
                    fmt_agg(aggs[mi][0]),
                    fmt_agg(aggs[mi][1]),
                    fmt_agg(aggs[mi][2]),
                    fmt_agg(aggs[mi][3]),
                    fmt_agg(aggs[mi][4]),
                    timing_days,
                    brier_days,
                    coverage_days
                )
                .unwrap();
            }
            writeln!(&mut report, "").unwrap();

            // Every case where Induction's mean is worse than a comparator.
            for (mi, _) in METHODS.iter().enumerate().skip(1) {
                for (ki, &kind) in METRICS.iter().enumerate() {
                    if let (Some(ind), Some(other)) = (aggs[0][ki], aggs[mi][ki]) {
                        if worse(ind.mean, other.mean, kind) {
                            worse_lines.push(format!(
                                "- {} / {} | {} vs {} | {} | Induction {:.3} vs {:.3} (Δ {:+.3}, {} seeds, {} vs {} days)",
                                scenario.name(),
                                task_name(task),
                                METHODS[mi].name(),
                                kind.name(),
                                "INDUCTION WORSE",
                                ind.mean,
                                other.mean,
                                ind.mean - other.mean,
                                ind.seeds.min(other.seeds),
                                ind.days,
                                other.days
                            ));
                        }
                    }
                }
            }

            // Primary H1 comparison: paired seed counts where Induction is worse.
            let mut counts = [0usize; METRICS.len()];
            let mut pairs = [0usize; METRICS.len()];
            for r in &results {
                for (ki, &kind) in METRICS.iter().enumerate() {
                    if let (Some(i), Some(h)) = (
                        metric_value(&r.metrics[0], r.eligible_days, kind),
                        metric_value(&r.metrics[1], r.eligible_days, kind),
                    ) {
                        pairs[ki] += 1;
                        if worse(i.0, h.0, kind) {
                            counts[ki] += 1;
                        }
                    }
                }
            }
            primary_lines.push(format!(
                "- {} / {} (paired seeds): timing error worse {}/{}, median worse {}/{}, Brier worse {}/{}, coverage worse {}/{}, abstention worse {}/{}",
                scenario.name(), task_name(task),
                counts[0], pairs[0], counts[1], pairs[1], counts[2], pairs[2], counts[3], pairs[3], counts[4], pairs[4]
            ));
        }
    }

    writeln!(&mut report, "## Every case where Induction does worse (mean across seeds)").unwrap();
    writeln!(&mut report, "A case is listed if Induction's aggregated mean is worse on that metric against that comparator, for that scenario and task.").unwrap();
    writeln!(&mut report, "").unwrap();
    if worse_lines.is_empty() {
        writeln!(&mut report, "None.").unwrap();
    } else {
        for line in &worse_lines {
            writeln!(&mut report, "{}", line).unwrap();
        }
    }
    writeln!(&mut report, "").unwrap();
    writeln!(&mut report, "### Primary comparison vs H1 — paired seed counts").unwrap();
    for line in &primary_lines {
        writeln!(&mut report, "{}", line).unwrap();
    }
    writeln!(&mut report, "").unwrap();
    writeln!(&mut report, "Full per-seed values: `per_seed.csv` next to this report.").unwrap();

    let dir = env!("CARGO_MANIFEST_DIR");
    fs::write(format!("{}/BENCH_REPORT.md", dir), &report).unwrap();
    fs::write(format!("{}/per_seed.csv", dir), &csv).unwrap();

    println!(
        "Ran {} (scenario, task, seed) walk-forward runs ({} scenarios × {} tasks × {} seeds).",
        total_runs,
        ALL_SCENARIOS.len(),
        TASKS.len(),
        SEEDS.len()
    );
    println!("Worse-than-comparator aggregate cases listed: {}", worse_lines.len());
    println!("Report: {}/BENCH_REPORT.md", dir);
    println!("Per-seed CSV: {}/per_seed.csv", dir);
}
