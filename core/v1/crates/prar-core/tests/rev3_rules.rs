//! Rev 3 rule conformance tests (spec draft rev 3, §5.2–5.3). Synthetic data only.

use prar_core::assimilation::{build_candidates, update_losses, InductionState};
use prar_core::retention::Engine;
use prar_core::time::{d_circ, nearest_rank_percentile};
use prar_core::types::{
    BehaviorId, CandidateId, EventRecord, ForecastRequest, ForecastTask, LocalDate, PersonId,
    PrarConfig, RecordId, Source, Status, UtcMillis,
};

const DAY_MS: i64 = 86_400_000;

fn date(day: i32) -> LocalDate {
    LocalDate::from_days_since_epoch(day)
}
fn tau(day: i32) -> UtcMillis {
    UtcMillis(day as i64 * DAY_MS)
}
fn person() -> PersonId {
    PersonId("p1".into())
}
fn behavior() -> BehaviorId {
    BehaviorId("wake".into())
}
fn companion() -> BehaviorId {
    BehaviorId("coffee".into())
}
fn rec(id: u64, beh: &BehaviorId, day: i32, minute: Option<u16>, recorded_at: UtcMillis) -> EventRecord {
    let occurred = minute.is_some();
    EventRecord {
        record_id: RecordId(id),
        person: person(),
        behavior: beh.clone(),
        local_date: date(day),
        status: if occurred { Status::Occurred } else { Status::DidNotOccur },
        local_minute: minute,
        occurred_at_utc: if occurred { Some(UtcMillis(recorded_at.0 - 60_000)) } else { None },
        timezone: "UTC".into(),
        recorded_at,
        source: Source::Synthetic,
    }
}
fn req(day: i32, task: ForecastTask, tau_val: UtcMillis) -> ForecastRequest {
    ForecastRequest {
        person: person(),
        behavior: behavior(),
        target_date: date(day),
        task,
        tau: tau_val,
        companion_behavior: Some(companion()),
    }
}

#[test]
fn rev3_defaults() {
    let c = PrarConfig::default();
    assert_eq!(c.spec_version.0, "prar-v0.1-draft-rev3");
    assert!((c.lambda - 0.1).abs() < 1e-12);
    assert!((c.candidate_min_resultant_length - 0.5).abs() < 1e-12);
    assert!((c.candidate_min_resultant_squared_n - 3.0).abs() < 1e-12);
    assert_eq!(c.interval_error_min_samples, 10);
}

#[test]
fn rule1_timing_gate_requires_r_and_n_r_squared() {
    let mut eng = Engine::new();
    let config = PrarConfig::default();
    // 3 tight occurrence times: R ~ 0.985 >= 0.5, but n*R^2 ~ 2.91 < 3 => abstain.
    // 10 tight occurrence times: n*R^2 ~ 9.8 >= 3 => active.
    for (day, minute) in [(1, 480u16), (2, 480), (3, 484)] {
        eng.store.append_event(rec(day as u64, &behavior(), day, Some(minute), tau(day + 1))).unwrap();
    }
    let (c3, _) = build_candidates(&eng.store, &req(4, ForecastTask::DayAhead, tau(4)), &config);
    let h1 = c3.iter().find(|c| c.candidate == CandidateId::H1Usual).unwrap();
    assert!(!h1.is_timing_active(), "3 times must fail n*R^2 >= 3: {:?}", h1.abstention_reasons);

    for day in 4..11 {
        eng.store.append_event(rec(day as u64, &behavior(), day, Some(480), tau(day + 1))).unwrap();
    }
    let (c10, _) = build_candidates(&eng.store, &req(11, ForecastTask::DayAhead, tau(11)), &config);
    let h1 = c10.iter().find(|c| c.candidate == CandidateId::H1Usual).unwrap();
    assert!(h1.is_timing_active(), "10 tight times must pass the gate");

    // Low concentration: 4 tight times plus 6 spread over the circle gives R ~ 0.4 < 0.5.
    let mut eng2 = Engine::new();
    let spread = [480u16, 480, 480, 480, 0, 144, 288, 720, 1008, 1296];
    for (i, m) in spread.iter().enumerate() {
        let day = i as i32 + 1;
        eng2.store.append_event(rec(i as u64 + 1, &behavior(), day, Some(*m), tau(day + 1))).unwrap();
    }
    let (c_low, _) = build_candidates(&eng2.store, &req(11, ForecastTask::DayAhead, tau(11)), &config);
    let h1 = c_low.iter().find(|c| c.candidate == CandidateId::H1Usual).unwrap();
    assert!(!h1.is_timing_active(), "R < 0.5 must abstain: {:?}", h1.abstention_reasons);
}

#[test]
fn rule2_h5_centered_wrapped_diff_feature_and_lambda() {
    let config = PrarConfig::default(); // lambda = 0.1
    let mut eng = Engine::new();
    let mut id = 1u64;
    for day in 1..=14 {
        let comp = (420 + (day - 8) * 15) as u16;
        let targ = (480 + (day - 8) * 15) as u16;
        let logged = tau(day + 1);
        eng.store.append_event(rec(id, &companion(), day, Some(comp), logged)).unwrap();
        id += 1;
        eng.store.append_event(rec(id, &behavior(), day, Some(targ), logged)).unwrap();
        id += 1;
    }
    eng.store.append_event(rec(id, &companion(), 15, Some(420), UtcMillis(tau(15).0 - 1))).unwrap();
    let f = eng.forecast_with_state(&req(15, ForecastTask::Conditional, tau(15)), &config, &InductionState::new()).unwrap();
    let h5 = f.candidates.iter().find(|c| c.candidate == CandidateId::H5AfterCompanion).unwrap();
    assert!(h5.is_timing_active(), "H5 abstained: {:?}", h5.abstention_reasons);
    assert!(d_circ(h5.predicted_minute.unwrap(), 480.0) < 2.0, "H5 predicted {}", h5.predicted_minute.unwrap());
}

