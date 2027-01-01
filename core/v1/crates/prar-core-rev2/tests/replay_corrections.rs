//! Replay scoring visibility split and correction resolution tests.

use prar_core_rev2::assimilation::InductionState;
use prar_core_rev2::recognition::collect_history;
use prar_core_rev2::retention::Engine;
use prar_core_rev2::store::Store;
use prar_core_rev2::types::{
    BehaviorId, EventRecord, ForecastRequest, ForecastTask, LocalDate, PersonId, PrarConfig,
    RecordId, Source, Status, UtcMillis,
};

const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;

fn tau_for_day(day: i32) -> UtcMillis {
    UtcMillis(day as i64 * DAY_MS)
}

/// Conditional issue time: companion received at 09:59:59, τ = 10:00 local.
fn conditional_tau_for_date(d: LocalDate) -> UtcMillis {
    UtcMillis(tau_for_day(d.days_since_epoch).0 + 10 * HOUR_MS)
}

fn date(day: i32) -> LocalDate {
    LocalDate::from_days_since_epoch(day)
}

fn person() -> PersonId {
    PersonId("rc-p1".to_string())
}

fn behavior() -> BehaviorId {
    BehaviorId("target".to_string())
}

fn companion() -> BehaviorId {
    BehaviorId("companion".to_string())
}

fn occurred(
    id: u64,
    who: &PersonId,
    beh: &BehaviorId,
    day: i32,
    minute: u16,
    recorded_at: UtcMillis,
    source: Source,
) -> EventRecord {
    EventRecord {
        record_id: RecordId(id),
        person: who.clone(),
        behavior: beh.clone(),
        local_date: date(day),
        status: Status::Occurred,
        local_minute: Some(minute),
        occurred_at_utc: Some(UtcMillis(tau_for_day(day).0 + minute as i64 * 60_000)),
        timezone: "UTC".to_string(),
        recorded_at,
        source,
    }
}

fn status_record(
    id: u64,
    who: &PersonId,
    beh: &BehaviorId,
    day: i32,
    status: Status,
    recorded_at: UtcMillis,
    source: Source,
) -> EventRecord {
    assert_ne!(status, Status::Occurred);
    EventRecord {
        record_id: RecordId(id),
        person: who.clone(),
        behavior: beh.clone(),
        local_date: date(day),
        status,
        local_minute: None,
        occurred_at_utc: None,
        timezone: "UTC".to_string(),
        recorded_at,
        source,
    }
}

fn loss_signature(eng: &Engine, req: &ForecastRequest) -> Vec<(u8, f64, f64)> {
    let state = eng.induction_losses(&req.person, &req.behavior, req.task);
    state
        .occurrence_losses
        .iter()
        .map(|(c, occ)| (*c, *occ, state.timing_losses.get(c).copied().unwrap_or(0.0)))
        .collect()
}

/// Replay scoring: candidates are built from V(tau_day), but the skip decision uses
/// V(request tau). A target that occurred before tau_day and was logged after tau_day
/// must cause no loss update for that day.
#[test]
fn replay_late_logged_early_occurrence_causes_no_loss_update() {
    let config = PrarConfig::default();

    // Builds a log through day 10; day 10's target is logged after tau_day(10) but
    // occurred at tau_day(10) + day10_offset_ms.
    let run_replay = |target_day: i32, day10_offset_ms: i64| -> Vec<(u8, f64, f64)> {
        let mut eng = Engine::new();
        let mut id = 1u64;
        for day in 0..=10 {
            let tau_day = conditional_tau_for_date(date(day));
            eng.store
                .append_event(occurred(
                    id,
                    &person(),
                    &companion(),
                    day,
                    480,
                    UtcMillis(tau_day.0 - 1),
                    Source::Synthetic,
                ))
                .unwrap();
            id += 1;
            if day < 10 {
                // Occur after tau_day (10:00), logged at 12:00. Varying times make
                // candidates disagree so their loss updates are non-zero.
                let minute = if day % 2 == 0 { 630 } else { 690 };
                eng.store
                    .append_event(occurred(
                        id,
                        &person(),
                        &behavior(),
                        day,
                        minute,
                        UtcMillis(tau_day.0 + 2 * HOUR_MS),
                        Source::Synthetic,
                    ))
                    .unwrap();
            } else {
                let minute = if day10_offset_ms < 0 { 599 } else { 600 };
                let recorded_at = UtcMillis(tau_day.0 + 4 * HOUR_MS); // day 10 14:00
                eng.store
                    .append_event(EventRecord {
                        record_id: RecordId(id),
                        person: person(),
                        behavior: behavior(),
                        local_date: date(day),
                        status: Status::Occurred,
                        local_minute: Some(minute),
                        occurred_at_utc: Some(UtcMillis(tau_day.0 + day10_offset_ms)),
                        timezone: "UTC".to_string(),
                        recorded_at,
                        source: Source::Synthetic,
                    })
                    .unwrap();
            }
            id += 1;
        }
        let target_tau = if target_day == 10 {
            UtcMillis(conditional_tau_for_date(date(10)).0 + 4 * HOUR_MS + 1)
        } else {
            conditional_tau_for_date(date(target_day))
        };
        eng.store
            .append_event(occurred(
                id,
                &person(),
                &companion(),
                target_day,
                480,
                UtcMillis(target_tau.0 - 1),
                Source::Synthetic,
            ))
            .unwrap();
        let req = ForecastRequest {
            person: person(),
            behavior: behavior(),
            target_date: date(target_day),
            task: ForecastTask::Conditional,
            tau: target_tau,
            companion_behavior: Some(companion()),
        };
        eng.replay_forecast(&req, &config, conditional_tau_for_date).unwrap();
        loss_signature(&eng, &req)
    };

    // Replay through day 9 (no day-10 loss update possible).
    let before_day10 = run_replay(10, -5_000);
    // Replay through day 10 with a late-logged occurrence BEFORE tau_day(10).
    let skipped = run_replay(11, -5_000);
    // Control: identical log except the occurrence is AFTER tau_day(10), so it is scored.
    let scored = run_replay(11, 5_000);

    // Not vacuous: earlier days produced non-zero losses.
    assert!(
        before_day10.iter().any(|(_, occ, tim)| *occ != 0.0 || *tim != 0.0),
        "expected non-zero induction losses from earlier days: {:?}",
        before_day10
    );
    // Day 10's late-logged early occurrence caused no loss update.
    assert_eq!(skipped, before_day10);
    // Sensitivity: had it occurred after tau_day, that day would have updated losses.
    assert_ne!(skipped, scored);
}

