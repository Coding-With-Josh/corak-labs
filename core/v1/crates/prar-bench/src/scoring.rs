//! Benchmark scoring for the five compared methods, on identical day sets.

use prar_core::time::{d_circ, interval_around, mean_direction};
use prar_core::types::{CandidateId, ForecastRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Induction,
    H1,
    Window7,
    H4,
    EqualWeights,
}

pub const METHODS: [Method; 5] = [
    Method::Induction,
    Method::H1,
    Method::Window7,
    Method::H4,
    Method::EqualWeights,
];

impl Method {
    pub fn name(self) -> &'static str {
        match self {
            Method::Induction => "Induction",
            Method::H1 => "H1 Usual",
            Method::Window7 => "7-day window (H3)",
            Method::H4 => "H4 Smoothed",
            Method::EqualWeights => "Equal weights",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Prediction {
    pub prob: Option<f64>,
    pub minute: Option<f64>,
    pub interval_low: Option<f64>,
    // Retained for interval symmetry; coverage uses the symmetric half-width from interval_low.
    #[allow(dead_code)]
    pub interval_high: Option<f64>,
}

/// Extract each method's prediction from one issued forecast record.
/// All comparators are derived from the same evidence and the same recorded forecast;
/// no engine state or config is modified.
pub fn predictions(record: &ForecastRecord) -> [Prediction; 5] {
    let by_candidate = |id: CandidateId| -> Prediction {
        record
            .candidates
            .iter()
            .find(|c| c.candidate == id)
            .map(|c| Prediction {
                prob: c.occurrence_probability,
                minute: c.predicted_minute,
                interval_low: c.interval_low_minute,
                interval_high: c.interval_high_minute,
            })
            .unwrap_or(Prediction { prob: None, minute: None, interval_low: None, interval_high: None })
    };

    let active_occ_probs: Vec<f64> = record
        .candidates
        .iter()
        .filter(|c| c.is_occurrence_active())
        .filter_map(|c| c.occurrence_probability)
        .collect();
    let active_times: Vec<f64> = record
        .candidates
        .iter()
        .filter(|c| c.is_timing_active())
        .filter_map(|c| c.predicted_minute)
        .collect();
    let active_half_widths: Vec<f64> = record
        .candidates
        .iter()
        .filter(|c| c.is_timing_active())
        .filter_map(|c| match (c.predicted_minute, c.interval_low_minute) {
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
        Prediction {
            prob: record.occurrence_probability,
            minute: record.predicted_minute,
            interval_low: record.interval_low_minute,
            interval_high: record.interval_high_minute,
        },
        by_candidate(CandidateId::H1Usual),
        by_candidate(CandidateId::H3Recent),
        by_candidate(CandidateId::H4Smoothed),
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
    pub preds: [Prediction; 5],
    pub outcome: Option<bool>,
    pub actual_minute: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Metrics {
    pub timing_error: Option<f64>,
    pub timing_median: Option<f64>,
    pub brier: Option<f64>,
    pub coverage: Option<f64>,
    pub abstention: f64,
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

/// Compute metrics for all five methods on identical common day sets:
/// - Brier: days where outcome is known and every method emits a probability.
/// - Timing error / coverage: occurred days with a known minute where every method emits a time
///   (coverage further requires every method to emit an interval).
/// - Abstention: share of eligible days where a method emits neither probability nor time.
pub fn score_days(samples: &[DaySample]) -> [Metrics; 5] {
    let mut out = [Metrics::default(); 5];
    if samples.is_empty() {
        return out;
    }

    let brier_days: Vec<&DaySample> = samples
        .iter()
        .filter(|s| s.outcome.is_some() && METHODS.iter().enumerate().all(|(i, _)| s.preds[i].prob.is_some()))
        .collect();
    let timing_days: Vec<&DaySample> = samples
        .iter()
        .filter(|s| {
            s.outcome == Some(true)
                && s.actual_minute.is_some()
                && METHODS.iter().enumerate().all(|(i, _)| s.preds[i].minute.is_some())
        })
        .collect();
    let coverage_days: Vec<&DaySample> = timing_days
        .iter()
        .copied()
        .filter(|s| METHODS.iter().enumerate().all(|(i, _)| s.preds[i].interval_low.is_some()))
        .collect();

    for (i, _) in METHODS.iter().enumerate() {
        let m = &mut out[i];
        m.brier_days = brier_days.len();
        m.timing_days = timing_days.len();
        m.coverage_days = coverage_days.len();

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
        }
        let abstained = samples
            .iter()
            .filter(|s| s.preds[i].prob.is_none() && s.preds[i].minute.is_none())
            .count();
        m.abstention = abstained as f64 / samples.len() as f64;
    }
    out
}
