//! Read-only rev 2 H5 slope diagnostic. No engine or spec changes.
//!
//! Rebuilds the rev 2 H5 training rows from V(req.tau) using `prar_core_rev2` and
//! solves the rev 2 4x4 normal equations for lambda = 1 and lambda = 0 (unpenalized).
//! Used only as a baseline diagnostic on the frozen rev 2 engine.

use prar_core_rev2::recognition::collect_history;
use prar_core_rev2::store::Store;
use prar_core_rev2::time::{angle_to_minute, unit_vec};
use prar_core_rev2::types::{ForecastRequest, PrarConfig, Status};

#[derive(Debug, Clone, Copy, Default)]
pub struct H5SlopeFit {
    pub training_rows: usize,
    /// Local finite-difference slope (predicted minutes per companion minute) at the
    /// generator's companion center, with the configured ridge penalty (lambda = 1).
    pub slope_penalized: Option<f64>,
    /// Same slope with lambda = 0, for shrinkage comparison.
    pub slope_unpenalized: Option<f64>,
    pub predicted_at_center_penalized: Option<f64>,
    pub predicted_at_center_unpenalized: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
struct H5Row {
    target_minute: f64,
    companion_minute: f64,
    is_weekend: bool,
}

fn solve_4x4(mut a: [[f64; 4]; 4], mut b: [f64; 4]) -> Option<[f64; 4]> {
    for i in 0..4 {
        let mut pivot = i;
        let mut max = a[i][i].abs();
        for r in (i + 1)..4 {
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
        for j in i..4 {
            a[i][j] /= diag;
        }
        b[i] /= diag;
        for r in 0..4 {
            if r == i {
                continue;
            }
            let factor = a[r][i];
            if factor == 0.0 {
                continue;
            }
            for j in i..4 {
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

fn fit_pred_at(rows: &[H5Row], lambda: f64, companion_minute: f64, weekend: bool) -> Option<f64> {
    let mut xtx = [[0.0f64; 4]; 4];
    let mut xty_cos = [0.0f64; 4];
    let mut xty_sin = [0.0f64; 4];
    for row in rows {
        let (tc, ts) = unit_vec(row.target_minute);
        let (pc, ps) = unit_vec(row.companion_minute);
        let w = if row.is_weekend { 1.0 } else { 0.0 };
        let x = [1.0, pc, ps, w];
        for i in 0..4 {
            for j in 0..4 {
                xtx[i][j] += x[i] * x[j];
            }
            xty_cos[i] += x[i] * tc;
            xty_sin[i] += x[i] * ts;
        }
    }
    for i in 1..4 {
        xtx[i][i] += lambda;
    }
    let bc = solve_4x4(xtx, xty_cos)?;
    let bs = solve_4x4(xtx, xty_sin)?;
    let (pc, ps) = unit_vec(companion_minute);
    let w = if weekend { 1.0 } else { 0.0 };
    let x = [1.0, pc, ps, w];
    let pred_cos: f64 = bc.iter().zip(x.iter()).map(|(a, b)| a * b).sum();
    let pred_sin: f64 = bs.iter().zip(x.iter()).map(|(a, b)| a * b).sum();
    Some(angle_to_minute(pred_sin.atan2(pred_cos)))
}

fn signed_circ_diff(a: f64, b: f64) -> f64 {
    (a - b + 720.0).rem_euclid(1440.0) - 720.0
}

/// Rebuild H5's training rows from V(req.tau) and estimate local slope in minutes per
/// companion minute at `center`, with lambda = config.lambda and lambda = 0.
pub fn h5_slope_fit(
    store: &Store,
    req: &ForecastRequest,
    config: &PrarConfig,
    center: f64,
) -> H5SlopeFit {
    let mut out = H5SlopeFit::default();
    let Some(companion) = &req.companion_behavior else {
        return out;
    };
    let history = collect_history(
        store,
        &req.person,
        &req.behavior,
        req.target_date,
        req.tau,
        req.task,
        config,
    );
    let mut rows = Vec::new();
    for day in &history {
        if let Some(comp) = store.day_outcome(&req.person, companion, day.date, req.tau, config) {
            if comp.status == Status::Occurred && day.status == Status::Occurred {
                if let (Some(tmin), Some(cmin)) = (day.local_minute, comp.local_minute) {
                    rows.push(H5Row {
                        target_minute: tmin,
                        companion_minute: cmin as f64,
                        is_weekend: day.date.is_weekend(config),
                    });
                }
            }
        }
    }
    out.training_rows = rows.len();
    if rows.len() < config.h5_min_training_days {
        return out;
    }
    // Finite difference of 1 minute on the companion circular feature; positive = target
    // advances with companion, matching the generator's true slope of +1.
    let delta = 1.0f64;
    let (p0, p1) = match (
        fit_pred_at(&rows, config.lambda, center, false),
        fit_pred_at(&rows, config.lambda, center + delta, false),
    ) {
        (Some(a), Some(b)) => (a, b),
        _ => return out,
    };
    out.predicted_at_center_penalized = Some(p0);
    out.slope_penalized = Some(signed_circ_diff(p1, p0) / delta);
    if let (Some(u0), Some(u1)) = (
        fit_pred_at(&rows, 0.0, center, false),
        fit_pred_at(&rows, 0.0, center + delta, false),
    ) {
        out.predicted_at_center_unpenalized = Some(u0);
        out.slope_unpenalized = Some(signed_circ_diff(u1, u0) / delta);
    }
    out
}
