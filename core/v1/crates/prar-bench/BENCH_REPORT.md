# P-RAR v0.1 Phase 3 — Synthetic Benchmark + Diagnostics Report

- Specification: `prar-v0.1-draft-rev2` (draft, not frozen, not validated).
- **Development/test split: seeds 1..=40 are development data; seeds 101..=140 are reserved and completely unused here** for testing later changes. No tuning on development results.
- Settings: `PrarConfig::default()` only (η=2, λ=1, α=0.2, a=b=1/1); engine and spec unchanged.
- Data: synthetic only, fixed UTC+1 offset (Africa/Lagos), no timezone dependency, no participants.
- Seeds: 40 fixed development seeds (1..=40) per scenario and task; 50 evaluation days per seed (days 10..59 of 75).
- Tasks run separately, walk-forward: candidates for day d use only V(τ_d); scoring uses outcomes visible at τ_(d+1).
- Skip rule: a day whose target occurred before τ_d is excluded from scoring and loss updates, even if logged later.
- Compared methods (7): Induction, H1 Usual, H2 Day type (added), 7-day window (engine H3: last 7 known days / 7 occurrence times, not 7 calendar days), H4 Smoothed, H5 After companion (added), and equal-weight average (benchmark-side: mean of active occurrence probabilities, circular mean of active timing candidates, mean candidate interval half-width; Induction itself does not average times).
- **Common-day-set rule (answer to Q1): YES, timing error requires every method in the compared set to have a timing forecast** on that day (and coverage/width additionally require every one of them to emit an interval). Six universally applicable methods (Induction, H1, H2, H3, H4, equal weights) share the primary common day set: Brier uses days where all six emit probability and outcome is known; timing error uses occurred days with known minute where all six emit a time; coverage and interval width further require all six to emit an interval. H5 is conditional-only and frequently abstains, so H5 is scored on the H5-active subset of those exact same days (i.e. all six universal methods plus H5 emit a time), with Induction re-scored on the identical paired subset (`Induction (H5-active paired subset)`). H5's abstention rates are reported over all eligible days. Denominators are printed for every table.
- **Self-forecast rule (additional tables):** each method is also scored on all occurred days with a known minute where **that method itself** emitted a time (coverage/width where it emitted an interval), with no requirement that other methods forecast. These denominators are method-specific and must not be compared directly against common-day numbers without accounting for abstention.
- **Selected-candidate breakdown:** Induction's timing rows are grouped by `ForecastRecord.selected_timing` (H1..H5 or `None`), over all occurred days with a known minute; a `None` row reports the count of days where Induction had no active timing candidate.
- Metrics: timing error = mean/median circular distance d(pred, actual) in minutes; Brier = mean (q−o)²; coverage = share of actual times within the circular interval; interval width = 2·d(center, low) in minutes (symmetric intervals; saturates at 1440 min because d caps at 720).
- Abstention rates are reported separately over eligible scored days: probability abstention = no probability, timing abstention = no predicted time, joint abstention = neither.
- Spread format: mean ± population sd [min..max] across seeds. Days column = summed comparable days across seeds.

## stable_routine — DayAhead
Eligible scored days (sum over 40 dev seeds): 1897; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 3.870 ± 0.588 [3.006..5.461] | 3.372 ± 0.504 [2.198..4.685] | 0.062 ± 0.034 [0.001..0.136] | 0.760 ± 0.057 [0.644..0.896] | 10.092 ± 1.312 [7.859..14.214] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1770 | 1893 | 1770 |
| H1 Usual | universal | 3.757 ± 0.563 [3.033..5.413] | 3.280 ± 0.475 [1.879..4.280] | 0.059 ± 0.032 [0.001..0.128] | 0.793 ± 0.059 [0.683..0.911] | 10.314 ± 1.111 [8.618..14.251] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1770 | 1893 | 1770 |
| H2 Day type | universal | 3.869 ± 0.640 [2.953..6.017] | 3.346 ± 0.545 [2.000..4.677] | 0.064 ± 0.032 [0.005..0.130] | 0.758 ± 0.050 [0.638..0.864] | 10.170 ± 1.488 [7.925..15.608] | 0.002 ± 0.006 [0.000..0.023] | 0.008 ± 0.013 [0.000..0.042] | 0.002 ± 0.006 [0.000..0.023] | 1770 | 1893 | 1770 |
| 7-day window (H3) | universal | 3.963 ± 0.639 [3.154..5.642] | 3.442 ± 0.376 [2.286..4.428] | 0.071 ± 0.033 [0.012..0.136] | 0.708 ± 0.049 [0.605..0.796] | 9.651 ± 1.154 [7.206..13.322] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1770 | 1893 | 1770 |
| H4 Smoothed | universal | 3.915 ± 0.631 [3.153..5.630] | 3.374 ± 0.414 [2.136..4.527] | 0.059 ± 0.032 [0.001..0.128] | 0.813 ± 0.055 [0.683..0.915] | 10.910 ± 1.067 [9.178..13.994] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1770 | 1893 | 1770 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 3.804 ± 0.578 [3.001..5.537] | 3.350 ± 0.430 [2.149..4.451] | 0.062 ± 0.032 [0.004..0.128] | 0.747 ± 0.055 [0.634..0.872] | 10.261 ± 1.082 [8.470..14.294] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1770 | 1893 | 1770 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.760 ± 0.057 [0.644..0.896] | 10.092 ± 1.312 [7.859..14.214] | 1770 |
| H1 Usual | universal | 0.793 ± 0.059 [0.683..0.911] | 10.314 ± 1.111 [8.618..14.251] | 1770 |
| H2 Day type | universal | 0.758 ± 0.050 [0.638..0.864] | 10.170 ± 1.488 [7.925..15.608] | 1770 |
| H3 Recent (7-day window) | universal | 0.708 ± 0.049 [0.605..0.796] | 9.651 ± 1.154 [7.206..13.322] | 1770 |
| H4 Smoothed | universal | 0.813 ± 0.055 [0.683..0.915] | 10.910 ± 1.067 [9.178..13.994] | 1770 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1784; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 3.897 ± 0.624 [3.006..5.461] | 3.376 ± 0.514 [2.198..4.857] | 0.758 ± 0.058 [0.644..0.896] | 10.087 ± 1.308 [7.800..14.214] | 1784 | 1784 |
| H1 Usual | 3.785 ± 0.589 [3.033..5.413] | 3.292 ± 0.467 [1.879..4.280] | 0.790 ± 0.060 [0.651..0.911] | 10.306 ± 1.107 [8.618..14.251] | 1784 | 1784 |
| H2 Day type | 3.869 ± 0.640 [2.953..6.017] | 3.346 ± 0.545 [2.000..4.677] | 0.758 ± 0.050 [0.638..0.864] | 10.170 ± 1.488 [7.925..15.608] | 1770 | 1770 |
| 7-day window (H3) | 3.991 ± 0.660 [3.154..5.642] | 3.446 ± 0.389 [2.286..4.571] | 0.706 ± 0.049 [0.615..0.796] | 9.637 ± 1.144 [7.206..13.322] | 1784 | 1784 |
| H4 Smoothed | 3.942 ± 0.647 [3.153..5.630] | 3.367 ± 0.407 [2.136..4.527] | 0.811 ± 0.055 [0.690..0.915] | 10.901 ± 1.066 [9.111..13.994] | 1784 | 1784 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 3.833 ± 0.602 [3.001..5.537] | 3.351 ± 0.427 [2.149..4.540] | 0.745 ± 0.054 [0.628..0.872] | 10.252 ± 1.078 [8.470..14.294] | 1784 | 1784 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 3.701 ± 0.953 [1.000..6.378] | 3.309 ± 0.902 [1.000..5.114] | 0.731 ± 0.246 [0.000..1.000] | 10.043 ± 1.479 [6.667..14.329] | 836 | 836 |
| H2 Day type | 3.917 ± 1.301 [2.000..7.102] | 3.552 ± 1.192 [1.263..6.445] | 0.704 ± 0.182 [0.250..1.000] | 9.524 ± 2.411 [6.458..19.299] | 417 | 417 |
| H3 Recent (7-day window) | 3.700 ± 1.094 [0.857..6.768] | 3.211 ± 1.098 [0.857..5.000] | 0.696 ± 0.202 [0.250..1.000] | 8.658 ± 2.450 [2.571..15.757] | 275 | 275 |
| H4 Smoothed | 6.340 ± 5.839 [0.885..27.988] | 6.078 ± 5.825 [0.885..27.988] | 0.704 ± 0.358 [0.000..1.000] | 10.969 ± 2.463 [6.759..18.805] | 256 | 256 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 0 | 0 |

## stable_routine — Conditional
Eligible scored days (sum over 40 dev seeds): 1939; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 3.884 ± 0.593 [2.970..5.602] | 3.390 ± 0.491 [2.362..4.602] | 0.063 ± 0.035 [0.001..0.126] | 0.747 ± 0.057 [0.638..0.896] | 10.050 ± 1.300 [7.632..14.153] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| H1 Usual | universal | 3.762 ± 0.571 [3.022..5.503] | 3.299 ± 0.434 [2.198..4.051] | 0.060 ± 0.033 [0.001..0.120] | 0.789 ± 0.060 [0.689..0.909] | 10.310 ± 1.098 [8.619..14.177] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| H2 Day type | universal | 3.877 ± 0.643 [2.926..6.153] | 3.338 ± 0.560 [2.000..4.714] | 0.065 ± 0.033 [0.005..0.124] | 0.754 ± 0.052 [0.630..0.857] | 10.176 ± 1.482 [7.884..15.578] | 0.031 ± 0.029 [0.000..0.106] | 0.037 ± 0.029 [0.000..0.106] | 0.031 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| 7-day window (H3) | universal | 3.976 ± 0.658 [3.123..5.761] | 3.450 ± 0.409 [2.000..4.428] | 0.071 ± 0.034 [0.012..0.132] | 0.708 ± 0.050 [0.590..0.792] | 9.678 ± 1.180 [7.219..13.337] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| H4 Smoothed | universal | 3.914 ± 0.636 [3.119..5.724] | 3.368 ± 0.403 [2.008..4.503] | 0.060 ± 0.033 [0.001..0.120] | 0.813 ± 0.051 [0.690..0.915] | 10.934 ± 1.064 [9.170..13.943] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| H5 After companion (paired subset) | H5-active subset | 3.831 ± 0.619 [2.988..5.931] | 3.305 ± 0.534 [2.068..4.517] | 0.061 ± 0.033 [0.001..0.120] | 0.730 ± 0.058 [0.595..0.854] | 10.079 ± 1.171 [7.629..14.526] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| Equal weights | universal | 3.801 ± 0.586 [2.991..5.686] | 3.325 ± 0.417 [2.096..4.337] | 0.062 ± 0.033 [0.003..0.121] | 0.745 ± 0.058 [0.595..0.875] | 10.236 ± 1.071 [8.494..14.312] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |
| Induction (paired to H5) | H5-active subset | 3.884 ± 0.593 [2.970..5.602] | 3.390 ± 0.491 [2.362..4.602] | 0.063 ± 0.035 [0.001..0.126] | 0.747 ± 0.057 [0.638..0.896] | 10.050 ± 1.300 [7.632..14.153] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 0.029 ± 0.029 [0.000..0.106] | 1754 | 1879 | 1754 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.747 ± 0.057 [0.638..0.896] | 10.050 ± 1.300 [7.632..14.153] | 1754 |
| H1 Usual | universal | 0.789 ± 0.060 [0.689..0.909] | 10.310 ± 1.098 [8.619..14.177] | 1754 |
| H2 Day type | universal | 0.754 ± 0.052 [0.630..0.857] | 10.176 ± 1.482 [7.884..15.578] | 1754 |
| H3 Recent (7-day window) | universal | 0.708 ± 0.050 [0.590..0.792] | 9.678 ± 1.180 [7.219..13.337] | 1754 |
| H4 Smoothed | universal | 0.813 ± 0.051 [0.690..0.915] | 10.934 ± 1.064 [9.170..13.943] | 1754 |
| H5 After companion | H5-active subset | 0.730 ± 0.058 [0.595..0.854] | 10.079 ± 1.171 [7.629..14.526] | 1754 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1823; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 3.912 ± 0.634 [2.970..5.602] | 3.389 ± 0.497 [2.362..4.760] | 0.745 ± 0.058 [0.638..0.896] | 10.044 ± 1.298 [7.632..14.153] | 1767 | 1767 |
| H1 Usual | 3.789 ± 0.597 [3.022..5.503] | 3.304 ± 0.432 [2.198..4.111] | 0.787 ± 0.060 [0.659..0.909] | 10.303 ± 1.094 [8.619..14.177] | 1767 | 1767 |
| H2 Day type | 3.877 ± 0.643 [2.926..6.153] | 3.338 ± 0.560 [2.000..4.714] | 0.754 ± 0.052 [0.630..0.857] | 10.176 ± 1.482 [7.884..15.578] | 1754 | 1754 |
| 7-day window (H3) | 4.003 ± 0.675 [3.123..5.761] | 3.448 ± 0.421 [2.000..4.500] | 0.705 ± 0.049 [0.590..0.792] | 9.663 ± 1.170 [7.219..13.337] | 1767 | 1767 |
| H4 Smoothed | 3.941 ± 0.651 [3.119..5.724] | 3.368 ± 0.397 [2.008..4.503] | 0.811 ± 0.051 [0.696..0.915] | 10.924 ± 1.061 [9.103..13.943] | 1767 | 1767 |
| H5 After companion | 3.863 ± 0.655 [2.988..5.931] | 3.306 ± 0.527 [2.068..4.537] | 0.729 ± 0.056 [0.605..0.854] | 10.070 ± 1.172 [7.629..14.526] | 1767 | 1767 |
| Equal weights | 3.830 ± 0.610 [2.991..5.686] | 3.324 ± 0.419 [2.096..4.456] | 0.743 ± 0.057 [0.605..0.875] | 10.226 ± 1.067 [8.460..14.312] | 1767 | 1767 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 3.743 ± 1.225 [1.050..6.770] | 3.145 ± 0.947 [1.050..5.114] | 0.750 ± 0.220 [0.000..1.000] | 9.981 ± 1.478 [7.100..14.317] | 724 | 724 |
| H2 Day type | 3.964 ± 1.082 [1.709..5.880] | 3.830 ± 1.197 [0.986..5.750] | 0.640 ± 0.255 [0.000..1.000] | 9.063 ± 2.691 [4.917..19.299] | 285 | 285 |
| H3 Recent (7-day window) | 3.700 ± 1.347 [0.857..7.407] | 3.205 ± 1.235 [0.857..5.143] | 0.705 ± 0.233 [0.000..1.000] | 8.806 ± 2.341 [2.571..14.074] | 284 | 284 |
| H4 Smoothed | 5.854 ± 5.335 [1.107..27.988] | 5.574 ± 5.387 [1.107..27.988] | 0.716 ± 0.362 [0.000..1.000] | 10.845 ± 2.776 [6.759..18.805] | 233 | 233 |
| H5 After companion | 5.361 ± 6.577 [1.553..36.259] | 5.138 ± 6.619 [1.553..36.259] | 0.712 ± 0.279 [0.000..1.000] | 10.724 ± 1.976 [7.668..17.638] | 241 | 241 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 56 | 0 |

## weekday_weekend_differences — DayAhead
Eligible scored days (sum over 40 dev seeds): 1914; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 6.469 ± 0.908 [4.728..8.612] | 4.410 ± 0.653 [3.185..6.172] | 0.061 ± 0.029 [0.002..0.122] | 0.769 ± 0.062 [0.609..0.889] | 16.857 ± 1.964 [12.866..24.495] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1789 | 1909 | 1789 |
| H1 Usual | universal | 49.930 ± 2.392 [45.954..55.387] | 38.548 ± 3.500 [31.250..47.754] | 0.058 ± 0.027 [0.002..0.113] | 0.807 ± 0.042 [0.698..0.884] | 163.734 ± 5.453 [149.583..178.758] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1789 | 1909 | 1789 |
| H2 Day type | universal | 5.053 ± 0.817 [3.467..7.117] | 4.335 ± 0.621 [3.185..6.172] | 0.063 ± 0.027 [0.006..0.115] | 0.770 ± 0.060 [0.630..0.889] | 13.522 ± 2.035 [9.445..21.158] | 0.003 ± 0.007 [0.000..0.021] | 0.007 ± 0.012 [0.000..0.041] | 0.003 ± 0.007 [0.000..0.021] | 1789 | 1909 | 1789 |
| 7-day window (H3) | universal | 48.488 ± 2.024 [44.812..52.776] | 38.222 ± 2.105 [34.416..43.996] | 0.070 ± 0.028 [0.012..0.125] | 0.801 ± 0.037 [0.733..0.878] | 148.354 ± 10.713 [124.545..173.831] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1789 | 1909 | 1789 |
| H4 Smoothed | universal | 52.060 ± 2.479 [47.881..57.808] | 43.019 ± 4.611 [33.208..51.791] | 0.058 ± 0.027 [0.002..0.113] | 0.802 ± 0.044 [0.674..0.875] | 165.589 ± 6.370 [144.541..182.226] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1789 | 1909 | 1789 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 37.783 ± 1.706 [34.869..42.096] | 30.369 ± 2.736 [26.100..35.314] | 0.060 ± 0.027 [0.004..0.112] | 0.828 ± 0.036 [0.761..0.915] | 122.800 ± 3.099 [115.853..131.937] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1789 | 1909 | 1789 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.769 ± 0.062 [0.609..0.889] | 16.857 ± 1.964 [12.866..24.495] | 1789 |
| H1 Usual | universal | 0.807 ± 0.042 [0.698..0.884] | 163.734 ± 5.453 [149.583..178.758] | 1789 |
| H2 Day type | universal | 0.770 ± 0.060 [0.630..0.889] | 13.522 ± 2.035 [9.445..21.158] | 1789 |
| H3 Recent (7-day window) | universal | 0.801 ± 0.037 [0.733..0.878] | 148.354 ± 10.713 [124.545..173.831] | 1789 |
| H4 Smoothed | universal | 0.802 ± 0.044 [0.674..0.875] | 165.589 ± 6.370 [144.541..182.226] | 1789 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1801; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 7.059 ± 1.237 [4.907..11.965] | 4.446 ± 0.668 [3.212..6.202] | 0.766 ± 0.062 [0.609..0.889] | 17.720 ± 2.558 [12.866..25.933] | 1801 | 1801 |
| H1 Usual | 50.237 ± 2.213 [45.957..55.387] | 38.682 ± 3.441 [31.295..47.754] | 0.804 ± 0.042 [0.698..0.884] | 163.640 ± 5.723 [149.583..178.758] | 1801 | 1801 |
| H2 Day type | 5.053 ± 0.817 [3.467..7.117] | 4.335 ± 0.621 [3.185..6.172] | 0.770 ± 0.060 [0.630..0.889] | 13.522 ± 2.035 [9.445..21.158] | 1789 | 1789 |
| 7-day window (H3) | 48.770 ± 1.983 [44.812..52.776] | 38.335 ± 2.083 [34.795..44.185] | 0.797 ± 0.038 [0.733..0.878] | 148.324 ± 10.580 [124.545..173.831] | 1801 | 1801 |
| H4 Smoothed | 52.390 ± 2.425 [47.881..57.808] | 43.367 ± 4.614 [33.208..51.791] | 0.798 ± 0.043 [0.674..0.875] | 165.566 ± 6.724 [142.189..182.226] | 1801 | 1801 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 38.168 ± 1.680 [34.869..42.096] | 30.442 ± 2.708 [26.100..35.314] | 0.824 ± 0.037 [0.745..0.896] | 122.986 ± 3.146 [114.347..131.937] | 1801 | 1801 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 82.092 ± 17.023 [22.781..110.118] | 82.092 ± 17.023 [22.781..110.118] | 0.425 ± 0.494 [0.000..1.000] | 163.646 ± 20.425 [56.854..188.438] | 41 | 41 |
| H2 Day type | 5.037 ± 0.823 [3.394..7.197] | 4.326 ± 0.648 [3.047..6.141] | 0.773 ± 0.061 [0.622..0.886] | 13.548 ± 1.986 [9.448..21.126] | 1749 | 1749 |
| H3 Recent (7-day window) | 40.904 ± 9.648 [30.278..59.081] | 40.904 ± 9.648 [30.278..59.081] | 1.000 ± 0.000 [1.000..1.000] | 158.991 ± 12.894 [139.548..175.967] | 10 | 10 |
| H4 Smoothed | 118.012 ± 0.000 [118.012..118.012] | 118.012 ± 0.000 [118.012..118.012] | 0.000 ± 0.000 [0.000..0.000] | 33.977 ± 0.000 [33.977..33.977] | 1 | 1 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 0 | 0 |

