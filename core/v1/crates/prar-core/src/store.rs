use std::collections::BTreeMap;

use crate::types::{
    BehaviorId, EventRecord, ForecastRecord, LocalDate, PersonId, PrarConfig, UtcMillis,
    ValidationError,
};

/// Append-only event log plus issued forecast records.
/// Derived state is rebuildable from these records.
#[derive(Debug, Default, Clone)]
pub struct Store {
    events: Vec<EventRecord>,
    forecasts: Vec<ForecastRecord>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append an event record after validation. Append-only: no in-place mutation.
    pub fn append_event(&mut self, record: EventRecord) -> Result<(), ValidationError> {
        record.validate()?;
        // Enforce unique record_id (simple linear check; small v0.1).
        if self.events.iter().any(|r| r.record_id == record.record_id) {
            return Err(ValidationError::InvalidConfig("duplicate record_id".into()));
        }
        self.events.push(record);
        Ok(())
    }

    pub fn append_forecast(&mut self, forecast: ForecastRecord) {
        self.forecasts.push(forecast);
    }

    pub fn events(&self) -> &[EventRecord] {
        &self.events
    }

    pub fn forecasts(&self) -> &[ForecastRecord] {
        &self.forecasts
    }

    pub fn delete_person(&mut self, person: &PersonId) {
        self.events.retain(|r| &r.person != person);
        self.forecasts.retain(|f| &f.person != person);
    }

    /// Spec §2.4: visible records are those with recorded_at < τ.
    pub fn visible_events(&self, tau: UtcMillis) -> Vec<EventRecord> {
        let mut out: Vec<EventRecord> = self
            .events
            .iter()
            .filter(|r| r.is_visible_at(tau))
            .cloned()
            .collect();
        out.sort_by_key(|r| (r.recorded_at.0, r.record_id.0));
        out
    }

    /// Current visible record for person/behavior/date: greatest (recorded_at, record_id).
    pub fn current_visible_record(
        &self,
        person: &PersonId,
        behavior: &BehaviorId,
        date: LocalDate,
        tau: UtcMillis,
    ) -> Option<EventRecord> {
        self.events
            .iter()
            .filter(|r| {
                &r.person == person
                    && &r.behavior == behavior
                    && r.local_date == date
                    && r.is_visible_at(tau)
            })
            .max_by_key(|r| (r.recorded_at.0, r.record_id.0))
            .cloned()
    }

    /// Visible records for person/behavior before target_date (day-ahead) or all visible (caller filters).
    pub fn visible_records_for_behavior(
        &self,
        person: &PersonId,
        behavior: &BehaviorId,
        tau: UtcMillis,
    ) -> Vec<EventRecord> {
        let mut out: Vec<EventRecord> = self
            .events
            .iter()
            .filter(|r| &r.person == person && &r.behavior == behavior && r.is_visible_at(tau))
            .cloned()
            .collect();
        out.sort_by_key(|r| (r.recorded_at.0, r.record_id.0));
        out
    }

    /// Resolve the day's outcome for a behavior using visible records.
    /// Spec §2.4: a record with source=correction replaces every earlier-received record
    /// for that person/behavior/date. Among the visible records from the latest correction
    /// onward, use the earliest occurrence (when first_occurrence_per_day is enabled);
    /// a later correction to did_not_occur or unobserved leaves no occurrence in scope and
    /// therefore sticks.
    pub fn day_outcome(
        &self,
        person: &PersonId,
        behavior: &BehaviorId,
        date: LocalDate,
        tau: UtcMillis,
        config: &PrarConfig,
    ) -> Option<EventRecord> {
        let mut visible: Vec<&EventRecord> = self
            .events
            .iter()
            .filter(|r| {
                &r.person == person
                    && &r.behavior == behavior
                    && r.local_date == date
                    && r.is_visible_at(tau)
            })
            .collect();
        if visible.is_empty() {
            return None;
        }
        // Threat closed (Phase 3): correction resurrection / state injection.
        // Latest correction by receipt order (recorded_at, record_id) defines the new
        // baseline; everything earlier-received is discarded.
        let latest_correction = visible
            .iter()
            .filter(|r| r.source == crate::types::Source::Correction)
            .map(|r| (r.recorded_at.0, r.record_id.0))
            .max();
        if let Some(boundary) = latest_correction {
            visible.retain(|r| (r.recorded_at.0, r.record_id.0) >= boundary);
        }
        // Current record within the surviving window: greatest (recorded_at, record_id).
        let current = visible
            .iter()
            .max_by_key(|r| (r.recorded_at.0, r.record_id.0))
            .map(|r| (*r).clone())?;
        if !config.first_occurrence_per_day || current.status != crate::types::Status::Occurred {
            return Some(current);
        }
        // Earliest occurrence from the latest correction onward.
        let earliest = visible
            .iter()
            .filter(|r| r.status == crate::types::Status::Occurred)
            .min_by_key(|r| {
                (
                    r.occurred_at_utc.map(|t| t.0).unwrap_or(i64::MAX),
                    r.record_id.0,
                )
            })
            .map(|r| (*r).clone());
        Some(earliest.unwrap_or(current))
    }

    /// All dates with any visible record for person/behavior (current view), sorted.
    pub fn visible_dates_for_behavior(
        &self,
        person: &PersonId,
        behavior: &BehaviorId,
        tau: UtcMillis,
    ) -> Vec<LocalDate> {
        let mut dates: BTreeMap<i32, LocalDate> = BTreeMap::new();
        for r in self.events.iter().filter(|r| {
            &r.person == person && &r.behavior == behavior && r.is_visible_at(tau)
        }) {
            dates.insert(r.local_date.days_since_epoch, r.local_date);
        }
        dates.into_values().collect()
    }
}