#[test]
fn rule3_occurrence_probability_is_weighted_average_time_is_selected() {
    let config = PrarConfig::default();
    let mut eng = Engine::new();
    let mut id = 1u64;
    // 12 days: 6 weekday-like, 6 weekend-like, target day is a weekday (day 14 -> check).
    // Use day parity via weekday_index: days 0..=13, target 14; pick a target weekday.
    for day in 0..14 {
        let minute = if date(day).is_weekend(&config) { 900 } else { 480 };
        let logged = tau(day + 1);
        eng.store.append_event(rec(id, &behavior(), day, Some(minute), logged)).unwrap();
        id += 1;
    }
    let target = 21; // weekday_index(21) = (0+3)%7 = 3 (Thu)
    assert!(!date(target).is_weekend(&config));
    let r = req(target, ForecastTask::DayAhead, tau(target));
    let (candidates, _) = build_candidates(&eng.store, &r, &config);
    let mut state = InductionState::new();
    // Force H1 to win timing and occurrence weights to be non-degenerate.
    state.set_loss(CandidateId::H1Usual, true, 0.0);
    state.set_loss(CandidateId::H2DayType, true, 1.0);
    state.set_loss(CandidateId::H3Recent, true, 1.0);
    state.set_loss(CandidateId::H4Smoothed, true, 1.0);
    state.set_loss(CandidateId::H1Usual, false, 0.0);
    state.set_loss(CandidateId::H2DayType, false, 0.5);
    state.set_loss(CandidateId::H3Recent, false, 0.5);
    state.set_loss(CandidateId::H4Smoothed, false, 0.5);
    let f = eng.forecast_with_state(&r, &config, &state).unwrap();
    assert_eq!(f.selected_timing, Some(CandidateId::H1Usual));
    let sel = f.selected_occurrence.unwrap();
    let q_sel = candidates.iter().find(|c| c.candidate == sel).unwrap().occurrence_probability.unwrap();
    let ow = prar_core::assimilation::weights_for(&candidates, &state, &config, false);
    let expected: f64 = ow.iter().map(|(cid, w)| {
        let q = candidates.iter().find(|c| c.candidate == *cid).unwrap().occurrence_probability.unwrap();
        w * q
    }).sum();
    assert!((f.occurrence_probability.unwrap() - expected).abs() < 1e-9);
    assert!((f.occurrence_probability.unwrap() - q_sel).abs() > 1e-3, "weighted avg must differ from selected q");
    let pred_sel = candidates.iter().find(|c| c.candidate == CandidateId::H1Usual).unwrap().predicted_minute.unwrap();
    assert!((f.predicted_minute.unwrap() - pred_sel).abs() < 1e-9);
}

#[test]
fn rule4_interval_uses_selected_candidate_past_errors_after_10() {
    let config = PrarConfig::default();
    let mut eng = Engine::new();
    let mut id = 1u64;
    for day in 0..20 {
        let logged = tau(day + 1);
        eng.store.append_event(rec(id, &behavior(), day, Some(480), logged)).unwrap();
        id += 1;
    }
    let r = req(20, ForecastTask::DayAhead, tau(20));
    let (candidates, _) = build_candidates(&eng.store, &r, &config);
    let mut state = InductionState::new();
    for c in [CandidateId::H2DayType, CandidateId::H3Recent, CandidateId::H4Smoothed] {
        state.set_loss(c, true, 2.0);
        state.set_loss(c, false, 2.0);
    }
    // Record 9 walk-forward errors of 42 min via update_losses (rule 4 threshold = 10).
    for _ in 0..9 {
        update_losses(&mut state, &candidates, &[(CandidateId::H1Usual, 1.0)], Some(true), Some(438.0), true);
    }
    assert_eq!(state.timing_errors_for(CandidateId::H1Usual).len(), 9);
    let f9 = eng.forecast_with_state(&r, &config, &state).unwrap();
    let hw9 = d_circ(f9.predicted_minute.unwrap(), f9.interval_low_minute.unwrap());
    assert!((hw9 - 42.0).abs() > 1.0, "with 9 errors must use evidence method, got hw={}", hw9);

    update_losses(&mut state, &candidates, &[(CandidateId::H1Usual, 1.0)], Some(true), Some(438.0), true);
    assert_eq!(state.timing_errors_for(CandidateId::H1Usual).len(), 10);
    let f10 = eng.forecast_with_state(&r, &config, &state).unwrap();
    let hw10 = d_circ(f10.predicted_minute.unwrap(), f10.interval_low_minute.unwrap());
    assert!((hw10 - 42.0).abs() < 1e-6, "with 10 errors p80 must be 42, got hw={}", hw10);

    // Non-constant errors: p80 nearest rank of 10 errors.
    let mut state2 = state.clone();
    state2.timing_errors.insert(CandidateId::H1Usual.number(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 25.0]);
    let mut expected = state2.timing_errors[&CandidateId::H1Usual.number()].clone();
    let p80 = nearest_rank_percentile(&mut expected, 80).unwrap();
    let f2 = eng.forecast_with_state(&r, &config, &state2).unwrap();
    let hw2 = d_circ(f2.predicted_minute.unwrap(), f2.interval_low_minute.unwrap());
    assert!((hw2 - p80).abs() < 1e-6, "p80={}, hw={}", p80, hw2);
}