## weekday_weekend_differences — Conditional
Eligible scored days (sum over 40 dev seeds): 1952; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 6.561 ± 0.901 [4.926..9.287] | 4.535 ± 0.724 [3.233..6.844] | 0.061 ± 0.028 [0.001..0.117] | 0.775 ± 0.066 [0.614..0.891] | 17.490 ± 2.647 [12.902..29.016] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |
| H1 Usual | universal | 49.940 ± 2.398 [45.707..55.115] | 38.577 ± 3.456 [31.250..47.754] | 0.059 ± 0.027 [0.001..0.113] | 0.804 ± 0.040 [0.705..0.875] | 163.680 ± 5.485 [149.594..178.791] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |
| H2 Day type | universal | 5.016 ± 0.830 [3.517..7.252] | 4.298 ± 0.609 [3.091..6.141] | 0.063 ± 0.027 [0.005..0.117] | 0.773 ± 0.060 [0.636..0.891] | 13.542 ± 2.021 [9.406..21.165] | 0.032 ± 0.025 [0.000..0.082] | 0.036 ± 0.026 [0.000..0.082] | 0.032 ± 0.025 [0.000..0.082] | 1768 | 1889 | 1768 |
| 7-day window (H3) | universal | 48.466 ± 2.110 [44.296..52.572] | 38.118 ± 1.978 [34.795..44.090] | 0.071 ± 0.027 [0.012..0.129] | 0.799 ± 0.036 [0.727..0.864] | 148.394 ± 10.696 [122.884..173.178] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |
| H4 Smoothed | universal | 51.987 ± 2.467 [47.411..57.086] | 43.097 ± 4.644 [34.401..52.003] | 0.059 ± 0.027 [0.001..0.113] | 0.800 ± 0.041 [0.682..0.875] | 165.433 ± 6.461 [142.417..182.262] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |
| H5 After companion (paired subset) | H5-active subset | 8.942 ± 1.005 [6.830..10.991] | 7.880 ± 1.250 [5.450..10.136] | 0.059 ± 0.027 [0.002..0.113] | 0.774 ± 0.066 [0.622..0.897] | 26.646 ± 2.238 [23.083..34.198] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |
| Equal weights | universal | 31.866 ± 1.398 [29.338..35.218] | 25.953 ± 2.481 [22.140..30.912] | 0.060 ± 0.026 [0.003..0.113] | 0.838 ± 0.034 [0.773..0.938] | 103.539 ± 2.551 [96.995..110.502] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |
| Induction (paired to H5) | H5-active subset | 6.561 ± 0.901 [4.926..9.287] | 4.535 ± 0.724 [3.233..6.844] | 0.061 ± 0.028 [0.001..0.117] | 0.775 ± 0.066 [0.614..0.891] | 17.490 ± 2.647 [12.902..29.016] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 0.030 ± 0.024 [0.000..0.082] | 1768 | 1889 | 1768 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.775 ± 0.066 [0.614..0.891] | 17.490 ± 2.647 [12.902..29.016] | 1768 |
| H1 Usual | universal | 0.804 ± 0.040 [0.705..0.875] | 163.680 ± 5.485 [149.594..178.791] | 1768 |
| H2 Day type | universal | 0.773 ± 0.060 [0.636..0.891] | 13.542 ± 2.021 [9.406..21.165] | 1768 |
| H3 Recent (7-day window) | universal | 0.799 ± 0.036 [0.727..0.864] | 148.394 ± 10.696 [122.884..173.178] | 1768 |
| H4 Smoothed | universal | 0.800 ± 0.041 [0.682..0.875] | 165.433 ± 6.461 [142.417..182.262] | 1768 |
| H5 After companion | H5-active subset | 0.774 ± 0.066 [0.622..0.897] | 26.646 ± 2.238 [23.083..34.198] | 1768 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1836; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 7.077 ± 1.295 [4.926..12.058] | 4.567 ± 0.750 [3.233..7.154] | 0.772 ± 0.066 [0.614..0.891] | 18.340 ± 3.380 [12.902..30.103] | 1780 | 1780 |
| H1 Usual | 50.251 ± 2.215 [46.351..55.115] | 38.676 ± 3.398 [31.295..47.754] | 0.801 ± 0.040 [0.705..0.875] | 163.583 ± 5.768 [149.594..178.791] | 1780 | 1780 |
| H2 Day type | 5.016 ± 0.830 [3.517..7.252] | 4.298 ± 0.609 [3.091..6.141] | 0.773 ± 0.060 [0.636..0.891] | 13.542 ± 2.021 [9.406..21.165] | 1768 | 1768 |
| 7-day window (H3) | 48.751 ± 2.084 [44.296..52.862] | 38.199 ± 1.953 [34.795..44.214] | 0.795 ± 0.037 [0.727..0.864] | 148.357 ± 10.582 [122.884..173.178] | 1780 | 1780 |
| H4 Smoothed | 52.322 ± 2.417 [47.501..57.086] | 43.431 ± 4.671 [34.401..52.003] | 0.796 ± 0.041 [0.682..0.875] | 165.408 ± 6.837 [140.007..182.262] | 1780 | 1780 |
| H5 After companion | 9.137 ± 1.161 [6.830..12.567] | 7.944 ± 1.264 [5.522..10.136] | 0.771 ± 0.066 [0.622..0.897] | 26.845 ± 2.397 [23.083..35.111] | 1780 | 1780 |
| Equal weights | 32.200 ± 1.419 [29.338..36.015] | 26.082 ± 2.393 [22.140..30.912] | 0.834 ± 0.035 [0.756..0.938] | 103.697 ± 2.596 [95.753..110.502] | 1780 | 1780 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 80.592 ± 19.131 [22.781..110.118] | 80.592 ± 19.131 [22.781..110.118] | 0.425 ± 0.494 [0.000..1.000] | 162.787 ± 21.399 [51.398..188.438] | 40 | 40 |
| H2 Day type | 4.984 ± 0.847 [3.447..7.330] | 4.288 ± 0.630 [2.833..5.969] | 0.778 ± 0.066 [0.628..0.892] | 13.584 ± 2.008 [9.407..21.441] | 1652 | 1652 |
| H3 Recent (7-day window) | n/a | n/a | n/a | n/a | 0 | 0 |
| H4 Smoothed | n/a | n/a | n/a | n/a | 0 | 0 |
| H5 After companion | 13.052 ± 2.685 [8.177..16.698] | 11.472 ± 2.854 [6.653..16.092] | 0.853 ± 0.106 [0.667..1.000] | 42.692 ± 6.892 [29.689..58.099] | 88 | 88 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 56 | 0 |

## sudden_shift — DayAhead
Eligible scored days (sum over 40 dev seeds): 1890; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 26.092 ± 1.613 [21.576..28.706] | 4.107 ± 0.544 [3.188..5.161] | 0.063 ± 0.032 [0.002..0.133] | 0.692 ± 0.052 [0.587..0.791] | 50.025 ± 3.673 [34.515..55.921] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1757 | 1886 | 1757 |
| H1 Usual | universal | 95.613 ± 3.639 [89.864..105.283] | 79.033 ± 61.076 [4.360..151.465] | 0.061 ± 0.030 [0.002..0.133] | 0.502 ± 0.055 [0.356..0.585] | 117.679 ± 9.480 [98.594..144.619] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1757 | 1886 | 1757 |
| H2 Day type | universal | 96.493 ± 3.722 [88.839..106.509] | 77.079 ± 58.520 [4.400..145.517] | 0.065 ± 0.029 [0.006..0.129] | 0.473 ± 0.061 [0.326..0.610] | 112.932 ± 9.460 [91.662..137.847] | 0.002 ± 0.007 [0.000..0.023] | 0.010 ± 0.014 [0.000..0.044] | 0.002 ± 0.007 [0.000..0.023] | 1757 | 1886 | 1757 |
| 7-day window (H3) | universal | 24.947 ± 1.508 [21.043..27.582] | 4.121 ± 0.555 [3.000..5.286] | 0.072 ± 0.030 [0.012..0.149] | 0.679 ± 0.044 [0.609..0.783] | 39.549 ± 2.858 [33.092..45.575] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1757 | 1886 | 1757 |
| H4 Smoothed | universal | 28.102 ± 1.595 [23.624..30.774] | 5.332 ± 0.737 [4.072..7.199] | 0.061 ± 0.030 [0.002..0.133] | 0.797 ± 0.039 [0.723..0.864] | 197.498 ± 12.813 [171.994..232.196] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1757 | 1886 | 1757 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 60.866 ± 2.246 [56.071..66.761] | 41.112 ± 27.758 [4.767..75.039] | 0.062 ± 0.029 [0.005..0.133] | 0.659 ± 0.044 [0.556..0.733] | 116.914 ± 7.848 [102.036..139.213] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1757 | 1886 | 1757 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.692 ± 0.052 [0.587..0.791] | 50.025 ± 3.673 [34.515..55.921] | 1757 |
| H1 Usual | universal | 0.502 ± 0.055 [0.356..0.585] | 117.679 ± 9.480 [98.594..144.619] | 1757 |
| H2 Day type | universal | 0.473 ± 0.061 [0.326..0.610] | 112.932 ± 9.460 [91.662..137.847] | 1757 |
| H3 Recent (7-day window) | universal | 0.679 ± 0.044 [0.609..0.783] | 39.549 ± 2.858 [33.092..45.575] | 1757 |
| H4 Smoothed | universal | 0.797 ± 0.039 [0.723..0.864] | 197.498 ± 12.813 [171.994..232.196] | 1757 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1773; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 25.903 ± 1.604 [21.183..28.706] | 4.109 ± 0.530 [3.188..5.161] | 0.692 ± 0.053 [0.587..0.791] | 49.664 ± 3.713 [33.941..55.921] | 1773 | 1773 |
| H1 Usual | 94.802 ± 3.917 [85.889..105.283] | 75.114 ± 61.279 [4.385..151.465] | 0.503 ± 0.056 [0.356..0.581] | 116.709 ± 9.512 [96.771..144.619] | 1773 | 1773 |
| H2 Day type | 96.493 ± 3.722 [88.839..106.509] | 77.079 ± 58.520 [4.400..145.517] | 0.473 ± 0.061 [0.326..0.610] | 112.932 ± 9.460 [91.662..137.847] | 1757 | 1757 |
| 7-day window (H3) | 24.769 ± 1.508 [20.680..27.582] | 4.125 ± 0.534 [3.000..5.286] | 0.678 ± 0.043 [0.609..0.783] | 39.280 ± 2.873 [32.596..45.575] | 1773 | 1773 |
| H4 Smoothed | 27.895 ± 1.608 [23.181..30.774] | 5.296 ± 0.738 [3.995..7.199] | 0.796 ± 0.039 [0.723..0.867] | 195.823 ± 13.069 [168.285..232.196] | 1773 | 1773 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 60.367 ± 2.415 [54.916..66.761] | 38.957 ± 27.816 [4.587..74.067] | 0.658 ± 0.045 [0.556..0.733] | 115.955 ± 7.951 [100.183..139.213] | 1773 | 1773 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 19.858 ± 20.200 [2.080..94.537] | 3.807 ± 0.996 [1.875..6.747] | 0.740 ± 0.165 [0.500..1.000] | 10.280 ± 2.017 [6.793..16.561] | 412 | 412 |
| H2 Day type | 16.864 ± 22.546 [2.071..96.944] | 3.957 ± 1.596 [1.942..9.400] | 0.646 ± 0.219 [0.000..1.000] | 10.263 ± 2.611 [6.825..20.009] | 242 | 242 |
| H3 Recent (7-day window) | 7.540 ± 6.945 [2.564..28.570] | 3.355 ± 0.760 [1.852..4.929] | 0.698 ± 0.082 [0.542..0.933] | 10.002 ± 2.155 [6.816..14.291] | 743 | 743 |
| H4 Smoothed | 74.869 ± 18.536 [29.747..107.044] | 62.847 ± 30.273 [3.300..103.178] | 0.702 ± 0.080 [0.455..0.857] | 231.051 ± 70.391 [67.679..305.894] | 376 | 376 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 0 | 0 |

## sudden_shift — Conditional
Eligible scored days (sum over 40 dev seeds): 1926; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 25.963 ± 1.862 [20.936..29.351] | 4.090 ± 0.488 [3.008..5.120] | 0.065 ± 0.030 [0.006..0.132] | 0.683 ± 0.054 [0.556..0.829] | 49.530 ± 4.090 [35.059..56.364] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |
| H1 Usual | universal | 96.240 ± 3.875 [88.812..104.474] | 82.391 ± 61.669 [5.700..155.731] | 0.063 ± 0.027 [0.006..0.117] | 0.499 ± 0.056 [0.364..0.585] | 118.954 ± 10.396 [93.194..141.493] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |
| H2 Day type | universal | 97.148 ± 3.898 [90.067..105.745] | 81.004 ± 59.950 [5.706..154.526] | 0.067 ± 0.027 [0.011..0.120] | 0.471 ± 0.058 [0.333..0.595] | 114.314 ± 10.265 [93.162..138.415] | 0.030 ± 0.023 [0.000..0.106] | 0.037 ± 0.025 [0.000..0.106] | 0.030 ± 0.023 [0.000..0.106] | 1738 | 1869 | 1738 |
| 7-day window (H3) | universal | 24.747 ± 1.863 [20.161..28.199] | 4.134 ± 0.537 [3.000..5.571] | 0.074 ± 0.028 [0.012..0.127] | 0.676 ± 0.046 [0.587..0.783] | 39.698 ± 2.774 [30.775..46.526] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |
| H4 Smoothed | universal | 27.921 ± 1.787 [23.893..31.414] | 5.412 ± 0.713 [4.312..7.332] | 0.063 ± 0.027 [0.006..0.117] | 0.798 ± 0.041 [0.732..0.875] | 199.851 ± 14.470 [164.751..228.743] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |
| H5 After companion (paired subset) | H5-active subset | 97.094 ± 3.643 [90.120..104.698] | 80.585 ± 59.708 [5.972..148.902] | 0.063 ± 0.027 [0.006..0.117] | 0.433 ± 0.054 [0.295..0.561] | 118.269 ± 9.591 [94.053..139.708] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |
| Equal weights | universal | 68.568 ± 2.413 [65.194..74.145] | 51.189 ± 34.532 [6.038..93.077] | 0.064 ± 0.027 [0.008..0.117] | 0.653 ± 0.041 [0.568..0.732] | 118.217 ± 8.746 [98.337..137.241] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |
| Induction (paired to H5) | H5-active subset | 25.963 ± 1.862 [20.936..29.351] | 4.090 ± 0.488 [3.008..5.120] | 0.065 ± 0.030 [0.006..0.132] | 0.683 ± 0.054 [0.556..0.829] | 49.530 ± 4.090 [35.059..56.364] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 0.028 ± 0.021 [0.000..0.085] | 1738 | 1869 | 1738 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.683 ± 0.054 [0.556..0.829] | 49.530 ± 4.090 [35.059..56.364] | 1738 |
| H1 Usual | universal | 0.499 ± 0.056 [0.364..0.585] | 118.954 ± 10.396 [93.194..141.493] | 1738 |
| H2 Day type | universal | 0.471 ± 0.058 [0.333..0.595] | 114.314 ± 10.265 [93.162..138.415] | 1738 |
| H3 Recent (7-day window) | universal | 0.676 ± 0.046 [0.587..0.783] | 39.698 ± 2.774 [30.775..46.526] | 1738 |
| H4 Smoothed | universal | 0.798 ± 0.041 [0.732..0.875] | 199.851 ± 14.470 [164.751..228.743] | 1738 |
| H5 After companion | H5-active subset | 0.433 ± 0.054 [0.295..0.561] | 118.269 ± 9.591 [94.053..139.708] | 1738 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1802; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 25.786 ± 1.874 [20.936..29.351] | 4.117 ± 0.473 [3.008..5.120] | 0.683 ± 0.055 [0.543..0.829] | 49.204 ± 4.202 [34.485..56.364] | 1753 | 1753 |
| H1 Usual | 95.452 ± 3.768 [88.305..102.916] | 76.148 ± 63.048 [5.670..155.731] | 0.501 ± 0.057 [0.364..0.585] | 117.993 ± 10.078 [93.194..141.493] | 1753 | 1753 |
| H2 Day type | 97.148 ± 3.898 [90.067..105.745] | 81.004 ± 59.950 [5.706..154.526] | 0.471 ± 0.058 [0.333..0.595] | 114.314 ± 10.265 [93.162..138.415] | 1738 | 1738 |
| 7-day window (H3) | 24.581 ± 1.882 [19.854..28.199] | 4.134 ± 0.532 [3.000..5.571] | 0.675 ± 0.046 [0.587..0.783] | 39.448 ± 2.799 [30.305..46.526] | 1753 | 1753 |
| H4 Smoothed | 27.726 ± 1.797 [23.570..31.414] | 5.370 ± 0.719 [4.312..7.332] | 0.797 ± 0.041 [0.733..0.875] | 198.199 ± 14.068 [164.751..226.969] | 1753 | 1753 |
| H5 After companion | 96.302 ± 3.553 [89.844..103.084] | 74.271 ± 60.952 [5.792..148.902] | 0.433 ± 0.055 [0.295..0.561] | 117.320 ± 9.385 [94.053..139.708] | 1753 | 1753 |
| Equal weights | 68.022 ± 2.381 [63.924..73.130] | 47.205 ± 35.488 [5.868..93.077] | 0.652 ± 0.041 [0.565..0.732] | 117.273 ± 8.517 [98.337..136.878] | 1753 | 1753 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 23.100 ± 20.589 [1.000..83.125] | 3.759 ± 1.157 [1.000..7.054] | 0.726 ± 0.157 [0.375..1.000] | 10.254 ± 1.862 [6.793..15.819] | 382 | 382 |
| H2 Day type | 10.717 ± 11.066 [2.267..37.534] | 3.737 ± 1.050 [2.133..6.000] | 0.615 ± 0.267 [0.000..1.000] | 9.819 ± 2.735 [5.968..20.009] | 157 | 157 |
| H3 Recent (7-day window) | 6.660 ± 6.221 [2.552..28.348] | 3.369 ± 0.776 [1.926..4.929] | 0.690 ± 0.082 [0.550..0.929] | 9.808 ± 2.228 [6.816..15.730] | 725 | 725 |
| H4 Smoothed | 78.592 ± 18.114 [45.533..123.882] | 68.712 ± 27.143 [3.951..110.070] | 0.712 ± 0.093 [0.500..1.000] | 248.850 ± 61.333 [101.097..309.754] | 321 | 321 |
| H5 After companion | 27.323 ± 48.964 [1.823..230.091] | 14.841 ± 49.396 [1.823..230.091] | 0.550 ± 0.310 [0.000..1.000] | 10.046 ± 3.858 [6.329..23.632] | 168 | 168 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 49 | 0 |

