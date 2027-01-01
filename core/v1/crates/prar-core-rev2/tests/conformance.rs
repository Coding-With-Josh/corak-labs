//! Spec §9 conformance tests (all 12 required).
//! All records are synthetic; times/dates are day offsets from epoch (local calendar proxy).

use prar_core_rev2::assimilation::{update_losses, weights_for, InductionState};
use prar_core_rev2::recognition::summarize_pattern;
use prar_core_rev2::retention::Engine;
use prar_core_rev2::store::Store;
use prar_core_rev2::time::d_circ;
use prar_core_rev2::types::{
    AbstentionReason, BehaviorId, CandidateConclusion, CandidateId, EventRecord, ForecastRequest,
    ForecastTask, LocalDate, PersonId, PrarConfig, RecordId, Source, Status, UtcMillis,
};

const DAY_MS: i64 = 86_400_000;
const PERSON: &str = "p1";
const BEHAVIOR: &str = "wake";
const COMPANION: &str = "workout";

fn tau_for_day(day: i32) -> UtcMillis {
    UtcMillis(day as i64 * DAY_MS)
}

fn tau_for_local_date(day: LocalDate) -> UtcMillis {
    tau_for_day(day.days_since_epoch)
}

fn date(day: i32) -> LocalDate {
    LocalDate::from_days_since_epoch(day)
}

fn person() -> PersonId {
    PersonId(PERSON.to_string())
}

fn behavior() -> BehaviorId {
    BehaviorId(BEHAVIOR.to_string())
}

fn companion() -> BehaviorId {
    BehaviorId(COMPANION.to_string())
}

fn rec(
    id: u64,
    who: &PersonId,
    beh: &BehaviorId,
    day: i32,
    status: Status,
    minute: Option<u16>,
    recorded_at: UtcMillis,
    source: Source,
) -> EventRecord {
    let (local_minute, occurred_at_utc) = match status {
        Status::Occurred => (minute, Some(UtcMillis(recorded_at.0 - 60_000))),
        Status::DidNotOccur | Status::Unobserved => (None, None),
    };
    EventRecord {
        record_id: RecordId(id),
        person: who.clone(),
        behavior: beh.clone(),
        local_date: date(day),
        status,
        local_minute,
        occurred_at_utc,
        timezone: "UTC".to_string(),
        recorded_at,
        source,
    }
}

fn req_day_ahead(day: i32) -> ForecastRequest {
    ForecastRequest {
        person: person(),
        behavior: behavior(),
        target_date: date(day),
        task: ForecastTask::DayAhead,
        tau: tau_for_day(day),
        companion_behavior: None,
    }
}

/// Stable history: days 0..=13 occurred at 08:00 (480), logged at 23:00 same day.
/// Forecast target: day 14 at τ = 00:00 day 14.
fn stable_engine() -> Engine {
    let mut eng = Engine::new();
    for day in 0..14 {
        let logged_at = UtcMillis(tau_for_day(day + 1).0 - 3_600_000);
        eng.store
            .append_event(rec(
                (day + 1) as u64,
                &person(),
                &behavior(),
                day,
                Status::Occurred,
                Some(480),
                logged_at,
                Source::Synthetic,
            ))
            .unwrap();
    }
    eng
}

fn forecast_stable(eng: &Engine) -> prar_core_rev2::types::ForecastRecord {
    eng.forecast_with_state(&req_day_ahead(14), &PrarConfig::default(), &InductionState::new())
        .unwrap()
}

// 1. Records received at or after τ do not change the forecast.
#[test]
fn conformance_01_records_at_or_after_tau_are_invisible() {
    let base = forecast_stable(&stable_engine());
    let mut eng = stable_engine();
    // Record at τ for an earlier day (correction) and one after τ.
    eng.store
        .append_event(rec(
            100,
            &person(),
            &behavior(),
            5,
            Status::Occurred,
            Some(600),
            tau_for_day(14),
            Source::Correction,
        ))
        .unwrap();
    eng.store
        .append_event(rec(
            101,
            &person(),
            &behavior(),
            6,
            Status::DidNotOccur,
            None,
            UtcMillis(tau_for_day(14).0 + 1000),
            Source::Synthetic,
        ))
        .unwrap();
    let after = forecast_stable(&eng);
    assert_eq!(base, after);
}

