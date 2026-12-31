# P-RAR v0.1 Phase 3 — Synthetic Benchmark Report

- Specification: `prar-v0.1-draft-rev2` (draft, not frozen, not validated).
- Settings: `PrarConfig::default()` only (η=2, λ=1, α=0.2, a=b=1/1); no tuning.
- Data: synthetic only, fixed UTC+1 offset (Africa/Lagos), no timezone dependency.
- Seeds: 40 fixed seeds (1..=40) per scenario and task; 50 evaluation days per seed (days 10..59 of 75).
- Tasks run separately, walk-forward: candidates for day d use only V(τ_d); scoring uses outcomes visible at τ_(d+1).
- Skip rule: a day whose target occurred before τ_d is excluded from scoring and loss updates, even if logged later.
- Baselines on identical day sets: H1 Usual, 7-day window (engine H3: last 7 known days / 7 occurrence times, not 7 calendar days), H4 alone, and equal-weight average (benchmark-side: mean of active occurrence probabilities, circular mean of active timing candidates, mean candidate interval half-width; Induction itself does not average times).
- Metrics: timing error = mean/median circular distance in minutes when occurred; Brier = mean (q-o)^2; interval coverage = share of actual times within the method's circular interval; abstention = share of eligible scored days with neither probability nor time.
- Spread format: mean ± population sd [min..max] across seeds. Days column = summed comparable days across seeds.

## stable_routine — DayAhead
Eligible scored days (sum over seeds): 1897; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 3.897 ± 0.624 [3.006..5.461] | 3.376 ± 0.514 [2.198..4.857] | 0.062 ± 0.035 [0.001..0.136] | 0.758 ± 0.058 [0.644..0.896] | 0.000 ± 0.000 [0.000..0.000] | 1784 | 1897 | 1784 |
| H1 Usual | 3.785 ± 0.589 [3.033..5.413] | 3.292 ± 0.467 [1.879..4.280] | 0.060 ± 0.033 [0.001..0.128] | 0.790 ± 0.060 [0.651..0.911] | 0.000 ± 0.000 [0.000..0.000] | 1784 | 1897 | 1784 |
| 7-day window (H3) | 3.991 ± 0.660 [3.154..5.642] | 3.446 ± 0.389 [2.286..4.571] | 0.071 ± 0.034 [0.012..0.136] | 0.706 ± 0.049 [0.615..0.796] | 0.000 ± 0.000 [0.000..0.000] | 1784 | 1897 | 1784 |
| H4 Smoothed | 3.942 ± 0.647 [3.153..5.630] | 3.367 ± 0.407 [2.136..4.527] | 0.060 ± 0.033 [0.001..0.128] | 0.811 ± 0.055 [0.690..0.915] | 0.000 ± 0.000 [0.000..0.000] | 1784 | 1897 | 1784 |
| Equal weights | 3.833 ± 0.602 [3.001..5.537] | 3.351 ± 0.427 [2.149..4.540] | 0.062 ± 0.032 [0.004..0.128] | 0.745 ± 0.054 [0.628..0.872] | 0.000 ± 0.000 [0.000..0.000] | 1784 | 1897 | 1784 |

## stable_routine — Conditional
Eligible scored days (sum over seeds): 1939; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 3.912 ± 0.634 [2.970..5.602] | 3.389 ± 0.497 [2.362..4.760] | 0.063 ± 0.035 [0.001..0.126] | 0.745 ± 0.058 [0.638..0.896] | 0.029 ± 0.029 [0.000..0.106] | 1767 | 1882 | 1767 |
| H1 Usual | 3.789 ± 0.597 [3.022..5.503] | 3.304 ± 0.432 [2.198..4.111] | 0.061 ± 0.033 [0.001..0.118] | 0.787 ± 0.060 [0.659..0.909] | 0.029 ± 0.029 [0.000..0.106] | 1767 | 1882 | 1767 |
| 7-day window (H3) | 4.003 ± 0.675 [3.123..5.761] | 3.448 ± 0.421 [2.000..4.500] | 0.072 ± 0.034 [0.012..0.132] | 0.705 ± 0.049 [0.590..0.792] | 0.029 ± 0.029 [0.000..0.106] | 1767 | 1882 | 1767 |
| H4 Smoothed | 3.941 ± 0.651 [3.119..5.724] | 3.368 ± 0.397 [2.008..4.503] | 0.061 ± 0.033 [0.001..0.118] | 0.811 ± 0.051 [0.696..0.915] | 0.029 ± 0.029 [0.000..0.106] | 1767 | 1882 | 1767 |
| Equal weights | 3.830 ± 0.610 [2.991..5.686] | 3.324 ± 0.419 [2.096..4.456] | 0.062 ± 0.033 [0.003..0.119] | 0.743 ± 0.057 [0.605..0.875] | 0.029 ± 0.029 [0.000..0.106] | 1767 | 1882 | 1767 |

## weekday_weekend_differences — DayAhead
Eligible scored days (sum over seeds): 1914; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 7.059 ± 1.237 [4.907..11.965] | 4.446 ± 0.668 [3.212..6.202] | 0.061 ± 0.029 [0.002..0.122] | 0.766 ± 0.062 [0.609..0.889] | 0.000 ± 0.000 [0.000..0.000] | 1801 | 1914 | 1801 |
| H1 Usual | 50.237 ± 2.213 [45.957..55.387] | 38.682 ± 3.441 [31.295..47.754] | 0.058 ± 0.027 [0.002..0.113] | 0.804 ± 0.042 [0.698..0.884] | 0.000 ± 0.000 [0.000..0.000] | 1801 | 1914 | 1801 |
| 7-day window (H3) | 48.770 ± 1.983 [44.812..52.776] | 38.335 ± 2.083 [34.795..44.185] | 0.070 ± 0.028 [0.012..0.125] | 0.797 ± 0.038 [0.733..0.878] | 0.000 ± 0.000 [0.000..0.000] | 1801 | 1914 | 1801 |
| H4 Smoothed | 52.390 ± 2.425 [47.881..57.808] | 43.367 ± 4.614 [33.208..51.791] | 0.058 ± 0.027 [0.002..0.113] | 0.798 ± 0.043 [0.674..0.875] | 0.000 ± 0.000 [0.000..0.000] | 1801 | 1914 | 1801 |
| Equal weights | 38.168 ± 1.680 [34.869..42.096] | 30.442 ± 2.708 [26.100..35.314] | 0.060 ± 0.027 [0.004..0.112] | 0.824 ± 0.037 [0.745..0.896] | 0.000 ± 0.000 [0.000..0.000] | 1801 | 1914 | 1801 |