## gradual_drift — DayAhead
Eligible scored days (sum over 40 dev seeds): 1893; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 17.683 ± 0.753 [16.166..19.443] | 17.119 ± 1.107 [14.714..19.001] | 0.064 ± 0.030 [0.001..0.131] | 0.261 ± 0.077 [0.095..0.457] | 26.520 ± 1.626 [22.775..30.417] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1761 | 1885 | 1761 |
| H1 Usual | universal | 70.869 ± 2.315 [66.439..78.549] | 70.725 ± 3.810 [64.200..83.258] | 0.061 ± 0.029 [0.001..0.129] | 0.027 ± 0.035 [0.000..0.163] | 109.823 ± 5.415 [99.724..121.352] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1761 | 1885 | 1761 |
| H2 Day type | universal | 71.851 ± 2.355 [67.252..79.759] | 71.883 ± 4.500 [64.865..85.105] | 0.066 ± 0.029 [0.005..0.133] | 0.047 ± 0.038 [0.000..0.163] | 107.495 ± 5.515 [97.785..119.170] | 0.004 ± 0.008 [0.000..0.022] | 0.008 ± 0.014 [0.000..0.067] | 0.004 ± 0.008 [0.000..0.022] | 1761 | 1885 | 1761 |
| 7-day window (H3) | universal | 17.590 ± 0.756 [16.028..19.376] | 17.064 ± 1.106 [14.357..19.001] | 0.072 ± 0.030 [0.012..0.139] | 0.261 ± 0.078 [0.095..0.457] | 26.344 ± 1.625 [22.899..30.436] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1761 | 1885 | 1761 |
| H4 Smoothed | universal | 21.631 ± 0.853 [19.603..23.370] | 21.028 ± 1.251 [18.588..23.121] | 0.061 ± 0.029 [0.001..0.129] | 0.953 ± 0.029 [0.891..1.000] | 180.518 ± 8.697 [165.141..198.385] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1761 | 1885 | 1761 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 45.486 ± 1.333 [42.331..50.061] | 45.732 ± 2.507 [41.099..54.846] | 0.063 ± 0.029 [0.004..0.129] | 0.764 ± 0.071 [0.571..0.907] | 106.045 ± 4.855 [96.788..116.264] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1761 | 1885 | 1761 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.261 ± 0.077 [0.095..0.457] | 26.520 ± 1.626 [22.775..30.417] | 1761 |
| H1 Usual | universal | 0.027 ± 0.035 [0.000..0.163] | 109.823 ± 5.415 [99.724..121.352] | 1761 |
| H2 Day type | universal | 0.047 ± 0.038 [0.000..0.163] | 107.495 ± 5.515 [97.785..119.170] | 1761 |
| H3 Recent (7-day window) | universal | 0.261 ± 0.078 [0.095..0.457] | 26.344 ± 1.625 [22.899..30.436] | 1761 |
| H4 Smoothed | universal | 0.953 ± 0.029 [0.891..1.000] | 180.518 ± 8.697 [165.141..198.385] | 1761 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1774; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 17.713 ± 0.760 [16.166..19.443] | 17.170 ± 1.135 [14.714..19.139] | 0.259 ± 0.075 [0.095..0.447] | 26.558 ± 1.614 [22.775..30.417] | 1774 | 1774 |
| H1 Usual | 70.526 ± 2.312 [66.107..77.208] | 70.422 ± 3.950 [63.446..82.838] | 0.028 ± 0.036 [0.000..0.163] | 109.282 ± 5.261 [99.724..119.372] | 1774 | 1774 |
| H2 Day type | 71.851 ± 2.355 [67.252..79.759] | 71.883 ± 4.500 [64.865..85.105] | 0.047 ± 0.038 [0.000..0.163] | 107.495 ± 5.515 [97.785..119.170] | 1761 | 1761 |
| 7-day window (H3) | 17.602 ± 0.760 [16.028..19.376] | 17.064 ± 1.090 [14.571..19.139] | 0.260 ± 0.076 [0.095..0.447] | 26.349 ± 1.628 [22.899..30.436] | 1774 | 1774 |
| H4 Smoothed | 21.622 ± 0.850 [19.603..23.370] | 21.030 ± 1.242 [18.621..23.121] | 0.950 ± 0.031 [0.891..1.000] | 179.494 ± 8.684 [162.134..194.751] | 1774 | 1774 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 45.308 ± 1.321 [42.331..49.313] | 45.602 ± 2.560 [41.099..54.841] | 0.760 ± 0.072 [0.571..0.907] | 105.520 ± 4.783 [96.788..114.428] | 1774 | 1774 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 23.374 ± 6.873 [14.414..57.497] | 23.374 ± 6.873 [14.414..57.497] | 0.175 ± 0.380 [0.000..1.000] | 33.764 ± 7.280 [19.428..58.652] | 40 | 40 |
| H2 Day type | 33.332 ± 0.000 [33.332..33.332] | 33.332 ± 0.000 [33.332..33.332] | 0.000 ± 0.000 [0.000..0.000] | 22.665 ± 0.000 [22.665..22.665] | 1 | 1 |
| H3 Recent (7-day window) | 17.542 ± 0.760 [16.165..19.412] | 17.028 ± 1.112 [14.714..19.001] | 0.261 ± 0.075 [0.098..0.457] | 26.328 ± 1.603 [22.832..30.352] | 1725 | 1725 |
| H4 Smoothed | 23.052 ± 3.821 [19.764..28.410] | 22.917 ± 3.631 [19.764..28.004] | 0.333 ± 0.236 [0.000..0.500] | 39.284 ± 4.167 [33.472..43.033] | 8 | 8 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 0 | 0 |

## gradual_drift — Conditional
Eligible scored days (sum over 40 dev seeds): 1943; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 17.646 ± 0.741 [16.269..19.227] | 17.074 ± 1.091 [14.571..19.071] | 0.065 ± 0.032 [0.002..0.131] | 0.265 ± 0.077 [0.071..0.455] | 26.567 ± 1.636 [22.885..30.435] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |
| H1 Usual | universal | 71.029 ± 2.086 [65.176..75.930] | 70.912 ± 3.594 [63.293..82.799] | 0.062 ± 0.030 [0.002..0.129] | 0.028 ± 0.034 [0.000..0.167] | 110.211 ± 5.026 [97.884..118.430] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |
| H2 Day type | universal | 72.002 ± 2.123 [66.028..77.021] | 72.235 ± 3.823 [64.861..81.915] | 0.067 ± 0.030 [0.006..0.133] | 0.049 ± 0.037 [0.000..0.163] | 107.945 ± 5.095 [96.051..117.543] | 0.031 ± 0.025 [0.000..0.083] | 0.035 ± 0.029 [0.000..0.104] | 0.031 ± 0.025 [0.000..0.083] | 1755 | 1883 | 1755 |
| 7-day window (H3) | universal | 17.520 ± 0.739 [16.122..19.195] | 16.949 ± 1.096 [14.143..18.714] | 0.073 ± 0.030 [0.012..0.139] | 0.265 ± 0.079 [0.071..0.455] | 26.379 ± 1.622 [23.008..30.436] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |
| H4 Smoothed | universal | 21.566 ± 0.842 [19.702..23.185] | 20.995 ± 1.307 [18.548..23.220] | 0.062 ± 0.030 [0.002..0.129] | 0.955 ± 0.029 [0.894..1.000] | 181.275 ± 8.117 [161.497..196.063] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |
| H5 After companion (paired subset) | H5-active subset | 71.653 ± 2.324 [64.306..76.954] | 71.786 ± 3.696 [64.440..81.931] | 0.062 ± 0.030 [0.002..0.128] | 0.033 ± 0.039 [0.000..0.167] | 109.061 ± 5.503 [93.268..119.453] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |
| Equal weights | universal | 50.796 ± 1.391 [46.300..54.232] | 51.073 ± 2.732 [46.441..60.717] | 0.064 ± 0.030 [0.003..0.128] | 0.643 ± 0.092 [0.463..0.886] | 106.974 ± 4.643 [94.479..114.187] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |
| Induction (paired to H5) | H5-active subset | 17.646 ± 0.741 [16.269..19.227] | 17.074 ± 1.091 [14.571..19.071] | 0.065 ± 0.032 [0.002..0.131] | 0.265 ± 0.077 [0.071..0.455] | 26.567 ± 1.636 [22.885..30.435] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 0.028 ± 0.024 [0.000..0.062] | 1755 | 1883 | 1755 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.265 ± 0.077 [0.071..0.455] | 26.567 ± 1.636 [22.885..30.435] | 1755 |
| H1 Usual | universal | 0.028 ± 0.034 [0.000..0.167] | 110.211 ± 5.026 [97.884..118.430] | 1755 |
| H2 Day type | universal | 0.049 ± 0.037 [0.000..0.163] | 107.945 ± 5.095 [96.051..117.543] | 1755 |
| H3 Recent (7-day window) | universal | 0.265 ± 0.079 [0.071..0.455] | 26.379 ± 1.622 [23.008..30.436] | 1755 |
| H4 Smoothed | universal | 0.955 ± 0.029 [0.894..1.000] | 181.275 ± 8.117 [161.497..196.063] | 1755 |
| H5 After companion | H5-active subset | 0.033 ± 0.039 [0.000..0.167] | 109.061 ± 5.503 [93.268..119.453] | 1755 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1819; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 17.677 ± 0.747 [16.269..19.199] | 17.125 ± 1.115 [14.714..19.141] | 0.264 ± 0.076 [0.071..0.455] | 26.606 ± 1.608 [22.885..30.435] | 1768 | 1768 |
| H1 Usual | 70.683 ± 2.171 [65.176..75.930] | 70.590 ± 3.715 [63.293..82.799] | 0.029 ± 0.035 [0.000..0.167] | 109.665 ± 5.007 [97.884..117.837] | 1768 | 1768 |
| H2 Day type | 72.002 ± 2.123 [66.028..77.021] | 72.235 ± 3.823 [64.861..81.915] | 0.049 ± 0.037 [0.000..0.163] | 107.945 ± 5.095 [96.051..117.543] | 1755 | 1755 |
| 7-day window (H3) | 17.535 ± 0.741 [16.122..19.134] | 16.964 ± 1.093 [14.357..19.139] | 0.264 ± 0.078 [0.071..0.455] | 26.374 ± 1.621 [23.008..30.436] | 1768 | 1768 |
| H4 Smoothed | 21.559 ± 0.835 [19.702..23.307] | 21.003 ± 1.303 [18.585..23.220] | 0.951 ± 0.028 [0.894..1.000] | 180.230 ± 8.314 [161.497..196.063] | 1768 | 1768 |
| H5 After companion | 71.298 ± 2.469 [64.306..76.954] | 71.468 ± 3.770 [63.710..81.931] | 0.033 ± 0.039 [0.000..0.167] | 108.512 ± 5.566 [93.268..119.453] | 1768 | 1768 |
| Equal weights | 50.582 ± 1.440 [46.300..54.232] | 50.881 ± 2.779 [46.441..60.717] | 0.640 ± 0.091 [0.463..0.886] | 106.435 ± 4.701 [94.479..114.187] | 1768 | 1768 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 24.013 ± 8.398 [14.414..57.497] | 24.013 ± 8.398 [14.414..57.497] | 0.175 ± 0.380 [0.000..1.000] | 33.534 ± 6.205 [19.428..49.498] | 40 | 40 |
| H2 Day type | 33.332 ± 0.000 [33.332..33.332] | 33.332 ± 0.000 [33.332..33.332] | 0.000 ± 0.000 [0.000..0.000] | 22.665 ± 0.000 [22.665..22.665] | 1 | 1 |
| H3 Recent (7-day window) | 17.479 ± 0.776 [16.270..19.320] | 16.907 ± 1.116 [14.571..19.001] | 0.265 ± 0.079 [0.073..0.465] | 26.361 ± 1.601 [22.943..30.352] | 1713 | 1713 |
| H4 Smoothed | 21.293 ± 3.665 [18.021..26.410] | 20.874 ± 4.750 [15.900..27.272] | 0.639 ± 0.307 [0.250..1.000] | 40.691 ± 6.336 [32.624..48.103] | 9 | 9 |
| H5 After companion | 25.164 ± 5.403 [18.806..32.421] | 25.164 ± 5.403 [18.806..32.421] | 0.000 ± 0.000 [0.000..0.000] | 30.871 ± 5.525 [20.234..36.208] | 5 | 5 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 51 | 0 |

## two_time_modes — DayAhead
Eligible scored days (sum over 40 dev seeds): 1916; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 517.368 ± 176.007 [289.453..720.000] | 510.745 ± 257.000 [6.625..720.000] | 0.143 ± 0.029 [0.090..0.207] | 0.248 ± 0.221 [0.000..0.500] | 17.278 ± 16.016 [6.400..56.025] | 0.000 ± 0.000 [0.000..0.000] | 0.781 ± 0.132 [0.380..0.978] | 0.000 ± 0.000 [0.000..0.000] | 15 | 1910 | 15 |
| H1 Usual | universal | 516.928 ± 175.622 [290.225..720.000] | 510.307 ± 256.990 [6.625..720.000] | 0.138 ± 0.030 [0.081..0.204] | 0.462 ± 0.383 [0.000..1.000] | 821.810 ± 700.755 [10.000..1434.025] | 0.000 ± 0.000 [0.000..0.000] | 0.984 ± 0.039 [0.833..1.000] | 0.000 ± 0.000 [0.000..0.000] | 15 | 1910 | 15 |
| H2 Day type | universal | 517.118 ± 175.635 [290.298..719.843] | 510.932 ± 256.208 [9.667..719.843] | 0.142 ± 0.029 [0.085..0.201] | 0.248 ± 0.221 [0.000..0.500] | 78.397 ± 164.931 [6.844..482.258] | 0.003 ± 0.009 [0.000..0.042] | 0.938 ± 0.091 [0.580..1.000] | 0.003 ± 0.009 [0.000..0.042] | 15 | 1910 | 15 |
| 7-day window (H3) | universal | 517.340 ± 175.992 [290.160..720.000] | 510.731 ± 256.851 [7.429..720.000] | 0.152 ± 0.033 [0.088..0.230] | 0.248 ± 0.221 [0.000..0.500] | 17.328 ± 16.089 [6.400..56.025] | 0.000 ± 0.000 [0.000..0.000] | 0.873 ± 0.118 [0.460..1.000] | 0.000 ± 0.000 [0.000..0.000] | 15 | 1910 | 15 |
| H4 Smoothed | universal | 516.948 ± 175.666 [289.295..719.574] | 510.090 ± 256.822 [5.831..719.574] | 0.138 ± 0.030 [0.081..0.204] | 0.510 ± 0.385 [0.000..1.000] | 822.108 ± 700.793 [10.875..1432.851] | 0.000 ± 0.000 [0.000..0.000] | 0.855 ± 0.110 [0.480..1.000] | 0.000 ± 0.000 [0.000..0.000] | 15 | 1910 | 15 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 517.117 ± 175.717 [290.058..719.427] | 510.540 ± 256.718 [7.388..719.427] | 0.140 ± 0.030 [0.082..0.206] | 0.248 ± 0.221 [0.000..0.500] | 434.911 ± 368.119 [9.399..836.739] | 0.000 ± 0.000 [0.000..0.000] | 0.781 ± 0.132 [0.380..0.978] | 0.000 ± 0.000 [0.000..0.000] | 15 | 1910 | 15 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.781 ± 0.132 [0.380..0.978] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.248 ± 0.221 [0.000..0.500] | 17.278 ± 16.016 [6.400..56.025] | 15 |
| H1 Usual | universal | 0.462 ± 0.383 [0.000..1.000] | 821.810 ± 700.755 [10.000..1434.025] | 15 |
| H2 Day type | universal | 0.248 ± 0.221 [0.000..0.500] | 78.397 ± 164.931 [6.844..482.258] | 15 |
| H3 Recent (7-day window) | universal | 0.248 ± 0.221 [0.000..0.500] | 17.328 ± 16.089 [6.400..56.025] | 15 |
| H4 Smoothed | universal | 0.510 ± 0.385 [0.000..1.000] | 822.108 ± 700.793 [10.875..1432.851] | 15 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1616; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 425.976 ± 158.784 [218.065..718.396] | 422.246 ± 333.076 [4.097..718.396] | 0.512 ± 0.218 [0.000..1.000] | 722.808 ± 317.470 [33.285..1431.086] | 355 | 355 |
| H1 Usual | 480.167 ± 182.610 [287.883..720.000] | 447.672 ± 292.133 [3.714..720.000] | 0.485 ± 0.323 [0.000..1.000] | 812.571 ± 480.244 [10.000..1427.033] | 27 | 27 |
| H2 Day type | 518.556 ± 196.826 [163.050..719.333] | 510.105 ± 295.807 [5.633..719.333] | 0.364 ± 0.325 [0.000..1.000] | 677.666 ± 538.663 [4.667..1429.000] | 98 | 98 |
| 7-day window (H3) | 435.390 ± 183.350 [198.600..719.200] | 371.012 ± 317.490 [3.000..719.200] | 0.344 ± 0.238 [0.000..0.714] | 17.011 ± 12.493 [7.467..64.792] | 208 | 208 |
| H4 Smoothed | 444.929 ± 170.086 [202.499..718.559] | 434.601 ± 305.999 [1.683..718.559] | 0.671 ± 0.265 [0.000..1.000] | 1376.866 ± 174.367 [418.257..1436.472] | 240 | 240 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 425.952 ± 158.773 [218.092..718.478] | 422.270 ± 333.135 [3.757..718.478] | 0.488 ± 0.212 [0.000..1.000] | 790.391 ± 260.457 [33.285..1431.086] | 355 | 355 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 382.542 ± 293.735 [6.589..720.000] | 421.777 ± 318.659 [6.589..720.000] | 0.472 ± 0.413 [0.000..1.000] | 803.146 ± 637.647 [10.000..1435.620] | 9 | 9 |
| H2 Day type | 536.104 ± 201.591 [163.050..718.500] | 521.739 ± 269.162 [5.667..718.500] | 0.366 ± 0.347 [0.000..1.000] | 801.100 ± 552.893 [4.667..1429.000] | 64 | 64 |
| H3 Recent (7-day window) | 426.644 ± 202.331 [3.800..719.200] | 391.336 ± 331.928 [3.000..719.200] | 0.349 ± 0.253 [0.000..0.750] | 16.695 ± 12.473 [5.000..64.792] | 136 | 136 |
| H4 Smoothed | 391.081 ± 194.839 [1.957..718.215] | 379.881 ± 300.932 [1.671..718.215] | 0.697 ± 0.289 [0.000..1.000] | 1402.871 ± 155.556 [486.357..1436.702] | 146 | 146 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 1261 | 0 |