// 2. A later correction does not alter an issued forecast.
#[test]
fn conformance_02_later_correction_does_not_alter_issued_forecast() {
    let mut eng = stable_engine();
    let issued = eng.forecast_and_commit(&req_day_ahead(14), &PrarConfig::default()).unwrap();
    // Later correction to an earlier day.
    eng.store
        .append_event(rec(
            200,
            &person(),
            &behavior(),
            5,
            Status::Occurred,
            Some(700),
            UtcMillis(tau_for_day(14).0 + 60_000),
            Source::Correction,
        ))
        .unwrap();
    assert_eq!(eng.store.forecasts().len(), 1);
    assert_eq!(eng.store.forecasts()[0], issued);
    // Same τ replay with same state is still unchanged.
    assert_eq!(forecast_stable(&eng), issued);
}

// 3. A day-ahead forecast ignores everything about the target day.
#[test]
fn conformance_03_day_ahead_ignores_target_day() {
    let base = forecast_stable(&stable_engine());
    let mut eng = stable_engine();
    // Target-day record visible before τ (early log) and after τ.
    eng.store
        .append_event(rec(
            300,
            &person(),
            &behavior(),
            14,
            Status::Occurred,
            Some(900),
            UtcMillis(tau_for_day(14).0 - 60_000),
            Source::Synthetic,
        ))
        .unwrap();
    eng.store
        .append_event(rec(
            301,
            &person(),
            &behavior(),
            14,
            Status::DidNotOccur,
            None,
            UtcMillis(tau_for_day(14).0 + 60_000),
            Source::Synthetic,
        ))
        .unwrap();
    assert_eq!(forecast_stable(&eng), base);
}

// 4. Shuffling the input log changes nothing.
#[test]
fn conformance_04_shuffled_log_gives_same_output() {
    let eng_a = stable_engine();
    let mut eng_b = Engine::new();
    let records: Vec<EventRecord> = eng_a.store.events().to_vec();
    // Reverse order of appends (record_ids unchanged).
    for r in records.iter().rev() {
        eng_b.store.append_event(r.clone()).unwrap();
    }
    assert_eq!(forecast_stable(&eng_a), forecast_stable(&eng_b));
}

// 5. An unobserved day changes no state.
#[test]
fn conformance_05_unobserved_day_changes_no_state() {
    // Baseline: day 7 missing entirely (unobserved by absence).
    let mut base_eng = Engine::new();
    for day in 0..14 {
        if day == 7 {
            continue;
        }
        let logged_at = UtcMillis(tau_for_day(day + 1).0 - 3_600_000);
        base_eng
            .store
            .append_event(rec(
                (day + 1) as u64,
                &person(),
                &behavior(),
                day,
                Status::Occurred,
                Some(480),
                logged_at,
                Source::Synthetic,
            ))
            .unwrap();
    }
    let base = forecast_stable(&base_eng);

    // Same, but day 7 is explicitly unobserved (should be identical to missing).
    let mut eng = base_eng.clone();
    eng.store
        .append_event(rec(
            777,
            &person(),
            &behavior(),
            7,
            Status::Unobserved,
            None,
            UtcMillis(tau_for_day(8).0 - 3_600_000),
            Source::Synthetic,
        ))
        .unwrap();
    let after = forecast_stable(&eng);
    assert_eq!(base, after);

    let history = prar_core_rev2::recognition::collect_history(
        &eng.store,
        &person(),
        &behavior(),
        date(14),
        tau_for_day(14),
        ForecastTask::DayAhead,
        &PrarConfig::default(),
    );
    let summary = summarize_pattern(&history, &behavior(), &PrarConfig::default());
    assert_eq!(summary.known_days, 13);
    assert_eq!(summary.occurrences, 13);
}

// 6. did_not_occur changes occurrence but not timing.
#[test]
fn conformance_06_did_not_occur_changes_occurrence_not_timing() {
    let base = forecast_stable(&stable_engine());
    let mut eng = stable_engine();
    eng.store
        .append_event(rec(
            400,
            &person(),
            &behavior(),
            7,
            Status::DidNotOccur,
            None,
            UtcMillis(tau_for_day(14).0 - 1000),
            Source::Synthetic,
        ))
        .unwrap();
    let after = forecast_stable(&eng);
    assert_ne!(after.occurrence_probability, base.occurrence_probability);
    assert!(after.occurrence_probability.unwrap() < base.occurrence_probability.unwrap());
    assert_eq!(after.predicted_minute, base.predicted_minute);
}

