use crate::recognition::{
    collect_history, collect_history_for_day_type, companion_time_for_date, evidence_minutes,
    occurrence_probability_mean, recent_known_days, recent_occurrences, timing_summary, DayObservation,
};
use crate::store::Store;
use crate::time::{angle_to_minute, d_circ, interval_around, mean_direction, nearest_rank_percentile, smooth_unit_vectors, unit_vec, wrapped_diff_minutes};
use crate::types::{
    AbstentionReason, CandidateConclusion, CandidateId, CandidateWeight,
    ForecastRequest, ForecastTask, PrarConfig, Status,
};

#[derive(Debug, Clone)]
pub struct EvidenceSet {
    all_history: Vec<DayObservation>,
    day_type_history: Vec<DayObservation>,
    recent_occurrence_history: Vec<DayObservation>,
    recent_known_history: Vec<DayObservation>,
    companion_time_today: Option<f64>,
    // For H5: earlier days with both events (target occurred and companion occurred)
    h5_training: Vec<H5Row>,
    // For H5 occurrence: earlier days with companion occurred and target status known
    h5_occurrence_history: Vec<DayObservation>,
}

#[derive(Debug, Clone)]
struct H5Row {
    target_minute: f64,
    companion_minute: f64,
    is_weekend: bool,
}