/// Correction: 06:00 corrected to 08:00 yields 08:00.
#[test]
fn correction_0600_to_0800_gives_0800() {
    let config = PrarConfig::default();
    let mut store = Store::new();
    let logged_at = UtcMillis(tau_for_day(0).0 + 7 * HOUR_MS); // day 0 07:00, after 06:00 occurrence
    store
        .append_event(occurred(
            1,
            &person(),
            &behavior(),
            0,
            360,
            logged_at,
            Source::SelfReport,
        ))
        .unwrap();
    // Correction received later, at day 0 22:30 (still before day 0 24:00 tau).
    let correction_at = UtcMillis(tau_for_day(1).0 - 1_800_000);
    assert!(correction_at.0 > logged_at.0);
    store
        .append_event(occurred(
            2,
            &person(),
            &behavior(),
            0,
            480,
            correction_at,
            Source::Correction,
        ))
        .unwrap();

    let before = store.day_outcome(&person(), &behavior(), date(0), correction_at, &config).unwrap();
    assert_eq!(before.local_minute, Some(360));

    let after = store
        .day_outcome(&person(), &behavior(), date(0), tau_for_day(1), &config)
        .unwrap();
    assert_eq!(after.local_minute, Some(480), "expected 08:00, got {:?}", after.local_minute);
    assert_eq!(after.source, Source::Correction);
}

/// Correction: an occurrence corrected to did_not_occur sticks and removes timing evidence.
#[test]
fn occurrence_corrected_to_did_not_occur_sticks() {
    let config = PrarConfig::default();
    let mut store = Store::new();
    store
        .append_event(occurred(
            1,
            &person(),
            &behavior(),
            0,
            360,
            UtcMillis(tau_for_day(0).0 + 7 * HOUR_MS),
            Source::Synthetic,
        ))
        .unwrap();
    let correction_at = UtcMillis(tau_for_day(1).0 - 1_800_000);
    store
        .append_event(status_record(
            2,
            &person(),
            &behavior(),
            0,
            Status::DidNotOccur,
            correction_at,
            Source::Correction,
        ))
        .unwrap();

    let after = store
        .day_outcome(&person(), &behavior(), date(0), tau_for_day(1), &config)
        .unwrap();
    assert_eq!(after.status, Status::DidNotOccur);
    assert_eq!(after.local_minute, None);

    let history = collect_history(
        &store,
        &person(),
        &behavior(),
        date(1),
        tau_for_day(1),
        ForecastTask::DayAhead,
        &config,
    );
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].status, Status::DidNotOccur);
    assert_eq!(history[0].local_minute, None);
}

/// A late correction does not change an issued forecast; once visible it sticks.
#[test]
fn late_correction_does_not_change_issued_forecast() {
    let config = PrarConfig::default();
    let mut eng = Engine::new();
    for day in 0..14 {
        eng.store
            .append_event(occurred(
                (day + 1) as u64,
                &person(),
                &behavior(),
                day,
                480,
                UtcMillis(tau_for_day(day + 1).0 - 3_600_000),
                Source::Synthetic,
            ))
            .unwrap();
    }
    let req = ForecastRequest {
        person: person(),
        behavior: behavior(),
        target_date: date(14),
        task: ForecastTask::DayAhead,
        tau: tau_for_day(14),
        companion_behavior: None,
    };
    let issued = eng.forecast_and_commit(&req, &config).unwrap();
    assert_eq!(eng.store.forecasts().len(), 1);
    assert_eq!(eng.store.forecasts()[0], issued);

    // Late correction for day 5, received after the issued forecast's τ.
    let late_at = UtcMillis(tau_for_day(14).0 + 1_000);
    eng.store
        .append_event(status_record(
            100,
            &person(),
            &behavior(),
            5,
            Status::DidNotOccur,
            late_at,
            Source::Correction,
        ))
        .unwrap();

    // Issued forecast record is unchanged, and recomputation at the original τ is unchanged.
    assert_eq!(eng.store.forecasts().len(), 1);
    assert_eq!(eng.store.forecasts()[0], issued);
    let recomputed = eng.forecast_with_state(&req, &config, &InductionState::new()).unwrap();
    assert_eq!(recomputed, issued);

    // Once visible, the correction sticks.
    let corrected = eng
        .store
        .day_outcome(&person(), &behavior(), date(5), UtcMillis(late_at.0 + 1), &config)
        .unwrap();
    assert_eq!(corrected.status, Status::DidNotOccur);
}