// 7. d(23:59, 00:01) equals 2.
#[test]
fn conformance_07_midnight_wrap_distance() {
    assert!((d_circ(1439.0, 1.0) - 2.0).abs() < 1e-9);
}

// 8. Active candidate weights sum to 1.
#[test]
fn conformance_08_active_weights_sum_to_one() {
    let eng = stable_engine();
    let config = PrarConfig::default();
    let forecast = forecast_stable(&eng);
    let mut state = InductionState::new();
    // Give non-zero losses to ensure softmax is exercised.
    state.set_loss(CandidateId::H1Usual, false, 0.1);
    state.set_loss(CandidateId::H2DayType, false, 0.2);
    state.set_loss(CandidateId::H3Recent, false, 0.0);
    state.set_loss(CandidateId::H4Smoothed, false, 0.3);
    let occ = weights_for(&forecast.candidates, &state, &config, false);
    let time = weights_for(&forecast.candidates, &state, &config, true);
    assert!(!occ.is_empty());
    assert!(!time.is_empty());
    assert!((occ.iter().map(|(_, w)| w).sum::<f64>() - 1.0).abs() < 1e-9);
    assert!((time.iter().map(|(_, w)| w).sum::<f64>() - 1.0).abs() < 1e-9);
}

// 9. Identical candidates keep equal weights.
#[test]
fn conformance_09_identical_candidates_equal_weights() {
    let config = PrarConfig::default();
    let make = |c: CandidateId| CandidateConclusion {
        candidate: c,
        occurrence_probability: Some(0.5),
        predicted_minute: Some(480.0),
        interval_low_minute: Some(460.0),
        interval_high_minute: Some(500.0),
        abstention_reasons: vec![],
        evidence_known_days: 10,
        evidence_occurrence_times: 10,
    };
    let candidates = CandidateId::all().iter().map(|&c| make(c)).collect::<Vec<_>>();
    let state = InductionState::new();
    let occ = weights_for(&candidates, &state, &config, false);
    let time = weights_for(&candidates, &state, &config, true);
    assert_eq!(occ.len(), 5);
    assert_eq!(time.len(), 5);
    let expected = 0.2;
    for (_, w) in &occ {
        assert!((w - expected).abs() < 1e-9);
    }
    for (_, w) in &time {
        assert!((w - expected).abs() < 1e-9);
    }
}

// 10. An abstaining candidate's loss is unchanged.
#[test]
fn conformance_10_abstaining_candidate_loss_unchanged() {
    let config = PrarConfig::default();
    let active = CandidateConclusion {
        candidate: CandidateId::H1Usual,
        occurrence_probability: Some(0.8),
        predicted_minute: Some(480.0),
        interval_low_minute: Some(470.0),
        interval_high_minute: Some(490.0),
        abstention_reasons: vec![],
        evidence_known_days: 10,
        evidence_occurrence_times: 10,
    };
    let abstaining = CandidateConclusion {
        candidate: CandidateId::H5AfterCompanion,
        occurrence_probability: None,
        predicted_minute: None,
        interval_low_minute: None,
        interval_high_minute: None,
        abstention_reasons: vec![AbstentionReason::NoCompanionEvent],
        evidence_known_days: 0,
        evidence_occurrence_times: 0,
    };
    let candidates = vec![active, abstaining];
    let mut state = InductionState::new();
    state.set_loss(CandidateId::H5AfterCompanion, false, 0.75);
    state.set_loss(CandidateId::H5AfterCompanion, true, 0.9);
    let occ_weights = weights_for(&candidates, &state, &config, false);
    let time_weights = weights_for(&candidates, &state, &config, true);
    update_losses(&mut state, &candidates, &occ_weights, Some(true), Some(480.0), false);
    update_losses(&mut state, &candidates, &time_weights, Some(true), Some(480.0), true);
    assert!((state.loss_for(CandidateId::H5AfterCompanion, false) - 0.75).abs() < 1e-12);
    assert!((state.loss_for(CandidateId::H5AfterCompanion, true) - 0.9).abs() < 1e-12);
}