## weekday_weekend_differences — Conditional
Eligible scored days (sum over seeds): 1952; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 7.077 ± 1.295 [4.926..12.058] | 4.567 ± 0.750 [3.233..7.154] | 0.062 ± 0.028 [0.001..0.117] | 0.772 ± 0.066 [0.614..0.891] | 0.030 ± 0.024 [0.000..0.082] | 1780 | 1894 | 1780 |
| H1 Usual | 50.251 ± 2.215 [46.351..55.115] | 38.676 ± 3.398 [31.295..47.754] | 0.059 ± 0.026 [0.001..0.113] | 0.801 ± 0.040 [0.705..0.875] | 0.030 ± 0.024 [0.000..0.082] | 1780 | 1894 | 1780 |
| 7-day window (H3) | 48.751 ± 2.084 [44.296..52.862] | 38.199 ± 1.953 [34.795..44.214] | 0.071 ± 0.027 [0.012..0.129] | 0.795 ± 0.037 [0.727..0.864] | 0.030 ± 0.024 [0.000..0.082] | 1780 | 1894 | 1780 |
| H4 Smoothed | 52.322 ± 2.417 [47.501..57.086] | 43.431 ± 4.671 [34.401..52.003] | 0.059 ± 0.026 [0.001..0.113] | 0.796 ± 0.041 [0.682..0.875] | 0.030 ± 0.024 [0.000..0.082] | 1780 | 1894 | 1780 |
| Equal weights | 32.200 ± 1.419 [29.338..36.015] | 26.082 ± 2.393 [22.140..30.912] | 0.061 ± 0.026 [0.003..0.113] | 0.834 ± 0.035 [0.756..0.938] | 0.030 ± 0.024 [0.000..0.082] | 1780 | 1894 | 1780 |

## sudden_shift — DayAhead
Eligible scored days (sum over seeds): 1890; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 25.903 ± 1.604 [21.183..28.706] | 4.109 ± 0.530 [3.188..5.161] | 0.063 ± 0.032 [0.002..0.133] | 0.692 ± 0.053 [0.587..0.791] | 0.000 ± 0.000 [0.000..0.000] | 1773 | 1890 | 1773 |
| H1 Usual | 94.802 ± 3.917 [85.889..105.283] | 75.114 ± 61.279 [4.385..151.465] | 0.061 ± 0.030 [0.002..0.133] | 0.503 ± 0.056 [0.356..0.581] | 0.000 ± 0.000 [0.000..0.000] | 1773 | 1890 | 1773 |
| 7-day window (H3) | 24.769 ± 1.508 [20.680..27.582] | 4.125 ± 0.534 [3.000..5.286] | 0.072 ± 0.030 [0.012..0.149] | 0.678 ± 0.043 [0.609..0.783] | 0.000 ± 0.000 [0.000..0.000] | 1773 | 1890 | 1773 |
| H4 Smoothed | 27.895 ± 1.608 [23.181..30.774] | 5.296 ± 0.738 [3.995..7.199] | 0.061 ± 0.030 [0.002..0.133] | 0.796 ± 0.039 [0.723..0.867] | 0.000 ± 0.000 [0.000..0.000] | 1773 | 1890 | 1773 |
| Equal weights | 60.367 ± 2.415 [54.916..66.761] | 38.957 ± 27.816 [4.587..74.067] | 0.062 ± 0.029 [0.005..0.133] | 0.658 ± 0.045 [0.556..0.733] | 0.000 ± 0.000 [0.000..0.000] | 1773 | 1890 | 1773 |

## sudden_shift — Conditional
Eligible scored days (sum over seeds): 1926; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 25.786 ± 1.874 [20.936..29.351] | 4.117 ± 0.473 [3.008..5.120] | 0.065 ± 0.030 [0.006..0.132] | 0.683 ± 0.055 [0.543..0.829] | 0.028 ± 0.021 [0.000..0.085] | 1753 | 1873 | 1753 |
| H1 Usual | 95.452 ± 3.768 [88.305..102.916] | 76.148 ± 63.048 [5.670..155.731] | 0.063 ± 0.027 [0.006..0.117] | 0.501 ± 0.057 [0.364..0.585] | 0.028 ± 0.021 [0.000..0.085] | 1753 | 1873 | 1753 |
| 7-day window (H3) | 24.581 ± 1.882 [19.854..28.199] | 4.134 ± 0.532 [3.000..5.571] | 0.074 ± 0.028 [0.012..0.127] | 0.675 ± 0.046 [0.587..0.783] | 0.028 ± 0.021 [0.000..0.085] | 1753 | 1873 | 1753 |
| H4 Smoothed | 27.726 ± 1.797 [23.570..31.414] | 5.370 ± 0.719 [4.312..7.332] | 0.063 ± 0.027 [0.006..0.117] | 0.797 ± 0.041 [0.733..0.875] | 0.028 ± 0.021 [0.000..0.085] | 1753 | 1873 | 1753 |
| Equal weights | 68.022 ± 2.381 [63.924..73.130] | 47.205 ± 35.488 [5.868..93.077] | 0.064 ± 0.027 [0.008..0.117] | 0.652 ± 0.041 [0.565..0.732] | 0.028 ± 0.021 [0.000..0.085] | 1753 | 1873 | 1753 |

## gradual_drift — DayAhead
Eligible scored days (sum over seeds): 1893; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 17.713 ± 0.760 [16.166..19.443] | 17.170 ± 1.135 [14.714..19.139] | 0.065 ± 0.030 [0.001..0.131] | 0.259 ± 0.075 [0.095..0.447] | 0.000 ± 0.000 [0.000..0.000] | 1774 | 1893 | 1774 |
| H1 Usual | 70.526 ± 2.312 [66.107..77.208] | 70.422 ± 3.950 [63.446..82.838] | 0.062 ± 0.029 [0.001..0.129] | 0.028 ± 0.036 [0.000..0.163] | 0.000 ± 0.000 [0.000..0.000] | 1774 | 1893 | 1774 |
| 7-day window (H3) | 17.602 ± 0.760 [16.028..19.376] | 17.064 ± 1.090 [14.571..19.139] | 0.073 ± 0.029 [0.012..0.139] | 0.260 ± 0.076 [0.095..0.447] | 0.000 ± 0.000 [0.000..0.000] | 1774 | 1893 | 1774 |
| H4 Smoothed | 21.622 ± 0.850 [19.603..23.370] | 21.030 ± 1.242 [18.621..23.121] | 0.062 ± 0.029 [0.001..0.129] | 0.950 ± 0.031 [0.891..1.000] | 0.000 ± 0.000 [0.000..0.000] | 1774 | 1893 | 1774 |
| Equal weights | 45.308 ± 1.321 [42.331..49.313] | 45.602 ± 2.560 [41.099..54.841] | 0.064 ± 0.028 [0.004..0.129] | 0.760 ± 0.072 [0.571..0.907] | 0.000 ± 0.000 [0.000..0.000] | 1774 | 1893 | 1774 |