## two_time_modes — Conditional
Eligible scored days (sum over 40 dev seeds): 1955; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 517.356 ± 176.018 [289.453..720.000] | 510.733 ± 257.008 [6.625..720.000] | 0.142 ± 0.029 [0.088..0.207] | 0.248 ± 0.221 [0.000..0.500] | 118.287 ± 244.709 [6.400..716.463] | 0.026 ± 0.026 [0.000..0.128] | 0.782 ± 0.124 [0.440..0.959] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |
| H1 Usual | universal | 516.928 ± 175.622 [290.225..720.000] | 510.307 ± 256.990 [6.625..720.000] | 0.136 ± 0.029 [0.080..0.204] | 0.462 ± 0.383 [0.000..1.000] | 821.810 ± 700.755 [10.000..1434.025] | 0.026 ± 0.026 [0.000..0.128] | 0.985 ± 0.037 [0.833..1.000] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |
| H2 Day type | universal | 517.118 ± 175.635 [290.298..719.843] | 510.932 ± 256.208 [9.667..719.843] | 0.141 ± 0.029 [0.084..0.201] | 0.248 ± 0.221 [0.000..0.500] | 78.397 ± 164.931 [6.844..482.258] | 0.029 ± 0.027 [0.000..0.128] | 0.941 ± 0.087 [0.580..1.000] | 0.029 ± 0.027 [0.000..0.128] | 15 | 1898 | 15 |
| 7-day window (H3) | universal | 517.340 ± 175.992 [290.160..720.000] | 510.731 ± 256.851 [7.429..720.000] | 0.150 ± 0.032 [0.087..0.230] | 0.248 ± 0.221 [0.000..0.500] | 17.328 ± 16.089 [6.400..56.025] | 0.026 ± 0.026 [0.000..0.128] | 0.876 ± 0.113 [0.500..1.000] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |
| H4 Smoothed | universal | 516.948 ± 175.666 [289.295..719.574] | 510.090 ± 256.822 [5.831..719.574] | 0.136 ± 0.029 [0.080..0.204] | 0.510 ± 0.385 [0.000..1.000] | 822.108 ± 700.793 [10.875..1432.851] | 0.026 ± 0.026 [0.000..0.128] | 0.858 ± 0.104 [0.540..1.000] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |
| H5 After companion (paired subset) | H5-active subset | 517.084 ± 175.729 [290.287..719.860] | 510.738 ± 256.565 [8.604..719.860] | 0.136 ± 0.029 [0.080..0.204] | 0.390 ± 0.317 [0.000..1.000] | 728.964 ± 643.941 [8.286..1427.507] | 0.026 ± 0.026 [0.000..0.128] | 0.954 ± 0.072 [0.700..1.000] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |
| Equal weights | universal | 517.111 ± 175.719 [290.104..719.513] | 510.579 ± 256.687 [7.631..719.513] | 0.137 ± 0.029 [0.080..0.206] | 0.248 ± 0.221 [0.000..0.500] | 493.722 ± 391.967 [9.270..954.893] | 0.026 ± 0.026 [0.000..0.128] | 0.782 ± 0.124 [0.440..0.959] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |
| Induction (paired to H5) | H5-active subset | 517.356 ± 176.018 [289.453..720.000] | 510.733 ± 257.008 [6.625..720.000] | 0.142 ± 0.029 [0.088..0.207] | 0.248 ± 0.221 [0.000..0.500] | 118.287 ± 244.709 [6.400..716.463] | 0.026 ± 0.026 [0.000..0.128] | 0.782 ± 0.124 [0.440..0.959] | 0.026 ± 0.026 [0.000..0.128] | 15 | 1898 | 15 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.248 ± 0.221 [0.000..0.500] | 118.287 ± 244.709 [6.400..716.463] | 15 |
| H1 Usual | universal | 0.462 ± 0.383 [0.000..1.000] | 821.810 ± 700.755 [10.000..1434.025] | 15 |
| H2 Day type | universal | 0.248 ± 0.221 [0.000..0.500] | 78.397 ± 164.931 [6.844..482.258] | 15 |
| H3 Recent (7-day window) | universal | 0.248 ± 0.221 [0.000..0.500] | 17.328 ± 16.089 [6.400..56.025] | 15 |
| H4 Smoothed | universal | 0.510 ± 0.385 [0.000..1.000] | 822.108 ± 700.793 [10.875..1432.851] | 15 |
| H5 After companion | H5-active subset | 0.390 ± 0.317 [0.000..1.000] | 728.964 ± 643.941 [8.286..1427.507] | 15 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1649; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 413.858 ± 152.165 [198.622..716.383] | 405.544 ± 335.815 [4.200..717.425] | 0.541 ± 0.194 [0.000..1.000] | 817.073 ± 278.429 [47.995..1423.844] | 362 | 362 |
| H1 Usual | 489.110 ± 174.691 [287.883..720.000] | 491.895 ± 245.711 [3.714..720.000] | 0.472 ± 0.320 [0.000..1.000] | 795.146 ± 480.829 [10.000..1427.033] | 26 | 26 |
| H2 Day type | 513.661 ± 194.065 [163.050..719.333] | 516.156 ± 283.174 [5.633..719.333] | 0.372 ± 0.324 [0.000..1.000] | 650.840 ± 526.403 [4.667..1429.000] | 96 | 96 |
| 7-day window (H3) | 418.401 ± 183.715 [182.250..719.200] | 351.503 ± 317.919 [3.000..719.200] | 0.365 ± 0.235 [0.000..0.714] | 16.514 ± 10.992 [7.467..54.102] | 206 | 206 |
| H4 Smoothed | 431.680 ± 166.138 [202.555..717.932] | 406.638 ± 316.852 [1.683..717.932] | 0.680 ± 0.236 [0.000..1.000] | 1376.360 ± 174.623 [418.257..1436.323] | 239 | 239 |
| H5 After companion | 526.549 ± 198.002 [182.231..719.532] | 515.185 ± 288.742 [5.171..719.532] | 0.473 ± 0.373 [0.000..1.000] | 1263.166 ± 373.054 [8.286..1434.424] | 74 | 74 |
| Equal weights | 413.836 ± 152.211 [198.635..716.360] | 405.482 ± 335.913 [4.123..717.425] | 0.510 ± 0.192 [0.000..1.000] | 861.285 ± 219.633 [484.385..1423.844] | 362 | 362 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 402.751 ± 295.745 [6.589..720.000] | 481.250 ± 334.721 [6.589..720.000] | 0.444 ± 0.416 [0.000..1.000] | 725.505 ± 584.261 [10.000..1435.620] | 10 | 10 |
| H2 Day type | 488.998 ± 264.694 [0.333..718.500] | 448.798 ± 330.920 [0.333..718.500] | 0.492 ± 0.406 [0.000..1.000] | 935.267 ± 553.025 [10.667..1429.000] | 43 | 43 |
| H3 Recent (7-day window) | 392.535 ± 220.406 [0.400..719.800] | 361.219 ± 328.675 [0.400..719.800] | 0.390 ± 0.278 [0.000..1.000] | 15.304 ± 10.360 [5.000..54.156] | 130 | 130 |
| H4 Smoothed | 399.482 ± 181.108 [144.229..718.215] | 360.376 ± 301.498 [1.671..718.215] | 0.678 ± 0.276 [0.000..1.000] | 1394.443 ± 160.662 [486.357..1436.377] | 149 | 149 |
| H5 After companion | 524.798 ± 211.047 [123.315..719.000] | 501.830 ± 252.013 [5.030..719.000] | 0.422 ± 0.389 [0.000..1.000] | 1373.874 ± 175.208 [721.044..1433.632] | 30 | 30 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 1287 | 0 |

## missing_logs — DayAhead
Eligible scored days (sum over 40 dev seeds): 1371; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 5.030 ± 0.832 [3.356..7.237] | 4.298 ± 0.694 [2.800..5.609] | 0.088 ± 0.040 [0.003..0.180] | 0.743 ± 0.082 [0.538..0.931] | 13.241 ± 2.010 [9.821..17.837] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 1197 | 1320 | 1197 |
| H1 Usual | universal | 4.863 ± 0.796 [3.303..6.997] | 4.282 ± 0.761 [2.680..6.535] | 0.085 ± 0.038 [0.003..0.179] | 0.782 ± 0.079 [0.621..0.967] | 13.435 ± 1.803 [10.077..17.732] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 1197 | 1320 | 1197 |
| H2 Day type | universal | 4.974 ± 0.821 [3.284..6.806] | 4.235 ± 0.660 [2.740..5.502] | 0.092 ± 0.039 [0.009..0.183] | 0.744 ± 0.082 [0.586..0.960] | 12.924 ± 2.088 [10.035..18.051] | 0.038 ± 0.039 [0.000..0.143] | 0.043 ± 0.039 [0.000..0.143] | 0.038 ± 0.039 [0.000..0.143] | 1197 | 1320 | 1197 |
| 7-day window (H3) | universal | 5.139 ± 0.889 [3.521..6.964] | 4.345 ± 0.741 [2.714..6.429] | 0.096 ± 0.039 [0.012..0.175] | 0.712 ± 0.057 [0.577..0.833] | 12.937 ± 1.973 [10.433..17.788] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 1197 | 1320 | 1197 |
| H4 Smoothed | universal | 5.016 ± 0.844 [3.566..7.075] | 4.264 ± 0.764 [2.594..6.320] | 0.085 ± 0.038 [0.003..0.179] | 0.778 ± 0.084 [0.621..0.967] | 14.230 ± 2.003 [10.392..18.321] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 1197 | 1320 | 1197 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 4.922 ± 0.814 [3.376..6.840] | 4.196 ± 0.767 [2.405..6.084] | 0.088 ± 0.038 [0.006..0.176] | 0.739 ± 0.084 [0.583..0.900] | 13.382 ± 1.743 [10.267..16.765] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 1197 | 1320 | 1197 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0.014 ± 0.024 [0.000..0.088] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.743 ± 0.082 [0.538..0.931] | 13.241 ± 2.010 [9.821..17.837] | 1197 |
| H1 Usual | universal | 0.782 ± 0.079 [0.621..0.967] | 13.435 ± 1.803 [10.077..17.732] | 1197 |
| H2 Day type | universal | 0.744 ± 0.082 [0.586..0.960] | 12.924 ± 2.088 [10.035..18.051] | 1197 |
| H3 Recent (7-day window) | universal | 0.712 ± 0.057 [0.577..0.833] | 12.937 ± 1.973 [10.433..17.788] | 1197 |
| H4 Smoothed | universal | 0.778 ± 0.084 [0.621..0.967] | 14.230 ± 2.003 [10.392..18.321] | 1197 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1248; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 5.072 ± 0.833 [3.594..7.237] | 4.329 ± 0.660 [2.901..5.609] | 0.736 ± 0.079 [0.556..0.885] | 13.188 ± 2.020 [9.827..17.837] | 1232 | 1232 |
| H1 Usual | 4.904 ± 0.803 [3.544..6.997] | 4.313 ± 0.752 [2.995..6.535] | 0.775 ± 0.078 [0.581..0.967] | 13.380 ± 1.831 [9.748..17.732] | 1232 | 1232 |
| H2 Day type | 4.974 ± 0.821 [3.284..6.806] | 4.235 ± 0.660 [2.740..5.502] | 0.744 ± 0.082 [0.586..0.960] | 12.924 ± 2.088 [10.035..18.051] | 1197 | 1197 |
| 7-day window (H3) | 5.180 ± 0.903 [3.827..7.390] | 4.406 ± 0.717 [3.000..6.429] | 0.706 ± 0.053 [0.588..0.800] | 12.887 ± 1.932 [10.156..17.788] | 1232 | 1232 |
| H4 Smoothed | 5.060 ± 0.868 [3.783..7.075] | 4.288 ± 0.723 [2.901..6.320] | 0.770 ± 0.083 [0.581..0.967] | 14.178 ± 2.028 [10.051..18.321] | 1232 | 1232 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 4.965 ± 0.829 [3.641..6.859] | 4.234 ± 0.758 [2.434..6.084] | 0.733 ± 0.083 [0.548..0.900] | 13.332 ± 1.753 [9.954..16.765] | 1232 | 1232 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 4.911 ± 2.014 [0.375..13.332] | 4.305 ± 1.979 [0.375..13.332] | 0.741 ± 0.206 [0.000..1.000] | 13.243 ± 2.787 [9.741..26.665] | 538 | 538 |
| H2 Day type | 5.501 ± 1.566 [2.922..10.167] | 4.939 ± 1.488 [1.200..8.667] | 0.606 ± 0.286 [0.000..1.000] | 12.157 ± 3.637 [6.667..26.065] | 267 | 267 |
| H3 Recent (7-day window) | 5.949 ± 3.809 [2.844..21.422] | 5.283 ± 3.721 [2.146..21.422] | 0.714 ± 0.223 [0.000..1.000] | 12.442 ± 3.608 [6.285..20.649] | 205 | 205 |
| H4 Smoothed | 5.986 ± 3.457 [0.955..18.126] | 5.456 ± 3.536 [0.955..18.126] | 0.633 ± 0.369 [0.000..1.000] | 13.985 ± 3.938 [6.040..24.741] | 222 | 222 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 16 | 0 |

## missing_logs — Conditional
Eligible scored days (sum over 40 dev seeds): 1399; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 5.042 ± 0.942 [3.204..8.181] | 4.426 ± 0.774 [2.754..6.687] | 0.090 ± 0.036 [0.003..0.189] | 0.735 ± 0.109 [0.480..0.920] | 13.156 ± 2.001 [9.494..18.344] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |
| H1 Usual | universal | 4.886 ± 0.862 [3.248..7.280] | 4.307 ± 0.761 [2.968..6.571] | 0.087 ± 0.035 [0.003..0.189] | 0.782 ± 0.088 [0.607..1.000] | 13.464 ± 1.827 [9.937..17.960] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |
| H2 Day type | universal | 4.996 ± 0.897 [3.244..7.048] | 4.259 ± 0.672 [2.740..5.713] | 0.093 ± 0.036 [0.009..0.194] | 0.748 ± 0.084 [0.571..0.957] | 12.936 ± 2.115 [10.051..18.395] | 0.127 ± 0.066 [0.030..0.361] | 0.132 ± 0.065 [0.053..0.361] | 0.127 ± 0.066 [0.030..0.361] | 1106 | 1223 | 1106 |
| 7-day window (H3) | universal | 5.188 ± 0.975 [3.487..7.246] | 4.398 ± 0.806 [2.715..6.714] | 0.098 ± 0.037 [0.012..0.184] | 0.710 ± 0.059 [0.560..0.812] | 12.954 ± 1.984 [10.418..17.823] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |
| H4 Smoothed | universal | 5.036 ± 0.905 [3.498..7.384] | 4.318 ± 0.853 [2.687..6.917] | 0.087 ± 0.035 [0.003..0.189] | 0.780 ± 0.089 [0.607..1.000] | 14.272 ± 1.989 [10.289..18.252] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |
| H5 After companion (paired subset) | H5-active subset | 4.956 ± 0.898 [3.151..7.224] | 4.287 ± 0.710 [2.339..5.898] | 0.088 ± 0.035 [0.003..0.187] | 0.717 ± 0.095 [0.520..0.889] | 12.948 ± 2.174 [9.592..18.507] | 0.105 ± 0.058 [0.026..0.306] | 0.106 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |
| Equal weights | universal | 4.934 ± 0.886 [3.249..7.191] | 4.241 ± 0.737 [2.656..5.992] | 0.089 ± 0.035 [0.005..0.186] | 0.736 ± 0.092 [0.536..0.920] | 13.315 ± 1.785 [10.058..16.917] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |
| Induction (paired to H5) | H5-active subset | 5.042 ± 0.942 [3.204..8.181] | 4.426 ± 0.774 [2.754..6.687] | 0.090 ± 0.036 [0.003..0.189] | 0.735 ± 0.109 [0.480..0.920] | 13.156 ± 2.001 [9.494..18.344] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 0.105 ± 0.058 [0.026..0.306] | 1106 | 1223 | 1106 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.735 ± 0.109 [0.480..0.920] | 13.156 ± 2.001 [9.494..18.344] | 1106 |
| H1 Usual | universal | 0.782 ± 0.088 [0.607..1.000] | 13.464 ± 1.827 [9.937..17.960] | 1106 |
| H2 Day type | universal | 0.748 ± 0.084 [0.571..0.957] | 12.936 ± 2.115 [10.051..18.395] | 1106 |
| H3 Recent (7-day window) | universal | 0.710 ± 0.059 [0.560..0.812] | 12.954 ± 1.984 [10.418..17.823] | 1106 |
| H4 Smoothed | universal | 0.780 ± 0.089 [0.607..1.000] | 14.272 ± 1.989 [10.289..18.252] | 1106 |
| H5 After companion | H5-active subset | 0.717 ± 0.095 [0.520..0.889] | 12.948 ± 2.174 [9.592..18.507] | 1106 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1273; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 5.096 ± 0.971 [3.523..8.181] | 4.439 ± 0.781 [2.859..6.687] | 0.728 ± 0.108 [0.480..0.920] | 13.094 ± 2.004 [9.442..18.344] | 1140 | 1140 |
| H1 Usual | 4.934 ± 0.874 [3.485..7.280] | 4.333 ± 0.750 [3.037..6.571] | 0.774 ± 0.087 [0.586..1.000] | 13.407 ± 1.850 [9.769..17.960] | 1140 | 1140 |
| H2 Day type | 4.996 ± 0.897 [3.244..7.048] | 4.259 ± 0.672 [2.740..5.713] | 0.748 ± 0.084 [0.571..0.957] | 12.936 ± 2.115 [10.051..18.395] | 1106 | 1106 |
| 7-day window (H3) | 5.236 ± 0.998 [3.786..7.929] | 4.459 ± 0.809 [2.786..6.714] | 0.703 ± 0.058 [0.560..0.812] | 12.899 ± 1.930 [10.315..17.563] | 1140 | 1140 |
| H4 Smoothed | 5.088 ± 0.941 [3.727..7.440] | 4.347 ± 0.815 [2.791..6.917] | 0.771 ± 0.087 [0.586..1.000] | 14.212 ± 2.000 [10.115..18.252] | 1140 | 1140 |
| H5 After companion | 4.992 ± 0.933 [3.412..7.482] | 4.285 ± 0.710 [2.368..5.898] | 0.711 ± 0.095 [0.517..0.889] | 12.904 ± 2.207 [9.450..18.507] | 1139 | 1139 |
| Equal weights | 4.982 ± 0.911 [3.511..7.301] | 4.285 ± 0.724 [2.843..5.992] | 0.729 ± 0.090 [0.517..0.920] | 13.262 ± 1.797 [9.911..16.917] | 1140 | 1140 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 5.262 ± 2.153 [0.375..13.332] | 4.466 ± 2.054 [0.375..13.332] | 0.713 ± 0.228 [0.000..1.000] | 13.241 ± 2.929 [8.000..26.665] | 380 | 380 |
| H2 Day type | 4.820 ± 2.155 [1.048..8.702] | 4.574 ± 1.894 [1.048..8.667] | 0.683 ± 0.349 [0.000..1.000] | 11.755 ± 2.934 [7.200..19.368] | 136 | 136 |
| H3 Recent (7-day window) | 6.645 ± 4.403 [2.270..21.280] | 6.117 ± 4.436 [2.429..21.280] | 0.621 ± 0.276 [0.000..1.000] | 12.708 ± 3.328 [9.314..19.711] | 144 | 144 |
| H4 Smoothed | 5.983 ± 3.363 [0.955..18.126] | 5.513 ± 3.407 [0.955..18.126] | 0.706 ± 0.342 [0.000..1.000] | 14.580 ± 3.756 [6.040..24.741] | 185 | 185 |
| H5 After companion | 4.804 ± 1.544 [2.048..9.315] | 4.537 ± 1.740 [2.048..9.315] | 0.650 ± 0.276 [0.000..1.000] | 11.811 ± 2.936 [3.111..17.218] | 295 | 295 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 133 | 0 |