// 11. The same log and version give identical output.
#[test]
fn conformance_11_determinism_same_log_and_version() {
    let config = PrarConfig::default();
    let a = stable_engine().forecast_and_commit(&req_day_ahead(14), &config).unwrap();
    let b = stable_engine().forecast_and_commit(&req_day_ahead(14), &config).unwrap();
    assert_eq!(a, b);

    let mut eng1 = stable_engine();
    let replay1 = eng1
        .replay_forecast(&req_day_ahead(14), &config, tau_for_local_date)
        .unwrap();
    let mut eng2 = stable_engine();
    let replay2 = eng2
        .replay_forecast(&req_day_ahead(14), &config, tau_for_local_date)
        .unwrap();
    assert_eq!(replay1, replay2);
    assert_eq!(replay1.spec_version, config.spec_version);
}

// 12. Deleting a person leaves no record or derived result.
#[test]
fn conformance_12_deleting_person_removes_all_records_and_derived_state() {
    let mut eng = stable_engine();
    let other = PersonId("p2".to_string());
    eng.store
        .append_event(rec(
            999,
            &other,
            &behavior(),
            1,
            Status::Occurred,
            Some(600),
            tau_for_day(2),
            Source::Synthetic,
        ))
        .unwrap();
    eng.forecast_and_commit(&req_day_ahead(14), &PrarConfig::default()).unwrap();
    // Create derived induction state for p1.
    eng.observe_and_update(&req_day_ahead(14), &PrarConfig::default()).unwrap();
    assert!(eng.derived_state_count() >= 1);
    assert!(!eng.store.events().is_empty());

    eng.delete_person(&person());
    assert!(eng.store.events().iter().all(|r| r.person != person()));
    assert!(eng.store.forecasts().iter().all(|f| f.person != person()));
    assert_eq!(eng.derived_state_count(), 0);
    // Recall/forecast for deleted person returns abstention with empty history.
    let after = eng.forecast_with_state(&req_day_ahead(14), &PrarConfig::default(), &InductionState::new()).unwrap();
    assert_eq!(after.evidence_known_days, 0);
    assert!(after.occurrence_probability.is_none());
    assert!(after.predicted_minute.is_none());
}

/// Additional guard: conditional forecast cannot use companion event received at or after τ.
#[test]
fn conditional_visibility_guard() {
    let mut eng = stable_engine();
    // Companion history days 0..13 visible before τ; today's companion received at τ (not visible).
    for day in 0..14 {
        let logged_at = UtcMillis(tau_for_day(day + 1).0 - 3_600_000);
        eng.store
            .append_event(rec(
                1000 + day as u64,
                &person(),
                &companion(),
                day,
                Status::Occurred,
                Some(420),
                logged_at,
                Source::Synthetic,
            ))
            .unwrap();
    }
    let req = ForecastRequest {
        person: person(),
        behavior: behavior(),
        target_date: date(14),
        task: ForecastTask::Conditional,
        tau: tau_for_day(14),
        companion_behavior: Some(companion()),
    };
    let no_companion = eng.forecast_with_state(&req, &PrarConfig::default(), &InductionState::new()).unwrap();
    assert!(no_companion.abstention_reasons.contains(&AbstentionReason::NoCompanionEvent));

    // Add companion event for day 14 one second before τ.
    eng.store
        .append_event(rec(
            2000,
            &person(),
            &companion(),
            14,
            Status::Occurred,
            Some(415),
            UtcMillis(tau_for_day(14).0 - 1),
            Source::Synthetic,
        ))
        .unwrap();
    let with_companion = eng.forecast_with_state(&req, &PrarConfig::default(), &InductionState::new()).unwrap();
    assert!(!with_companion.abstention_reasons.contains(&AbstentionReason::NoCompanionEvent));
    // H5 becomes active (5+ training days).
    let h5 = with_companion.candidates.iter().find(|c| c.candidate == CandidateId::H5AfterCompanion).unwrap();
    assert!(h5.is_timing_active());
}