## gradual_drift — Conditional
Eligible scored days (sum over seeds): 1943; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 17.677 ± 0.747 [16.269..19.199] | 17.125 ± 1.115 [14.714..19.141] | 0.065 ± 0.031 [0.002..0.131] | 0.264 ± 0.076 [0.071..0.455] | 0.028 ± 0.024 [0.000..0.062] | 1768 | 1889 | 1768 |
| H1 Usual | 70.683 ± 2.171 [65.176..75.930] | 70.590 ± 3.715 [63.293..82.799] | 0.063 ± 0.030 [0.002..0.129] | 0.029 ± 0.035 [0.000..0.167] | 0.028 ± 0.024 [0.000..0.062] | 1768 | 1889 | 1768 |
| 7-day window (H3) | 17.535 ± 0.741 [16.122..19.134] | 16.964 ± 1.093 [14.357..19.139] | 0.073 ± 0.030 [0.012..0.139] | 0.264 ± 0.078 [0.071..0.455] | 0.028 ± 0.024 [0.000..0.062] | 1768 | 1889 | 1768 |
| H4 Smoothed | 21.559 ± 0.835 [19.702..23.307] | 21.003 ± 1.303 [18.585..23.220] | 0.063 ± 0.030 [0.002..0.129] | 0.951 ± 0.028 [0.894..1.000] | 0.028 ± 0.024 [0.000..0.062] | 1768 | 1889 | 1768 |
| Equal weights | 50.582 ± 1.440 [46.300..54.232] | 50.881 ± 2.779 [46.441..60.717] | 0.064 ± 0.029 [0.003..0.128] | 0.640 ± 0.091 [0.463..0.886] | 0.028 ± 0.024 [0.000..0.062] | 1768 | 1889 | 1768 |

## two_time_modes — DayAhead
Eligible scored days (sum over seeds): 1916; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 518.185 ± 195.162 [287.434..720.000] | 447.640 ± 292.547 [4.200..720.000] | 0.143 ± 0.029 [0.089..0.207] | 0.250 ± 0.255 [0.000..0.600] | 0.000 ± 0.000 [0.000..0.000] | 21 | 1916 | 21 |
| H1 Usual | 517.724 ± 195.011 [287.883..720.000] | 446.946 ± 292.514 [3.714..720.000] | 0.138 ± 0.030 [0.080..0.204] | 0.406 ± 0.356 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 21 | 1916 | 21 |
| 7-day window (H3) | 517.951 ± 195.254 [287.434..720.000] | 447.242 ± 292.499 [4.200..720.000] | 0.152 ± 0.033 [0.086..0.230] | 0.250 ± 0.255 [0.000..0.600] | 0.000 ± 0.000 [0.000..0.000] | 21 | 1916 | 21 |
| H4 Smoothed | 517.734 ± 195.018 [287.365..719.220] | 447.090 ± 292.524 [3.941..719.220] | 0.138 ± 0.030 [0.080..0.204] | 0.431 ± 0.375 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 21 | 1916 | 21 |
| Equal weights | 517.823 ± 195.028 [287.675..719.406] | 447.219 ± 292.335 [3.952..719.406] | 0.140 ± 0.030 [0.080..0.206] | 0.250 ± 0.255 [0.000..0.600] | 0.000 ± 0.000 [0.000..0.000] | 21 | 1916 | 21 |

## two_time_modes — Conditional
Eligible scored days (sum over seeds): 1955; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 518.247 ± 195.255 [287.434..720.000] | 447.694 ± 292.627 [4.200..720.000] | 0.142 ± 0.030 [0.087..0.207] | 0.250 ± 0.255 [0.000..0.600] | 0.026 ± 0.026 [0.000..0.128] | 21 | 1904 | 21 |
| H1 Usual | 517.724 ± 195.011 [287.883..720.000] | 446.946 ± 292.514 [3.714..720.000] | 0.136 ± 0.029 [0.079..0.204] | 0.406 ± 0.356 [0.000..1.000] | 0.026 ± 0.026 [0.000..0.128] | 21 | 1904 | 21 |
| 7-day window (H3) | 517.951 ± 195.254 [287.434..720.000] | 447.242 ± 292.499 [4.200..720.000] | 0.150 ± 0.032 [0.085..0.230] | 0.250 ± 0.255 [0.000..0.600] | 0.026 ± 0.026 [0.000..0.128] | 21 | 1904 | 21 |
| H4 Smoothed | 517.734 ± 195.018 [287.365..719.220] | 447.090 ± 292.524 [3.941..719.220] | 0.136 ± 0.029 [0.079..0.204] | 0.431 ± 0.375 [0.000..1.000] | 0.026 ± 0.026 [0.000..0.128] | 21 | 1904 | 21 |
| Equal weights | 517.808 ± 195.015 [287.747..719.431] | 447.223 ± 292.284 [3.952..719.431] | 0.137 ± 0.029 [0.079..0.206] | 0.250 ± 0.255 [0.000..0.600] | 0.026 ± 0.026 [0.000..0.128] | 21 | 1904 | 21 |

## missing_logs — DayAhead
Eligible scored days (sum over seeds): 1371; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 5.072 ± 0.833 [3.594..7.237] | 4.329 ± 0.660 [2.901..5.609] | 0.088 ± 0.040 [0.003..0.176] | 0.736 ± 0.079 [0.556..0.885] | 0.014 ± 0.024 [0.000..0.088] | 1232 | 1352 | 1232 |
| H1 Usual | 4.904 ± 0.803 [3.544..6.997] | 4.313 ± 0.752 [2.995..6.535] | 0.086 ± 0.039 [0.003..0.175] | 0.775 ± 0.078 [0.581..0.967] | 0.014 ± 0.024 [0.000..0.088] | 1232 | 1352 | 1232 |
| 7-day window (H3) | 5.180 ± 0.903 [3.827..7.390] | 4.406 ± 0.717 [3.000..6.429] | 0.097 ± 0.040 [0.012..0.175] | 0.706 ± 0.053 [0.588..0.800] | 0.014 ± 0.024 [0.000..0.088] | 1232 | 1352 | 1232 |
| H4 Smoothed | 5.060 ± 0.868 [3.783..7.075] | 4.288 ± 0.723 [2.901..6.320] | 0.086 ± 0.039 [0.003..0.175] | 0.770 ± 0.083 [0.581..0.967] | 0.014 ± 0.024 [0.000..0.088] | 1232 | 1352 | 1232 |
| Equal weights | 4.965 ± 0.829 [3.641..6.859] | 4.234 ± 0.758 [2.434..6.084] | 0.088 ± 0.039 [0.006..0.172] | 0.733 ± 0.083 [0.548..0.900] | 0.014 ± 0.024 [0.000..0.088] | 1232 | 1352 | 1232 |