pub fn collect_evidence(store: &Store, req: &ForecastRequest, config: &PrarConfig) -> EvidenceSet {
    let all_history = collect_history(
        store,
        &req.person,
        &req.behavior,
        req.target_date,
        req.tau,
        req.task,
        config,
    );
    let day_type_history = collect_history_for_day_type(&all_history, req.target_date, config);
    let recent_occurrence_history = recent_occurrences(&all_history, config.recent_window);
    let recent_known_history = recent_known_days(&all_history, config.recent_window);
    let companion_time_today = if req.task == ForecastTask::Conditional {
        companion_time_for_date(store, req, config)
    } else {
        None
    };

    let mut h5_training = Vec::new();
    let mut h5_occurrence_history = Vec::new();
    if req.task == ForecastTask::Conditional {
        if let Some(companion) = &req.companion_behavior {
            for day in &all_history {
                // Need companion outcome for same date visible at tau.
                if let Some(comp_rec) = store.day_outcome(&req.person, companion, day.date, req.tau, config) {
                    let comp_occurred = comp_rec.status == Status::Occurred;
                    let comp_min = comp_rec.local_minute.map(|m| m as f64);
                    if comp_occurred {
                        if day.status == Status::Occurred || day.status == Status::DidNotOccur {
                            h5_occurrence_history.push(day.clone());
                        }
                        if day.status == Status::Occurred {
                            if let (Some(tmin), Some(cmin)) = (day.local_minute, comp_min) {
                                h5_training.push(H5Row {
                                    target_minute: tmin,
                                    companion_minute: cmin,
                                    is_weekend: day.date.is_weekend(config),
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    EvidenceSet {
        all_history,
        day_type_history,
        recent_occurrence_history,
        recent_known_history,
        companion_time_today,
        h5_training,
        h5_occurrence_history,
    }
}

/// Rev 3 timing activation gate (spec §5.2): R >= 0.5 AND n*R^2 >= 3, in addition to
/// the minimum observation count. Closes the low-concentration / small-sample timing
/// forecast vector (Phase 3 adversarial finding).
fn timing_gate_ok(n: usize, r: Option<f64>, config: &PrarConfig) -> bool {
    if n < config.candidate_min_occurrence_times {
        return false;
    }
    let Some(rv) = r else { return false };
    if !rv.is_finite() || rv < config.candidate_min_resultant_length {
        return false;
    }
    (n as f64) * rv * rv >= config.candidate_min_resultant_squared_n
}

fn candidate_from_history(
    candidate: CandidateId,
    occ_history: &[DayObservation],
    time_history: &[DayObservation],
    config: &PrarConfig,
    extra_occ_abstain: Vec<AbstentionReason>,
    extra_time_abstain: Vec<AbstentionReason>,
) -> CandidateConclusion {
    let (known_days, _occ, p_mean) = occurrence_probability_mean(occ_history, config);
    let minutes = evidence_minutes(time_history);
    let (n_times, mu, r) = timing_summary(time_history);

    let mut occ_abstain = extra_occ_abstain;
    if known_days < config.candidate_min_known_days {
        occ_abstain.push(AbstentionReason::CandidateInsufficientData);
    }
    let occurrence_probability = if occ_abstain.is_empty() { Some(p_mean) } else { None };

    let mut time_abstain = extra_time_abstain;
    if n_times < config.candidate_min_occurrence_times {
        time_abstain.push(AbstentionReason::CandidateInsufficientData);
    }
    if matches!(r, None) || !r.unwrap().is_finite() {
        time_abstain.push(AbstentionReason::CandidateInsufficientData);
    } else if !timing_gate_ok(n_times, r, config) {
        time_abstain.push(AbstentionReason::CandidateLowConcentration);
    }
    let predicted_minute = if time_abstain.is_empty() { mu } else { None };

    let (interval_low_minute, interval_high_minute) = if let Some(mu_val) = predicted_minute {
        let mut distances = minutes.iter().map(|&m| d_circ(mu_val, m)).collect::<Vec<_>>();
        if let Some(delta) = nearest_rank_percentile(&mut distances, config.interval_percentile) {
            let (lo, hi) = interval_around(mu_val, delta);
            (Some(lo), Some(hi))
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    // Merge abstentions (keep simple; callers may have added readiness reasons separately)
    let mut abstention_reasons = occ_abstain;
    for r in time_abstain {
        if !abstention_reasons.contains(&r) {
            abstention_reasons.push(r);
        }
    }

    CandidateConclusion {
        candidate,
        occurrence_probability,
        predicted_minute,
        interval_low_minute,
        interval_high_minute,
        abstention_reasons,
        evidence_known_days: known_days,
        evidence_occurrence_times: n_times,
    }
}

fn h4_candidate(history: &[DayObservation], config: &PrarConfig) -> CandidateConclusion {
    // Occurrence uses all days (no decay) per spec.
    let (known_days, _occ, p_mean) = occurrence_probability_mean(history, config);
    let mut occ_abstain = Vec::new();
    if known_days < config.candidate_min_known_days {
        occ_abstain.push(AbstentionReason::CandidateInsufficientData);
    }
    let occurrence_probability = if occ_abstain.is_empty() { Some(p_mean) } else { None };

    let minutes: Vec<f64> = history
        .iter()
        .filter(|d| d.status == Status::Occurred)
        .filter_map(|d| d.local_minute)
        .collect();
    let mut time_abstain = Vec::new();
    if minutes.len() < config.candidate_min_occurrence_times {
        time_abstain.push(AbstentionReason::CandidateInsufficientData);
    }
    let mut predicted_minute = None;
    let mut interval_low_minute = None;
    let mut interval_high_minute = None;
    if time_abstain.is_empty() {
        // H4: start at first time's vector, then update; store unnormalized.
        let state = smooth_unit_vectors(&minutes, config.alpha);
        let (rc, rs) = match state {
            Some(v) => v,
            None => {
                time_abstain.push(AbstentionReason::CandidateLowConcentration);
                (0.0, 0.0)
            }
        };
        let r = (rc * rc + rs * rs).sqrt();
        if !timing_gate_ok(minutes.len(), Some(r), config) {
            time_abstain.push(AbstentionReason::CandidateLowConcentration);
        } else {
            let mu = angle_to_minute(rs.atan2(rc));
            predicted_minute = Some(mu);
            let mut distances = minutes.iter().map(|&m| d_circ(mu, m)).collect::<Vec<_>>();
            if let Some(delta) = nearest_rank_percentile(&mut distances, config.interval_percentile) {
                let (lo, hi) = interval_around(mu, delta);
                interval_low_minute = Some(lo);
                interval_high_minute = Some(hi);
            }
        }
    }

    let mut abstention_reasons = occ_abstain;
    for r in time_abstain {
        if !abstention_reasons.contains(&r) {
            abstention_reasons.push(r);
        }
    }

    CandidateConclusion {
        candidate: CandidateId::H4Smoothed,
        occurrence_probability,
        predicted_minute,
        interval_low_minute,
        interval_high_minute,
        abstention_reasons,
        evidence_known_days: known_days,
        evidence_occurrence_times: minutes.len(),
    }
}

fn solve_3x3(mut a: [[f64; 3]; 3], mut b: [f64; 3]) -> Option<[f64; 3]> {
    // Gaussian elimination with partial pivoting; returns None on singular / non-finite systems.
    for i in 0..3 {
        let mut pivot = i;
        let mut max = a[i][i].abs();
        for r in (i + 1)..3 {
            if a[r][i].abs() > max {
                max = a[r][i].abs();
                pivot = r;
            }
        }
        if max < 1e-12 || !max.is_finite() {
            return None;
        }
        if pivot != i {
            a.swap(i, pivot);
            b.swap(i, pivot);
        }
        let diag = a[i][i];
        for j in i..3 {
            a[i][j] /= diag;
        }
        b[i] /= diag;
        for r in 0..3 {
            if r == i {
                continue;
            }
            let factor = a[r][i];
            if factor == 0.0 {
                continue;
            }
            for j in i..3 {
                a[r][j] -= factor * a[i][j];
            }
            b[r] -= factor * b[i];
        }
    }
    if b.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(b)
}

fn h5_candidate(
    req: &ForecastRequest,
    evidence: &EvidenceSet,
    config: &PrarConfig,
) -> CandidateConclusion {
    let mut abstention_reasons = Vec::new();
    if req.task != ForecastTask::Conditional {
        abstention_reasons.push(AbstentionReason::CandidateInsufficientData);
        return CandidateConclusion {
            candidate: CandidateId::H5AfterCompanion,
            occurrence_probability: None,
            predicted_minute: None,
            interval_low_minute: None,
            interval_high_minute: None,
            abstention_reasons,
            evidence_known_days: 0,
            evidence_occurrence_times: 0,
        };
    }
    let Some(companion_minute) = evidence.companion_time_today else {
        return CandidateConclusion {
            candidate: CandidateId::H5AfterCompanion,
            occurrence_probability: None,
            predicted_minute: None,
            interval_low_minute: None,
            interval_high_minute: None,
            abstention_reasons: vec![AbstentionReason::NoCompanionEvent],
            evidence_known_days: 0,
            evidence_occurrence_times: 0,
        };
    };

    // Occurrence from earlier days with a companion event (and known target status).
    let (known_days, _occ, p_mean) = occurrence_probability_mean(&evidence.h5_occurrence_history, config);
    let mut occ_abstain = Vec::new();
    if known_days < config.candidate_min_known_days {
        occ_abstain.push(AbstentionReason::CandidateInsufficientData);
    }
    let occurrence_probability = if occ_abstain.is_empty() { Some(p_mean) } else { None };

    let rows = &evidence.h5_training;
    let mut time_abstain = Vec::new();
    if rows.len() < config.h5_min_training_days {
        time_abstain.push(AbstentionReason::CandidateInsufficientData);
    }
    let mut predicted_minute = None;
    let mut interval_low_minute = None;
    let mut interval_high_minute = None;
    if time_abstain.is_empty() {
        // Rev 3 H5 feature (spec §5.2): wrapped companion difference in hours from the
        // circular mean companion time of the training rows (V(tau) only), plus weekend.
        let Some((companion_mean, _, _)) = mean_direction(
            &rows.iter().map(|r| r.companion_minute).collect::<Vec<_>>(),
        ) else {
            time_abstain.push(AbstentionReason::CandidateInsufficientData);
            let mut abstention_reasons = occ_abstain;
            for r in time_abstain {
                if !abstention_reasons.contains(&r) {
                    abstention_reasons.push(r);
                }
            }
            return CandidateConclusion {
                candidate: CandidateId::H5AfterCompanion,
                occurrence_probability,
                predicted_minute: None,
                interval_low_minute: None,
                interval_high_minute: None,
                abstention_reasons,
                evidence_known_days: known_days,
                evidence_occurrence_times: rows.len(),
            };
        };
        let feature = |comp_min: f64, weekend: bool| -> [f64; 3] {
            [
                1.0,
                wrapped_diff_minutes(comp_min, companion_mean) / 60.0,
                if weekend { 1.0 } else { 0.0 },
            ]
        };
        // Normal equations for two circular outputs (cos, sin) on 3 features.
        let mut xtx = [[0.0f64; 3]; 3];
        let mut xty_cos = [0.0f64; 3];
        let mut xty_sin = [0.0f64; 3];
        for row in rows {
            let (tc, ts) = unit_vec(row.target_minute);
            let x = feature(row.companion_minute, row.is_weekend);
            for i in 0..3 {
                for j in 0..3 {
                    xtx[i][j] += x[i] * x[j];
                }
                xty_cos[i] += x[i] * tc;
                xty_sin[i] += x[i] * ts;
            }
        }
        // Ridge penalty: lambda * ||B_j||^2 for j>=1 (intercept not penalized).
        for i in 1..3 {
            xtx[i][i] += config.lambda;
        }
        let b_cos = solve_3x3(xtx, xty_cos);
        let b_sin = solve_3x3(xtx, xty_sin);
        if let (Some(bc), Some(bs)) = (b_cos, b_sin) {
            let x_today = feature(companion_minute, req.target_date.is_weekend(config));
            let pred_cos: f64 = bc.iter().zip(x_today.iter()).map(|(a, b)| a * b).sum();
            let pred_sin: f64 = bs.iter().zip(x_today.iter()).map(|(a, b)| a * b).sum();
            let pred_len = (pred_cos * pred_cos + pred_sin * pred_sin).sqrt();
            if !pred_len.is_finite() || pred_len < config.candidate_min_resultant_length {
                time_abstain.push(AbstentionReason::CandidateLowConcentration);
            } else {
                // Training residuals: concentration R of the timing observations under this fit.
                let mut residuals: Vec<f64> = Vec::with_capacity(rows.len());
                for row in rows {
                    let x2 = feature(row.companion_minute, row.is_weekend);
                    let pc_hat: f64 = bc.iter().zip(x2.iter()).map(|(a, b)| a * b).sum();
                    let ps_hat: f64 = bs.iter().zip(x2.iter()).map(|(a, b)| a * b).sum();
                    let len2 = (pc_hat * pc_hat + ps_hat * ps_hat).sqrt();
                    if len2 < 1e-12 || !len2.is_finite() {
                        residuals.push(f64::NAN);
                    } else {
                        let mu_hat = angle_to_minute(ps_hat.atan2(pc_hat));
                        residuals.push(d_circ(mu_hat, row.target_minute));
                    }
                }
                let residual_r = mean_direction(&residuals).map(|(_, r, _)| r);
                if !timing_gate_ok(rows.len(), residual_r, config) {
                    time_abstain.push(AbstentionReason::CandidateLowConcentration);
                } else {
                    let mu = angle_to_minute(pred_sin.atan2(pred_cos));
                    predicted_minute = Some(mu);
                    let mut finite_residuals: Vec<f64> = residuals
                        .into_iter()
                        .filter(|v| v.is_finite())
                        .collect();
                    if let Some(delta) = nearest_rank_percentile(&mut finite_residuals, config.interval_percentile) {
                        let (lo, hi) = interval_around(mu, delta);
                        interval_low_minute = Some(lo);
                        interval_high_minute = Some(hi);
                    }
                }
            }
        } else {
            time_abstain.push(AbstentionReason::CandidateInsufficientData);
        }
    }

    let mut abstention_reasons = occ_abstain;
    for r in time_abstain {
        if !abstention_reasons.contains(&r) {
            abstention_reasons.push(r);
        }
    }

    CandidateConclusion {
        candidate: CandidateId::H5AfterCompanion,
        occurrence_probability,
        predicted_minute,
        interval_low_minute,
        interval_high_minute,
        abstention_reasons,
        evidence_known_days: known_days,
        evidence_occurrence_times: rows.len(),
    }
}

pub fn build_candidates(store: &Store, req: &ForecastRequest, config: &PrarConfig) -> (Vec<CandidateConclusion>, EvidenceSet) {
    let evidence = collect_evidence(store, req, config);

    let h1 = candidate_from_history(CandidateId::H1Usual, &evidence.all_history, &evidence.all_history, config, vec![], vec![]);
    let h2 = candidate_from_history(CandidateId::H2DayType, &evidence.day_type_history, &evidence.day_type_history, config, vec![], vec![]);
    let h3 = candidate_from_history(CandidateId::H3Recent, &evidence.recent_known_history, &evidence.recent_occurrence_history, config, vec![], vec![]);
    let h4 = h4_candidate(&evidence.all_history, config);
    let h5 = h5_candidate(req, &evidence, config);

    (vec![h1, h2, h3, h4, h5], evidence)
}

#[derive(Debug, Clone, Default)]
pub struct InductionState {
    // keyed by (person, behavior, task, outcome_kind, candidate) in store layer; this is per-key state.
    pub occurrence_losses: std::collections::BTreeMap<u8, f64>,
    pub timing_losses: std::collections::BTreeMap<u8, f64>,
    /// Rev 3: past walk-forward timing errors of each active candidate (minutes),
    /// appended only for days whose outcome was visible at that day's next issue time.
    pub timing_errors: std::collections::BTreeMap<u8, Vec<f64>>,
}

impl InductionState {
    pub fn new() -> Self {
        let mut s = Self::default();
        for c in CandidateId::all() {
            s.occurrence_losses.insert(c.number(), 0.0);
            s.timing_losses.insert(c.number(), 0.0);
            s.timing_errors.insert(c.number(), Vec::new());
        }
        s
    }

    pub fn loss_for(&self, candidate: CandidateId, timing: bool) -> f64 {
        let map = if timing { &self.timing_losses } else { &self.occurrence_losses };
        *map.get(&candidate.number()).unwrap_or(&0.0)
    }

    pub fn set_loss(&mut self, candidate: CandidateId, timing: bool, value: f64) {
        let map = if timing { &mut self.timing_losses } else { &mut self.occurrence_losses };
        map.insert(candidate.number(), value);
    }

    pub fn timing_errors_for(&self, candidate: CandidateId) -> &[f64] {
        self.timing_errors.get(&candidate.number()).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn record_timing_error(&mut self, candidate: CandidateId, error: f64) {
        if error.is_finite() {
            self.timing_errors.entry(candidate.number()).or_default().push(error);
        }
    }
}

pub fn weights_for(
    candidates: &[CandidateConclusion],
    state: &InductionState,
    config: &PrarConfig,
    timing: bool,
) -> Vec<(CandidateId, f64)> {
    let active: Vec<CandidateId> = candidates
        .iter()
        .filter(|c| if timing { c.is_timing_active() } else { c.is_occurrence_active() })
        .map(|c| c.candidate)
        .collect();
    if active.is_empty() {
        return Vec::new();
    }
    // Softmax over -eta * L
    let mut exps: Vec<(CandidateId, f64)> = Vec::new();
    let mut max_v = f64::NEG_INFINITY;
    for &c in &active {
        let l = state.loss_for(c, timing);
        let v = -config.eta * l;
        if v > max_v {
            max_v = v;
        }
        exps.push((c, v));
    }
    let mut sum = 0.0;
    for (_, v) in &mut exps {
        *v = (*v - max_v).exp();
        sum += *v;
    }
    if sum <= 0.0 || !sum.is_finite() {
        let uniform = 1.0 / active.len() as f64;
        return active.into_iter().map(|c| (c, uniform)).collect();
    }
    exps.into_iter().map(|(c, v)| (c, v / sum)).collect()
}

pub fn select_candidate(weights: &[(CandidateId, f64)]) -> Option<CandidateId> {
    if weights.is_empty() {
        return None;
    }
    let mut best: Option<(CandidateId, f64)> = None;
    for &(c, w) in weights {
        match best {
            None => best = Some((c, w)),
            Some((bc, bw)) => {
                if w > bw || ((w - bw).abs() <= f64::EPSILON && c.number() < bc.number()) {
                    best = Some((c, w));
                }
            }
        }
    }
    best.map(|(c, _)| c)
}

pub fn update_losses(
    state: &mut InductionState,
    candidates: &[CandidateConclusion],
    weights: &[(CandidateId, f64)],
    actual_occurred: Option<bool>,
    actual_minute: Option<f64>,
    timing: bool,
) {
    if weights.is_empty() {
        return; // no active candidates
    }
    // Compute losses for active candidates.
    let mut losses: std::collections::BTreeMap<u8, f64> = std::collections::BTreeMap::new();
    for c in candidates {
        let is_active = if timing { c.is_timing_active() } else { c.is_occurrence_active() };
        if !is_active {
            continue;
        }
        let loss = if timing {
            let (Some(pred), Some(actual)) = (c.predicted_minute, actual_minute) else { continue; };
            let error = d_circ(pred, actual);
            // Rev 3 rule 4: record each active candidate's walk-forward timing error for
            // the selected-candidate interval once 10 errors have accumulated.
            state.record_timing_error(c.candidate, error);
            error / 720.0
        } else {
            let (Some(q), Some(o)) = (c.occurrence_probability, actual_occurred) else { continue; };
            let o_f = if o { 1.0 } else { 0.0 };
            (q - o_f) * (q - o_f)
        };
        losses.insert(c.candidate.number(), loss);
    }
    if losses.is_empty() {
        return;
    }
    let weighted_avg: f64 = weights
        .iter()
        .map(|(c, w)| w * losses.get(&c.number()).copied().unwrap_or(0.0))
        .sum();
    for (cid, loss) in losses {
        let candidate = match cid {
            1 => CandidateId::H1Usual,
            2 => CandidateId::H2DayType,
            3 => CandidateId::H3Recent,
            4 => CandidateId::H4Smoothed,
            5 => CandidateId::H5AfterCompanion,
            _ => continue,
        };
        let old = state.loss_for(candidate, timing);
        state.set_loss(candidate, timing, old + loss - weighted_avg);
    }
}

pub fn build_weight_records(
    candidates: &[CandidateConclusion],
    state: &InductionState,
    config: &PrarConfig,
) -> Vec<CandidateWeight> {
    let occ_weights = weights_for(candidates, state, config, false);
    let time_weights = weights_for(candidates, state, config, true);
    let mut out = Vec::new();
    for c in candidates {
        let ow = occ_weights.iter().find(|(id, _)| *id == c.candidate).map(|(_, w)| *w).unwrap_or(0.0);
        let tw = time_weights.iter().find(|(id, _)| *id == c.candidate).map(|(_, w)| *w).unwrap_or(0.0);
        out.push(CandidateWeight {
            candidate: c.candidate,
            occurrence_weight: ow,
            timing_weight: tw,
            occurrence_loss: state.loss_for(c.candidate, false),
            timing_loss: state.loss_for(c.candidate, true),
        });
    }
    out
}
