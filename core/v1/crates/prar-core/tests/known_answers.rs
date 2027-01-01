//! Known-answer tests with explicit tolerances. Expected values are fixed;
//! do not change them to make an implementation pass.

use prar_core::assimilation::{weights_for, InductionState};
use prar_core::recognition::{occurrence_probability_mean, DayObservation};
use prar_core::retention::Engine;
use prar_core::time::{angle_to_minute, d_circ, mean_direction, nearest_rank_percentile, smooth_unit_vectors};
use prar_core::types::{
    BehaviorId, CandidateConclusion, CandidateId, EventRecord, ForecastRequest, ForecastTask,
    LocalDate, PersonId, PrarConfig, RecordId, Source, Status, UtcMillis,
};

const DAY_MS: i64 = 86_400_000;

fn tau_for_day(day: i32) -> UtcMillis {
    UtcMillis(day as i64 * DAY_MS)
}

fn date(day: i32) -> LocalDate {
    LocalDate::from_days_since_epoch(day)
}

fn person() -> PersonId {
    PersonId("ka-p1".to_string())
}

fn behavior() -> BehaviorId {
    BehaviorId("target".to_string())
}

fn companion() -> BehaviorId {
    BehaviorId("companion".to_string())
}

fn rec(
    id: u64,
    who: &PersonId,
    beh: &BehaviorId,
    day: i32,
    minute: u16,
    recorded_at: UtcMillis,
) -> EventRecord {
    EventRecord {
        record_id: RecordId(id),
        person: who.clone(),
        behavior: beh.clone(),
        local_date: date(day),
        status: Status::Occurred,
        local_minute: Some(minute),
        occurred_at_utc: Some(UtcMillis(recorded_at.0 - 60_000)),
        timezone: "UTC".to_string(),
        recorded_at,
        source: Source::Synthetic,
    }
}

#[test]
fn known_circular_mean_0600_0700_0800() {
    let (mu, r, n) = mean_direction(&[360.0, 420.0, 480.0]).unwrap();
    assert_eq!(n, 3.0);
    assert!((mu - 420.0).abs() < 1e-6, "mu={}", mu); // 07:00
    assert!((r - 0.977).abs() < 0.001, "R={}", r);   // ≈ 0.977
}

#[test]
fn known_occurrence_probability_5_in_7_with_beta_1_1() {
    let mut history = Vec::new();
    for day in 0..5 {
        history.push(DayObservation {
            date: date(day),
            status: Status::Occurred,
            local_minute: Some(420.0),
        });
    }
    for day in 5..7 {
        history.push(DayObservation {
            date: date(day),
            status: Status::DidNotOccur,
            local_minute: None,
        });
    }
    let config = PrarConfig::default(); // a = b = 1
    let (known, occurrences, q) = occurrence_probability_mean(&history, &config);
    assert_eq!(known, 7);
    assert_eq!(occurrences, 5);
    assert!((q - 6.0 / 9.0).abs() < 1e-9, "q={}", q);
}

#[test]
fn known_smoothing_0700_new_0800_alpha_02_is_about_0712() {
    let (rc, rs) = smooth_unit_vectors(&[420.0, 480.0], 0.2).unwrap();
    let mu = angle_to_minute(rs.atan2(rc));
    assert!(d_circ(mu, 432.0) < 0.5, "mu={} (expected about 432 / 07:12)", mu);
}

#[test]
fn known_induction_weights_losses_004_and_036_eta_2() {
    let mut config = PrarConfig::default();
    config.eta = 2.0;
    let make_candidate = |candidate: CandidateId| CandidateConclusion {
        candidate,
        occurrence_probability: Some(0.5),
        predicted_minute: Some(420.0),
        interval_low_minute: Some(400.0),
        interval_high_minute: Some(440.0),
        abstention_reasons: vec![],
        evidence_known_days: 10,
        evidence_occurrence_times: 10,
    };
    let candidates = vec![
        make_candidate(CandidateId::H1Usual),
        make_candidate(CandidateId::H2DayType),
    ];
    let mut state = InductionState::new();
    state.set_loss(CandidateId::H1Usual, false, 0.04);
    state.set_loss(CandidateId::H2DayType, false, 0.36);

    let weights = weights_for(&candidates, &state, &config, false);
    assert_eq!(weights.len(), 2);
    let w1 = weights.iter().find(|(c, _)| *c == CandidateId::H1Usual).unwrap().1;
    let w2 = weights.iter().find(|(c, _)| *c == CandidateId::H2DayType).unwrap().1;
    assert!((w1 - 0.655).abs() < 0.001, "w1={}", w1);
    assert!((w2 - 0.345).abs() < 0.001, "w2={}", w2);
    assert!((w1 + w2 - 1.0).abs() < 1e-9);
}

#[test]
fn known_nearest_rank_80th_percentile_of_2_5_8_10_25_is_10() {
    let mut values = [2.0, 5.0, 8.0, 10.0, 25.0];
    let p80 = nearest_rank_percentile(&mut values, 80).unwrap();
    assert!((p80 - 10.0).abs() < 1e-9, "p80={}", p80);
}

#[test]
fn known_h5_recovers_clean_relationship_with_tiny_lambda() {
    // Rev 3 H5 basis: (1, Δh, w), where Δh is the companion's wrapped difference in hours
    // from the training circular mean. Clean synthetic relationship near the mean:
    // target = 480 + (companion - 420), no weekend effect.
    let mut config = PrarConfig::default();
    config.lambda = 1e-9;
    let mut eng = Engine::new();
    let n_days = 14;

    let mut next_id = 1u64;
    for day in 0..n_days {
        let comp_min = (420 + (day as i32 - 7) * 15) as u16;
        let target_min = (480 + (day as i32 - 7) * 15) as u16;
        let logged_at = UtcMillis(tau_for_day(day + 1).0 - 3_600_000);
        eng.store
            .append_event(rec(next_id, &person(), &companion(), day, comp_min, logged_at))
            .unwrap();
        next_id += 1;
        eng.store
            .append_event(rec(next_id, &person(), &behavior(), day, target_min, logged_at))
            .unwrap();
        next_id += 1;
    }

    // Target day's companion time, visible one second before τ.
    let tau = tau_for_day(n_days);
    eng.store
        .append_event(rec(
            next_id,
            &person(),
            &companion(),
            n_days,
            420, // 07:00 companion -> 08:00 expected target
            UtcMillis(tau.0 - 1),
        ))
        .unwrap();

    let req = ForecastRequest {
        person: person(),
        behavior: behavior(),
        target_date: date(n_days),
        task: ForecastTask::Conditional,
        tau,
        companion_behavior: Some(companion()),
    };
    let forecast = eng.forecast_with_state(&req, &config, &InductionState::new()).unwrap();
    let h5 = forecast
        .candidates
        .iter()
        .find(|c| c.candidate == CandidateId::H5AfterCompanion)
        .unwrap();
    assert!(h5.is_timing_active(), "H5 abstained: {:?}", h5.abstention_reasons);
    let predicted = h5.predicted_minute.unwrap();
    assert!(
        d_circ(predicted, 480.0) < 1.0,
        "H5 predicted {} min, expected about 480 min (08:00)",
        predicted
    );
}