## missing_logs — Conditional
Eligible scored days (sum over seeds): 1399; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 5.096 ± 0.971 [3.523..8.181] | 4.439 ± 0.781 [2.859..6.687] | 0.090 ± 0.036 [0.003..0.185] | 0.728 ± 0.108 [0.480..0.920] | 0.105 ± 0.058 [0.026..0.306] | 1140 | 1253 | 1140 |
| H1 Usual | 4.934 ± 0.874 [3.485..7.280] | 4.333 ± 0.750 [3.037..6.571] | 0.087 ± 0.035 [0.003..0.185] | 0.774 ± 0.087 [0.586..1.000] | 0.105 ± 0.058 [0.026..0.306] | 1140 | 1253 | 1140 |
| 7-day window (H3) | 5.236 ± 0.998 [3.786..7.929] | 4.459 ± 0.809 [2.786..6.714] | 0.098 ± 0.037 [0.012..0.180] | 0.703 ± 0.058 [0.560..0.812] | 0.105 ± 0.058 [0.026..0.306] | 1140 | 1253 | 1140 |
| H4 Smoothed | 5.088 ± 0.941 [3.727..7.440] | 4.347 ± 0.815 [2.791..6.917] | 0.087 ± 0.035 [0.003..0.185] | 0.771 ± 0.087 [0.586..1.000] | 0.105 ± 0.058 [0.026..0.306] | 1140 | 1253 | 1140 |
| Equal weights | 4.982 ± 0.911 [3.511..7.301] | 4.285 ± 0.724 [2.843..5.992] | 0.088 ± 0.035 [0.005..0.181] | 0.729 ± 0.090 [0.517..0.920] | 0.105 ± 0.058 [0.026..0.306] | 1140 | 1253 | 1140 |

## midnight_crossing — DayAhead
Eligible scored days (sum over seeds): 1896; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 10.344 ± 0.978 [8.352..11.970] | 9.724 ± 1.451 [7.213..12.629] | 0.050 ± 0.029 [0.001..0.119] | 0.734 ± 0.063 [0.605..0.848] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1896 | 1804 |
| H1 Usual | 10.132 ± 1.016 [8.192..12.316] | 9.827 ± 1.346 [7.156..12.270] | 0.049 ± 0.028 [0.001..0.116] | 0.775 ± 0.054 [0.659..0.913] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1896 | 1804 |
| 7-day window (H3) | 10.505 ± 1.126 [8.164..12.978] | 9.693 ± 1.266 [7.071..12.071] | 0.061 ± 0.028 [0.012..0.127] | 0.678 ± 0.044 [0.565..0.778] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1896 | 1804 |
| H4 Smoothed | 10.401 ± 1.069 [8.318..12.683] | 9.793 ± 1.355 [7.358..12.942] | 0.049 ± 0.028 [0.001..0.116] | 0.774 ± 0.063 [0.628..0.913] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1896 | 1804 |
| Equal weights | 10.211 ± 1.044 [8.071..12.295] | 9.938 ± 1.236 [7.437..12.388] | 0.051 ± 0.028 [0.004..0.119] | 0.739 ± 0.054 [0.605..0.826] | 0.000 ± 0.000 [0.000..0.000] | 1804 | 1896 | 1804 |

## midnight_crossing — Conditional
Eligible scored days (sum over seeds): 1205; skipped pre-τ days: 739.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 8.924 ± 1.411 [6.477..11.901] | 8.204 ± 1.970 [4.654..12.059] | 0.079 ± 0.044 [0.001..0.201] | 0.784 ± 0.095 [0.500..0.962] | 0.033 ± 0.034 [0.000..0.156] | 1071 | 1165 | 1071 |
| H1 Usual | 8.786 ± 1.506 [6.020..12.470] | 8.404 ± 2.247 [4.780..14.098] | 0.076 ± 0.041 [0.001..0.193] | 0.802 ± 0.096 [0.526..0.967] | 0.033 ± 0.034 [0.000..0.156] | 1071 | 1165 | 1071 |
| 7-day window (H3) | 9.564 ± 1.382 [6.952..12.335] | 8.862 ± 1.946 [5.999..13.856] | 0.084 ± 0.040 [0.012..0.195] | 0.718 ± 0.068 [0.500..0.871] | 0.033 ± 0.034 [0.000..0.156] | 1071 | 1165 | 1071 |
| H4 Smoothed | 9.400 ± 1.355 [7.109..11.993] | 8.891 ± 2.016 [5.849..14.073] | 0.076 ± 0.041 [0.001..0.193] | 0.802 ± 0.086 [0.591..0.962] | 0.033 ± 0.034 [0.000..0.156] | 1071 | 1165 | 1071 |
| Equal weights | 9.000 ± 1.445 [6.501..12.328] | 8.566 ± 2.324 [5.506..15.341] | 0.077 ± 0.041 [0.003..0.194] | 0.766 ± 0.095 [0.526..0.962] | 0.033 ± 0.034 [0.000..0.156] | 1071 | 1165 | 1071 |

## companion_dependence — DayAhead
Eligible scored days (sum over seeds): 1912; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 16.528 ± 1.647 [12.435..19.151] | 15.789 ± 2.408 [9.501..19.550] | 0.055 ± 0.028 [0.001..0.119] | 0.717 ± 0.073 [0.524..0.867] | 0.000 ± 0.000 [0.000..0.000] | 1810 | 1912 | 1810 |
| H1 Usual | 16.139 ± 1.565 [12.310..18.735] | 15.402 ± 2.127 [10.420..19.731] | 0.054 ± 0.027 [0.001..0.113] | 0.754 ± 0.065 [0.638..0.875] | 0.000 ± 0.000 [0.000..0.000] | 1810 | 1912 | 1810 |
| 7-day window (H3) | 16.791 ± 1.708 [12.748..20.095] | 15.778 ± 2.190 [11.143..19.511] | 0.064 ± 0.028 [0.012..0.126] | 0.670 ± 0.051 [0.553..0.787] | 0.000 ± 0.000 [0.000..0.000] | 1810 | 1912 | 1810 |
| H4 Smoothed | 16.508 ± 1.526 [12.983..19.970] | 15.430 ± 1.731 [10.628..17.721] | 0.054 ± 0.027 [0.001..0.113] | 0.751 ± 0.049 [0.667..0.872] | 0.000 ± 0.000 [0.000..0.000] | 1810 | 1912 | 1810 |
| Equal weights | 16.277 ± 1.544 [12.285..19.312] | 15.534 ± 1.701 [11.056..18.484] | 0.055 ± 0.027 [0.004..0.113] | 0.728 ± 0.056 [0.605..0.841] | 0.000 ± 0.000 [0.000..0.000] | 1810 | 1912 | 1810 |