fn conditional_engine_with_visible_companion() -> (Engine, ForecastRequest) {
    let mut eng = stable_engine();
    // Companion history days 0..13 visible before τ.
    for day in 0..14 {
        let logged_at = UtcMillis(tau_for_day(day + 1).0 - 3_600_000);
        eng.store
            .append_event(rec(
                1000 + day as u64,
                &person(),
                &companion(),
                day,
                Status::Occurred,
                Some(420),
                logged_at,
                Source::Synthetic,
            ))
            .unwrap();
    }
    // Companion event for day 14 received one second before τ.
    eng.store
        .append_event(rec(
            2000,
            &person(),
            &companion(),
            14,
            Status::Occurred,
            Some(415),
            UtcMillis(tau_for_day(14).0 - 1),
            Source::Synthetic,
        ))
        .unwrap();
    let req = ForecastRequest {
        person: person(),
        behavior: behavior(),
        target_date: date(14),
        task: ForecastTask::Conditional,
        tau: tau_for_day(14),
        companion_behavior: Some(companion()),
    };
    (eng, req)
}

/// A target that occurred before τ but was logged after τ must not affect the engine forecast
/// or abstention. Benchmark scoring, not the engine, excludes late-known pre-τ occurrences.
#[test]
fn conditional_late_target_record_logged_after_tau_does_not_change_forecast() {
    let (mut eng, req) = conditional_engine_with_visible_companion();
    let config = PrarConfig::default();
    let base = eng.forecast_with_state(&req, &config, &InductionState::new()).unwrap();
    assert!(!base.abstention_reasons.contains(&AbstentionReason::TargetAlreadyOccurredByTau));

    let tau = req.tau;
    let late = EventRecord {
        record_id: RecordId(3000),
        person: person(),
        behavior: behavior(),
        local_date: req.target_date,
        status: Status::Occurred,
        local_minute: Some(900),
        occurred_at_utc: Some(UtcMillis(tau.0 - 5_000)), // occurred before τ
        timezone: "UTC".to_string(),
        recorded_at: UtcMillis(tau.0 + 5_000), // logged after τ
        source: Source::Synthetic,
    };
    eng.store.append_event(late).unwrap();

    let after = eng.forecast_with_state(&req, &config, &InductionState::new()).unwrap();
    assert_eq!(after, base);
    assert!(!after.abstention_reasons.contains(&AbstentionReason::TargetAlreadyOccurredByTau));
}

/// A visible target occurrence before τ can block the conditional forecast, but only because
/// its record was received before τ.
#[test]
fn conditional_visible_target_occurred_before_tau_abstains() {
    let (mut eng, req) = conditional_engine_with_visible_companion();
    let config = PrarConfig::default();
    let tau = req.tau;
    let visible_before_tau = EventRecord {
        record_id: RecordId(3001),
        person: person(),
        behavior: behavior(),
        local_date: req.target_date,
        status: Status::Occurred,
        local_minute: Some(900),
        occurred_at_utc: Some(UtcMillis(tau.0 - 5_000)),
        timezone: "UTC".to_string(),
        recorded_at: UtcMillis(tau.0 - 1),
        source: Source::Synthetic,
    };
    eng.store.append_event(visible_before_tau).unwrap();
    let after = eng.forecast_with_state(&req, &config, &InductionState::new()).unwrap();
    assert!(after.abstention_reasons.contains(&AbstentionReason::TargetAlreadyOccurredByTau));
    assert!(after.occurrence_probability.is_none());
    assert!(after.predicted_minute.is_none());
}

#[test]
fn config_validation_rejects_invalid_values() {
    let mut cfg = PrarConfig::default();
    cfg.alpha = 0.0;
    assert!(Engine::config_validate(&cfg).is_err());
    let mut cfg = PrarConfig::default();
    cfg.eta = -1.0;
    assert!(Engine::config_validate(&cfg).is_err());
}

#[test]
fn event_validation_rejects_invalid_records() {
    let mut eng = Store::new();
    let bad = rec(
        1,
        &person(),
        &behavior(),
        1,
        Status::Occurred,
        Some(1440),
        tau_for_day(2),
        Source::Synthetic,
    );
    assert!(eng.append_event(bad).is_err());
    assert!(eng.events().is_empty());
}
