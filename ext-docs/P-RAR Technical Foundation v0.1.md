# P-RAR Technical Foundation v0.1

**Corak Labs · Research artifact C · Version 0.1 · 14 December 2026**  
**Author:** Manus AI

P-RAR can be made technically testable as a three-stage personalized forecasting process, but it is not yet a single algorithm. This version defines observations, patterns, dependencies, uncertainty, predictions, and updates while preserving the names Recognition, Assimilation, and Retention. It chooses low-complexity, inspectable starting methods for a first experiment. It does not claim that these methods are novel or validated.

> **Revision note (2026-12-30, aligned to Specification v0.1 draft rev 2):** This document is retained as historical technical foundation. The draft `P-RAR Specification v0.1.md` refines and expands it: Assimilation is now specified as three sub-stages (**Collection, Processing, Induction**) with candidate conclusions H1–H5 and Induction selecting by record. **Induction expands the earlier single-model Assimilation plan in this document; it does not replace the need to beat simple baselines (H1 is the bar).** The spec also makes visibility (`V(τ)`), append-only records, replay, and forecast-record rules explicit. This foundation remains useful context; where it conflicts with the spec draft, the spec draft governs v0.1 implementation work, pending owner reconciliation/freeze (spec §11). Not frozen, not validated, not novel.

## 1. Scope and conceptual boundaries

