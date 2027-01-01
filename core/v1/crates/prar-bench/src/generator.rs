//! Synthetic data generator for spec §8 scenarios.
//!
//! Completely separate from engine logic: no Recognition/Processing/Induction math here.
//! Deterministic seeded PRNG, fixed UTC+1 offset (Africa/Lagos), no timezone dependency
//! and no real participant data.

use prar_core::types::{
    BehaviorId, EventRecord, ForecastTask, LocalDate, PersonId, RecordId, Source, Status, UtcMillis,
};

/// Fixed UTC+1 offset for Africa/Lagos. No TZ database or environment lookups.
pub const UTC_OFFSET_MS: i64 = 3_600_000;
pub const DAY_MS: i64 = 86_400_000;

/// Total generated local calendar days; evaluation uses EVAL_START..EVAL_END.
pub const N_DAYS: i32 = 75;
pub const EVAL_START: i32 = 10;
pub const EVAL_END: i32 = 60;

/// Ground-truth parameters for the `companion_dependence` scenario:
/// target_minute = COMPANION_CENTER_MIN + COMPANION_JITTER * u + TARGET_OFFSET_MIN
///                 + TARGET_SLOPE * (companion_minute - COMPANION_CENTER_MIN) + noise.
pub const COMPANION_CENTER_MIN: f64 = 350.0;
pub const COMPANION_JITTER_MIN: i32 = 30;
pub const TARGET_OFFSET_MIN: i32 = 120;
pub const TARGET_SLOPE: f64 = 1.0;

pub fn synthetic_person() -> PersonId {
    PersonId("synthetic-person".to_string())
}

pub fn synthetic_target() -> BehaviorId {
    BehaviorId("target".to_string())
}

pub fn synthetic_companion() -> BehaviorId {
    BehaviorId("companion".to_string())
}

/// Convert a local calendar day and local minute (0..=1439) to UTC millis at fixed UTC+1.
pub fn local_utc(day: i32, minute: u16) -> UtcMillis {
    UtcMillis(day as i64 * DAY_MS + minute as i64 * 60_000 - UTC_OFFSET_MS)
}

/// Issue time τ for (task, day) derived from the generated log.
/// Day-ahead: 00:00 local on day. Conditional: 1s after the companion receipt for day.
pub fn tau_for_day(task: ForecastTask, events: &[EventRecord], day: i32) -> UtcMillis {
    match task {
        ForecastTask::DayAhead => local_utc(day, 0),
        ForecastTask::Conditional => {
            let companion = synthetic_companion();
            let person = synthetic_person();
            events
                .iter()
                .filter(|r| {
                    r.person == person
                        && r.behavior == companion
                        && r.local_date == LocalDate::from_days_since_epoch(day)
                        && r.status == Status::Occurred
                })
                .map(|r| r.recorded_at.0)
                .min()
                .map(|t| UtcMillis(t + 1_000))
                .unwrap_or_else(|| local_utc(day, 365))
        }
    }
}

/// SplitMix64 deterministic PRNG (std-only, no entropy).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        let mut z = self.0;
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }

    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        debug_assert!(hi >= lo);
        lo + (self.next_u64() % ((hi - lo + 1) as u64)) as i32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    StableRoutine,
    WeekdayWeekend,
    SuddenShift,
    GradualDrift,
    TwoTimeModes,
    MissingLogs,
    MidnightCrossing,
    CompanionDependence,
    NoPattern,
}

pub const ALL_SCENARIOS: [Scenario; 9] = [
    Scenario::StableRoutine,
    Scenario::WeekdayWeekend,
    Scenario::SuddenShift,
    Scenario::GradualDrift,
    Scenario::TwoTimeModes,
    Scenario::MissingLogs,
    Scenario::MidnightCrossing,
    Scenario::CompanionDependence,
    Scenario::NoPattern,
];

impl Scenario {
    pub fn name(self) -> &'static str {
        match self {
            Scenario::StableRoutine => "stable_routine",
            Scenario::WeekdayWeekend => "weekday_weekend_differences",
            Scenario::SuddenShift => "sudden_shift",
            Scenario::GradualDrift => "gradual_drift",
            Scenario::TwoTimeModes => "two_time_modes",
            Scenario::MissingLogs => "missing_logs",
            Scenario::MidnightCrossing => "midnight_crossing",
            Scenario::CompanionDependence => "companion_dependence",
            Scenario::NoPattern => "no_pattern",
        }
    }
}

fn clamp_minute(m: i32) -> u16 {
    m.rem_euclid(1440) as u16
}

fn make_record(
    id: u64,
    beh: &BehaviorId,
    day: i32,
    status: Status,
    minute: Option<u16>,
    recorded_at: UtcMillis,
    source: Source,
) -> EventRecord {
    let (local_minute, occurred_at_utc) = match status {
        Status::Occurred => {
            let m = minute.expect("occurred requires minute");
            (Some(m), Some(local_utc(day, m)))
        }
        Status::DidNotOccur | Status::Unobserved => (None, None),
    };
    EventRecord {
        record_id: RecordId(id),
        person: synthetic_person(),
        behavior: beh.clone(),
        local_date: LocalDate::from_days_since_epoch(day),
        status,
        local_minute,
        occurred_at_utc,
        timezone: "Africa/Lagos".to_string(),
        recorded_at,
        source,
    }
}

