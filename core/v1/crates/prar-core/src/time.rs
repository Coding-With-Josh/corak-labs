use std::f64::consts::PI;

pub const MINUTES_PER_DAY: f64 = 1440.0;

pub fn minute_to_angle(minute: f64) -> f64 {
    2.0 * PI * (minute.rem_euclid(MINUTES_PER_DAY)) / MINUTES_PER_DAY
}

pub fn angle_to_minute(angle: f64) -> f64 {
    let mut m = (angle.rem_euclid(2.0 * PI)) * MINUTES_PER_DAY / (2.0 * PI);
    if m >= MINUTES_PER_DAY {
        m = 0.0;
    }
    m
}

pub fn unit_vec(minute: f64) -> (f64, f64) {
    let theta = minute_to_angle(minute);
    (theta.cos(), theta.sin())
}

/// Wrap-aware circular distance in minutes. Spec §3: d(23:59,00:01)=2.
pub fn d_circ(a_minutes: f64, b_minutes: f64) -> f64 {
    let a = a_minutes.rem_euclid(MINUTES_PER_DAY);
    let b = b_minutes.rem_euclid(MINUTES_PER_DAY);
    let diff = (a - b).abs();
    diff.min(MINUTES_PER_DAY - diff)
}

pub fn mean_direction(minutes: &[f64]) -> Option<(f64, f64, f64)> {
    if minutes.is_empty() {
        return None;
    }
    let mut sum_cos = 0.0;
    let mut sum_sin = 0.0;
    for &m in minutes {
        let (c, s) = unit_vec(m);
        sum_cos += c;
        sum_sin += s;
    }
    let n = minutes.len() as f64;
    let mean_cos = sum_cos / n;
    let mean_sin = sum_sin / n;
    let r = (mean_cos * mean_cos + mean_sin * mean_sin).sqrt();
    if !r.is_finite() {
        return None;
    }
    let mu = angle_to_minute(mean_sin.atan2(mean_cos));
    Some((mu, r, n))
}

pub fn mean_direction_from_vectors(vectors: &[(f64, f64)]) -> Option<(f64, f64)> {
    if vectors.is_empty() {
        return None;
    }
    let mut sum_cos = 0.0;
    let mut sum_sin = 0.0;
    for &(c, s) in vectors {
        sum_cos += c;
        sum_sin += s;
    }
    let n = vectors.len() as f64;
    let mean_cos = sum_cos / n;
    let mean_sin = sum_sin / n;
    let r = (mean_cos * mean_cos + mean_sin * mean_sin).sqrt();
    if !r.is_finite() {
        return None;
    }
    Some((angle_to_minute(mean_sin.atan2(mean_cos)), r))
}

pub fn normalize_vec(cos: f64, sin: f64) -> Option<(f64, f64)> {
    let r = (cos * cos + sin * sin).sqrt();
    if !r.is_finite() || r == 0.0 {
        return None;
    }
    Some((cos / r, sin / r))
}

/// Circular-vector exponential smoothing state, stored unnormalized (spec §5.2 H4).
/// Starts at the first time's vector, then applies r_t = (1-α)r_{t-1} + α v(y_t).
/// Returns None on empty input or invalid/non-finite alpha/state.
pub fn smooth_unit_vectors(minutes: &[f64], alpha: f64) -> Option<(f64, f64)> {
    if minutes.is_empty() || !alpha.is_finite() || alpha <= 0.0 || alpha > 1.0 {
        return None;
    }
    let (mut rc, mut rs) = unit_vec(minutes[0]);
    for &m in minutes.iter().skip(1) {
        let (vc, vs) = unit_vec(m);
        rc = (1.0 - alpha) * rc + alpha * vc;
        rs = (1.0 - alpha) * rs + alpha * vs;
    }
    if !rc.is_finite() || !rs.is_finite() {
        return None;
    }
    Some((rc, rs))
}

/// Nearest-rank percentile (1..=100). Returns None for empty input.
pub fn nearest_rank_percentile(values: &mut [f64], percentile: u8) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p = percentile.clamp(1, 100) as f64 / 100.0;
    let rank = (p * values.len() as f64).ceil() as usize;
    let idx = rank.saturating_sub(1).min(values.len() - 1);
    Some(values[idx])
}

/// Signed wrapped difference a - b in minutes, in (-720, 720] (spec §5.2 rev 3 H5 feature).
pub fn wrapped_diff_minutes(a_minutes: f64, b_minutes: f64) -> f64 {
    let d = (a_minutes - b_minutes).rem_euclid(MINUTES_PER_DAY);
    if d >= MINUTES_PER_DAY / 2.0 {
        d - MINUTES_PER_DAY
    } else {
        d
    }
}

pub fn interval_around(mu: f64, delta: f64) -> (f64, f64) {
    let low = (mu - delta).rem_euclid(MINUTES_PER_DAY);
    let high = (mu + delta).rem_euclid(MINUTES_PER_DAY);
    (low, high)
}