## midnight_crossing — DayAhead
Eligible scored days (sum over 40 dev seeds): 1896; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 10.344 ± 0.983 [8.326..11.970] | 9.718 ± 1.475 [6.827..12.629] | 0.050 ± 0.029 [0.001..0.119] | 0.734 ± 0.063 [0.605..0.848] | 28.123 ± 2.974 [21.122..32.698] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1792 | 1892 | 1792 |
| H1 Usual | universal | 10.129 ± 1.023 [8.192..12.316] | 9.789 ± 1.366 [6.827..12.270] | 0.049 ± 0.028 [0.001..0.116] | 0.775 ± 0.054 [0.659..0.913] | 28.849 ± 2.305 [22.641..32.384] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1792 | 1892 | 1792 |
| H2 Day type | universal | 10.269 ± 1.022 [8.115..12.209] | 9.894 ± 1.482 [6.193..12.790] | 0.054 ± 0.028 [0.005..0.124] | 0.725 ± 0.057 [0.610..0.829] | 27.672 ± 2.424 [21.693..31.550] | 0.002 ± 0.006 [0.000..0.023] | 0.006 ± 0.010 [0.000..0.023] | 0.002 ± 0.006 [0.000..0.023] | 1792 | 1892 | 1792 |
| 7-day window (H3) | universal | 10.505 ± 1.130 [8.104..12.978] | 9.699 ± 1.272 [7.000..12.071] | 0.061 ± 0.028 [0.012..0.127] | 0.678 ± 0.044 [0.565..0.778] | 26.280 ± 2.697 [19.916..30.802] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1792 | 1892 | 1792 |
| H4 Smoothed | universal | 10.395 ± 1.076 [8.220..12.683] | 9.764 ± 1.345 [7.358..13.013] | 0.049 ± 0.028 [0.001..0.116] | 0.774 ± 0.062 [0.628..0.913] | 30.335 ± 2.502 [23.540..35.458] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1792 | 1892 | 1792 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 10.208 ± 1.051 [7.993..12.295] | 9.960 ± 1.221 [7.437..12.388] | 0.052 ± 0.028 [0.004..0.119] | 0.740 ± 0.053 [0.605..0.826] | 28.284 ± 2.169 [22.760..31.452] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1792 | 1892 | 1792 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.734 ± 0.063 [0.605..0.848] | 28.123 ± 2.974 [21.122..32.698] | 1792 |
| H1 Usual | universal | 0.775 ± 0.054 [0.659..0.913] | 28.849 ± 2.305 [22.641..32.384] | 1792 |
| H2 Day type | universal | 0.725 ± 0.057 [0.610..0.829] | 27.672 ± 2.424 [21.693..31.550] | 1792 |
| H3 Recent (7-day window) | universal | 0.678 ± 0.044 [0.565..0.778] | 26.280 ± 2.697 [19.916..30.802] | 1792 |
| H4 Smoothed | universal | 0.774 ± 0.062 [0.628..0.913] | 30.335 ± 2.502 [23.540..35.458] | 1792 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1804; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 10.344 ± 0.978 [8.352..11.970] | 9.724 ± 1.451 [7.213..12.629] | 0.734 ± 0.063 [0.605..0.848] | 28.116 ± 2.971 [21.122..32.698] | 1804 | 1804 |
| H1 Usual | 10.132 ± 1.016 [8.192..12.316] | 9.827 ± 1.346 [7.156..12.270] | 0.775 ± 0.054 [0.659..0.913] | 28.837 ± 2.316 [22.641..32.384] | 1804 | 1804 |
| H2 Day type | 10.269 ± 1.022 [8.115..12.209] | 9.894 ± 1.482 [6.193..12.790] | 0.725 ± 0.057 [0.610..0.829] | 27.672 ± 2.424 [21.693..31.550] | 1792 | 1792 |
| 7-day window (H3) | 10.505 ± 1.126 [8.164..12.978] | 9.693 ± 1.266 [7.071..12.071] | 0.678 ± 0.044 [0.565..0.778] | 26.272 ± 2.696 [19.916..30.802] | 1804 | 1804 |
| H4 Smoothed | 10.401 ± 1.069 [8.318..12.683] | 9.793 ± 1.355 [7.358..12.942] | 0.774 ± 0.063 [0.628..0.913] | 30.313 ± 2.509 [23.540..35.458] | 1804 | 1804 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 10.211 ± 1.044 [8.071..12.295] | 9.938 ± 1.236 [7.437..12.388] | 0.739 ± 0.054 [0.605..0.826] | 28.270 ± 2.177 [22.760..31.448] | 1804 | 1804 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 9.924 ± 2.268 [2.302..15.626] | 9.802 ± 2.568 [2.302..15.626] | 0.766 ± 0.184 [0.000..1.000] | 28.732 ± 3.438 [18.595..37.342] | 828 | 828 |
| H2 Day type | 11.219 ± 2.207 [7.517..16.166] | 10.680 ± 2.729 [5.265..16.751] | 0.624 ± 0.204 [0.000..1.000] | 26.213 ± 4.722 [14.395..35.769] | 408 | 408 |
| H3 Recent (7-day window) | 11.815 ± 4.646 [2.433..23.000] | 11.007 ± 5.369 [2.433..26.276] | 0.584 ± 0.276 [0.000..1.000] | 24.199 ± 5.088 [17.213..37.420] | 312 | 312 |
| H4 Smoothed | 10.851 ± 3.111 [2.128..17.450] | 10.156 ± 3.463 [2.128..17.450] | 0.684 ± 0.291 [0.000..1.000] | 30.453 ± 5.401 [15.991..41.258] | 256 | 256 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 0 | 0 |

## midnight_crossing — Conditional
Eligible scored days (sum over 40 dev seeds): 1205; skipped pre-τ days: 739.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 8.930 ± 1.420 [6.477..11.901] | 8.165 ± 1.982 [4.654..12.059] | 0.079 ± 0.044 [0.001..0.201] | 0.783 ± 0.095 [0.500..0.962] | 28.350 ± 2.883 [22.022..33.656] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |
| H1 Usual | universal | 8.792 ± 1.516 [6.020..12.470] | 8.412 ± 2.299 [4.780..14.098] | 0.076 ± 0.041 [0.001..0.193] | 0.801 ± 0.096 [0.526..0.967] | 28.854 ± 2.329 [22.604..32.283] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |
| H2 Day type | universal | 9.020 ± 1.614 [6.192..12.885] | 8.291 ± 2.295 [4.144..15.502] | 0.080 ± 0.041 [0.004..0.198] | 0.770 ± 0.110 [0.421..0.960] | 27.625 ± 2.453 [21.686..32.229] | 0.034 ± 0.037 [0.000..0.188] | 0.037 ± 0.036 [0.000..0.188] | 0.034 ± 0.037 [0.000..0.188] | 1066 | 1164 | 1066 |
| 7-day window (H3) | universal | 9.574 ± 1.391 [6.952..12.335] | 8.854 ± 1.971 [5.643..13.856] | 0.084 ± 0.040 [0.012..0.195] | 0.717 ± 0.068 [0.500..0.871] | 26.192 ± 2.701 [20.194..31.060] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |
| H4 Smoothed | universal | 9.403 ± 1.365 [7.109..11.993] | 8.875 ± 2.032 [5.849..14.073] | 0.076 ± 0.041 [0.001..0.193] | 0.801 ± 0.086 [0.591..0.962] | 30.408 ± 2.579 [23.618..34.604] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |
| H5 After companion (paired subset) | H5-active subset | 8.988 ± 1.592 [6.411..13.199] | 8.435 ± 2.308 [4.654..15.249] | 0.076 ± 0.042 [0.001..0.192] | 0.763 ± 0.113 [0.368..0.931] | 28.163 ± 2.481 [21.766..33.043] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |
| Equal weights | universal | 9.005 ± 1.454 [6.501..12.328] | 8.561 ± 2.341 [5.292..15.341] | 0.077 ± 0.041 [0.003..0.194] | 0.767 ± 0.095 [0.526..0.962] | 28.248 ± 2.218 [22.852..31.506] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |
| Induction (paired to H5) | H5-active subset | 8.930 ± 1.420 [6.477..11.901] | 8.165 ± 1.982 [4.654..12.059] | 0.079 ± 0.044 [0.001..0.201] | 0.783 ± 0.095 [0.500..0.962] | 28.350 ± 2.883 [22.022..33.656] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 0.033 ± 0.034 [0.000..0.156] | 1066 | 1164 | 1066 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.783 ± 0.095 [0.500..0.962] | 28.350 ± 2.883 [22.022..33.656] | 1066 |
| H1 Usual | universal | 0.801 ± 0.096 [0.526..0.967] | 28.854 ± 2.329 [22.604..32.283] | 1066 |
| H2 Day type | universal | 0.770 ± 0.110 [0.421..0.960] | 27.625 ± 2.453 [21.686..32.229] | 1066 |
| H3 Recent (7-day window) | universal | 0.717 ± 0.068 [0.500..0.871] | 26.192 ± 2.701 [20.194..31.060] | 1066 |
| H4 Smoothed | universal | 0.801 ± 0.086 [0.591..0.962] | 30.408 ± 2.579 [23.618..34.604] | 1066 |
| H5 After companion | H5-active subset | 0.763 ± 0.113 [0.368..0.931] | 28.163 ± 2.481 [21.766..33.043] | 1066 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1109; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 8.924 ± 1.411 [6.477..11.901] | 8.204 ± 1.970 [4.654..12.059] | 0.784 ± 0.095 [0.500..0.962] | 28.343 ± 2.849 [22.022..33.656] | 1071 | 1071 |
| H1 Usual | 8.786 ± 1.506 [6.020..12.470] | 8.404 ± 2.247 [4.780..14.098] | 0.802 ± 0.096 [0.526..0.967] | 28.841 ± 2.328 [22.604..32.283] | 1071 | 1071 |
| H2 Day type | 9.020 ± 1.614 [6.192..12.885] | 8.291 ± 2.295 [4.144..15.502] | 0.770 ± 0.110 [0.421..0.960] | 27.625 ± 2.453 [21.686..32.229] | 1066 | 1066 |
| 7-day window (H3) | 9.564 ± 1.382 [6.952..12.335] | 8.862 ± 1.946 [5.999..13.856] | 0.718 ± 0.068 [0.500..0.871] | 26.183 ± 2.691 [20.194..31.060] | 1071 | 1071 |
| H4 Smoothed | 9.400 ± 1.355 [7.109..11.993] | 8.891 ± 2.016 [5.849..14.073] | 0.802 ± 0.086 [0.591..0.962] | 30.397 ± 2.583 [23.618..34.604] | 1071 | 1071 |
| H5 After companion | 8.988 ± 1.586 [6.411..13.199] | 8.415 ± 2.290 [4.654..15.249] | 0.763 ± 0.113 [0.368..0.931] | 28.131 ± 2.468 [21.766..33.043] | 1071 | 1071 |
| Equal weights | 9.000 ± 1.445 [6.501..12.328] | 8.566 ± 2.324 [5.506..15.341] | 0.766 ± 0.095 [0.526..0.962] | 28.232 ± 2.212 [22.852..31.506] | 1071 | 1071 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 8.836 ± 2.863 [3.551..14.478] | 8.421 ± 3.118 [3.465..15.071] | 0.797 ± 0.235 [0.000..1.000] | 28.744 ± 4.116 [18.001..37.531] | 396 | 396 |
| H2 Day type | 10.804 ± 4.875 [3.507..22.859] | 10.423 ± 5.331 [3.507..22.859] | 0.669 ± 0.311 [0.000..1.000] | 26.423 ± 4.745 [19.815..39.588] | 121 | 121 |
| H3 Recent (7-day window) | 9.772 ± 2.943 [6.381..18.776] | 9.258 ± 3.402 [4.002..18.776] | 0.731 ± 0.177 [0.444..1.000] | 25.736 ± 5.661 [16.273..41.399] | 191 | 191 |
| H4 Smoothed | 8.560 ± 2.282 [2.128..11.639] | 7.810 ± 2.622 [2.128..11.639] | 0.822 ± 0.170 [0.500..1.000] | 31.109 ± 2.473 [27.276..37.256] | 194 | 194 |
| H5 After companion | 9.459 ± 3.341 [3.978..17.669] | 9.168 ± 3.890 [4.320..17.669] | 0.763 ± 0.289 [0.000..1.000] | 27.364 ± 2.936 [21.062..32.960] | 169 | 169 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 38 | 0 |

## companion_dependence — DayAhead
Eligible scored days (sum over 40 dev seeds): 1912; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 16.534 ± 1.630 [12.435..19.046] | 15.820 ± 2.399 [9.501..19.550] | 0.055 ± 0.028 [0.001..0.119] | 0.717 ± 0.074 [0.512..0.867] | 45.232 ± 5.098 [36.696..56.393] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1909 | 1804 |
| H1 Usual | universal | 16.143 ± 1.547 [12.310..18.735] | 15.420 ± 2.107 [10.420..19.731] | 0.053 ± 0.027 [0.001..0.113] | 0.754 ± 0.066 [0.638..0.894] | 46.126 ± 4.401 [37.338..56.508] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1909 | 1804 |
| H2 Day type | universal | 16.343 ± 1.592 [12.065..19.035] | 15.419 ± 2.189 [9.207..19.590] | 0.058 ± 0.028 [0.006..0.121] | 0.717 ± 0.067 [0.561..0.864] | 44.395 ± 4.677 [36.295..56.568] | 0.002 ± 0.006 [0.000..0.022] | 0.004 ± 0.012 [0.000..0.065] | 0.002 ± 0.006 [0.000..0.022] | 1804 | 1909 | 1804 |
| 7-day window (H3) | universal | 16.806 ± 1.689 [12.748..20.095] | 15.799 ± 2.148 [11.143..19.364] | 0.064 ± 0.028 [0.012..0.126] | 0.670 ± 0.051 [0.553..0.787] | 42.632 ± 3.609 [35.923..51.807] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1909 | 1804 |
| H4 Smoothed | universal | 16.516 ± 1.507 [12.983..19.970] | 15.437 ± 1.707 [10.628..17.721] | 0.053 ± 0.027 [0.001..0.113] | 0.750 ± 0.051 [0.659..0.872] | 48.201 ± 4.317 [38.456..57.826] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1909 | 1804 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 16.285 ± 1.523 [12.285..19.312] | 15.552 ± 1.681 [11.056..18.484] | 0.055 ± 0.027 [0.004..0.113] | 0.728 ± 0.057 [0.605..0.841] | 45.338 ± 3.858 [37.366..55.677] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1909 | 1804 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.717 ± 0.074 [0.512..0.867] | 45.232 ± 5.098 [36.696..56.393] | 1804 |
| H1 Usual | universal | 0.754 ± 0.066 [0.638..0.894] | 46.126 ± 4.401 [37.338..56.508] | 1804 |
| H2 Day type | universal | 0.717 ± 0.067 [0.561..0.864] | 44.395 ± 4.677 [36.295..56.568] | 1804 |
| H3 Recent (7-day window) | universal | 0.670 ± 0.051 [0.553..0.787] | 42.632 ± 3.609 [35.923..51.807] | 1804 |
| H4 Smoothed | universal | 0.750 ± 0.051 [0.659..0.872] | 48.201 ± 4.317 [38.456..57.826] | 1804 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1810; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 16.528 ± 1.647 [12.435..19.151] | 15.789 ± 2.408 [9.501..19.550] | 0.717 ± 0.073 [0.524..0.867] | 45.236 ± 5.086 [36.696..56.393] | 1810 | 1810 |
| H1 Usual | 16.139 ± 1.565 [12.310..18.735] | 15.402 ± 2.127 [10.420..19.731] | 0.754 ± 0.065 [0.638..0.875] | 46.123 ± 4.397 [37.338..56.508] | 1810 | 1810 |
| H2 Day type | 16.343 ± 1.592 [12.065..19.035] | 15.419 ± 2.189 [9.207..19.590] | 0.717 ± 0.067 [0.561..0.864] | 44.395 ± 4.677 [36.295..56.568] | 1804 | 1804 |
| 7-day window (H3) | 16.791 ± 1.708 [12.748..20.095] | 15.778 ± 2.190 [11.143..19.511] | 0.670 ± 0.051 [0.553..0.787] | 42.633 ± 3.595 [35.923..51.807] | 1810 | 1810 |
| H4 Smoothed | 16.508 ± 1.526 [12.983..19.970] | 15.430 ± 1.731 [10.628..17.721] | 0.751 ± 0.049 [0.667..0.872] | 48.198 ± 4.313 [38.456..57.826] | 1810 | 1810 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 16.277 ± 1.544 [12.285..19.312] | 15.534 ± 1.701 [11.056..18.484] | 0.728 ± 0.056 [0.605..0.841] | 45.339 ± 3.851 [37.366..55.677] | 1810 | 1810 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 16.100 ± 2.044 [10.659..20.804] | 15.442 ± 2.790 [9.586..20.804] | 0.770 ± 0.117 [0.500..1.000] | 46.256 ± 5.455 [36.536..56.964] | 901 | 901 |
| H2 Day type | 18.043 ± 6.781 [4.662..41.782] | 17.696 ± 7.308 [4.506..41.782] | 0.629 ± 0.262 [0.000..1.000] | 44.155 ± 7.368 [31.870..71.563] | 378 | 378 |
| H3 Recent (7-day window) | 19.505 ± 5.477 [9.900..33.649] | 19.347 ± 7.051 [6.070..37.277] | 0.503 ± 0.258 [0.000..1.000] | 38.363 ± 8.350 [24.283..57.136] | 215 | 215 |
| H4 Smoothed | 17.615 ± 7.109 [1.533..35.995] | 16.930 ± 7.849 [1.533..35.995] | 0.694 ± 0.252 [0.000..1.000] | 49.180 ± 6.648 [33.065..65.990] | 316 | 316 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 0 | 0 |

### H5 fitted slope vs generator truth — DayAhead

H5 has no timing fit in this task (H5 is conditional-only).