/// Generate the full synthetic event log for one (scenario, seed).
/// Includes missing days, late logs, and corrections across scenarios.
pub fn generate_log(scenario: Scenario, seed: u64) -> Vec<EventRecord> {
    let mut rng = Rng::new(seed ^ (scenario_discriminant(scenario) << 56));
    let mut events = Vec::new();
    let mut next_id = 1u64;
    let target = synthetic_target();
    let companion = synthetic_companion();

    for day in 0..N_DAYS {
        let weekend = LocalDate::from_days_since_epoch(day).is_weekend(&prar_core::types::PrarConfig::default());
        let comp_missing = rng.unit() < if scenario == Scenario::MissingLogs { 0.08 } else { 0.03 };
        let comp_minute = if scenario == Scenario::CompanionDependence {
            clamp_minute(COMPANION_CENTER_MIN as i32 + rng.range(-COMPANION_JITTER_MIN, COMPANION_JITTER_MIN))
        } else {
            clamp_minute(355 + rng.range(-20, 20)) // 05:35..06:15
        };
        let comp_recorded_at = local_utc(day, ((comp_minute as i32 + 5).rem_euclid(1440)) as u16);
        let comp_status = if comp_missing { Status::Unobserved } else { Status::Occurred };
        events.push(make_record(
            next_id,
            &companion,
            day,
            comp_status,
            Some(comp_minute),
            comp_recorded_at,
            Source::Synthetic,
        ));
        next_id += 1;

        // Target status and time from the scenario definition.
        let mut status = Status::Occurred;
        let mut minute: u16;
        let base_missing = if scenario == Scenario::MissingLogs { 0.30 } else { 0.02 };
        let base_dnc = if scenario == Scenario::NoPattern { 0.50 } else { 0.05 };

        match scenario {
            Scenario::StableRoutine => minute = clamp_minute(480 + rng.range(-6, 6)),
            Scenario::WeekdayWeekend => {
                let center = if weekend { 570 } else { 450 };
                minute = clamp_minute(center + rng.range(-8, 8));
            }
            Scenario::SuddenShift => {
                let center = if day < 35 { 420 } else { 660 };
                minute = clamp_minute(center + rng.range(-6, 6));
            }
            Scenario::GradualDrift => {
                let center = 420 + day * 4;
                minute = clamp_minute(center + rng.range(-6, 6));
            }
            Scenario::TwoTimeModes => {
                let center = if rng.unit() < 0.5 { 420 } else { 1140 };
                minute = clamp_minute(center + rng.range(-6, 6));
                if rng.unit() < 0.10 {
                    status = Status::DidNotOccur;
                }
            }
            Scenario::MissingLogs => minute = clamp_minute(480 + rng.range(-8, 8)),
            Scenario::MidnightCrossing => minute = clamp_minute(1435 + rng.range(-18, 18)),
            Scenario::CompanionDependence => {
                // True effect: +1 target minute per companion minute, +120 min offset, ±5 noise.
                minute = clamp_minute(
                    COMPANION_CENTER_MIN as i32
                        + TARGET_OFFSET_MIN
                        + ((TARGET_SLOPE * (comp_minute as f64 - COMPANION_CENTER_MIN)).round() as i32)
                        + rng.range(-5, 5),
                );
            }
            Scenario::NoPattern => {
                minute = clamp_minute(rng.range(0, 1439));
            }
        }
        if status == Status::Occurred {
            let u = rng.unit();
            if u < base_missing {
                status = Status::Unobserved;
            } else if u < base_missing + base_dnc {
                status = Status::DidNotOccur;
            }
        }
        if status != Status::Occurred {
            minute = 0;
        }

        // Normal receipt: after occurrence and after companion receipt; before local midnight.
        let default_rec = local_utc(day, (minute as i32 + 20).clamp(0, 1438) as u16);
        let mut recorded_at = default_rec
            .max(UtcMillis(comp_recorded_at.0 + 60_000))
            .min(local_utc(day, 1438));
        let record_kind = rng.unit();
        if record_kind < 0.06 {
            // Late log: after τ, still visible at the next day's issue time.
            recorded_at = local_utc(day, 1400);
        } else if record_kind < 0.08 {
            // Very late log: often invisible even at the next day's issue time.
            recorded_at = local_utc(day + 1, 120);
        }

        events.push(make_record(
            next_id,
            &target,
            day,
            status,
            if status == Status::Occurred { Some(minute) } else { None },
            recorded_at,
            Source::Synthetic,
        ));
        next_id += 1;

        // Corrections (append-only new records received later).
        if rng.unit() < 0.04 {
            let correction_choice = rng.range(0, 3);
            let mut corr_recorded_at = local_utc(day, 1420);
            if corr_recorded_at.0 <= recorded_at.0 {
                corr_recorded_at = UtcMillis(recorded_at.0 + 60_000);
            }
            let (corr_status, corr_minute) = match correction_choice {
                0 if status == Status::Occurred => (Status::DidNotOccur, None),
                1 => (Status::Unobserved, None),
                _ if status == Status::Occurred => (Status::Occurred, Some(clamp_minute(minute as i32 + 30))),
                _ => (Status::DidNotOccur, None),
            };
            events.push(make_record(
                next_id,
                &target,
                day,
                corr_status,
                corr_minute,
                corr_recorded_at,
                Source::Correction,
            ));
            next_id += 1;
        }
    }
    events
}

fn scenario_discriminant(scenario: Scenario) -> u64 {
    ALL_SCENARIOS.iter().position(|&s| s == scenario).unwrap() as u64 + 1
}