## companion_dependence — Conditional
Eligible scored days (sum over seeds): 1943; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 14.481 ± 1.389 [10.971..17.189] | 13.458 ± 1.744 [8.908..16.580] | 0.056 ± 0.031 [0.001..0.124] | 0.709 ± 0.074 [0.574..0.864] | 0.030 ± 0.021 [0.000..0.080] | 1785 | 1885 | 1785 |
| H1 Usual | 16.111 ± 1.534 [12.310..18.914] | 15.384 ± 2.022 [10.308..18.737] | 0.054 ± 0.029 [0.001..0.115] | 0.758 ± 0.067 [0.643..0.884] | 0.030 ± 0.021 [0.000..0.080] | 1785 | 1885 | 1785 |
| 7-day window (H3) | 16.756 ± 1.652 [12.748..20.281] | 15.598 ± 2.076 [10.929..19.511] | 0.064 ± 0.029 [0.012..0.129] | 0.671 ± 0.051 [0.535..0.787] | 0.030 ± 0.021 [0.000..0.080] | 1785 | 1885 | 1785 |
| H4 Smoothed | 16.488 ± 1.478 [12.983..19.780] | 15.402 ± 1.849 [10.835..18.397] | 0.054 ± 0.029 [0.001..0.115] | 0.753 ± 0.051 [0.667..0.872] | 0.030 ± 0.021 [0.000..0.080] | 1785 | 1885 | 1785 |
| Equal weights | 15.792 ± 1.456 [11.879..18.838] | 14.992 ± 1.586 [11.127..18.334] | 0.055 ± 0.029 [0.003..0.116] | 0.730 ± 0.056 [0.600..0.851] | 0.030 ± 0.021 [0.000..0.080] | 1785 | 1885 | 1785 |

## no_pattern — DayAhead
Eligible scored days (sum over seeds): 1901; skipped pre-τ days: 0.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 402.849 ± 151.496 [160.242..656.759] | 376.326 ± 178.120 [116.070..656.759] | 0.267 ± 0.016 [0.210..0.309] | 0.282 ± 0.305 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 46 | 1901 | 46 |
| H1 Usual | 405.781 ± 146.011 [215.640..656.759] | 377.713 ± 174.620 [128.422..656.759] | 0.257 ± 0.008 [0.230..0.273] | 0.296 ± 0.306 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 46 | 1901 | 46 |
| 7-day window (H3) | 404.584 ± 145.504 [215.949..656.759] | 376.008 ± 173.735 [128.422..656.759] | 0.269 ± 0.015 [0.200..0.294] | 0.314 ± 0.310 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 46 | 1901 | 46 |
| H4 Smoothed | 391.506 ± 134.782 [222.589..681.482] | 358.533 ± 170.076 [110.897..681.482] | 0.257 ± 0.008 [0.230..0.273] | 0.282 ± 0.305 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 46 | 1901 | 46 |
| Equal weights | 398.700 ± 143.099 [202.629..664.997] | 367.553 ± 173.940 [119.839..664.997] | 0.257 ± 0.007 [0.238..0.272] | 0.282 ± 0.305 [0.000..1.000] | 0.000 ± 0.000 [0.000..0.000] | 46 | 1901 | 46 |

## no_pattern — Conditional
Eligible scored days (sum over seeds): 1700; skipped pre-τ days: 244.

| Method | Timing err mean min | Timing err median min | Brier | Coverage | Abstention | Timing days | Brier days | Coverage days |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Induction | 412.760 ± 177.510 [149.546..665.312] | 409.226 ± 195.753 [156.659..665.312] | 0.258 ± 0.017 [0.203..0.291] | 0.246 ± 0.314 [0.000..1.000] | 0.031 ± 0.026 [0.000..0.093] | 30 | 1647 | 30 |
| H1 Usual | 419.888 ± 173.553 [158.433..674.584] | 404.333 ± 187.445 [165.677..674.584] | 0.253 ± 0.013 [0.212..0.281] | 0.235 ± 0.323 [0.000..1.000] | 0.031 ± 0.026 [0.000..0.093] | 30 | 1647 | 30 |
| 7-day window (H3) | 418.505 ± 176.234 [148.272..688.768] | 404.653 ± 188.304 [165.677..688.768] | 0.268 ± 0.021 [0.192..0.297] | 0.256 ± 0.332 [0.000..1.000] | 0.031 ± 0.026 [0.000..0.093] | 30 | 1647 | 30 |
| H4 Smoothed | 411.293 ± 170.071 [147.525..681.482] | 388.879 ± 189.072 [110.897..681.482] | 0.253 ± 0.013 [0.212..0.281] | 0.218 ± 0.320 [0.000..1.000] | 0.031 ± 0.026 [0.000..0.093] | 30 | 1647 | 30 |
| Equal weights | 414.263 ± 180.769 [144.227..685.164] | 399.889 ± 196.673 [140.656..685.164] | 0.253 ± 0.013 [0.215..0.276] | 0.218 ± 0.320 [0.000..1.000] | 0.031 ± 0.026 [0.000..0.093] | 30 | 1647 | 30 |

## Every case where Induction does worse (mean across seeds)
A case is listed if Induction's aggregated mean is worse on that metric against that comparator, for that scenario and task.