## companion_dependence — Conditional
Eligible scored days (sum over 40 dev seeds): 1943; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 14.479 ± 1.368 [10.971..17.189] | 13.446 ± 1.733 [8.908..16.580] | 0.056 ± 0.031 [0.001..0.124] | 0.709 ± 0.075 [0.574..0.864] | 38.892 ± 4.004 [32.581..49.771] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |
| H1 Usual | universal | 16.115 ± 1.515 [12.310..18.914] | 15.408 ± 1.998 [10.308..18.737] | 0.054 ± 0.029 [0.001..0.115] | 0.758 ± 0.068 [0.644..0.894] | 46.136 ± 4.403 [37.194..56.508] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |
| H2 Day type | universal | 16.305 ± 1.572 [12.065..19.213] | 15.411 ± 2.120 [9.207..19.496] | 0.058 ± 0.030 [0.005..0.122] | 0.721 ± 0.067 [0.561..0.851] | 44.393 ± 4.705 [36.295..56.568] | 0.031 ± 0.022 [0.000..0.080] | 0.033 ± 0.023 [0.000..0.087] | 0.031 ± 0.022 [0.000..0.080] | 1779 | 1883 | 1779 |
| 7-day window (H3) | universal | 16.770 ± 1.629 [12.748..20.281] | 15.597 ± 2.037 [10.929..19.425] | 0.064 ± 0.029 [0.012..0.129] | 0.671 ± 0.051 [0.535..0.787] | 42.611 ± 3.536 [36.834..51.807] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |
| H4 Smoothed | universal | 16.497 ± 1.457 [12.983..19.780] | 15.383 ± 1.805 [10.835..18.201] | 0.054 ± 0.029 [0.001..0.115] | 0.752 ± 0.053 [0.659..0.872] | 48.233 ± 4.334 [38.754..57.826] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |
| H5 After companion (paired subset) | H5-active subset | 14.122 ± 1.296 [10.560..16.431] | 13.297 ± 1.698 [8.443..16.342] | 0.054 ± 0.030 [0.001..0.115] | 0.721 ± 0.068 [0.587..0.848] | 38.556 ± 3.876 [32.296..49.168] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |
| Equal weights | universal | 15.800 ± 1.435 [11.879..18.838] | 14.997 ± 1.547 [11.127..18.334] | 0.055 ± 0.029 [0.003..0.116] | 0.730 ± 0.057 [0.600..0.851] | 43.986 ± 3.831 [36.791..54.375] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |
| Induction (paired to H5) | H5-active subset | 14.479 ± 1.368 [10.971..17.189] | 13.446 ± 1.733 [8.908..16.580] | 0.056 ± 0.031 [0.001..0.124] | 0.709 ± 0.075 [0.574..0.864] | 38.892 ± 4.004 [32.581..49.771] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 0.030 ± 0.021 [0.000..0.080] | 1779 | 1883 | 1779 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.709 ± 0.075 [0.574..0.864] | 38.892 ± 4.004 [32.581..49.771] | 1779 |
| H1 Usual | universal | 0.758 ± 0.068 [0.644..0.894] | 46.136 ± 4.403 [37.194..56.508] | 1779 |
| H2 Day type | universal | 0.721 ± 0.067 [0.561..0.851] | 44.393 ± 4.705 [36.295..56.568] | 1779 |
| H3 Recent (7-day window) | universal | 0.671 ± 0.051 [0.535..0.787] | 42.611 ± 3.536 [36.834..51.807] | 1779 |
| H4 Smoothed | universal | 0.752 ± 0.053 [0.659..0.872] | 48.233 ± 4.334 [38.754..57.826] | 1779 |
| H5 After companion | H5-active subset | 0.721 ± 0.068 [0.587..0.848] | 38.556 ± 3.876 [32.296..49.168] | 1779 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 1839; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 14.481 ± 1.389 [10.971..17.189] | 13.458 ± 1.744 [8.908..16.580] | 0.709 ± 0.074 [0.574..0.864] | 38.916 ± 4.001 [32.581..49.771] | 1785 | 1785 |
| H1 Usual | 16.111 ± 1.534 [12.310..18.914] | 15.384 ± 2.022 [10.308..18.737] | 0.758 ± 0.067 [0.643..0.884] | 46.132 ± 4.398 [37.194..56.508] | 1785 | 1785 |
| H2 Day type | 16.305 ± 1.572 [12.065..19.213] | 15.411 ± 2.120 [9.207..19.496] | 0.721 ± 0.067 [0.561..0.851] | 44.393 ± 4.705 [36.295..56.568] | 1779 | 1779 |
| 7-day window (H3) | 16.756 ± 1.652 [12.748..20.281] | 15.598 ± 2.076 [10.929..19.511] | 0.671 ± 0.051 [0.535..0.787] | 42.612 ± 3.522 [36.834..51.807] | 1785 | 1785 |
| H4 Smoothed | 16.488 ± 1.478 [12.983..19.780] | 15.402 ± 1.849 [10.835..18.397] | 0.753 ± 0.051 [0.667..0.872] | 48.231 ± 4.330 [38.754..57.826] | 1785 | 1785 |
| H5 After companion | 14.121 ± 1.313 [10.560..16.431] | 13.316 ± 1.707 [8.443..16.342] | 0.722 ± 0.067 [0.587..0.848] | 38.570 ± 3.881 [32.296..49.168] | 1785 | 1785 |
| Equal weights | 15.792 ± 1.456 [11.879..18.838] | 14.992 ± 1.586 [11.127..18.334] | 0.730 ± 0.056 [0.600..0.851] | 43.988 ± 3.827 [36.791..54.375] | 1785 | 1785 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 16.946 ± 8.493 [1.501..37.224] | 16.730 ± 8.568 [1.501..37.224] | 0.700 ± 0.396 [0.000..1.000] | 42.917 ± 8.264 [22.385..67.053] | 101 | 101 |
| H2 Day type | 17.133 ± 8.006 [4.190..34.130] | 16.631 ± 8.131 [4.190..34.130] | 0.514 ± 0.451 [0.000..1.000] | 39.287 ± 12.840 [8.000..61.611] | 47 | 47 |
| H3 Recent (7-day window) | 20.522 ± 7.483 [11.942..41.870] | 20.573 ± 8.720 [7.420..41.870] | 0.434 ± 0.340 [0.000..1.000] | 35.666 ± 12.033 [15.708..60.287] | 89 | 89 |
| H4 Smoothed | 16.652 ± 6.969 [6.134..35.995] | 16.191 ± 7.626 [6.914..35.995] | 0.748 ± 0.275 [0.000..1.000] | 47.879 ± 7.770 [33.941..65.990] | 87 | 87 |
| H5 After companion | 14.076 ± 1.272 [10.635..16.980] | 13.151 ± 2.055 [8.170..17.587] | 0.723 ± 0.077 [0.559..0.895] | 38.429 ± 3.751 [32.035..48.143] | 1461 | 1461 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 54 | 0 |

### H5 fitted slope vs generator truth — Conditional

Generator truth in `companion_dependence`: target_minute = 470 + 1.000×(companion_minute − 350) + jitter ±5 min, i.e. **true slope = 1.000 target min per companion min**, offset +120 min, companion center 350 min ± 30 min.
H5 diagnostic: local finite-difference slope of the ridge-fitted circular map at companion = 350 min (weekday), Δcompanion = 1 min; rebuilt from V(τ) using the same normal equations as H5, with λ = 1 and λ = 0 (unpenalized).

| Quantity | Mean ± sd [min..max] across seeds |
| --- | --- |
| Training rows (earlier days with both events) | 52.675 ± 2.464 [47.000..57.000] |
| Fitted slope, λ = 1 (default) | 0.232 ± 0.023 [0.182..0.267] |
| Fitted slope, λ = 0 (unpenalized diagnostic) | 1.007 ± 0.041 [0.929..1.112] |
| Shrinkage ratio slope(λ=1)/slope(λ=0) | 0.231 ± 0.022 [0.183..0.267] |
| Reduction from λ=1: 1 − ratio | 0.769 ± 0.022 [0.733..0.817] |
| Predicted minute at companion center, λ = 1 | 470.769 ± 2.198 [465.993..475.157] |
| Predicted minute at companion center, λ = 0 | 470.818 ± 1.134 [469.005..473.413] |


## no_pattern — DayAhead
Eligible scored days (sum over 40 dev seeds): 1901; skipped pre-τ days: 0.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 301.176 ± 138.894 [64.133..574.851] | 284.447 ± 144.141 [64.133..574.851] | 0.267 ± 0.017 [0.210..0.309] | 0.445 ± 0.343 [0.000..1.000] | 427.904 ± 88.586 [313.334..603.233] | 0.000 ± 0.000 [0.000..0.000] | 0.732 ± 0.211 [0.163..1.000] | 0.000 ± 0.000 [0.000..0.000] | 29 | 1894 | 29 |
| H1 Usual | universal | 309.695 ± 138.068 [41.721..574.851] | 290.834 ± 151.354 [41.721..574.851] | 0.257 ± 0.008 [0.230..0.274] | 0.465 ± 0.334 [0.000..1.000] | 500.956 ± 89.881 [365.702..663.558] | 0.000 ± 0.000 [0.000..0.000] | 0.925 ± 0.142 [0.510..1.000] | 0.000 ± 0.000 [0.000..0.000] | 29 | 1894 | 29 |
| H2 Day type | universal | 284.515 ± 153.624 [66.744..585.812] | 268.047 ± 157.212 [66.744..585.812] | 0.261 ± 0.011 [0.236..0.282] | 0.525 ± 0.369 [0.000..1.000] | 405.399 ± 145.770 [168.377..668.384] | 0.004 ± 0.008 [0.000..0.022] | 0.858 ± 0.170 [0.286..1.000] | 0.004 ± 0.008 [0.000..0.022] | 29 | 1894 | 29 |
| 7-day window (H3) | universal | 309.321 ± 143.729 [9.453..574.851] | 289.316 ± 152.994 [9.453..574.851] | 0.270 ± 0.015 [0.200..0.294] | 0.490 ± 0.326 [0.000..1.000] | 466.179 ± 98.457 [344.094..680.644] | 0.000 ± 0.000 [0.000..0.000] | 0.836 ± 0.155 [0.479..1.000] | 0.000 ± 0.000 [0.000..0.000] | 29 | 1894 | 29 |
| H4 Smoothed | universal | 297.814 ± 115.326 [85.021..520.231] | 273.260 ± 126.728 [85.021..520.231] | 0.257 ± 0.008 [0.230..0.274] | 0.445 ± 0.343 [0.000..1.000] | 493.120 ± 73.357 [400.342..626.276] | 0.000 ± 0.000 [0.000..0.000] | 0.871 ± 0.151 [0.396..1.000] | 0.000 ± 0.000 [0.000..0.000] | 29 | 1894 | 29 |
| H5 After companion (paired subset) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 1.000 ± 0.000 [1.000..1.000] | 0 | 0 | 0 |
| Equal weights | universal | 300.677 ± 136.259 [50.777..563.992] | 279.727 ± 145.814 [50.777..563.992] | 0.257 ± 0.008 [0.238..0.273] | 0.445 ± 0.343 [0.000..1.000] | 466.414 ± 75.804 [334.330..621.904] | 0.000 ± 0.000 [0.000..0.000] | 0.732 ± 0.211 [0.163..1.000] | 0.000 ± 0.000 [0.000..0.000] | 29 | 1894 | 29 |
| Induction (paired to H5) | H5-active subset | n/a | n/a | n/a | n/a | n/a | 0.000 ± 0.000 [0.000..0.000] | 0.732 ± 0.211 [0.163..1.000] | 0.000 ± 0.000 [0.000..0.000] | 0 | 0 | 0 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.445 ± 0.343 [0.000..1.000] | 427.904 ± 88.586 [313.334..603.233] | 29 |
| H1 Usual | universal | 0.465 ± 0.334 [0.000..1.000] | 500.956 ± 89.881 [365.702..663.558] | 29 |
| H2 Day type | universal | 0.525 ± 0.369 [0.000..1.000] | 405.399 ± 145.770 [168.377..668.384] | 29 |
| H3 Recent (7-day window) | universal | 0.490 ± 0.326 [0.000..1.000] | 466.179 ± 98.457 [344.094..680.644] | 29 |
| H4 Smoothed | universal | 0.445 ± 0.343 [0.000..1.000] | 493.120 ± 73.357 [400.342..626.276] | 29 |
| H5 After companion | H5-active subset | n/a | n/a | 0 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 944; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 417.349 ± 112.101 [246.609..656.759] | 411.071 ± 140.165 [159.990..668.203] | 0.294 ± 0.245 [0.000..0.800] | 612.435 ± 101.062 [448.089..869.664] | 253 | 253 |
| H1 Usual | 409.936 ± 132.986 [259.332..656.759] | 386.596 ± 161.604 [165.677..656.759] | 0.309 ± 0.247 [0.000..0.667] | 502.651 ± 94.991 [234.768..644.482] | 63 | 63 |
| H2 Day type | 404.234 ± 104.603 [256.609..612.518] | 408.467 ± 130.990 [159.990..697.744] | 0.310 ± 0.257 [0.000..0.800] | 551.273 ± 133.443 [270.129..855.402] | 126 | 126 |
| 7-day window (H3) | 408.697 ± 109.367 [241.206..656.759] | 415.777 ± 134.431 [165.677..656.759] | 0.247 ± 0.220 [0.000..0.667] | 559.879 ± 102.422 [406.362..827.577] | 150 | 150 |
| H4 Smoothed | 420.378 ± 116.973 [222.589..681.482] | 405.093 ± 149.907 [110.897..681.482] | 0.406 ± 0.303 [0.000..1.000] | 749.630 ± 202.901 [428.324..1128.473] | 111 | 111 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| Equal weights | 416.244 ± 111.991 [243.996..664.997] | 412.490 ± 138.498 [140.656..668.203] | 0.273 ± 0.235 [0.000..0.667] | 614.289 ± 85.398 [460.029..794.634] | 253 | 253 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 389.182 ± 172.748 [165.677..656.759] | 386.811 ± 177.184 [142.583..656.759] | 0.272 ± 0.348 [0.000..1.000] | 468.077 ± 97.457 [234.768..644.482] | 28 | 28 |
| H2 Day type | 413.814 ± 150.577 [49.586..647.156] | 416.733 ± 179.088 [49.586..697.744] | 0.281 ± 0.327 [0.000..1.000] | 564.743 ± 129.053 [270.129..855.402] | 94 | 94 |
| H3 Recent (7-day window) | 414.292 ± 137.037 [78.296..657.353] | 431.236 ± 145.713 [78.296..657.353] | 0.214 ± 0.266 [0.000..1.000] | 593.376 ± 89.199 [456.920..827.577] | 80 | 80 |
| H4 Smoothed | 416.192 ± 168.573 [139.723..646.415] | 407.701 ± 181.915 [139.723..646.415] | 0.566 ± 0.436 [0.000..1.000] | 851.931 ± 178.527 [435.477..1106.583] | 51 | 51 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 691 | 0 |

## no_pattern — Conditional
Eligible scored days (sum over 40 dev seeds): 1700; skipped pre-τ days: 244.

### Method comparison (7 methods, disclosed common day sets)

| Method | Day set | Timing err mean min | Timing err median min | Brier | Coverage | Width min | Prob abst | Time abst | Joint abst | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | universal | 350.780 ± 158.151 [134.350..637.321] | 346.329 ± 157.831 [134.350..637.321] | 0.258 ± 0.017 [0.203..0.291] | 0.383 ± 0.377 [0.000..1.000] | 444.087 ± 84.737 [302.306..544.291] | 0.031 ± 0.026 [0.000..0.093] | 0.723 ± 0.215 [0.132..1.000] | 0.031 ± 0.026 [0.000..0.093] | 18 | 1641 | 18 |
| H1 Usual | universal | 377.293 ± 150.027 [142.902..616.568] | 374.599 ± 151.216 [142.902..616.568] | 0.253 ± 0.013 [0.212..0.281] | 0.350 ± 0.390 [0.000..1.000] | 479.370 ± 81.664 [359.804..603.233] | 0.031 ± 0.026 [0.000..0.093] | 0.925 ± 0.148 [0.447..1.000] | 0.031 ± 0.026 [0.000..0.093] | 18 | 1641 | 18 |
| H2 Day type | universal | 334.860 ± 175.610 [105.808..632.915] | 328.990 ± 176.014 [105.808..632.915] | 0.257 ± 0.014 [0.218..0.284] | 0.472 ± 0.416 [0.000..1.000] | 396.193 ± 143.483 [168.377..668.384] | 0.034 ± 0.028 [0.000..0.116] | 0.861 ± 0.174 [0.237..1.000] | 0.034 ± 0.028 [0.000..0.116] | 18 | 1641 | 18 |
| 7-day window (H3) | universal | 376.271 ± 145.727 [142.902..610.571] | 373.622 ± 146.103 [142.902..610.571] | 0.268 ± 0.021 [0.192..0.297] | 0.378 ± 0.391 [0.000..1.000] | 485.396 ± 96.438 [359.804..680.644] | 0.031 ± 0.026 [0.000..0.093] | 0.839 ± 0.156 [0.455..1.000] | 0.031 ± 0.026 [0.000..0.093] | 18 | 1641 | 18 |
| H4 Smoothed | universal | 359.752 ± 152.100 [134.350..637.321] | 354.169 ± 154.870 [134.350..637.321] | 0.253 ± 0.013 [0.212..0.281] | 0.328 ± 0.392 [0.000..1.000] | 484.542 ± 81.496 [342.701..626.276] | 0.031 ± 0.026 [0.000..0.093] | 0.869 ± 0.161 [0.364..1.000] | 0.031 ± 0.026 [0.000..0.093] | 18 | 1641 | 18 |
| H5 After companion (paired subset) | H5-active subset | 369.628 ± 201.028 [113.883..687.203] | 365.182 ± 201.963 [113.883..687.203] | 0.253 ± 0.014 [0.210..0.280] | 0.272 ± 0.399 [0.000..1.000] | 434.985 ± 79.629 [332.690..601.733] | 0.031 ± 0.026 [0.000..0.093] | 0.867 ± 0.167 [0.421..1.000] | 0.031 ± 0.026 [0.000..0.093] | 16 | 1641 | 16 |
| Equal weights | universal | 360.816 ± 155.969 [132.140..624.926] | 356.571 ± 157.063 [132.140..624.926] | 0.253 ± 0.013 [0.215..0.276] | 0.328 ± 0.392 [0.000..1.000] | 458.576 ± 77.802 [348.874..617.870] | 0.031 ± 0.026 [0.000..0.093] | 0.723 ± 0.215 [0.132..1.000] | 0.031 ± 0.026 [0.000..0.093] | 18 | 1641 | 18 |
| Induction (paired to H5) | H5-active subset | 379.323 ± 181.207 [134.350..637.386] | 374.872 ± 181.628 [134.350..637.386] | 0.258 ± 0.017 [0.203..0.291] | 0.272 ± 0.399 [0.000..1.000] | 442.320 ± 94.950 [302.306..615.228] | 0.031 ± 0.026 [0.000..0.093] | 0.723 ± 0.215 [0.132..1.000] | 0.031 ± 0.026 [0.000..0.093] | 16 | 1641 | 16 |

### Interval coverage and width per candidate (disclosed common occurred-day sets)

