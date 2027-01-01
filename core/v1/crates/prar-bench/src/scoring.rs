//! Benchmark scoring for seven methods, on explicitly disclosed common day sets.
//! Diagnostics only: no engine or spec changes.
//!
//! Six methods are defined for both tasks (Induction, H1, H2, H3, H4, equal weights)
//! and share the primary common day set. H5 is conditional-only and often abstains,
//! so it is scored on the H5-active subset of those exact same days; Induction is
//! re-scored on that identical subset for a strictly paired comparison.

use prar_core::time::{d_circ, interval_around, mean_direction};

/// Engine-agnostic candidate conclusion extracted from either rev 2 or rev 3 forecast records.
#[derive(Debug, Clone, Copy)]
pub struct CandidatePred {
    pub id: u8,
    pub prob: Option<f64>,
    pub minute: Option<f64>,
    pub interval_low: Option<f64>,
    pub interval_high: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Induction,
    H1,
    H2,
    Window7,
    H4,
    H5,
    EqualWeights,
}

pub const METHODS: [Method; 7] = [
    Method::Induction,
    Method::H1,
    Method::H2,
    Method::Window7,
    Method::H4,
    Method::H5,
    Method::EqualWeights,
];

/// Indices of the six universally applicable methods in `METHODS`.
pub const UNIVERSAL: [usize; 6] = [0, 1, 2, 3, 4, 6];
pub const H5_INDEX: usize = 5;

