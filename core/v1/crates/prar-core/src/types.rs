use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PersonId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BehaviorId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDate {
    /// Days since Unix epoch (1970-01-01) in the person's local calendar.
    /// This keeps v0.1 std-only and deterministic; callers map local calendar dates to this value.
    pub days_since_epoch: i32,
}

impl LocalDate {
    pub fn from_days_since_epoch(days_since_epoch: i32) -> Self {
        Self { days_since_epoch }
    }

    pub fn weekday_index(self) -> u8 {
        // 1970-01-01 was a Thursday. 0=Mon .. 6=Sun.
        let days = self.days_since_epoch.rem_euclid(7) as u8;
        (days + 3) % 7
    }

    pub fn is_weekend(self, config: &PrarConfig) -> bool {
        let wd = self.weekday_index();
        config.weekend_weekday_indices.contains(&wd)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcMillis(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Occurred,
    DidNotOccur,
    Unobserved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    SelfReport,
    Correction,
    Synthetic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    pub record_id: RecordId,
    pub person: PersonId,
    pub behavior: BehaviorId,
    pub local_date: LocalDate,
    pub status: Status,
    /// 0..=1439, present only if occurred.
    pub local_minute: Option<u16>,
    /// Present only if occurred.
    pub occurred_at_utc: Option<UtcMillis>,
    /// IANA timezone name in effect on local_date.
    pub timezone: String,
    /// UTC time system received the record.
    pub recorded_at: UtcMillis,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    InvalidMinute(u16),
    OccurredMinuteMissing,
    OccurredAtMissing,
    NonOccurredHasMinute,
    NonOccurredHasOccurredAt,
    EmptyTimezone,
    EmptyPerson,
    EmptyBehavior,
    InvalidConfig(String),
    MissingCompanionEvent,
    FutureOrEqualVisibility,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl std::error::Error for ValidationError {}

impl EventRecord {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.person.0.trim().is_empty() {
            return Err(ValidationError::EmptyPerson);
        }
        if self.behavior.0.trim().is_empty() {
            return Err(ValidationError::EmptyBehavior);
        }
        if self.timezone.trim().is_empty() {
            return Err(ValidationError::EmptyTimezone);
        }
        match self.status {
            Status::Occurred => {
                let minute = self.local_minute.ok_or(ValidationError::OccurredMinuteMissing)?;
                if minute > 1439 {
                    return Err(ValidationError::InvalidMinute(minute));
                }
                if self.occurred_at_utc.is_none() {
                    return Err(ValidationError::OccurredAtMissing);
                }
            }
            Status::DidNotOccur | Status::Unobserved => {
                if self.local_minute.is_some() {
                    return Err(ValidationError::NonOccurredHasMinute);
                }
                if self.occurred_at_utc.is_some() {
                    return Err(ValidationError::NonOccurredHasOccurredAt);
                }
            }
        }
        Ok(())
    }

    pub fn is_visible_at(&self, tau: UtcMillis) -> bool {
        // Spec §2.4: visible only if recorded_at is earlier than τ.
        self.recorded_at.0 < tau.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ForecastTask {
    DayAhead,
    Conditional,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForecastRequest {
    pub person: PersonId,
    pub behavior: BehaviorId,
    pub target_date: LocalDate,
    pub task: ForecastTask,
    /// Issue time τ. Caller is responsible for constructing τ per task rules.
    pub tau: UtcMillis,
    /// Required for conditional task; the companion behavior whose event must be visible at τ.
    pub companion_behavior: Option<BehaviorId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CandidateId {
    H1Usual,
    H2DayType,
    H3Recent,
    H4Smoothed,
    H5AfterCompanion,
}

impl CandidateId {
    pub fn number(self) -> u8 {
        match self {
            CandidateId::H1Usual => 1,
            CandidateId::H2DayType => 2,
            CandidateId::H3Recent => 3,
            CandidateId::H4Smoothed => 4,
            CandidateId::H5AfterCompanion => 5,
        }
    }

    pub fn all() -> [CandidateId; 5] {
        [
            CandidateId::H1Usual,
            CandidateId::H2DayType,
            CandidateId::H3Recent,
            CandidateId::H4Smoothed,
            CandidateId::H5AfterCompanion,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbstentionReason {
    NotEnoughKnownDays,
    NotEnoughOccurrenceTimes,
    NoActiveCandidate,
    NoCompanionEvent,
    CandidateInsufficientData,
    CandidateLowConcentration,
    TargetAlreadyOccurredByTau,
    InvalidInput(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CandidateConclusion {
    pub candidate: CandidateId,
    pub occurrence_probability: Option<f64>,
    pub predicted_minute: Option<f64>,
    pub interval_low_minute: Option<f64>,
    pub interval_high_minute: Option<f64>,
    pub abstention_reasons: Vec<AbstentionReason>,
    pub evidence_known_days: usize,
    pub evidence_occurrence_times: usize,
}

impl CandidateConclusion {
    pub fn is_occurrence_active(&self) -> bool {
        self.occurrence_probability.is_some()
    }
    pub fn is_timing_active(&self) -> bool {
        self.predicted_minute.is_some()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CandidateWeight {
    pub candidate: CandidateId,
    pub occurrence_weight: f64,
    pub timing_weight: f64,
    pub occurrence_loss: f64,
    pub timing_loss: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForecastRecord {
    pub spec_version: SpecVersion,
    pub person: PersonId,
    pub behavior: BehaviorId,
    pub target_date: LocalDate,
    pub task: ForecastTask,
    pub tau: UtcMillis,
    pub candidates: Vec<CandidateConclusion>,
    pub weights: Vec<CandidateWeight>,
    pub selected_occurrence: Option<CandidateId>,
    pub selected_timing: Option<CandidateId>,
    pub occurrence_probability: Option<f64>,
    pub predicted_minute: Option<f64>,
    pub interval_low_minute: Option<f64>,
    pub interval_high_minute: Option<f64>,
    pub abstention_reasons: Vec<AbstentionReason>,
    pub evidence_known_days: usize,
    pub evidence_occurrence_times: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecVersion(pub String);

impl Default for SpecVersion {
    fn default() -> Self {
        Self("prar-v0.1-draft-rev3".to_string())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrarConfig {
    pub spec_version: SpecVersion,
    /// Beta prior a (proposed 1.0)
    pub beta_a: f64,
    /// Beta prior b (proposed 1.0)
    pub beta_b: f64,
    /// H4 smoothing alpha (proposed 0.2)
    pub alpha: f64,
    /// Induction eta (proposed 2.0)
    pub eta: f64,
    /// H5 ridge lambda (proposed 0.1 in rev 3)
    pub lambda: f64,
    /// Readiness: min known days for occurrence (proposed 7)
    pub readiness_min_known_days: usize,
    /// Readiness: min occurrence times for timing (proposed 5)
    pub readiness_min_occurrence_times: usize,
    /// Candidate activation min known days for occurrence (proposed 3)
    pub candidate_min_known_days: usize,
    /// Candidate activation min occurrence times for timing (proposed 3)
    pub candidate_min_occurrence_times: usize,
    /// Candidate activation min resultant length R for timing (proposed 0.5)
    pub candidate_min_resultant_length: f64,
    /// Candidate activation min n*R^2 for timing (proposed 3)
    pub candidate_min_resultant_squared_n: f64,
    /// H5 min training days (proposed 5)
    pub h5_min_training_days: usize,
    /// Past walk-forward errors of the selected candidate required before using them for intervals (proposed 10)
    pub interval_error_min_samples: usize,
    /// H3 recent window in known days / occurrence times (proposed 7)
    pub recent_window: usize,
    /// Interval percentile (proposed 80)
    pub interval_percentile: u8,
    /// Weekend weekday indices, 0=Mon..6=Sun (proposed Sat,Sun)
    pub weekend_weekday_indices: Vec<u8>,
    /// One outcome per day: first occurrence (proposed true)
    pub first_occurrence_per_day: bool,
}

impl Default for PrarConfig {
    fn default() -> Self {
        Self {
            spec_version: SpecVersion::default(),
            beta_a: 1.0,
            beta_b: 1.0,
            alpha: 0.2,
            eta: 2.0,
            lambda: 0.1,
            readiness_min_known_days: 7,
            readiness_min_occurrence_times: 5,
            candidate_min_known_days: 3,
            candidate_min_occurrence_times: 3,
            candidate_min_resultant_length: 0.5,
            candidate_min_resultant_squared_n: 3.0,
            h5_min_training_days: 5,
            interval_error_min_samples: 10,
            recent_window: 7,
            interval_percentile: 80,
            weekend_weekday_indices: vec![5, 6],
            first_occurrence_per_day: true,
        }
    }
}

impl PrarConfig {
    pub fn validate(&self) -> Result<(), ValidationError> {
        if !(self.beta_a > 0.0 && self.beta_b > 0.0) {
            return Err(ValidationError::InvalidConfig("beta priors must be > 0".into()));
        }
        if !(self.alpha > 0.0 && self.alpha <= 1.0) || !self.alpha.is_finite() {
            return Err(ValidationError::InvalidConfig("alpha must be in (0,1]".into()));
        }
        if !(self.eta > 0.0) || !self.eta.is_finite() {
            return Err(ValidationError::InvalidConfig("eta must be > 0".into()));
        }
        if !(self.lambda >= 0.0) || !self.lambda.is_finite() {
            return Err(ValidationError::InvalidConfig("lambda must be >= 0".into()));
        }
        if self.readiness_min_known_days == 0 || self.readiness_min_occurrence_times == 0 {
            return Err(ValidationError::InvalidConfig("readiness thresholds must be >= 1".into()));
        }
        if self.candidate_min_known_days == 0 || self.candidate_min_occurrence_times == 0 {
            return Err(ValidationError::InvalidConfig("candidate thresholds must be >= 1".into()));
        }
        if !(self.candidate_min_resultant_length >= 0.0 && self.candidate_min_resultant_length <= 1.0)
            || !self.candidate_min_resultant_length.is_finite()
        {
            return Err(ValidationError::InvalidConfig("candidate_min_resultant_length must be in [0,1]".into()));
        }
        if !(self.candidate_min_resultant_squared_n > 0.0) || !self.candidate_min_resultant_squared_n.is_finite() {
            return Err(ValidationError::InvalidConfig("candidate_min_resultant_squared_n must be > 0".into()));
        }
        if self.h5_min_training_days == 0 || self.recent_window == 0 || self.interval_error_min_samples == 0 {
            return Err(ValidationError::InvalidConfig("window/training thresholds must be >= 1".into()));
        }
        if self.interval_percentile == 0 || self.interval_percentile > 100 {
            return Err(ValidationError::InvalidConfig("interval_percentile must be 1..=100".into()));
        }
        if self.weekend_weekday_indices.iter().any(|d| *d > 6) {
            return Err(ValidationError::InvalidConfig("weekday indices must be 0..=6".into()));
        }
        Ok(())
    }
}