| Candidate | Day set | Coverage (mean ± sd [min..max]) | Width min (mean ± sd [min..max]) | Days |
| --- | --- | --- | --- | --- |
| Induction (selected) | universal | 0.383 ± 0.377 [0.000..1.000] | 444.087 ± 84.737 [302.306..544.291] | 18 |
| H1 Usual | universal | 0.350 ± 0.390 [0.000..1.000] | 479.370 ± 81.664 [359.804..603.233] | 18 |
| H2 Day type | universal | 0.472 ± 0.416 [0.000..1.000] | 396.193 ± 143.483 [168.377..668.384] | 18 |
| H3 Recent (7-day window) | universal | 0.378 ± 0.391 [0.000..1.000] | 485.396 ± 96.438 [359.804..680.644] | 18 |
| H4 Smoothed | universal | 0.328 ± 0.392 [0.000..1.000] | 484.542 ± 81.496 [342.701..626.276] | 18 |
| H5 After companion | H5-active subset | 0.272 ± 0.399 [0.000..1.000] | 434.985 ± 79.629 [332.690..601.733] | 16 |

### Self-forecast timing error and coverage (each method on its own forecast occurred days)
Occurred days with known minute (sum over 40 dev seeds): 720; no cross-method timing filter. Coverage denominator = days where that method also emitted an interval.

| Method | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| Induction | 414.456 ± 131.357 [146.079..714.685] | 409.383 ± 144.381 [141.199..714.685] | 0.327 ± 0.258 [0.000..0.875] | 669.208 ± 147.002 [422.124..1056.400] | 185 | 185 |
| H1 Usual | 415.896 ± 162.828 [180.314..656.759] | 388.345 ± 187.294 [165.677..657.841] | 0.269 ± 0.277 [0.000..0.667] | 500.702 ± 103.777 [234.768..644.482] | 43 | 43 |
| H2 Day type | 383.941 ± 121.268 [49.586..612.518] | 360.789 ± 148.570 [49.586..612.518] | 0.355 ± 0.315 [0.000..1.000] | 541.084 ± 134.463 [270.129..855.402] | 84 | 84 |
| 7-day window (H3) | 405.638 ± 148.988 [55.462..683.480] | 401.517 ± 162.304 [55.462..688.768] | 0.233 ± 0.280 [0.000..1.000] | 557.054 ± 113.389 [380.066..827.577] | 105 | 105 |
| H4 Smoothed | 416.806 ± 136.393 [147.525..681.482] | 411.500 ± 161.950 [110.897..681.482] | 0.379 ± 0.346 [0.000..1.000] | 736.472 ± 212.866 [398.550..1128.473] | 80 | 80 |
| H5 After companion | 437.010 ± 172.275 [43.639..714.685] | 432.189 ± 186.836 [43.639..714.685] | 0.369 ± 0.376 [0.000..1.000] | 739.123 ± 245.436 [230.085..1172.974] | 77 | 77 |
| Equal weights | 414.081 ± 131.480 [146.079..714.685] | 414.223 ± 145.605 [141.199..714.685] | 0.304 ± 0.249 [0.000..0.750] | 672.474 ± 139.171 [424.169..1056.400] | 185 | 185 |

### Induction timing breakdown by selected candidate (`ForecastRecord.selected_timing`)
Denominators are occurred days with known minute assigned to that selected candidate; `None` row counts days with no active timing candidate (timing error and coverage are not applicable).

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 410.580 ± 195.592 [165.677..691.328] | 404.983 ± 196.897 [165.677..691.328] | 0.182 ± 0.321 [0.000..1.000] | 449.746 ± 108.666 [234.768..644.482] | 18 | 18 |
| H2 Day type | 394.663 ± 166.280 [47.812..647.156] | 384.203 ± 174.610 [47.812..647.156] | 0.321 ± 0.381 [0.000..1.000] | 574.587 ± 142.402 [270.129..855.402] | 54 | 54 |
| H3 Recent (7-day window) | 408.640 ± 153.560 [78.296..657.353] | 404.310 ± 157.730 [78.296..657.353] | 0.242 ± 0.327 [0.000..1.000] | 607.908 ± 103.548 [424.169..827.577] | 54 | 54 |
| H4 Smoothed | 435.106 ± 174.366 [2.975..646.415] | 437.606 ± 181.306 [2.975..646.415] | 0.420 ± 0.415 [0.000..1.000] | 823.325 ± 190.650 [402.933..1106.583] | 42 | 42 |
| H5 After companion | 429.024 ± 189.093 [121.896..714.685] | 426.123 ± 189.792 [121.896..714.685] | 0.538 ± 0.458 [0.000..1.000] | 952.262 ± 201.215 [355.128..1169.555] | 17 | 17 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 535 | 0 |

## Every case where Induction does worse (mean across seeds)
A case is listed if Induction's aggregated mean is worse on that metric against that comparator, for that scenario and task. For H5, the baseline is `Induction (paired to H5)` on the identical H5-active day subset; for all other comparators the baseline is universal-set Induction. Coverage: lower is worse; all other metrics: higher is worse (wider interval = less sharp).