impl Method {
    pub fn name(self) -> &'static str {
        match self {
            Method::Induction => "Induction",
            Method::H1 => "H1 Usual",
            Method::H2 => "H2 Day type",
            Method::Window7 => "7-day window (H3)",
            Method::H4 => "H4 Smoothed",
            Method::H5 => "H5 After companion",
            Method::EqualWeights => "Equal weights",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Prediction {
    pub prob: Option<f64>,
    pub minute: Option<f64>,
    pub interval_low: Option<f64>,
    // Retained for interval symmetry; coverage and width use the symmetric half-width from interval_low.
    #[allow(dead_code)]
    pub interval_high: Option<f64>,
}

impl Prediction {
    /// Symmetric circular interval width in minutes: 2 * d(center, low).
    /// Saturates at 1440 for full-circle intervals because d_circ caps at 720.
    pub fn interval_width(&self) -> Option<f64> {
        match (self.minute, self.interval_low) {
            (Some(center), Some(low)) => Some(2.0 * d_circ(center, low)),
            _ => None,
        }
    }
}

/// Extract each method's prediction from one issued forecast record's candidate conclusions.
/// Shared identically by rev 2 and rev 3 so comparator definitions cannot drift.
pub fn predictions(candidates: &[CandidatePred], induction: Prediction) -> [Prediction; 7] {
    let by_candidate = |id: u8| -> Prediction {
        candidates
            .iter()
            .find(|c| c.id == id)
            .map(|c| Prediction {
                prob: c.prob,
                minute: c.minute,
                interval_low: c.interval_low,
                interval_high: c.interval_high,
            })
            .unwrap_or(Prediction { prob: None, minute: None, interval_low: None, interval_high: None })
    };

    let active_occ_probs: Vec<f64> = candidates.iter().filter_map(|c| c.prob).collect();
    let active_times: Vec<f64> = candidates.iter().filter_map(|c| c.minute).collect();
    let active_half_widths: Vec<f64> = candidates
        .iter()
        .filter_map(|c| match (c.minute, c.interval_low) {
            (Some(m), Some(lo)) => Some(d_circ(m, lo)),
            _ => None,
        })
        .collect();

    // Benchmark-side definition of "equal-weight average of the candidates" (spec §8):
    // arithmetic mean of active occurrence probabilities; circular mean of active timing
    // candidates (a diagnostic baseline — Induction itself never averages times);
    // interval half-width = equal-weight mean of active candidate half-widths.
    let equal_prob = if active_occ_probs.is_empty() {
        None
    } else {
        Some(active_occ_probs.iter().sum::<f64>() / active_occ_probs.len() as f64)
    };
    let (equal_minute, equal_interval) = match mean_direction(&active_times) {
        Some((mu, _, _)) => {
            let interval = if active_half_widths.is_empty() {
                None
            } else {
                let hw = active_half_widths.iter().sum::<f64>() / active_half_widths.len() as f64;
                let (lo, hi) = interval_around(mu, hw);
                Some((lo, hi))
            };
            (Some(mu), interval)
        }
        None => (None, None),
    };

    [
        induction,
        by_candidate(1),
        by_candidate(2),
        by_candidate(3),
        by_candidate(4),
        by_candidate(5),
        Prediction {
            prob: equal_prob,
            minute: equal_minute,
            interval_low: equal_interval.map(|(lo, _)| lo),
            interval_high: equal_interval.map(|(_, hi)| hi),
        },
    ]
}

#[derive(Debug, Clone, Copy)]
pub struct DaySample {
    pub preds: [Prediction; 7],
    /// Induction's selected timing candidate number (1..=5) from the issued `ForecastRecord`.
    pub selected_timing: Option<u8>,
    pub outcome: Option<bool>,
    pub actual_minute: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Metrics {
    pub timing_error: Option<f64>,
    pub timing_median: Option<f64>,
    pub brier: Option<f64>,
    pub coverage: Option<f64>,
    pub interval_width: Option<f64>,
    pub prob_abstention: f64,
    pub timing_abstention: f64,
    pub joint_abstention: f64,
    pub timing_days: usize,
    pub brier_days: usize,
    pub coverage_days: usize,
}

fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    } else {
        Some(sorted[mid])
    }
}

fn covered(pred: &Prediction, actual: f64) -> bool {
    match (pred.minute, pred.interval_low) {
        (Some(center), Some(low)) => d_circ(actual, center) <= d_circ(center, low) + 1e-9,
        _ => false,
    }
}

fn metrics_on_sets(
    samples: &[DaySample],
    indices: &[usize],
    brier_days: &[&DaySample],
    timing_days: &[&DaySample],
    coverage_days: &[&DaySample],
) -> Vec<Metrics> {
    let n = samples.len() as f64;
    indices
        .iter()
        .map(|&i| {
            let mut m = Metrics {
                brier_days: brier_days.len(),
                timing_days: timing_days.len(),
                coverage_days: coverage_days.len(),
                ..Metrics::default()
            };
            if !brier_days.is_empty() {
                let losses: Vec<f64> = brier_days
                    .iter()
                    .map(|s| {
                        let o = if s.outcome.unwrap() { 1.0 } else { 0.0 };
                        let q = s.preds[i].prob.unwrap();
                        (q - o) * (q - o)
                    })
                    .collect();
                m.brier = mean(&losses);
            }
            if !timing_days.is_empty() {
                let errs: Vec<f64> = timing_days
                    .iter()
                    .map(|s| d_circ(s.preds[i].minute.unwrap(), s.actual_minute.unwrap()))
                    .collect();
                m.timing_error = mean(&errs);
                m.timing_median = median(&errs);
            }
            if !coverage_days.is_empty() {
                let hits = coverage_days
                    .iter()
                    .filter(|s| covered(&s.preds[i], s.actual_minute.unwrap()))
                    .count();
                m.coverage = Some(hits as f64 / coverage_days.len() as f64);
                m.interval_width = mean(
                    &coverage_days
                        .iter()
                        .filter_map(|s| s.preds[i].interval_width())
                        .collect::<Vec<_>>(),
                );
            }
            if n > 0.0 {
                m.prob_abstention = samples.iter().filter(|s| s.preds[i].prob.is_none()).count() as f64 / n;
                m.timing_abstention = samples.iter().filter(|s| s.preds[i].minute.is_none()).count() as f64 / n;
                m.joint_abstention = samples
                    .iter()
                    .filter(|s| s.preds[i].prob.is_none() && s.preds[i].minute.is_none())
                    .count() as f64
                    / n;
            }
            m
        })
        .collect()
}

/// Score all seven methods. The six universal methods share the primary common day sets;
/// H5 uses the H5-active subset of those same days (its abstentions are still reported over
/// all eligible days, and `paired_induction_h5` gives Induction on H5's exact active days).
pub fn score_days(samples: &[DaySample]) -> ([Metrics; 7], Metrics) {
    let mut out = [Metrics::default(); 7];
    let mut paired_induction_h5 = Metrics::default();
    if samples.is_empty() {
        return (out, paired_induction_h5);
    }

    let base_brier: Vec<&DaySample> = samples
        .iter()
        .filter(|s| s.outcome.is_some() && UNIVERSAL.iter().all(|&i| s.preds[i].prob.is_some()))
        .collect();
    let base_timing: Vec<&DaySample> = samples
        .iter()
        .filter(|s| {
            s.outcome == Some(true)
                && s.actual_minute.is_some()
                && UNIVERSAL.iter().all(|&i| s.preds[i].minute.is_some())
        })
        .collect();
    let base_coverage: Vec<&DaySample> = base_timing
        .iter()
        .copied()
        .filter(|s| UNIVERSAL.iter().all(|&i| s.preds[i].interval_low.is_some()))
        .collect();

    let base_metrics = metrics_on_sets(samples, &UNIVERSAL, &base_brier, &base_timing, &base_coverage);
    for (&i, m) in UNIVERSAL.iter().zip(base_metrics.into_iter()) {
        out[i] = m;
    }

    // H5-active paired subsets of the exact same base days.
    let h5_brier: Vec<&DaySample> = base_brier
        .iter()
        .copied()
        .filter(|s| s.preds[H5_INDEX].prob.is_some())
        .collect();
    let h5_timing: Vec<&DaySample> = base_timing
        .iter()
        .copied()
        .filter(|s| s.preds[H5_INDEX].minute.is_some())
        .collect();
    let h5_coverage: Vec<&DaySample> = base_coverage
        .iter()
        .copied()
        .filter(|s| s.preds[H5_INDEX].interval_low.is_some())
        .collect();
    let h5_pair = metrics_on_sets(samples, &[0, H5_INDEX], &h5_brier, &h5_timing, &h5_coverage);
    paired_induction_h5 = h5_pair[0];
    out[H5_INDEX] = h5_pair[1];
    // Keep H5's abstention rates over all eligible days (already computed by metrics_on_sets).
    (out, paired_induction_h5)
}

/// Per-candidate interval diagnostics (coverage and mean width) on a disclosed common
/// occurred-day set. Candidates 0..=4 (Induction selected, H1..H4) share the universal
/// common set; candidate 5 (H5) uses its active-day subset of those same days.
#[allow(dead_code)]
pub const CANDIDATE_LABELS: [&str; 6] = [
    "Induction (selected)",
    "H1 Usual",
    "H2 Day type",
    "H3 Recent (7-day window)",
    "H4 Smoothed",
    "H5 After companion",
];
#[allow(dead_code)]
const UNIVERSAL_CANDIDATES: [usize; 5] = [0, 1, 2, 3, 4];

#[derive(Debug, Clone, Copy, Default)]
#[allow(dead_code)]
pub struct CandidateIntervalStats {
    pub coverage: Option<f64>,
    pub mean_width: Option<f64>,
    pub days: usize,
}

#[allow(dead_code)]
pub fn candidate_interval_stats(samples: &[DaySample]) -> [CandidateIntervalStats; 6] {
    let mut out = [CandidateIntervalStats::default(); 6];
    let base: Vec<&DaySample> = samples
        .iter()
        .filter(|s| {
            s.outcome == Some(true)
                && s.actual_minute.is_some()
                && UNIVERSAL_CANDIDATES.iter().all(|&i| s.preds[i].minute.is_some() && s.preds[i].interval_low.is_some())
        })
        .collect();
    let h5_days: Vec<&DaySample> = base
        .iter()
        .copied()
        .filter(|s| s.preds[H5_INDEX].minute.is_some() && s.preds[H5_INDEX].interval_low.is_some())
        .collect();
    let sets: [&[&DaySample]; 6] = [
        &base, &base, &base, &base, &base, &h5_days,
    ];
    for (i, set) in sets.iter().enumerate() {
        let days = set.len();
        out[i].days = days;
        if days == 0 {
            continue;
        }
        let hits = set
            .iter()
            .filter(|s| covered(&s.preds[i], s.actual_minute.unwrap()))
            .count();
        out[i].coverage = Some(hits as f64 / days as f64);
        out[i].mean_width = mean(&set.iter().filter_map(|s| s.preds[i].interval_width()).collect::<Vec<_>>());
    }
    out
}

/// Metrics for one method on the occurred days that method itself forecast (no cross-method filter),
/// plus shares of all eligible days answered.
#[derive(Debug, Clone, Copy, Default)]
pub struct SelfForecastMetrics {
    pub timing_error: Option<f64>,
    pub timing_median: Option<f64>,
    pub coverage: Option<f64>,
    pub interval_width: Option<f64>,
    pub prob_brier: Option<f64>,
    pub timing_days: usize,
    pub coverage_days: usize,
    pub prob_days: usize,
    pub answered_prob_days: usize,
    pub answered_time_days: usize,
    pub answered_joint_days: usize,
    pub prob_answered_share: f64,
    pub time_answered_share: f64,
    pub joint_answered_share: f64,
}

fn self_forecast_stats(occurred: &[&DaySample], eligible: &[DaySample], idx: usize) -> SelfForecastMetrics {
    let mut out = SelfForecastMetrics::default();
    let timing: Vec<&DaySample> = occurred.iter().copied().filter(|s| s.preds[idx].minute.is_some()).collect();
    let cov: Vec<&DaySample> = timing.iter().copied().filter(|s| s.preds[idx].interval_low.is_some()).collect();
    let prob: Vec<&DaySample> = eligible.iter().filter(|s| s.outcome.is_some() && s.preds[idx].prob.is_some()).collect();
    out.timing_days = timing.len();
    out.coverage_days = cov.len();
    out.prob_days = prob.len();
    out.answered_prob_days = prob.len();
    out.answered_time_days = eligible.iter().filter(|s| s.preds[idx].minute.is_some()).count();
    out.answered_joint_days = eligible.iter().filter(|s| s.preds[idx].prob.is_some() && s.preds[idx].minute.is_some()).count();
    if !eligible.is_empty() {
        let n = eligible.len() as f64;
        out.prob_answered_share = out.answered_prob_days as f64 / n;
        out.time_answered_share = out.answered_time_days as f64 / n;
        out.joint_answered_share = out.answered_joint_days as f64 / n;
    }
    if !timing.is_empty() {
        let errs: Vec<f64> = timing
            .iter()
            .map(|s| d_circ(s.preds[idx].minute.unwrap(), s.actual_minute.unwrap()))
            .collect();
        out.timing_error = mean(&errs);
        out.timing_median = median(&errs);
    }
    if !cov.is_empty() {
        let hits = cov.iter().filter(|s| covered(&s.preds[idx], s.actual_minute.unwrap())).count();
        out.coverage = Some(hits as f64 / cov.len() as f64);
        out.interval_width = mean(&cov.iter().filter_map(|s| s.preds[idx].interval_width()).collect::<Vec<_>>());
    }
    if !prob.is_empty() {
        let losses: Vec<f64> = prob
            .iter()
            .map(|s| {
                let o = if s.outcome.unwrap() { 1.0 } else { 0.0 };
                let q = s.preds[idx].prob.unwrap();
                (q - o) * (q - o)
            })
            .collect();
        out.prob_brier = mean(&losses);
    }
    out
}

/// For each of the seven methods, timing error and coverage on all occurred days with a known
/// minute where that method itself emitted a timing forecast (and, for coverage, an interval).
pub fn self_forecast_metrics(samples: &[DaySample]) -> [SelfForecastMetrics; 7] {
    let occurred: Vec<&DaySample> = samples
        .iter()
        .filter(|s| s.outcome == Some(true) && s.actual_minute.is_some())
        .collect();
    let mut out = [SelfForecastMetrics::default(); 7];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = self_forecast_stats(&occurred, samples, i);
    }
    out
}