This formulation follows the [Corak Labs Company Profile](https://docs.google.com/document/d/1Zexy-XNFWpjthqs3Yn8B_Ls3JPk975ClnDE5HgzfltU/edit) and [P-RAR Concept Document](https://docs.google.com/document/d/1QQ8ZI8BJbuqxG_FxPYi_BSmKVi27Wb4FMVX3uO0DlrQ/edit). Recognition means identifying recurring patterns in observed behavior. Assimilation means estimating contextual and cross-behavior relationships that may improve predictions. Retention means preserving and updating learned quantities as observations arrive.

Here, **behavior pattern** means an empirically recurring event or time distribution. It does not mean psychological habit strength. Psychological habit refers to a context–response association and automaticity, which cannot be measured by frequency alone.[1] [2] The initial P-RAR task is therefore event-occurrence and event-time prediction. A future habit-strength model would require a separate latent construct and validation measure.

## 2. Observation model

Let `u` index a person, `j` a behavior, and `d` a local calendar day. Each possible person–behavior–day record is:

`o_(u,j,d) = (s_(u,j,d), y_(u,j,d), c_(u,d), τ_(u,j,d), z_(u,j,d))`

where:

- `s` is the reporting state: `occurred`, `did_not_occur`, or `unobserved`;
- `y` is the event time in local minutes after midnight, defined only when `s = occurred`;
- `c` is context available for that day, such as weekday/weekend or schedule class;
- `τ` is the time the event was logged or otherwise observed;
- `z` records source and quality metadata, such as self-report, correction, timezone, and confidence.

The three reporting states must remain distinct. A blank log is not evidence that an event did not happen. A reported non-occurrence can update an occurrence model, but it has no event time. A late entry can be a valid outcome observation while still being unavailable to a forecast issued earlier that day.

The event’s local date and timezone should be stored alongside a UTC timestamp. Daylight-saving transitions and travel can make a UTC clock time misleading for a routine expressed in local time. A first pilot can avoid complexity by asking participants to report local event times and record timezone changes.

## 3. Time-of-day representation and forecast target

Clock time is circular: 23:59 and 00:01 are two minutes apart on the clock. Circular data should not be treated as ordinary linear observations without checking the boundary problem.[3] Convert observed minutes `y ∈ [0, 1440)` to angle

`θ = 2πy / 1440`

and unit vector

`v(y) = (cos θ, sin θ)`.

For two clock times `a` and `b`, use wrap-aware error in minutes:

`d_circ(a,b) = min(|a-b|, 1440 - |a-b|)`.

This is a useful first metric, but it is not sufficient for every use case. If a user performs an activity at multiple distinct times, a single circular mean can land between modes where the event rarely occurs. Recognition should retain multimodal patterns where data support them, or return a broad/low-confidence distribution rather than forcing a single average.

The model’s output should be a predictive distribution for both event occurrence and event time conditional on occurrence:

`P(S_(j,d)=1 | H_τ, c_d)` and `p(y_(j,d) | S_(j,d)=1, H_τ, c_d)`

where `H_τ` is only the person’s history available by forecast issue time `τ`. This decomposition prevents a missing or absent event from being mistaken for a time-prediction error.

## 4. Recognition

### 4.1 What Recognition estimates

For each behavior and time window, Recognition estimates:

1. whether the event recurs often enough to justify a forecast;
2. the distribution of its occurrence time;
3. the amount and quality of evidence behind those estimates;
4. whether context separates the observations into different patterns.

For an initial occurrence model, let `N_obs` be days with known status and `N_yes` be days with a reported occurrence. With a Beta prior `Beta(a₀,b₀)`, the recurrence probability has posterior

`q | data ~ Beta(a₀ + N_yes, b₀ + N_obs - N_yes)`.

Days marked `unobserved` do not contribute to either count. The posterior mean is a compact estimate; a credible interval communicates how uncertain it is. The prior and any threshold for declaring a forecast-ready pattern must be pre-specified and tested for sensitivity.

For timestamps, define `v_i = v(y_i)` and a weight `w_i` for each eligible observation. The weighted resultant vector is

`r = (Σ_i w_i v_i) / (Σ_i w_i)`.

When `||r||` is not close to zero, the circular mean estimate is

`μ = atan2(r_y, r_x) mod 2π`,

converted back to minutes by `ŷ = 1440 μ / (2π)`. The resultant length `R = ||r||` summarizes concentration around one direction. A small `R` can indicate substantial dispersion or multiple modes; it should not be presented as high-confidence evidence of one typical time.[3]

### 4.2 Pattern decision and confidence

The system should not label an event a “habit” based on a small fixed count. For v0.1, Recognition can label it a **recurring observed pattern** once a pre-registered minimum number of observed days and occurrences is reached. A candidate pilot threshold is at least five occurrence timestamps across at least seven days with known status. The system should also report recurrence probability, effective sample size, concentration, and a time interval. This threshold is a design assumption, not a research finding; the first pilot should compare lower and higher thresholds and should never imply psychological habit strength.

Confidence has at least two parts. **Occurrence confidence** concerns whether the behavior will occur. **Timing confidence** concerns the distribution of its time when it occurs. One can be high while the other is low. These should be shown separately in an interface and evaluated separately in analysis.

### 4.3 Recognition alternatives

| Candidate | Strength | Limitation | Use in v0.1 |
|---|---|---|---|
| Minimum count plus recurrence-rate interval | Simple, auditable, suitable for sparse logs. | Threshold may be arbitrary; ignores complex context. | Use for initial readiness flag, with sensitivity analysis. |
| Circular mean and concentration | Low-cost summary for one concentrated time pattern.[3] | Fails for multimodal or diffuse patterns. | Use only after checking distribution shape. |
| Circular kernel or von Mises mixture | Represents one or more modes and can provide a distribution. | More tuning and more observations needed. | Compare on synthetic cases; defer for small pilot unless data justify. |
| Sequence or frequent-pattern mining | Finds recurring event orderings.[4] | Can overfit sparse logs and create many patterns. | Defer beyond two behaviors and four weeks. |

## 5. Assimilation

> **Revision note (2026-12-30, spec draft rev 2 alignment):** Assimilation is expanded from the earlier single-model plan into three sub-stages: **Collection, Processing, and Induction** (name kept: "Induction"). This expands the earlier plan below; it does not lower the bar — Induction must beat H1 (usual/independent-history baseline) on the same forecast days. The weighting/selection rule follows established forecaster-combination methods and is not claimed as new (spec refs [1][2]). Learning from user selections is specified but **not active in v0.1**.

Assimilation uses recognized patterns and eligible context to produce a forecast conclusion. Its purpose in v0.1 is predictive. A learned association does not establish causal influence.

### 5.1 Collection (spec §5.1)

For one person, behavior, date, task, and issue time `τ`, Collection builds the evidence set. It admits only: the target behavior's visible history (`V(τ)`), patterns Recognition derived from that history, the target day's type, and (conditional task only) the companion history plus today's companion time. Nothing received at or after `τ` may enter.

### 5.2 Processing (spec §5.2)

Processing passes over the evidence several times. Each pass tests a different explanation and yields one candidate conclusion (probability, time, or abstention). Repeating the same calculation on the same data adds no evidence.

| Candidate | Explanation tested | Evidence used |
|---|---|---|
| H1 Usual | Long-run pattern | All earlier days |
| H2 Day type | Weekdays and weekends differ | Earlier days of target day type |
| H3 Recent | Routine changed lately | Last 7 known days (occurrence); last 7 occurrence times (timing) |
| H4 Smoothed | Recent days matter gradually more | Times smoothed with α=0.2; all days for occurrence |
| H5 After companion | Timing follows companion behavior | Days with both events; conditional task only |

H1–H3 apply Recognition formulas to their subset. H4 uses circular-vector smoothing `r_t = (1-α) r_{t-1} + α v(y_t)` (state stored unnormalized; normalized only to read time; occurrence uses all days). H5 fits ridge regression over earlier days with both events using `x_k=(1, cosφ_k, sinφ_k, w_k)` (weekend indicator `w`, intercept not penalized, λ proposed = 1); predicted time is the direction of the fitted vector; occurrence is estimated from earlier days with a companion event.

Proposed activation gates (configurable): occurrence >= 3 known days in subset; timing >= 3 occurrence times and vector length >= 0.5; H5 needs 5 training days.

### 5.3 Induction (spec §5.3)

Induction weighs candidate conclusions against their record for this person/behavior/task (separately for occurrence and timing) and selects the best supported one.

- **Loss (after outcome known):** `ℓ_occ_i=(q_i-o)^2`; `ℓ_time_i=d(μ_i,y)/720` (timing scored only when occurred).
- **Weights:** `p_i = exp(-η L_i) / Σ_{j∈A} exp(-η L_j)`, `L_i` starts at 0 (η proposed = 2), active candidates `A` only.
- **Learning:** `L_i <- L_i + ℓ_i - Σ_{j∈A} p_j ℓ_j` for active candidates; abstaining candidates neither rewarded nor penalized.
- **Selection:** greatest weight wins; ties go to lowest candidate number. Alternatives are kept. Times are not averaged.
- **Interval (proposed):** selected time ± 80th percentile (nearest rank) of distances between that candidate's evidence and its time; H5 uses training residuals. Coverage must be measured, not assumed.
- **Abstention:** if readiness not met or no candidate active, record reason and give no value.

A weight ranks candidates; it is not the probability a candidate is correct.

### 5.4 Forecast tasks are different information sets

A day-ahead prediction of behavior `j` on day `d` uses only information available before day `d` begins:

`p(y_(j,d), S_(j,d) | H_(d−1), calendar_d)`.

It cannot use that day’s wake time, workout progress, or any other event observed after midnight. A conditional same-day prediction of a workout after wake time is logged has a different information set:

`p(y_(workout,d), S_(workout,d) | H_(d−1), calendar_d, y_(wake,d))`.

The conditional model can test whether wake timing adds predictive information, but its scores must be reported separately from day-ahead scores. If the wake time is not available by the workout forecast’s issue time, it cannot be used. Per spec: conditional `τ` is one second after the companion record is received (proposed), and a conditional forecast is scored only if the target had not occurred by `τ`.

### 5.5 Historical (pre-rev-2) single-model plan (kept for context)

The earlier plan below is preserved as history. It informed H5 and the baseline comparisons, but v0.1 implementation follows the spec's candidate/Induction structure above.

Assimilation was previously framed as a single small conditional model. Candidate terms included intercept, weekend indicator, day-of-week, a seasonal time feature, and the time of another behavior if that time is already observed. For a target clock time, a simple circular-linear model can regress the target’s sine and cosine components:

`m_d = B x_d`, where `m_d = (m_cos,d, m_sin,d)`.

If `||m_d||` is safely nonzero, the predicted direction is `atan2(m_sin,d, m_cos,d)`. A probabilistic alternative models `θ_d` with a von Mises distribution whose mean direction depends on `x_d` and whose concentration expresses timing precision. Regularization or a prior can reduce unstable estimates when each person has few observations. Any parameter selection must occur inside training history, not on the final forecast dates.

#### Architectural alternatives considered (historical)

| Structure | What it represents | Advantages | Costs and risks | Assessment for first experiment |
|---|---|---|---|---|
| Context-feature regression | Conditional relation between target time and weekday/other known event. | Compact; straightforward ablation; measurable incremental value. | Sparse per-user data, confounding, and unstable coefficients. | Recommended. Fit only a very small feature set with shrinkage. |
| Dependency graph | Nodes are behaviors/context; edges encode candidate links and direction. | Easy to inspect; makes user-visible explanations possible. | A graph is a representation, not a learning method. Edge discovery may create spurious correlations. | Use as an explanation view only; do not claim causal edges. |
| Bayesian network or dynamic Bayesian network | Conditional distributions over variables or state transitions. | Handles uncertainty and structured conditional independence. | Requires choices about graph, discretization, priors, and data volume. | Candidate for later multi-behavior datasets. |
| Multivariate temporal point process | Event intensities depend on event history, time, periodicity, and excitation.[5] | Models event occurrence and timing jointly at fine time resolution. | High complexity; needs many event times and careful model evaluation. | Not justified for two sparse self-reported behaviors. |
| State-space / latent-state model | Hidden routine state evolves over time and emits event times. | Represents gradual changes and uncertain latent routine states. | Harder to identify with four weeks; less transparent. | Synthetic evaluation now; real data later if a state interpretation is justified. |

For the first test, Assimilation should be the simplest model that isolates the proposed value: independent-history timing prediction versus a conditional model with weekday/weekend and a previously observed companion event. A dependency graph alone is not a sufficient implementation specification.

## 6. Retention

> **Revision note (2026-12-30, spec draft rev 2 alignment):** Spec §6 defines Retention as store/recall/update/forget (log integrity + replayable state), while recency behavior is represented by Processing candidates H3/H4 and Induction selection. The 80/20 proposal remains the H4 smoothing interpretation (α=0.2), not a novel mechanism. Occurrence estimates do not decay under H4 (spec §11 recommendation).

Retention stores what was observed and concluded, and recalls it whenever needed (spec §6).

- **Store:** event log, forecast records, any user picks (not active in v0.1), and specification versions are permanent records. Counts, time states, and Induction losses are derived and rebuildable.
- **Recall:** for person/behavior/task/`τ`, return visible history, patterns, candidate weights, and past forecasts. Same request returns same result.
- **Update table:**

| Day's status | Occurrence | Timing |
|---|---|---|
| occurred | Updates | Updates |
| did_not_occur | Updates | Unchanged |
| unobserved | Unchanged | Unchanged |

- **Forget:** H3/H4 give recent behavior more influence without erasing the log. Deleting a person removes their records and everything derived from them.

### 6.1 Interpreting the 80/20 proposal (historical context; maps to H4)

If the time estimate is a single state `s_t`, the proposed update can be written

`s_t = 0.8 s_(t−1) + 0.2 y_t`.

This is simple exponential smoothing with smoothing parameter `α=0.2`. It recursively gives recent observations greater influence and gives the full history geometrically decreasing weights. It is not a fixed weighting between one “stored pattern” and one newest event in a separately defined memory architecture.[6]

For circular time, smooth the unit-vector state rather than averaging clock minutes:

`r_t = (1−α) r_(t−1) + α v(y_t)`,

then normalize and recover the direction with `atan2`. The concentration or norm should not be inflated artificially; uncertainty should also account for the number of observations and model residuals.

An occurrence posterior can also be discounted over time. If a daily Beta state uses a power discount `ρ`, then prior evidence is gradually reduced before each new known observation. This is one proposal, not a default to ship. The simplest implementation may instead retain occurrence counts over a rolling window and separately test the window length.

### 6.2 Retention alternatives

| Update method | How it forgets | Strength | Limitation |
|---|---|---|---|
| Expanding mean | No forgetting. | Stable and simple. | Slow response to genuine change. |
| Fixed rolling window | Drops observations older than a set window. | Easy to explain; fixed memory horizon. | Abrupt boundary; window length is a consequential choice. |
| Exponential smoothing | Weights recency geometrically. | Compact state; gradual forgetting. | Fixed α may be too slow or too reactive. |
| Robust update with innovation guard | Limits the effect of one extreme residual. | Resists isolated logging errors. | Can suppress a real change if the guard is too strong. |
| State-space filter | Updates latent level using estimated process/measurement noise. | Models gradual change and uncertainty. | Needs more data and interpretable assumptions. |
| Change-point detector or adaptive ensemble | Changes model after evidence of a shift. | Can respond to abrupt or recurring drift. | More complex, prone to false alarms in short sparse sequences.[7] | 

For v0.1, compare α=0.2 with a seven-day or seven-observation window and an independent-history expanding baseline. Do not tune α on test days. If the pilot includes an outlier guard, specify it in advance and also report results without the guard. In a four-week sample, describe responsiveness rather than claiming to have validated concept-drift handling.

## 7. Stage interaction and end-to-end definition

At forecast origin `τ`, the system performs the following computation (spec §7 replay procedure is authoritative for v0.1 implementation):

1. **Recognition:** use visible data `V(τ)` to estimate recurrence, time distribution, evidence quantity, and uncertainty for each behavior.
2. **Assimilation (Collection/Processing/Induction):** build the eligible evidence set for the task; run candidate conclusions H1–H5 (each testing a different explanation); weigh active candidates by record and select one (keep alternatives). Only information visible at `τ` may enter.
3. **Retention:** store the issued forecast record (never revised), update stored states only from valid outcomes per the update table, and support replay/recall/deletion. The forecast itself is never revised retroactively for evaluation.

A compact end-to-end target is:

`P(S_(j,d), Y_(j,d) | H_τ, X_(d,τ); Φ_τ)`

where `Φ_τ` contains the retained/rebuildable model state at origin `τ`, and `X_(d,τ)` contains only context known by `τ`. After the observation is validated, a transition function updates `Φ_(τ+) = U(Φ_τ, o_(u,j,d))`. The complete model, thresholds, and update rule must be versioned so every forecast can be reproduced. Late logs/corrections/deletions are handled by replay; issued forecast records are not changed.

## 8. Confidence, calibration, and abstention

A point forecast should not be shown without a confidence signal. The system can return a median or most likely circular time and a predictive interval or circular credible arc. For event occurrence it can return a probability. Calibration is assessed by comparing predicted probabilities with observed event rates and by checking empirical coverage of nominal intervals. A broad interval means the forecast is weakly informative even if the point estimate looks precise.

The system should abstain or display “not enough evidence” when there are too few known observations, multiple unresolved time modes, too much uncertainty, or missing context for an assimilation feature. Abstention thresholds are product and study decisions. They should be logged and evaluated for both coverage and accuracy among the forecasts actually made.

## 9. Proposed v0.1 implementation boundary

A suitable research prototype can be a local/offline data pipeline with explicit event status, local timestamps, forecast issue logs, append-only/correctable records, visibility rule `V(τ)`, replay, a one-pattern circular summary, a Beta occurrence model, candidate conclusions H1–H5, and Induction (with H1 as the required comparison bar). It should compare Induction against H1 (primary), plus a 7-day window, H4 alone, and an equal-weight average on the same days (spec §8). It should generate predictions and explanations for analysis, but it need not take actions or send unsolicited reminders.

Do not build a neural sequence model, passive sensing stack, general dependency graph discovery, or production memory service yet. The available design has two behaviors, a short series, and no demonstrated benefit over simple baselines. The first implementation should make data lineage, forecast-time availability, and user deletion easier than model complexity. Learning from user selections is specified but not active in v0.1.

## References

[1]: https://doi.org/10.1080/17437199.2013.876238 "A review and analysis of the use of habit in understanding, predicting and influencing health-related behaviour"
[2]: https://doi.org/10.3390/healthcare12232488 "Time to Form a Habit: A Systematic Review and Meta-Analysis of Health Behaviour Habit Formation and Its Determinants"
[3]: https://doi.org/10.18637/jss.v031.i10 "CircStat: A MATLAB Toolbox for Circular Statistics"
[4]: https://doi.org/10.3390/s130202682 "A Unified Framework for Activity Recognition-Based Behavior Analysis and Action Prediction in Smart Homes"
[5]: https://doi.org/10.1145/3178876.3186161 "Modeling Interdependent and Periodic Real-World Action Sequences"
[6]: https://otexts.com/fpp3/toolbox.html "Forecasting: Principles and Practice, The forecaster’s toolbox"
[7]: https://doi.org/10.1145/2523813 "A survey on concept drift adaptation"
