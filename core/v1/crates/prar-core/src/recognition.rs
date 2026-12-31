use crate::store::Store;
use crate::time::{d_circ, mean_direction};
use crate::types::{
    AbstentionReason, BehaviorId, ForecastRequest, ForecastTask, LocalDate, PersonId, PrarConfig,
    Status, UtcMillis,
};

#[derive(Debug, Clone, PartialEq)]
pub struct DayObservation {
    pub date: LocalDate,
    pub status: Status,
    pub local_minute: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PatternSummary {
    pub behavior: BehaviorId,
    pub known_days: usize,
    pub occurrences: usize,
    pub occurrence_probability_mean: f64,
    pub typical_minute: Option<f64>,
    pub resultant_length: Option<f64>,
    pub occurrence_ready: bool,
    pub timing_ready: bool,
}

/// Collect visible day outcomes for a behavior before target_date (day-ahead) or before tau
/// with task-specific rules. For day-ahead, only earlier local dates are eligible.
pub fn collect_history(
    store: &Store,
    person: &PersonId,
    behavior: &BehaviorId,
    target_date: LocalDate,
    tau: UtcMillis,
    task: ForecastTask,
    config: &PrarConfig,
) -> Vec<DayObservation> {
    let dates = store.visible_dates_for_behavior(person, behavior, tau);
    let mut out = Vec::new();
    for date in dates {
        // Day-ahead: only earlier days. Conditional: earlier days (same-day companion handled separately).
        if date.days_since_epoch >= target_date.days_since_epoch {
            continue;
        }
        if let Some(rec) = store.day_outcome(person, behavior, date, tau, config) {
            let local_minute = rec.local_minute.map(|m| m as f64);
            out.push(DayObservation {
                date,
                status: rec.status,
                local_minute,
            });
        }
    }
    // Ensure deterministic order
    out.sort_by_key(|d| d.date.days_since_epoch);
    // task currently doesn't change history selection beyond date filter; kept for clarity.
    let _ = task;
    out
}

pub fn collect_history_for_day_type(
    history: &[DayObservation],
    target_date: LocalDate,
    config: &PrarConfig,
) -> Vec<DayObservation> {
    let want_weekend = target_date.is_weekend(config);
    history
        .iter()
        .filter(|d| d.date.is_weekend(config) == want_weekend)
        .cloned()
        .collect()
}

pub fn recent_known_days(history: &[DayObservation], window: usize) -> Vec<DayObservation> {
    let known: Vec<DayObservation> = history
        .iter()
        .filter(|d| d.status == Status::Occurred || d.status == Status::DidNotOccur)
        .cloned()
        .collect();
    let start = known.len().saturating_sub(window);
    known[start..].to_vec()
}

pub fn recent_occurrences(history: &[DayObservation], window: usize) -> Vec<DayObservation> {
    let occ: Vec<DayObservation> = history
        .iter()
        .filter(|d| d.status == Status::Occurred && d.local_minute.is_some())
        .cloned()
        .collect();
    let start = occ.len().saturating_sub(window);
    occ[start..].to_vec()
}

pub fn occurrence_counts(history: &[DayObservation]) -> (usize, usize) {
    let mut known = 0usize;
    let mut occ = 0usize;
    for d in history {
        match d.status {
            Status::Occurred => {
                known += 1;
                occ += 1;
            }
            Status::DidNotOccur => {
                known += 1;
            }
            Status::Unobserved => {}
        }
    }
    (known, occ)
}

pub fn occurrence_probability_mean(history: &[DayObservation], config: &PrarConfig) -> (usize, usize, f64) {
    let (n_known, n_occ) = occurrence_counts(history);
    let a = config.beta_a;
    let b = config.beta_b;
    let mean = (a + n_occ as f64) / (a + b + n_known as f64);
    (n_known, n_occ, mean)
}

pub fn timing_summary(history: &[DayObservation]) -> (usize, Option<f64>, Option<f64>) {
    let minutes: Vec<f64> = history
        .iter()
        .filter(|d| d.status == Status::Occurred)
        .filter_map(|d| d.local_minute)
        .collect();
    let n = minutes.len();
    if n == 0 {
        return (0, None, None);
    }
    match mean_direction(&minutes) {
        Some((mu, r, _)) => (n, Some(mu), Some(r)),
        None => (n, None, None),
    }
}

pub fn summarize_pattern(
    history: &[DayObservation],
    behavior: &BehaviorId,
    config: &PrarConfig,
) -> PatternSummary {
    let (known_days, occurrences, p_mean) = occurrence_probability_mean(history, config);
    let (_n_times, mu, r) = timing_summary(history);
    PatternSummary {
        behavior: behavior.clone(),
        known_days,
        occurrences,
        occurrence_probability_mean: p_mean,
        typical_minute: mu,
        resultant_length: r,
        occurrence_ready: known_days >= config.readiness_min_known_days,
        timing_ready: occurrences >= config.readiness_min_occurrence_times,
    }
}

pub fn readiness_abstentions(summary: &PatternSummary, config: &PrarConfig) -> (Vec<AbstentionReason>, Vec<AbstentionReason>) {
    let mut occ = Vec::new();
    let mut time = Vec::new();
    if summary.known_days < config.readiness_min_known_days {
        occ.push(AbstentionReason::NotEnoughKnownDays);
        time.push(AbstentionReason::NotEnoughKnownDays);
    }
    if summary.occurrences < config.readiness_min_occurrence_times {
        time.push(AbstentionReason::NotEnoughOccurrenceTimes);
    }
    (occ, time)
}

pub fn evidence_minutes(history: &[DayObservation]) -> Vec<f64> {
    history
        .iter()
        .filter(|d| d.status == Status::Occurred)
        .filter_map(|d| d.local_minute)
        .collect()
}

pub fn distances_to_mean(mu: f64, minutes: &[f64]) -> Vec<f64> {
    minutes.iter().map(|&m| d_circ(mu, m)).collect()
}

/// Helper for conditional task: find companion time for target date visible at tau.
pub fn companion_time_for_date(
    store: &Store,
    req: &ForecastRequest,
    config: &PrarConfig,
) -> Option<f64> {
    let companion = req.companion_behavior.as_ref()?;
    let rec = store.day_outcome(&req.person, companion, req.target_date, req.tau, config)?;
    if rec.status != Status::Occurred {
        return None;
    }
    rec.local_minute.map(|m| m as f64)
}