pub const SELECTED_CANDIDATE_LABELS: [&str; 6] = [
    "H1 Usual",
    "H2 Day type",
    "H3 Recent (7-day window)",
    "H4 Smoothed",
    "H5 After companion",
    "None (no active timing candidate)",
];
const SELECTED_IDS: [u8; 5] = [1, 2, 3, 4, 5];

/// Induction's timing error and coverage broken down by `ForecastRecord.selected_timing` on
/// occurred days with a known minute. Slots 0..=4 are the five candidates; slot 5 counts days
/// where Induction emitted no timing forecast (no active timing candidate).
pub fn induction_by_selected_timing(samples: &[DaySample]) -> [SelfForecastMetrics; 6] {
    let occurred: Vec<&DaySample> = samples
        .iter()
        .filter(|s| s.outcome == Some(true) && s.actual_minute.is_some())
        .collect();
    let mut out = [SelfForecastMetrics::default(); 6];
    for (i, id) in SELECTED_IDS.iter().enumerate() {
        let subset: Vec<&DaySample> = occurred.iter().copied().filter(|s| s.selected_timing == Some(*id)).collect();
        out[i] = self_forecast_stats(&subset, &[], 0);
    }
    let none_subset: Vec<&DaySample> = occurred.iter().copied().filter(|s| s.selected_timing.is_none()).collect();
    out[5].timing_days = none_subset.len();
    out
}
