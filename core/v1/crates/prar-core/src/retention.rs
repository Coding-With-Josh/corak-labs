use std::collections::BTreeMap;

use crate::assimilation::{
    build_candidates, build_weight_records, select_candidate, update_losses, weights_for, InductionState,
};
use crate::recognition::{collect_history, summarize_pattern};
use crate::store::Store;
use crate::time::{interval_around, nearest_rank_percentile};
use crate::types::{
    AbstentionReason, BehaviorId, ForecastRecord, ForecastRequest, ForecastTask,
    PersonId, PrarConfig, Status, UtcMillis, ValidationError,
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct InductionKey {
    person: PersonId,
    behavior: BehaviorId,
    task: ForecastTask,
}

#[derive(Debug, Default, Clone)]
pub struct Engine {
    pub store: Store,
    induction: BTreeMap<InductionKey, InductionState>,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn config_validate(config: &PrarConfig) -> Result<(), ValidationError> {
        config.validate()
    }

    fn induction_state_mut(&mut self, key: InductionKey) -> &mut InductionState {
        self.induction.entry(key).or_insert_with(InductionState::new)
    }

    fn induction_state(&self, key: &InductionKey) -> InductionState {
        self.induction.get(key).cloned().unwrap_or_else(InductionState::new)
    }

    pub fn delete_person(&mut self, person: &PersonId) {
        self.store.delete_person(person);
        self.induction.retain(|k, _| &k.person != person);
    }

    /// Returns number of derived induction states (for deletion verification, test 12).
    pub fn derived_state_count(&self) -> usize {
        self.induction.len()
    }

    /// Read-only view of the derived induction losses for a person/behavior/task.
    pub fn induction_losses(
        &self,
        person: &PersonId,
        behavior: &BehaviorId,
        task: ForecastTask,
    ) -> InductionState {
        self.induction_state(&InductionKey {
            person: person.clone(),
            behavior: behavior.clone(),
            task,
        })
    }

    /// Build a forecast for a request. Does NOT append to forecast log unless `commit` is true.
    /// Uses current induction state (caller controls replay).
    pub fn forecast_with_state(
        &self,
        req: &ForecastRequest,
        config: &PrarConfig,
        state: &InductionState,
    ) -> Result<ForecastRecord, ValidationError> {
        config.validate()?;
        if req.person.0.trim().is_empty() {
            return Err(ValidationError::EmptyPerson);
        }
        if req.behavior.0.trim().is_empty() {
            return Err(ValidationError::EmptyBehavior);
        }
        if req.task == ForecastTask::Conditional && req.companion_behavior.is_none() {
            return Err(ValidationError::MissingCompanionEvent);
        }

        let history = collect_history(
            &self.store,
            &req.person,
            &req.behavior,
            req.target_date,
            req.tau,
            req.task,
            config,
        );
        let summary = summarize_pattern(&history, &req.behavior, config);

        let mut global_abstentions: Vec<AbstentionReason> = Vec::new();
        if summary.known_days < config.readiness_min_known_days {
            global_abstentions.push(AbstentionReason::NotEnoughKnownDays);
        }
        if summary.occurrences < config.readiness_min_occurrence_times {
            global_abstentions.push(AbstentionReason::NotEnoughOccurrenceTimes);
        }

        // Conditional eligibility: must have companion event visible and target not already
        // occurred by tau among visible records.
        // Threat closed (Phase 3): late-arriving information injection in abstention.
        // Every read below goes through day_outcome(..., req.tau), which filters strictly
        // recorded_at < req.tau. A target that occurred before tau but was logged later is
        // invisible here and is left to benchmark scoring to exclude; the engine must not
        // use it to abstain.
        if req.task == ForecastTask::Conditional {
            let companion = req.companion_behavior.as_ref().ok_or(ValidationError::MissingCompanionEvent)?;
            let comp = self.store.day_outcome(&req.person, companion, req.target_date, req.tau, config);
            let has_companion = comp.as_ref().map(|r| r.status == Status::Occurred).unwrap_or(false);
            if !has_companion {
                global_abstentions.push(AbstentionReason::NoCompanionEvent);
            }
            // Only a visible occurrence with occurred_at_utc < tau can block the conditional
            // forecast. A visible pre-log of a future occurrence cannot.
            let target = self.store.day_outcome(&req.person, &req.behavior, req.target_date, req.tau, config);
            if let Some(t) = target {
                if t.status == Status::Occurred
                    && t.occurred_at_utc.map(|at| at.0 < req.tau.0).unwrap_or(false)
                {
                    global_abstentions.push(AbstentionReason::TargetAlreadyOccurredByTau);
                }
            }
        }

        let (mut candidates, _evidence) = build_candidates(&self.store, req, config);

        // If readiness not met, force abstention.
        let readiness_blocks_occ = global_abstentions.iter().any(|r| matches!(r, AbstentionReason::NotEnoughKnownDays | AbstentionReason::NoCompanionEvent | AbstentionReason::TargetAlreadyOccurredByTau));
        let readiness_blocks_time = global_abstentions.iter().any(|r| matches!(r, AbstentionReason::NotEnoughKnownDays | AbstentionReason::NotEnoughOccurrenceTimes | AbstentionReason::NoCompanionEvent | AbstentionReason::TargetAlreadyOccurredByTau));
        if readiness_blocks_occ || readiness_blocks_time {
            for c in &mut candidates {
                if readiness_blocks_occ {
                    c.occurrence_probability = None;
                }
                if readiness_blocks_time {
                    c.predicted_minute = None;
                    c.interval_low_minute = None;
                    c.interval_high_minute = None;
                }
                for r in &global_abstentions {
                    if !c.abstention_reasons.contains(r) {
                        c.abstention_reasons.push(r.clone());
                    }
                }
            }
        }

        let occ_weights = weights_for(&candidates, state, config, false);
        let time_weights = weights_for(&candidates, state, config, true);
        let selected_occurrence = select_candidate(&occ_weights);
        let selected_timing = select_candidate(&time_weights);

        let mut occurrence_probability = None;
        let mut predicted_minute = None;
        let mut interval_low_minute = None;
        let mut interval_high_minute = None;
        let mut abstention_reasons = global_abstentions.clone();

        // Rev 3 rule 3: occurrence probability is the Induction-weighted average of all
        // active occurrence candidates (spec §5.3). Fail closed on non-finite terms.
        if occ_weights.is_empty() {
            if !abstention_reasons.contains(&AbstentionReason::NoActiveCandidate) {
                abstention_reasons.push(AbstentionReason::NoActiveCandidate);
            }
        } else {
            let mut weighted_sum = 0.0;
            let mut weight_sum = 0.0;
            let mut valid = true;
            for (id, w) in &occ_weights {
                let q = candidates
                    .iter()
                    .find(|c| c.candidate == *id)
                    .and_then(|c| c.occurrence_probability);
                match q {
                    Some(qv) if w.is_finite() && qv.is_finite() => {
                        weighted_sum += w * qv;
                        weight_sum += w;
                    }
                    _ => {
                        valid = false;
                        break;
                    }
                }
            }
            if valid && weight_sum.is_finite() && weight_sum > 0.0 {
                let avg = weighted_sum / weight_sum;
                if avg.is_finite() {
                    occurrence_probability = Some(avg.clamp(0.0, 1.0));
                }
            }
            if occurrence_probability.is_none() && !abstention_reasons.contains(&AbstentionReason::NoActiveCandidate) {
                abstention_reasons.push(AbstentionReason::NoActiveCandidate);
            }
        }

        // Time remains the selected timing candidate's; rev 3 rule 4 replaces its interval
        // with the 80th percentile of that candidate's past walk-forward errors once >= 10.
        if let Some(sel) = selected_timing {
            if let Some(c) = candidates.iter().find(|c| c.candidate == sel) {
                predicted_minute = c.predicted_minute;
                interval_low_minute = c.interval_low_minute;
                interval_high_minute = c.interval_high_minute;
                if let Some(mu) = predicted_minute {
                    let errors: Vec<f64> = state
                        .timing_errors_for(sel)
                        .iter()
                        .copied()
                        .filter(|v| v.is_finite())
                        .collect();
                    if errors.len() >= config.interval_error_min_samples {
                        let mut sorted_errors = errors;
                        if let Some(delta) = nearest_rank_percentile(&mut sorted_errors, config.interval_percentile) {
                            if delta.is_finite() {
                                let (lo, hi) = interval_around(mu, delta);
                                interval_low_minute = Some(lo);
                                interval_high_minute = Some(hi);
                            } else {
                                // Rev 3 fail-closed: no interval on invalid percentile.
                                interval_low_minute = None;
                                interval_high_minute = None;
                            }
                        }
                    }
                }
            }
        } else if !abstention_reasons.contains(&AbstentionReason::NoActiveCandidate) {
            abstention_reasons.push(AbstentionReason::NoActiveCandidate);
        }

        let weights = build_weight_records(&candidates, state, config);

        Ok(ForecastRecord {
            spec_version: config.spec_version.clone(),
            person: req.person.clone(),
            behavior: req.behavior.clone(),
            target_date: req.target_date,
            task: req.task,
            tau: req.tau,
            candidates,
            weights,
            selected_occurrence,
            selected_timing,
            occurrence_probability,
            predicted_minute,
            interval_low_minute,
            interval_high_minute,
            abstention_reasons,
            evidence_known_days: summary.known_days,
            evidence_occurrence_times: summary.occurrences,
        })
    }

    /// Forecast and commit forecast record. Does not update induction losses.
    pub fn forecast_and_commit(
        &mut self,
        req: &ForecastRequest,
        config: &PrarConfig,
    ) -> Result<ForecastRecord, ValidationError> {
        let key = InductionKey { person: req.person.clone(), behavior: req.behavior.clone(), task: req.task };
        let state = self.induction_state(&key);
        let record = self.forecast_with_state(req, config, &state)?;
        self.store.append_forecast(record.clone());
        Ok(record)
    }

    /// Observe outcome for a target date and update induction losses for a task.
    /// This uses candidate conclusions rebuilt from visibility at tau (the evaluation time).
    pub fn observe_and_update(
        &mut self,
        req: &ForecastRequest,
        config: &PrarConfig,
    ) -> Result<(), ValidationError> {
        config.validate()?;
        let key = InductionKey { person: req.person.clone(), behavior: req.behavior.clone(), task: req.task };
        let state_snapshot = self.induction_state(&key);
        let (candidates, _evidence) = build_candidates(&self.store, req, config);
        let occ_weights = weights_for(&candidates, &state_snapshot, config, false);
        let time_weights = weights_for(&candidates, &state_snapshot, config, true);

        // Outcome visible at tau.
        let outcome = self.store.day_outcome(&req.person, &req.behavior, req.target_date, req.tau, config);
        let (actual_occurred, actual_minute) = match outcome {
            Some(rec) if rec.status == Status::Occurred => (Some(true), rec.local_minute.map(|m| m as f64)),
            Some(rec) if rec.status == Status::DidNotOccur => (Some(false), None),
            _ => (None, None), // unobserved/missing => no update
        };

        let state = self.induction_state_mut(key);
        if actual_occurred.is_some() {
            update_losses(state, &candidates, &occ_weights, actual_occurred, actual_minute, false);
        }
        if actual_occurred == Some(true) && actual_minute.is_some() {
            update_losses(state, &candidates, &time_weights, actual_occurred, actual_minute, true);
        }
        Ok(())
    }

    /// Replay procedure (spec §7) for one forecast. Rebuilds induction state from earlier days in date order.
    pub fn replay_forecast(
        &mut self,
        req: &ForecastRequest,
        config: &PrarConfig,
        day_ahead_tau_for_date: impl Fn(crate::types::LocalDate) -> UtcMillis,
    ) -> Result<ForecastRecord, ValidationError> {
        config.validate()?;
        let key = InductionKey { person: req.person.clone(), behavior: req.behavior.clone(), task: req.task };
        // Reset state for this key (rebuildable).
        self.induction.insert(key.clone(), InductionState::new());

        // Collect target dates from visible history before target.
        let mut dates = self.store.visible_dates_for_behavior(&req.person, &req.behavior, req.tau);
        dates.retain(|d| d.days_since_epoch < req.target_date.days_since_epoch);
        dates.sort_by_key(|d| d.days_since_epoch);

        for date in dates {
            let tau_day = day_ahead_tau_for_date(date);
            // Only learn from days whose issue time is before current request tau.
            if tau_day.0 >= req.tau.0 {
                continue;
            }
            let past_req = ForecastRequest {
                person: req.person.clone(),
                behavior: req.behavior.clone(),
                target_date: date,
                task: req.task,
                tau: tau_day,
                companion_behavior: req.companion_behavior.clone(),
            };
            // Candidate eligibility at that day's own issue time uses only V(tau_day).
            if req.task == ForecastTask::Conditional {
                let Some(companion) = &req.companion_behavior else { continue; };
                let comp = self.store.day_outcome(&req.person, companion, date, tau_day, config);
                let has_companion = comp.as_ref().map(|r| r.status == Status::Occurred).unwrap_or(false);
                if !has_companion {
                    continue;
                }
            }
            // Build candidates using only what was visible at that day's issue time.
            let (candidates, _) = build_candidates(&self.store, &past_req, config);
            // Threat closed (Phase 3): label leakage into replay losses.
            // The skip decision is made from records visible at the request tau, not tau_day:
            // if the target occurred before tau_day, skip this day's loss update even when the
            // outcome was logged after tau_day. Benchmark-side scoring exclusion, not evidence
            // for the past day's forecast.
            let outcome = self.store.day_outcome(&req.person, &req.behavior, date, req.tau, config);
            if let Some(t) = &outcome {
                if t.status == Status::Occurred
                    && t.occurred_at_utc.map(|at| at.0 < tau_day.0).unwrap_or(false)
                {
                    continue;
                }
            }
            let state_snapshot = self.induction_state(&key);
            let occ_weights = weights_for(&candidates, &state_snapshot, config, false);
            let time_weights = weights_for(&candidates, &state_snapshot, config, true);
            let (actual_occurred, actual_minute) = match outcome {
                Some(rec) if rec.status == Status::Occurred => (Some(true), rec.local_minute.map(|m| m as f64)),
                Some(rec) if rec.status == Status::DidNotOccur => (Some(false), None),
                _ => (None, None),
            };
            let state = self.induction_state_mut(key.clone());
            if actual_occurred.is_some() {
                update_losses(state, &candidates, &occ_weights, actual_occurred, actual_minute, false);
            }
            if actual_occurred == Some(true) && actual_minute.is_some() {
                update_losses(state, &candidates, &time_weights, actual_occurred, actual_minute, true);
            }
        }

        let state = self.induction_state(&key);
        let record = self.forecast_with_state(req, config, &state)?;
        self.store.append_forecast(record.clone());
        Ok(record)
    }
}