- stable_routine / DayAhead | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 3.897 vs 3.785 (Δ +0.111, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 3.376 vs 3.292 (Δ +0.084, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.062 vs 0.060 (Δ +0.003, 40 seeds, 1897 vs 1897 days)
- stable_routine / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.758 vs 0.790 (Δ -0.032, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 3.376 vs 3.367 (Δ +0.009, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.062 vs 0.060 (Δ +0.003, 40 seeds, 1897 vs 1897 days)
- stable_routine / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.758 vs 0.811 (Δ -0.053, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 3.897 vs 3.833 (Δ +0.064, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 3.376 vs 3.351 (Δ +0.024, 40 seeds, 1784 vs 1784 days)
- stable_routine / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.062 vs 0.062 (Δ +0.001, 40 seeds, 1897 vs 1897 days)
- stable_routine / Conditional | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 3.912 vs 3.789 (Δ +0.123, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 3.389 vs 3.304 (Δ +0.085, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.063 vs 0.061 (Δ +0.003, 40 seeds, 1882 vs 1882 days)
- stable_routine / Conditional | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.745 vs 0.787 (Δ -0.042, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 3.389 vs 3.368 (Δ +0.021, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.063 vs 0.061 (Δ +0.003, 40 seeds, 1882 vs 1882 days)
- stable_routine / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.745 vs 0.811 (Δ -0.066, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 3.912 vs 3.830 (Δ +0.083, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 3.389 vs 3.324 (Δ +0.065, 40 seeds, 1767 vs 1767 days)
- stable_routine / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.063 vs 0.062 (Δ +0.001, 40 seeds, 1882 vs 1882 days)
- weekday_weekend_differences / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.061 vs 0.058 (Δ +0.003, 40 seeds, 1914 vs 1914 days)
- weekday_weekend_differences / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.766 vs 0.804 (Δ -0.038, 40 seeds, 1801 vs 1801 days)
- weekday_weekend_differences / DayAhead | 7-day window (H3) vs interval coverage | INDUCTION WORSE | Induction 0.766 vs 0.797 (Δ -0.031, 40 seeds, 1801 vs 1801 days)
- weekday_weekend_differences / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.061 vs 0.058 (Δ +0.003, 40 seeds, 1914 vs 1914 days)
- weekday_weekend_differences / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.766 vs 0.798 (Δ -0.033, 40 seeds, 1801 vs 1801 days)
- weekday_weekend_differences / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.061 vs 0.060 (Δ +0.000, 40 seeds, 1914 vs 1914 days)
- weekday_weekend_differences / DayAhead | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.766 vs 0.824 (Δ -0.059, 40 seeds, 1801 vs 1801 days)
- weekday_weekend_differences / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.062 vs 0.059 (Δ +0.002, 40 seeds, 1894 vs 1894 days)
- weekday_weekend_differences / Conditional | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.772 vs 0.801 (Δ -0.029, 40 seeds, 1780 vs 1780 days)
- weekday_weekend_differences / Conditional | 7-day window (H3) vs interval coverage | INDUCTION WORSE | Induction 0.772 vs 0.795 (Δ -0.023, 40 seeds, 1780 vs 1780 days)
- weekday_weekend_differences / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.062 vs 0.059 (Δ +0.002, 40 seeds, 1894 vs 1894 days)
- weekday_weekend_differences / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.772 vs 0.796 (Δ -0.024, 40 seeds, 1780 vs 1780 days)
- weekday_weekend_differences / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.062 vs 0.061 (Δ +0.001, 40 seeds, 1894 vs 1894 days)
- weekday_weekend_differences / Conditional | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.772 vs 0.834 (Δ -0.062, 40 seeds, 1780 vs 1780 days)
- sudden_shift / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.063 vs 0.061 (Δ +0.002, 40 seeds, 1890 vs 1890 days)
- sudden_shift / DayAhead | 7-day window (H3) vs timing error (mean min) | INDUCTION WORSE | Induction 25.903 vs 24.769 (Δ +1.134, 40 seeds, 1773 vs 1773 days)
- sudden_shift / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.063 vs 0.061 (Δ +0.002, 40 seeds, 1890 vs 1890 days)
- sudden_shift / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.692 vs 0.796 (Δ -0.104, 40 seeds, 1773 vs 1773 days)
- sudden_shift / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.063 vs 0.062 (Δ +0.001, 40 seeds, 1890 vs 1890 days)
- sudden_shift / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.063 (Δ +0.003, 40 seeds, 1873 vs 1873 days)
- sudden_shift / Conditional | 7-day window (H3) vs timing error (mean min) | INDUCTION WORSE | Induction 25.786 vs 24.581 (Δ +1.205, 40 seeds, 1753 vs 1753 days)
- sudden_shift / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.063 (Δ +0.003, 40 seeds, 1873 vs 1873 days)
- sudden_shift / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.683 vs 0.797 (Δ -0.114, 40 seeds, 1753 vs 1753 days)
- sudden_shift / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.064 (Δ +0.001, 40 seeds, 1873 vs 1873 days)
- gradual_drift / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.062 (Δ +0.003, 40 seeds, 1893 vs 1893 days)
- gradual_drift / DayAhead | 7-day window (H3) vs timing error (mean min) | INDUCTION WORSE | Induction 17.713 vs 17.602 (Δ +0.110, 40 seeds, 1774 vs 1774 days)
- gradual_drift / DayAhead | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 17.170 vs 17.064 (Δ +0.105, 40 seeds, 1774 vs 1774 days)
- gradual_drift / DayAhead | 7-day window (H3) vs interval coverage | INDUCTION WORSE | Induction 0.259 vs 0.260 (Δ -0.001, 40 seeds, 1774 vs 1774 days)
- gradual_drift / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.062 (Δ +0.003, 40 seeds, 1893 vs 1893 days)
- gradual_drift / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.259 vs 0.950 (Δ -0.690, 40 seeds, 1774 vs 1774 days)
- gradual_drift / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.064 (Δ +0.001, 40 seeds, 1893 vs 1893 days)
- gradual_drift / DayAhead | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.259 vs 0.760 (Δ -0.501, 40 seeds, 1774 vs 1774 days)
- gradual_drift / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.063 (Δ +0.003, 40 seeds, 1889 vs 1889 days)
- gradual_drift / Conditional | 7-day window (H3) vs timing error (mean min) | INDUCTION WORSE | Induction 17.677 vs 17.535 (Δ +0.142, 40 seeds, 1768 vs 1768 days)
- gradual_drift / Conditional | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 17.125 vs 16.964 (Δ +0.162, 40 seeds, 1768 vs 1768 days)
- gradual_drift / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.063 (Δ +0.003, 40 seeds, 1889 vs 1889 days)
- gradual_drift / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.264 vs 0.951 (Δ -0.687, 40 seeds, 1768 vs 1768 days)
- gradual_drift / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.065 vs 0.064 (Δ +0.001, 40 seeds, 1889 vs 1889 days)
- gradual_drift / Conditional | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.264 vs 0.640 (Δ -0.376, 40 seeds, 1768 vs 1768 days)
- two_time_modes / DayAhead | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 518.185 vs 517.724 (Δ +0.462, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 447.640 vs 446.946 (Δ +0.693, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.143 vs 0.138 (Δ +0.005, 40 seeds, 1916 vs 1916 days)
- two_time_modes / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.250 vs 0.406 (Δ -0.156, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | 7-day window (H3) vs timing error (mean min) | INDUCTION WORSE | Induction 518.185 vs 517.951 (Δ +0.235, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 447.640 vs 447.242 (Δ +0.397, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 518.185 vs 517.734 (Δ +0.451, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 447.640 vs 447.090 (Δ +0.550, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.143 vs 0.138 (Δ +0.005, 40 seeds, 1916 vs 1916 days)
- two_time_modes / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.250 vs 0.431 (Δ -0.181, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 518.185 vs 517.823 (Δ +0.362, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 447.640 vs 447.219 (Δ +0.420, 8 seeds, 21 vs 21 days)
- two_time_modes / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.143 vs 0.140 (Δ +0.004, 40 seeds, 1916 vs 1916 days)
- two_time_modes / Conditional | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 518.247 vs 517.724 (Δ +0.524, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 447.694 vs 446.946 (Δ +0.748, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.142 vs 0.136 (Δ +0.006, 40 seeds, 1904 vs 1904 days)
- two_time_modes / Conditional | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.250 vs 0.406 (Δ -0.156, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | 7-day window (H3) vs timing error (mean min) | INDUCTION WORSE | Induction 518.247 vs 517.951 (Δ +0.297, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 447.694 vs 447.242 (Δ +0.452, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 518.247 vs 517.734 (Δ +0.513, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 447.694 vs 447.090 (Δ +0.605, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.142 vs 0.136 (Δ +0.006, 40 seeds, 1904 vs 1904 days)
- two_time_modes / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.250 vs 0.431 (Δ -0.181, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 518.247 vs 517.808 (Δ +0.439, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 447.694 vs 447.223 (Δ +0.472, 8 seeds, 21 vs 21 days)
- two_time_modes / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.142 vs 0.137 (Δ +0.004, 40 seeds, 1904 vs 1904 days)
- missing_logs / DayAhead | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 5.072 vs 4.904 (Δ +0.167, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 4.329 vs 4.313 (Δ +0.016, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.088 vs 0.086 (Δ +0.003, 40 seeds, 1352 vs 1352 days)
- missing_logs / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.736 vs 0.775 (Δ -0.038, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 5.072 vs 5.060 (Δ +0.012, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 4.329 vs 4.288 (Δ +0.041, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.088 vs 0.086 (Δ +0.003, 40 seeds, 1352 vs 1352 days)
- missing_logs / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.736 vs 0.770 (Δ -0.034, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 5.072 vs 4.965 (Δ +0.106, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 4.329 vs 4.234 (Δ +0.095, 40 seeds, 1232 vs 1232 days)
- missing_logs / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.088 vs 0.088 (Δ +0.000, 40 seeds, 1352 vs 1352 days)
- missing_logs / Conditional | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 5.096 vs 4.934 (Δ +0.162, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 4.439 vs 4.333 (Δ +0.106, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.090 vs 0.087 (Δ +0.003, 40 seeds, 1253 vs 1253 days)
- missing_logs / Conditional | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.728 vs 0.774 (Δ -0.046, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 5.096 vs 5.088 (Δ +0.008, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 4.439 vs 4.347 (Δ +0.092, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.090 vs 0.087 (Δ +0.003, 40 seeds, 1253 vs 1253 days)
- missing_logs / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.728 vs 0.771 (Δ -0.043, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 5.096 vs 4.982 (Δ +0.114, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 4.439 vs 4.285 (Δ +0.154, 40 seeds, 1140 vs 1140 days)
- missing_logs / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.090 vs 0.088 (Δ +0.001, 40 seeds, 1253 vs 1253 days)
- missing_logs / Conditional | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.728 vs 0.729 (Δ -0.001, 40 seeds, 1140 vs 1140 days)
- midnight_crossing / DayAhead | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 10.344 vs 10.132 (Δ +0.212, 40 seeds, 1804 vs 1804 days)
- midnight_crossing / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.050 vs 0.049 (Δ +0.001, 40 seeds, 1896 vs 1896 days)
- midnight_crossing / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.734 vs 0.775 (Δ -0.041, 40 seeds, 1804 vs 1804 days)
- midnight_crossing / DayAhead | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 9.724 vs 9.693 (Δ +0.030, 40 seeds, 1804 vs 1804 days)
- midnight_crossing / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.050 vs 0.049 (Δ +0.001, 40 seeds, 1896 vs 1896 days)
- midnight_crossing / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.734 vs 0.774 (Δ -0.040, 40 seeds, 1804 vs 1804 days)
- midnight_crossing / DayAhead | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 10.344 vs 10.211 (Δ +0.133, 40 seeds, 1804 vs 1804 days)
- midnight_crossing / DayAhead | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.734 vs 0.739 (Δ -0.005, 40 seeds, 1804 vs 1804 days)
- midnight_crossing / Conditional | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 8.924 vs 8.786 (Δ +0.138, 40 seeds, 1071 vs 1071 days)
- midnight_crossing / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.079 vs 0.076 (Δ +0.004, 40 seeds, 1165 vs 1165 days)
- midnight_crossing / Conditional | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.784 vs 0.802 (Δ -0.018, 40 seeds, 1071 vs 1071 days)
- midnight_crossing / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.079 vs 0.076 (Δ +0.004, 40 seeds, 1165 vs 1165 days)
- midnight_crossing / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.784 vs 0.802 (Δ -0.017, 40 seeds, 1071 vs 1071 days)
- midnight_crossing / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.079 vs 0.077 (Δ +0.003, 40 seeds, 1165 vs 1165 days)
- companion_dependence / DayAhead | H1 Usual vs timing error (mean min) | INDUCTION WORSE | Induction 16.528 vs 16.139 (Δ +0.389, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 15.789 vs 15.402 (Δ +0.387, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.055 vs 0.054 (Δ +0.001, 40 seeds, 1912 vs 1912 days)
- companion_dependence / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.717 vs 0.754 (Δ -0.037, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 15.789 vs 15.778 (Δ +0.011, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 16.528 vs 16.508 (Δ +0.020, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 15.789 vs 15.430 (Δ +0.359, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.055 vs 0.054 (Δ +0.001, 40 seeds, 1912 vs 1912 days)
- companion_dependence / DayAhead | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.717 vs 0.751 (Δ -0.033, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 16.528 vs 16.277 (Δ +0.251, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 15.789 vs 15.534 (Δ +0.254, 40 seeds, 1810 vs 1810 days)
- companion_dependence / DayAhead | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.717 vs 0.728 (Δ -0.010, 40 seeds, 1810 vs 1810 days)
- companion_dependence / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.056 vs 0.054 (Δ +0.002, 40 seeds, 1885 vs 1885 days)
- companion_dependence / Conditional | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.709 vs 0.758 (Δ -0.049, 40 seeds, 1785 vs 1785 days)
- companion_dependence / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.056 vs 0.054 (Δ +0.002, 40 seeds, 1885 vs 1885 days)
- companion_dependence / Conditional | H4 Smoothed vs interval coverage | INDUCTION WORSE | Induction 0.709 vs 0.753 (Δ -0.044, 40 seeds, 1785 vs 1785 days)
- companion_dependence / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.056 vs 0.055 (Δ +0.001, 40 seeds, 1885 vs 1885 days)
- companion_dependence / Conditional | Equal weights vs interval coverage | INDUCTION WORSE | Induction 0.709 vs 0.730 (Δ -0.021, 40 seeds, 1785 vs 1785 days)
- no_pattern / DayAhead | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.267 vs 0.257 (Δ +0.010, 40 seeds, 1901 vs 1901 days)
- no_pattern / DayAhead | H1 Usual vs interval coverage | INDUCTION WORSE | Induction 0.282 vs 0.296 (Δ -0.014, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 376.326 vs 376.008 (Δ +0.318, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | 7-day window (H3) vs interval coverage | INDUCTION WORSE | Induction 0.282 vs 0.314 (Δ -0.032, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 402.849 vs 391.506 (Δ +11.342, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 376.326 vs 358.533 (Δ +17.793, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.267 vs 0.257 (Δ +0.010, 40 seeds, 1901 vs 1901 days)
- no_pattern / DayAhead | Equal weights vs timing error (mean min) | INDUCTION WORSE | Induction 402.849 vs 398.700 (Δ +4.149, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 376.326 vs 367.553 (Δ +8.773, 14 seeds, 46 vs 46 days)
- no_pattern / DayAhead | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.267 vs 0.257 (Δ +0.010, 40 seeds, 1901 vs 1901 days)
- no_pattern / Conditional | H1 Usual vs timing error (median min) | INDUCTION WORSE | Induction 409.226 vs 404.333 (Δ +4.893, 12 seeds, 30 vs 30 days)
- no_pattern / Conditional | H1 Usual vs Brier score | INDUCTION WORSE | Induction 0.258 vs 0.253 (Δ +0.005, 40 seeds, 1647 vs 1647 days)
- no_pattern / Conditional | 7-day window (H3) vs timing error (median min) | INDUCTION WORSE | Induction 409.226 vs 404.653 (Δ +4.573, 12 seeds, 30 vs 30 days)
- no_pattern / Conditional | 7-day window (H3) vs interval coverage | INDUCTION WORSE | Induction 0.246 vs 0.256 (Δ -0.010, 12 seeds, 30 vs 30 days)
- no_pattern / Conditional | H4 Smoothed vs timing error (mean min) | INDUCTION WORSE | Induction 412.760 vs 411.293 (Δ +1.467, 12 seeds, 30 vs 30 days)
- no_pattern / Conditional | H4 Smoothed vs timing error (median min) | INDUCTION WORSE | Induction 409.226 vs 388.879 (Δ +20.348, 12 seeds, 30 vs 30 days)
- no_pattern / Conditional | H4 Smoothed vs Brier score | INDUCTION WORSE | Induction 0.258 vs 0.253 (Δ +0.005, 40 seeds, 1647 vs 1647 days)
- no_pattern / Conditional | Equal weights vs timing error (median min) | INDUCTION WORSE | Induction 409.226 vs 399.889 (Δ +9.338, 12 seeds, 30 vs 30 days)
- no_pattern / Conditional | Equal weights vs Brier score | INDUCTION WORSE | Induction 0.258 vs 0.253 (Δ +0.004, 40 seeds, 1647 vs 1647 days)

### Primary comparison vs H1 — paired seed counts
- stable_routine / DayAhead (paired seeds): timing error worse 34/40, median worse 26/40, Brier worse 30/40, coverage worse 23/40, abstention worse 0/40
- stable_routine / Conditional (paired seeds): timing error worse 35/40, median worse 27/40, Brier worse 31/40, coverage worse 27/40, abstention worse 0/40
- weekday_weekend_differences / DayAhead (paired seeds): timing error worse 0/40, median worse 0/40, Brier worse 28/40, coverage worse 24/40, abstention worse 0/40
- weekday_weekend_differences / Conditional (paired seeds): timing error worse 0/40, median worse 0/40, Brier worse 29/40, coverage worse 20/40, abstention worse 0/40
- sudden_shift / DayAhead (paired seeds): timing error worse 0/40, median worse 0/40, Brier worse 25/40, coverage worse 0/40, abstention worse 0/40
- sudden_shift / Conditional (paired seeds): timing error worse 0/40, median worse 0/40, Brier worse 28/40, coverage worse 0/40, abstention worse 0/40
- gradual_drift / DayAhead (paired seeds): timing error worse 0/40, median worse 0/40, Brier worse 33/40, coverage worse 0/40, abstention worse 0/40
- gradual_drift / Conditional (paired seeds): timing error worse 0/40, median worse 0/40, Brier worse 31/40, coverage worse 0/40, abstention worse 0/40
- two_time_modes / DayAhead (paired seeds): timing error worse 3/8, median worse 4/8, Brier worse 37/40, coverage worse 2/8, abstention worse 0/40
- two_time_modes / Conditional (paired seeds): timing error worse 3/8, median worse 4/8, Brier worse 38/40, coverage worse 2/8, abstention worse 0/40
- missing_logs / DayAhead (paired seeds): timing error worse 35/40, median worse 18/40, Brier worse 31/40, coverage worse 22/40, abstention worse 0/40
- missing_logs / Conditional (paired seeds): timing error worse 32/40, median worse 25/40, Brier worse 31/40, coverage worse 27/40, abstention worse 0/40
- midnight_crossing / DayAhead (paired seeds): timing error worse 35/40, median worse 18/40, Brier worse 23/40, coverage worse 31/40, abstention worse 0/40
- midnight_crossing / Conditional (paired seeds): timing error worse 25/40, median worse 15/40, Brier worse 32/40, coverage worse 21/40, abstention worse 0/40
- companion_dependence / DayAhead (paired seeds): timing error worse 35/40, median worse 24/40, Brier worse 22/40, coverage worse 27/40, abstention worse 0/40
- companion_dependence / Conditional (paired seeds): timing error worse 0/40, median worse 3/40, Brier worse 30/40, coverage worse 32/40, abstention worse 0/40
- no_pattern / DayAhead (paired seeds): timing error worse 5/14, median worse 1/14, Brier worse 35/40, coverage worse 1/14, abstention worse 0/40
- no_pattern / Conditional (paired seeds): timing error worse 4/12, median worse 2/12, Brier worse 32/40, coverage worse 1/12, abstention worse 0/40

Full per-seed values: `per_seed.csv` next to this report.