- stable_routine / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 3.870 vs H1 Usual 3.757 (Δ +0.113, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 3.372 vs H1 Usual 3.280 (Δ +0.092, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.062 vs H1 Usual 0.059 (Δ +0.003, 40 seeds, 1893 vs 1893 days)
- stable_routine / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.760 vs H1 Usual 0.793 (Δ -0.033, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 3.870 vs H2 Day type 3.869 (Δ +0.001, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 3.372 vs H2 Day type 3.346 (Δ +0.026, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 10.092 vs 7-day window (H3) 9.651 (Δ +0.442, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.062 vs H4 Smoothed 0.059 (Δ +0.003, 40 seeds, 1893 vs 1893 days)
- stable_routine / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.760 vs H4 Smoothed 0.813 (Δ -0.053, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 3.870 vs Equal weights 3.804 (Δ +0.066, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 3.372 vs Equal weights 3.350 (Δ +0.023, 40 seeds, 1770 vs 1770 days)
- stable_routine / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.062 vs Equal weights 0.062 (Δ +0.001, 40 seeds, 1893 vs 1893 days)
- stable_routine / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 3.884 vs H1 Usual 3.762 (Δ +0.122, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 3.390 vs H1 Usual 3.299 (Δ +0.091, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.063 vs H1 Usual 0.060 (Δ +0.003, 40 seeds, 1879 vs 1879 days)
- stable_routine / Conditional | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.747 vs H1 Usual 0.789 (Δ -0.042, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 3.884 vs H2 Day type 3.877 (Δ +0.007, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 3.390 vs H2 Day type 3.338 (Δ +0.053, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.747 vs H2 Day type 0.754 (Δ -0.007, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 10.050 vs 7-day window (H3) 9.678 (Δ +0.372, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 3.390 vs H4 Smoothed 3.368 (Δ +0.023, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.063 vs H4 Smoothed 0.060 (Δ +0.003, 40 seeds, 1879 vs 1879 days)
- stable_routine / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.747 vs H4 Smoothed 0.813 (Δ -0.066, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (mean min) 3.884 vs H5 After companion 3.831 (Δ +0.052, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (median min) 3.390 vs H5 After companion 3.305 (Δ +0.086, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.063 vs H5 After companion 0.061 (Δ +0.003, 40 seeds, 1879 vs 1879 days)
- stable_routine / Conditional | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 3.884 vs Equal weights 3.801 (Δ +0.082, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 3.390 vs Equal weights 3.325 (Δ +0.065, 40 seeds, 1754 vs 1754 days)
- stable_routine / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.063 vs Equal weights 0.062 (Δ +0.001, 40 seeds, 1879 vs 1879 days)
- weekday_weekend_differences / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.061 vs H1 Usual 0.058 (Δ +0.003, 40 seeds, 1909 vs 1909 days)
- weekday_weekend_differences / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.769 vs H1 Usual 0.807 (Δ -0.038, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 6.469 vs H2 Day type 5.053 (Δ +1.417, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 4.410 vs H2 Day type 4.335 (Δ +0.075, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.769 vs H2 Day type 0.770 (Δ -0.000, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 16.857 vs H2 Day type 13.522 (Δ +3.335, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval coverage 0.769 vs 7-day window (H3) 0.801 (Δ -0.031, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.061 vs H4 Smoothed 0.058 (Δ +0.003, 40 seeds, 1909 vs 1909 days)
- weekday_weekend_differences / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.769 vs H4 Smoothed 0.802 (Δ -0.033, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.061 vs Equal weights 0.060 (Δ +0.000, 40 seeds, 1909 vs 1909 days)
- weekday_weekend_differences / DayAhead | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.769 vs Equal weights 0.828 (Δ -0.059, 40 seeds, 1789 vs 1789 days)
- weekday_weekend_differences / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.061 vs H1 Usual 0.059 (Δ +0.002, 40 seeds, 1889 vs 1889 days)
- weekday_weekend_differences / Conditional | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.775 vs H1 Usual 0.804 (Δ -0.029, 40 seeds, 1768 vs 1768 days)
- weekday_weekend_differences / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 6.561 vs H2 Day type 5.016 (Δ +1.545, 40 seeds, 1768 vs 1768 days)
- weekday_weekend_differences / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 4.535 vs H2 Day type 4.298 (Δ +0.236, 40 seeds, 1768 vs 1768 days)
- weekday_weekend_differences / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 17.490 vs H2 Day type 13.542 (Δ +3.948, 40 seeds, 1768 vs 1768 days)
- weekday_weekend_differences / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval coverage 0.775 vs 7-day window (H3) 0.799 (Δ -0.023, 40 seeds, 1768 vs 1768 days)
- weekday_weekend_differences / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.061 vs H4 Smoothed 0.059 (Δ +0.002, 40 seeds, 1889 vs 1889 days)
- weekday_weekend_differences / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.775 vs H4 Smoothed 0.800 (Δ -0.024, 40 seeds, 1768 vs 1768 days)
- weekday_weekend_differences / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.061 vs H5 After companion 0.059 (Δ +0.002, 40 seeds, 1889 vs 1889 days)
- weekday_weekend_differences / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.061 vs Equal weights 0.060 (Δ +0.001, 40 seeds, 1889 vs 1889 days)
- weekday_weekend_differences / Conditional | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.775 vs Equal weights 0.838 (Δ -0.062, 40 seeds, 1768 vs 1768 days)
- sudden_shift / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.063 vs H1 Usual 0.061 (Δ +0.002, 40 seeds, 1886 vs 1886 days)
- sudden_shift / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (mean min) 26.092 vs 7-day window (H3) 24.947 (Δ +1.145, 40 seeds, 1757 vs 1757 days)
- sudden_shift / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 50.025 vs 7-day window (H3) 39.549 (Δ +10.476, 40 seeds, 1757 vs 1757 days)
- sudden_shift / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.063 vs H4 Smoothed 0.061 (Δ +0.002, 40 seeds, 1886 vs 1886 days)
- sudden_shift / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.692 vs H4 Smoothed 0.797 (Δ -0.104, 40 seeds, 1757 vs 1757 days)
- sudden_shift / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.063 vs Equal weights 0.062 (Δ +0.001, 40 seeds, 1886 vs 1886 days)
- sudden_shift / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.065 vs H1 Usual 0.063 (Δ +0.003, 40 seeds, 1869 vs 1869 days)
- sudden_shift / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (mean min) 25.963 vs 7-day window (H3) 24.747 (Δ +1.216, 40 seeds, 1738 vs 1738 days)
- sudden_shift / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 49.530 vs 7-day window (H3) 39.698 (Δ +9.832, 40 seeds, 1738 vs 1738 days)
- sudden_shift / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.065 vs H4 Smoothed 0.063 (Δ +0.003, 40 seeds, 1869 vs 1869 days)
- sudden_shift / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.683 vs H4 Smoothed 0.798 (Δ -0.115, 40 seeds, 1738 vs 1738 days)
- sudden_shift / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.065 vs H5 After companion 0.063 (Δ +0.002, 40 seeds, 1869 vs 1869 days)
- sudden_shift / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.065 vs Equal weights 0.064 (Δ +0.001, 40 seeds, 1869 vs 1869 days)
- gradual_drift / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.064 vs H1 Usual 0.061 (Δ +0.003, 40 seeds, 1885 vs 1885 days)
- gradual_drift / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (mean min) 17.683 vs 7-day window (H3) 17.590 (Δ +0.093, 40 seeds, 1761 vs 1761 days)
- gradual_drift / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 17.119 vs 7-day window (H3) 17.064 (Δ +0.055, 40 seeds, 1761 vs 1761 days)
- gradual_drift / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval coverage 0.261 vs 7-day window (H3) 0.261 (Δ -0.000, 40 seeds, 1761 vs 1761 days)
- gradual_drift / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 26.520 vs 7-day window (H3) 26.344 (Δ +0.176, 40 seeds, 1761 vs 1761 days)
- gradual_drift / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.064 vs H4 Smoothed 0.061 (Δ +0.003, 40 seeds, 1885 vs 1885 days)
- gradual_drift / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.261 vs H4 Smoothed 0.953 (Δ -0.692, 40 seeds, 1761 vs 1761 days)
- gradual_drift / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.064 vs Equal weights 0.063 (Δ +0.001, 40 seeds, 1885 vs 1885 days)
- gradual_drift / DayAhead | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.261 vs Equal weights 0.764 (Δ -0.503, 40 seeds, 1761 vs 1761 days)
- gradual_drift / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.065 vs H1 Usual 0.062 (Δ +0.003, 40 seeds, 1883 vs 1883 days)
- gradual_drift / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (mean min) 17.646 vs 7-day window (H3) 17.520 (Δ +0.125, 40 seeds, 1755 vs 1755 days)
- gradual_drift / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 17.074 vs 7-day window (H3) 16.949 (Δ +0.125, 40 seeds, 1755 vs 1755 days)
- gradual_drift / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 26.567 vs 7-day window (H3) 26.379 (Δ +0.188, 40 seeds, 1755 vs 1755 days)
- gradual_drift / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.065 vs H4 Smoothed 0.062 (Δ +0.003, 40 seeds, 1883 vs 1883 days)
- gradual_drift / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.265 vs H4 Smoothed 0.955 (Δ -0.690, 40 seeds, 1755 vs 1755 days)
- gradual_drift / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.065 vs H5 After companion 0.062 (Δ +0.003, 40 seeds, 1883 vs 1883 days)
- gradual_drift / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.065 vs Equal weights 0.064 (Δ +0.001, 40 seeds, 1883 vs 1883 days)
- gradual_drift / Conditional | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.265 vs Equal weights 0.643 (Δ -0.377, 40 seeds, 1755 vs 1755 days)
- two_time_modes / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 517.368 vs H1 Usual 516.928 (Δ +0.440, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 510.745 vs H1 Usual 510.307 (Δ +0.438, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.143 vs H1 Usual 0.138 (Δ +0.005, 40 seeds, 1910 vs 1910 days)
- two_time_modes / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.248 vs H1 Usual 0.462 (Δ -0.214, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 517.368 vs H2 Day type 517.118 (Δ +0.250, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | Brier score 0.143 vs H2 Day type 0.142 (Δ +0.001, 40 seeds, 1910 vs 1910 days)
- two_time_modes / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (mean min) 517.368 vs 7-day window (H3) 517.340 (Δ +0.028, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 510.745 vs 7-day window (H3) 510.731 (Δ +0.014, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (mean min) 517.368 vs H4 Smoothed 516.948 (Δ +0.420, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 510.745 vs H4 Smoothed 510.090 (Δ +0.655, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.143 vs H4 Smoothed 0.138 (Δ +0.005, 40 seeds, 1910 vs 1910 days)
- two_time_modes / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.248 vs H4 Smoothed 0.510 (Δ -0.262, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 517.368 vs Equal weights 517.117 (Δ +0.251, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 510.745 vs Equal weights 510.540 (Δ +0.205, 7 seeds, 15 vs 15 days)
- two_time_modes / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.143 vs Equal weights 0.140 (Δ +0.004, 40 seeds, 1910 vs 1910 days)
- two_time_modes / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 517.356 vs H1 Usual 516.928 (Δ +0.428, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 510.733 vs H1 Usual 510.307 (Δ +0.425, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.142 vs H1 Usual 0.136 (Δ +0.006, 40 seeds, 1898 vs 1898 days)
- two_time_modes / Conditional | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.248 vs H1 Usual 0.462 (Δ -0.214, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 517.356 vs H2 Day type 517.118 (Δ +0.237, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H2 Day type | INDUCTION WORSE | Brier score 0.142 vs H2 Day type 0.141 (Δ +0.001, 40 seeds, 1898 vs 1898 days)
- two_time_modes / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 118.287 vs H2 Day type 78.397 (Δ +39.890, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (mean min) 517.356 vs 7-day window (H3) 517.340 (Δ +0.016, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 510.733 vs 7-day window (H3) 510.731 (Δ +0.002, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 118.287 vs 7-day window (H3) 17.328 (Δ +100.959, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (mean min) 517.356 vs H4 Smoothed 516.948 (Δ +0.408, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 510.733 vs H4 Smoothed 510.090 (Δ +0.642, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.142 vs H4 Smoothed 0.136 (Δ +0.006, 40 seeds, 1898 vs 1898 days)
- two_time_modes / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.248 vs H4 Smoothed 0.510 (Δ -0.262, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (mean min) 517.356 vs H5 After companion 517.084 (Δ +0.272, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.142 vs H5 After companion 0.136 (Δ +0.006, 40 seeds, 1898 vs 1898 days)
- two_time_modes / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | interval coverage 0.248 vs H5 After companion 0.390 (Δ -0.143, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 517.356 vs Equal weights 517.111 (Δ +0.245, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 510.733 vs Equal weights 510.579 (Δ +0.153, 7 seeds, 15 vs 15 days)
- two_time_modes / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.142 vs Equal weights 0.137 (Δ +0.004, 40 seeds, 1898 vs 1898 days)
- missing_logs / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 5.030 vs H1 Usual 4.863 (Δ +0.167, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 4.298 vs H1 Usual 4.282 (Δ +0.016, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.088 vs H1 Usual 0.085 (Δ +0.003, 40 seeds, 1320 vs 1320 days)
- missing_logs / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.743 vs H1 Usual 0.782 (Δ -0.038, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 5.030 vs H2 Day type 4.974 (Δ +0.056, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 4.298 vs H2 Day type 4.235 (Δ +0.063, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.743 vs H2 Day type 0.744 (Δ -0.000, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 13.241 vs H2 Day type 12.924 (Δ +0.317, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 13.241 vs 7-day window (H3) 12.937 (Δ +0.304, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (mean min) 5.030 vs H4 Smoothed 5.016 (Δ +0.014, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 4.298 vs H4 Smoothed 4.264 (Δ +0.035, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.088 vs H4 Smoothed 0.085 (Δ +0.003, 40 seeds, 1320 vs 1320 days)
- missing_logs / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.743 vs H4 Smoothed 0.778 (Δ -0.034, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 5.030 vs Equal weights 4.922 (Δ +0.108, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 4.298 vs Equal weights 4.196 (Δ +0.102, 40 seeds, 1197 vs 1197 days)
- missing_logs / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.088 vs Equal weights 0.088 (Δ +0.000, 40 seeds, 1320 vs 1320 days)
- missing_logs / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 5.042 vs H1 Usual 4.886 (Δ +0.157, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 4.426 vs H1 Usual 4.307 (Δ +0.119, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.090 vs H1 Usual 0.087 (Δ +0.003, 40 seeds, 1223 vs 1223 days)
- missing_logs / Conditional | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.735 vs H1 Usual 0.782 (Δ -0.047, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 5.042 vs H2 Day type 4.996 (Δ +0.047, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 4.426 vs H2 Day type 4.259 (Δ +0.167, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.735 vs H2 Day type 0.748 (Δ -0.013, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 13.156 vs H2 Day type 12.936 (Δ +0.220, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 4.426 vs 7-day window (H3) 4.398 (Δ +0.028, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 13.156 vs 7-day window (H3) 12.954 (Δ +0.202, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (mean min) 5.042 vs H4 Smoothed 5.036 (Δ +0.007, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 4.426 vs H4 Smoothed 4.318 (Δ +0.108, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.090 vs H4 Smoothed 0.087 (Δ +0.003, 40 seeds, 1223 vs 1223 days)
- missing_logs / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.735 vs H4 Smoothed 0.780 (Δ -0.045, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (mean min) 5.042 vs H5 After companion 4.956 (Δ +0.086, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (median min) 4.426 vs H5 After companion 4.287 (Δ +0.138, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.090 vs H5 After companion 0.088 (Δ +0.003, 40 seeds, 1223 vs 1223 days)
- missing_logs / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | interval width (min) 13.156 vs H5 After companion 12.948 (Δ +0.208, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 5.042 vs Equal weights 4.934 (Δ +0.108, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 4.426 vs Equal weights 4.241 (Δ +0.184, 40 seeds, 1106 vs 1106 days)
- missing_logs / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.090 vs Equal weights 0.089 (Δ +0.001, 40 seeds, 1223 vs 1223 days)
- missing_logs / Conditional | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.735 vs Equal weights 0.736 (Δ -0.001, 40 seeds, 1106 vs 1106 days)
- midnight_crossing / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 10.344 vs H1 Usual 10.129 (Δ +0.214, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.050 vs H1 Usual 0.049 (Δ +0.001, 40 seeds, 1892 vs 1892 days)
- midnight_crossing / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.734 vs H1 Usual 0.775 (Δ -0.041, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 10.344 vs H2 Day type 10.269 (Δ +0.075, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 28.123 vs H2 Day type 27.672 (Δ +0.451, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 9.718 vs 7-day window (H3) 9.699 (Δ +0.019, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 28.123 vs 7-day window (H3) 26.280 (Δ +1.843, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.050 vs H4 Smoothed 0.049 (Δ +0.001, 40 seeds, 1892 vs 1892 days)
- midnight_crossing / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.734 vs H4 Smoothed 0.774 (Δ -0.040, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 10.344 vs Equal weights 10.208 (Δ +0.136, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / DayAhead | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.734 vs Equal weights 0.740 (Δ -0.006, 40 seeds, 1792 vs 1792 days)
- midnight_crossing / Conditional | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 8.930 vs H1 Usual 8.792 (Δ +0.138, 40 seeds, 1066 vs 1066 days)
- midnight_crossing / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.079 vs H1 Usual 0.076 (Δ +0.004, 40 seeds, 1164 vs 1164 days)
- midnight_crossing / Conditional | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.783 vs H1 Usual 0.801 (Δ -0.018, 40 seeds, 1066 vs 1066 days)
- midnight_crossing / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 28.350 vs H2 Day type 27.625 (Δ +0.725, 40 seeds, 1066 vs 1066 days)
- midnight_crossing / Conditional | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 28.350 vs 7-day window (H3) 26.192 (Δ +2.158, 40 seeds, 1066 vs 1066 days)
- midnight_crossing / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.079 vs H4 Smoothed 0.076 (Δ +0.004, 40 seeds, 1164 vs 1164 days)
- midnight_crossing / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.783 vs H4 Smoothed 0.801 (Δ -0.018, 40 seeds, 1066 vs 1066 days)
- midnight_crossing / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.079 vs H5 After companion 0.076 (Δ +0.004, 40 seeds, 1164 vs 1164 days)
- midnight_crossing / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | interval width (min) 28.350 vs H5 After companion 28.163 (Δ +0.186, 40 seeds, 1066 vs 1066 days)
- midnight_crossing / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.079 vs Equal weights 0.077 (Δ +0.003, 40 seeds, 1164 vs 1164 days)
- midnight_crossing / Conditional | Induction vs Equal weights | INDUCTION WORSE | interval width (min) 28.350 vs Equal weights 28.248 (Δ +0.101, 40 seeds, 1066 vs 1066 days)
- companion_dependence / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (mean min) 16.534 vs H1 Usual 16.143 (Δ +0.391, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | timing error (median min) 15.820 vs H1 Usual 15.420 (Δ +0.400, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.055 vs H1 Usual 0.053 (Δ +0.001, 40 seeds, 1909 vs 1909 days)
- companion_dependence / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.717 vs H1 Usual 0.754 (Δ -0.037, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 16.534 vs H2 Day type 16.343 (Δ +0.191, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 15.820 vs H2 Day type 15.419 (Δ +0.401, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 45.232 vs H2 Day type 44.395 (Δ +0.837, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | timing error (median min) 15.820 vs 7-day window (H3) 15.799 (Δ +0.021, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval width (min) 45.232 vs 7-day window (H3) 42.632 (Δ +2.600, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (mean min) 16.534 vs H4 Smoothed 16.516 (Δ +0.018, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 15.820 vs H4 Smoothed 15.437 (Δ +0.383, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.055 vs H4 Smoothed 0.053 (Δ +0.001, 40 seeds, 1909 vs 1909 days)
- companion_dependence / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.717 vs H4 Smoothed 0.750 (Δ -0.033, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 16.534 vs Equal weights 16.285 (Δ +0.249, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 15.820 vs Equal weights 15.552 (Δ +0.268, 40 seeds, 1804 vs 1804 days)
- companion_dependence / DayAhead | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.717 vs Equal weights 0.728 (Δ -0.010, 40 seeds, 1804 vs 1804 days)
- companion_dependence / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.056 vs H1 Usual 0.054 (Δ +0.002, 40 seeds, 1883 vs 1883 days)
- companion_dependence / Conditional | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.709 vs H1 Usual 0.758 (Δ -0.049, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.709 vs H2 Day type 0.721 (Δ -0.012, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.056 vs H4 Smoothed 0.054 (Δ +0.002, 40 seeds, 1883 vs 1883 days)
- companion_dependence / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | interval coverage 0.709 vs H4 Smoothed 0.752 (Δ -0.043, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (mean min) 14.479 vs H5 After companion 14.122 (Δ +0.357, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (median min) 13.446 vs H5 After companion 13.297 (Δ +0.150, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.056 vs H5 After companion 0.054 (Δ +0.002, 40 seeds, 1883 vs 1883 days)
- companion_dependence / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | interval coverage 0.709 vs H5 After companion 0.721 (Δ -0.012, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | interval width (min) 38.892 vs H5 After companion 38.556 (Δ +0.337, 40 seeds, 1779 vs 1779 days)
- companion_dependence / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.056 vs Equal weights 0.055 (Δ +0.001, 40 seeds, 1883 vs 1883 days)
- companion_dependence / Conditional | Induction vs Equal weights | INDUCTION WORSE | interval coverage 0.709 vs Equal weights 0.730 (Δ -0.021, 40 seeds, 1779 vs 1779 days)
- no_pattern / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.267 vs H1 Usual 0.257 (Δ +0.010, 40 seeds, 1894 vs 1894 days)
- no_pattern / DayAhead | Induction vs H1 Usual | INDUCTION WORSE | interval coverage 0.445 vs H1 Usual 0.465 (Δ -0.020, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 301.176 vs H2 Day type 284.515 (Δ +16.661, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 284.447 vs H2 Day type 268.047 (Δ +16.399, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | Brier score 0.267 vs H2 Day type 0.261 (Δ +0.006, 40 seeds, 1894 vs 1894 days)
- no_pattern / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.445 vs H2 Day type 0.525 (Δ -0.080, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 427.904 vs H2 Day type 405.399 (Δ +22.504, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs 7-day window (H3) | INDUCTION WORSE | interval coverage 0.445 vs 7-day window (H3) 0.490 (Δ -0.045, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (mean min) 301.176 vs H4 Smoothed 297.814 (Δ +3.362, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | timing error (median min) 284.447 vs H4 Smoothed 273.260 (Δ +11.187, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.267 vs H4 Smoothed 0.257 (Δ +0.010, 40 seeds, 1894 vs 1894 days)
- no_pattern / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (mean min) 301.176 vs Equal weights 300.677 (Δ +0.499, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs Equal weights | INDUCTION WORSE | timing error (median min) 284.447 vs Equal weights 279.727 (Δ +4.720, 10 seeds, 29 vs 29 days)
- no_pattern / DayAhead | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.267 vs Equal weights 0.257 (Δ +0.010, 40 seeds, 1894 vs 1894 days)
- no_pattern / Conditional | Induction vs H1 Usual | INDUCTION WORSE | Brier score 0.258 vs H1 Usual 0.253 (Δ +0.005, 40 seeds, 1641 vs 1641 days)
- no_pattern / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (mean min) 350.780 vs H2 Day type 334.860 (Δ +15.920, 9 seeds, 18 vs 18 days)
- no_pattern / Conditional | Induction vs H2 Day type | INDUCTION WORSE | timing error (median min) 346.329 vs H2 Day type 328.990 (Δ +17.339, 9 seeds, 18 vs 18 days)
- no_pattern / Conditional | Induction vs H2 Day type | INDUCTION WORSE | Brier score 0.258 vs H2 Day type 0.257 (Δ +0.001, 40 seeds, 1641 vs 1641 days)
- no_pattern / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval coverage 0.383 vs H2 Day type 0.472 (Δ -0.089, 9 seeds, 18 vs 18 days)
- no_pattern / Conditional | Induction vs H2 Day type | INDUCTION WORSE | interval width (min) 444.087 vs H2 Day type 396.193 (Δ +47.894, 9 seeds, 18 vs 18 days)
- no_pattern / Conditional | Induction vs H4 Smoothed | INDUCTION WORSE | Brier score 0.258 vs H4 Smoothed 0.253 (Δ +0.005, 40 seeds, 1641 vs 1641 days)
- no_pattern / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (mean min) 379.323 vs H5 After companion 369.628 (Δ +9.696, 9 seeds, 16 vs 16 days)
- no_pattern / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | timing error (median min) 374.872 vs H5 After companion 365.182 (Δ +9.691, 9 seeds, 16 vs 16 days)
- no_pattern / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | Brier score 0.258 vs H5 After companion 0.253 (Δ +0.005, 40 seeds, 1641 vs 1641 days)
- no_pattern / Conditional | Induction (paired to H5) vs H5 After companion | INDUCTION WORSE | interval width (min) 442.320 vs H5 After companion 434.985 (Δ +7.334, 9 seeds, 16 vs 16 days)
- no_pattern / Conditional | Induction vs Equal weights | INDUCTION WORSE | Brier score 0.258 vs Equal weights 0.253 (Δ +0.005, 40 seeds, 1641 vs 1641 days)

### Primary comparison vs H1 — paired seed counts (worse/total)

| Scenario / Task | Timing mean | Timing median | Brier | Coverage | Width | Prob abst | Time abst | Joint abst |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| stable_routine / DayAhead | 34/40 | 26/40 | 30/40 | 23/40 | 13/40 | 0/40 | 0/40 | 0/40 |
| stable_routine / Conditional | 34/40 | 26/40 | 31/40 | 27/40 | 12/40 | 0/40 | 0/40 | 0/40 |
| weekday_weekend_differences / DayAhead | 0/40 | 0/40 | 28/40 | 24/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| weekday_weekend_differences / Conditional | 0/40 | 0/40 | 29/40 | 20/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| sudden_shift / DayAhead | 0/40 | 0/40 | 25/40 | 0/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| sudden_shift / Conditional | 0/40 | 0/40 | 28/40 | 0/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| gradual_drift / DayAhead | 0/40 | 0/40 | 33/40 | 0/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| gradual_drift / Conditional | 0/40 | 0/40 | 31/40 | 0/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| two_time_modes / DayAhead | 3/7 | 3/7 | 37/40 | 2/7 | 1/7 | 0/40 | 0/40 | 0/40 |
| two_time_modes / Conditional | 3/7 | 3/7 | 38/40 | 2/7 | 1/7 | 0/40 | 0/40 | 0/40 |
| missing_logs / DayAhead | 35/40 | 18/40 | 31/40 | 22/40 | 17/40 | 0/40 | 0/40 | 0/40 |
| missing_logs / Conditional | 30/40 | 25/40 | 31/40 | 26/40 | 15/40 | 0/40 | 0/40 | 0/40 |
| midnight_crossing / DayAhead | 35/40 | 19/40 | 23/40 | 31/40 | 10/40 | 0/40 | 0/40 | 0/40 |
| midnight_crossing / Conditional | 25/40 | 14/40 | 32/40 | 21/40 | 17/40 | 0/40 | 0/40 | 0/40 |
| companion_dependence / DayAhead | 35/40 | 24/40 | 22/40 | 27/40 | 15/40 | 0/40 | 0/40 | 0/40 |
| companion_dependence / Conditional | 0/40 | 3/40 | 30/40 | 32/40 | 0/40 | 0/40 | 0/40 | 0/40 |
| no_pattern / DayAhead | 3/10 | 2/10 | 35/40 | 1/10 | 1/10 | 0/40 | 0/40 | 0/40 |
| no_pattern / Conditional | 2/9 | 1/9 | 32/40 | 1/9 | 3/9 | 0/40 | 0/40 | 0/40 |

## Focus: `two_time_modes` and `no_pattern` — Induction by selected candidate
Detailed breakdown of Induction's own timing forecasts (`ForecastRecord.selected_timing`) on occurred days with a known minute, repeated from the per-block sections for these two scenarios. Small `Timing days` counts are descriptive only.

### two_time_modes — DayAhead (1616 eligible occurred days across 40 dev seeds)

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 382.542 ± 293.735 [6.589..720.000] | 421.777 ± 318.659 [6.589..720.000] | 0.472 ± 0.413 [0.000..1.000] | 803.146 ± 637.647 [10.000..1435.620] | 9 | 9 |
| H2 Day type | 536.104 ± 201.591 [163.050..718.500] | 521.739 ± 269.162 [5.667..718.500] | 0.366 ± 0.347 [0.000..1.000] | 801.100 ± 552.893 [4.667..1429.000] | 64 | 64 |
| H3 Recent (7-day window) | 426.644 ± 202.331 [3.800..719.200] | 391.336 ± 331.928 [3.000..719.200] | 0.349 ± 0.253 [0.000..0.750] | 16.695 ± 12.473 [5.000..64.792] | 136 | 136 |
| H4 Smoothed | 391.081 ± 194.839 [1.957..718.215] | 379.881 ± 300.932 [1.671..718.215] | 0.697 ± 0.289 [0.000..1.000] | 1402.871 ± 155.556 [486.357..1436.702] | 146 | 146 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 1261 | 0 |

### two_time_modes — Conditional (1649 eligible occurred days across 40 dev seeds)

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 402.751 ± 295.745 [6.589..720.000] | 481.250 ± 334.721 [6.589..720.000] | 0.444 ± 0.416 [0.000..1.000] | 725.505 ± 584.261 [10.000..1435.620] | 10 | 10 |
| H2 Day type | 488.998 ± 264.694 [0.333..718.500] | 448.798 ± 330.920 [0.333..718.500] | 0.492 ± 0.406 [0.000..1.000] | 935.267 ± 553.025 [10.667..1429.000] | 43 | 43 |
| H3 Recent (7-day window) | 392.535 ± 220.406 [0.400..719.800] | 361.219 ± 328.675 [0.400..719.800] | 0.390 ± 0.278 [0.000..1.000] | 15.304 ± 10.360 [5.000..54.156] | 130 | 130 |
| H4 Smoothed | 399.482 ± 181.108 [144.229..718.215] | 360.376 ± 301.498 [1.671..718.215] | 0.678 ± 0.276 [0.000..1.000] | 1394.443 ± 160.662 [486.357..1436.377] | 149 | 149 |
| H5 After companion | 524.798 ± 211.047 [123.315..719.000] | 501.830 ± 252.013 [5.030..719.000] | 0.422 ± 0.389 [0.000..1.000] | 1373.874 ± 175.208 [721.044..1433.632] | 30 | 30 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 1287 | 0 |

### no_pattern — DayAhead (944 eligible occurred days across 40 dev seeds)

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 389.182 ± 172.748 [165.677..656.759] | 386.811 ± 177.184 [142.583..656.759] | 0.272 ± 0.348 [0.000..1.000] | 468.077 ± 97.457 [234.768..644.482] | 28 | 28 |
| H2 Day type | 413.814 ± 150.577 [49.586..647.156] | 416.733 ± 179.088 [49.586..697.744] | 0.281 ± 0.327 [0.000..1.000] | 564.743 ± 129.053 [270.129..855.402] | 94 | 94 |
| H3 Recent (7-day window) | 414.292 ± 137.037 [78.296..657.353] | 431.236 ± 145.713 [78.296..657.353] | 0.214 ± 0.266 [0.000..1.000] | 593.376 ± 89.199 [456.920..827.577] | 80 | 80 |
| H4 Smoothed | 416.192 ± 168.573 [139.723..646.415] | 407.701 ± 181.915 [139.723..646.415] | 0.566 ± 0.436 [0.000..1.000] | 851.931 ± 178.527 [435.477..1106.583] | 51 | 51 |
| H5 After companion | n/a | n/a | n/a | n/a | 0 | 0 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 691 | 0 |

### no_pattern — Conditional (720 eligible occurred days across 40 dev seeds)

| Selected timing candidate | Timing err mean min | Timing err median min | Coverage | Width min | Timing days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- |
| H1 Usual | 410.580 ± 195.592 [165.677..691.328] | 404.983 ± 196.897 [165.677..691.328] | 0.182 ± 0.321 [0.000..1.000] | 449.746 ± 108.666 [234.768..644.482] | 18 | 18 |
| H2 Day type | 394.663 ± 166.280 [47.812..647.156] | 384.203 ± 174.610 [47.812..647.156] | 0.321 ± 0.381 [0.000..1.000] | 574.587 ± 142.402 [270.129..855.402] | 54 | 54 |
| H3 Recent (7-day window) | 408.640 ± 153.560 [78.296..657.353] | 404.310 ± 157.730 [78.296..657.353] | 0.242 ± 0.327 [0.000..1.000] | 607.908 ± 103.548 [424.169..827.577] | 54 | 54 |
| H4 Smoothed | 435.106 ± 174.366 [2.975..646.415] | 437.606 ± 181.306 [2.975..646.415] | 0.420 ± 0.415 [0.000..1.000] | 823.325 ± 190.650 [402.933..1106.583] | 42 | 42 |
| H5 After companion | 429.024 ± 189.093 [121.896..714.685] | 426.123 ± 189.792 [121.896..714.685] | 0.538 ± 0.458 [0.000..1.000] | 952.262 ± 201.215 [355.128..1169.555] | 17 | 17 |
| None (no active timing candidate) | n/a | n/a | n/a | n/a | 535 | 0 |

Per-seed data: `per_seed.csv` (method metrics), `candidate_intervals_per_seed.csv` (per-candidate intervals), `self_forecast_per_seed.csv` (each method on its own forecast days), `induction_selected_timing_per_seed.csv` (Induction by selected candidate), `h5_slope_per_seed.csv` (H5 slope diagnostic).
