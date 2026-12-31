# P-RAR Experimental Protocol v0.1

**Corak Labs · Research artifact D · Version 0.1 · 14 December 2026**  
**Author:** Manus AI

The first P-RAR study should be an exploratory feasibility and forecast-evaluation pilot, not a confirmatory test of habit formation or framework superiority. Four weeks of two behavior logs can test whether participants can provide usable data and whether explicitly defined P-RAR variants improve time predictions over history-only baselines. It cannot establish psychological habit strength, causal relationships, or broad generalizability.

> **Revision note (2026-12-30, aligned to Specification v0.1 draft rev 2):** This protocol is retained but **not yet reconciled/frozen** with the spec draft. The spec expands Assimilation into Collection/Processing/Induction with candidates H1–H5; **Induction expands the earlier single-model plan**. Where this protocol conflicts with the spec draft, reconcile before freezing/recruitment (spec §11). Key reconciliations to apply in the next protocol revision: use spec visibility rule `V(τ)`/append-only records/current-record rule; primary model comparison = Induction vs H1 (usual) on same days, plus 7-day window/H4/equal-weight-average baselines; conditional forecast scored only if target had not occurred by `τ`; keep feasibility/ethics/safety safeguards unchanged. Not validated, not novel.

## 1. Source proposal and purpose

This protocol starts from the [P-RAR Concept Document](https://docs.google.com/document/d/1QQ8ZI8BJbuqxG_FxPYi_BSmKVi27Wb4FMVX3uO0DlrQ/edit), which proposes 5–10 volunteers logging two daily habits over four weeks, with comparisons against “same as yesterday,” a seven-day average, and models with and without assimilation. It preserves Recognition, Assimilation, and Retention as the proposed stages. The [Company Profile](https://docs.google.com/document/d/1Zexy-XNFWpjthqs3Yn8B_Ls3JPk975ClnDE5HgzfltU/edit) describes P-RAR as conceptual and reports no released product or experimental results.

Published habit research distinguishes repeated event frequency from psychological automaticity.[1] A systematic review found substantial variability in habit formation time and identified reported medians around two months in the small subset of studies reporting duration.[2] The present study therefore tests recurring behavior timing and prediction. It does not claim that participants form new habits during the study.

Pilot studies are most useful when their aims, measurements, and sample sizes are matched to feasibility and planning questions. Small pilot estimates should not be treated as confirmatory effect estimates.[3]

## 2. Research objectives

1. **Feasibility:** estimate recruitment, completion, logging compliance, timestamp quality, missingness, correction frequency, and participant burden for a 28-day self-logging protocol.
2. **Recognition:** determine whether a simple, pre-defined pattern rule provides enough evidence to issue a forecast, and measure its uncertainty and abstention rate.
3. **Day-ahead prediction:** estimate time-of-day and occurrence prediction errors for an operational P-RAR v0.1 implementation versus pre-specified baselines.
4. **Assimilation:** test whether context and a companion behavior already observed before the prediction improve same-day conditional workout timing prediction over the workout’s independent history.
5. **Retention:** describe how fixed smoothing and window-based updates behave across the study, including their response to isolated deviations and any sustained natural changes.

The primary purpose is feasibility and pilot estimation. The model comparisons are exploratory and are not powered as definitive hypothesis tests.

## 3. Hypotheses and estimands

The following hypotheses are directional research questions. They should be registered before collection. With the proposed small sample, estimates and uncertainty are more informative than p-values.

- **H1:** The full P-RAR v0.1 model will have lower participant-level wrap-aware time error than “last observed event time” and the prior-seven-calendar-day circular mean on the day-ahead task.
- **H2:** For a workout-time forecast issued after the participant logs that day’s wake time, adding wake time and weekday/weekend context will reduce time error relative to an otherwise identical independent-history workout model.
- **H3:** Within-person time error may decline across forecast weeks as history accumulates. This is descriptive and does not prove that a habit has formed.
- **H4:** Retention variants will differ in their stability and adaptation following deviations. Natural changes are not guaranteed in four weeks, so drift evaluation is exploratory and should be supplemented with synthetic tests.

The primary day-ahead estimand is the per-participant mean wrap-aware absolute time error, computed only for forecasted events that occurred and had a valid observed time. Event occurrence is evaluated separately for all known-status days. The primary assimilation estimand is the within-participant paired difference in conditional workout-time error between the model with and without the eligible companion/context features.

## 4. Participants and sample size

Recruit adults who already enact two personally meaningful, observable routines on a recurring basis and are willing to report their timing for four weeks. One should be a daily or near-daily anchor such as waking. The second can be a routine such as exercise, a first meal, or another scheduled activity. Participants should define the behavior boundary before the study and keep it stable. The study should not instruct them to start, increase, or schedule the behavior.

A practical target is **15–20 participants** for a small feasibility study if recruitment permits. This is not a power-based sample size and does not establish efficacy. It offers more variation in routines and more interpretable feasibility estimates than the concept’s 5–10 person starting range, while remaining modest. If resources allow only 5–10 participants, retain that range but call the work a formative technical pilot and make no population-level performance claim. Report the reason for the sample size, recruitment, participant flow, and missingness. Use the pilot’s participant-level variability and completion rates to design a later study rather than using its observed improvement as the assumed effect size.[3]

Exclude only where the participant cannot provide informed consent or cannot reasonably log the defined behaviors. Do not select participants based on whether their routine appears predictable. Record relevant schedule context voluntarily and minimally; do not collect sensitive health information unless necessary and separately justified.

## 5. Study design and schedule

Use a prospective, observational, within-person study lasting 28 consecutive days. Do not provide behavior-change prompts, rewards, or feedback that may change the target routines. If users see predictions during the first pilot, that exposure may itself alter behavior. The safer initial design is **silent evaluation**: forecasts are stored for analysis and not shown to participants until data collection ends.

| Study period | Data/model activity |
|---|---|
| Before day 1 | Consent; define the two recurring behaviors; set local timezone and reporting rules; explain event, non-occurrence, and missing-log statuses. |
| Days 1–7 | Observation-only warm-up. Record behavior and status. Generate no scored forecasts. Finalize no model parameters using future study outcomes. |
| Days 8–28 | Generate and timestamp day-ahead forecasts before each local day begins. Generate a separately labeled conditional workout forecast only after that day’s wake time is logged and before the workout could occur. Log outcomes and status. |
| After day 28 | Freeze the analysis dataset; apply registered exclusions and quality rules; evaluate all baselines and ablations; return a participant-friendly explanation and delete data according to the consented retention schedule. |

A rolling-origin evaluation may also be run retrospectively using earlier dates for training and later dates for testing. It must preserve chronology. Forecast evaluation literature documents leakage and misleading conclusions from unsuitable partitions or weak benchmarks.[4]

## 6. Data collection and event definitions

For each participant, behavior, and calendar day, collect:

- status: `occurred`, `did_not_occur`, or `not_logged/unknown`;
- event time in local clock time if it occurred;
- time of entry and any later correction;
- timezone and local date;
- optional, pre-defined context: weekday/weekend and whether a known schedule exception occurred;
- optional brief participant burden or usability rating at a low-frequency interval.

A non-occurrence is an explicit report that the behavior did not happen. A missing report is unknown and must not be converted to non-occurrence. For a behavior with a defined duration or threshold, specify it before collection. Do not let participants redefine “workout” mid-study without recording the change. The app or form should allow a correction with an audit trail and should not silently overwrite a prior entry.

Use the participants’ local time for routine timing. Store the timezone and timestamp of entry. If participants travel or change timezone, flag those days for sensitivity analysis. Do not collect GPS, contacts, messages, app usage, or sensor feeds in this first study. Minimal self-report data makes it easier to explain the research and restricts the privacy surface.

## 7. Forecast timing and task separation

### Day-ahead prediction

Issue the forecast before the next local calendar day begins, using only data available before that boundary. Predict both (a) whether the behavior will occur and (b) its time conditional on occurrence. Do not use tomorrow’s wake time or any later observation. Save the forecast, information timestamp, input history version, model version, and uncertainty before the target day begins.

### Conditional same-day prediction

For the secondary assimilation test, predict the workout time only after that day’s wake time has been logged and before the workout begins. Record the forecast issue time. Compare the conditional model against the same model family using the workout’s independent history but not that day’s wake-time value. Report these results separately from day-ahead results. They answer a different question because the conditional model has additional information.

Per spec draft rev 2: conditional `τ` is one second after the companion record is received (proposed/configurable); a conditional forecast is scored only if the target had not occurred by `τ`. Without a companion event, no conditional forecast is issued.

If the wake time is entered retrospectively after the workout, it is ineligible as a predictor. If there is no valid wake observation before the workout prediction, skip the conditional prediction and report its coverage.

## 8. Candidate models and baselines

The operational P-RAR v0.1 model should be frozen before outcomes are inspected. Per Specification v0.1 draft rev 2, the v0.1 implementation uses Recognition + Assimilation (Collection/Processing/Induction) + Retention (store/recall/replay/update-table). Processing produces candidate conclusions H1–H5; Induction selects among active candidates by record (H1 is the required bar Induction must beat). A framework label without a reproducible algorithm is not an evaluable model.

### 8.1 Spec-aligned candidates / baselines (primary)

| Model | Definition for the pilot |
|---|---|
| H1 Usual (primary baseline) | Long-run pattern from all earlier days (Recognition formulas on full eligible subset). Primary comparison: Induction vs H1 on same days where both forecast. |
| H2 Day type | Earlier days of the target day type (weekday/weekend). |
| H3 Recent (7-day window) | Last 7 known days for occurrence; last 7 occurrence times for timing. |
| H4 Smoothed | Times smoothed by circular-vector update with α=0.2; all days for occurrence (no occurrence decay). |
| H5 After companion (conditional only) | Ridge regression over earlier days with both events; features `(1, cosφ, sinφ, w)`; intercept not penalized; λ proposed = 1; needs 5 training days. |
| Equal-weight average | Equal-weight average of active candidates (diagnostic baseline; times not averaged into a single "mean routine" for selection — use only as explicitly defined evaluation baseline). |
| Induction (full v0.1 selector) | Weighs active candidates by record per person/behavior/task and occurrence/timing; selects greatest weight; keeps alternatives. |

### 8.2 Historical/additional simple baselines (kept for context)

These baselines from the earlier protocol draft remain useful comparators where feasible; they must be pre-specified and reported separately (not used to replace the spec's primary H1 comparison).

| Model | Definition for the pilot |
|---|---|
| Last observed / same as yesterday | Predict the most recent observed event time. If it did not occur yesterday, use the most recent earlier occurrence and record the fallback. |
| Moving average | Circular mean of the latest three eligible occurrence times; specify whether the window is observations or calendar days. |
| Seven-day average | Circular mean of observed occurrence times in the prior seven calendar days. |
| Same weekday last week | Use the most recent available observation from the same weekday, when available. Secondary weekly-seasonality baseline. |

The forecast must not be selected from whichever baseline performs worst after the fact. Compare against the strongest pre-specified baseline for the same task. “Last observed,” calendar averages, and exponential smoothing are standard simple forecasting comparators.[5]

## 9. Ablation plan

Use the same observation history, forecast dates, and tuning budget for each variant.

| Variant | Component removed or changed | Question answered |
|---|---|---|
| Full P-RAR v0.1 (Induction over H1–H5) | Recognition, Assimilation (Collection/Processing/Induction), and Retention included. | What is the performance of the specified complete candidate? |
| H1 only (no candidate selection) | Use H1 Usual only; no Induction selection across candidates. | Does Induction/candidate selection add value over the long-run baseline? (primary spec comparison) |
| No H5 / no companion context | Remove H5 After companion (and any companion feature use). | Does conditional companion/context information add predictive information? |
| No Recognition pattern gate | Forecast from raw eligible history without requiring a detected recurring pattern or confidence threshold. | Does an explicit recurrence/readiness rule improve reliability, coverage, or error? |
| No Retention update / frozen state | Fit/initialize from the first seven days, then freeze parameters/state for the scored period. | Does updating after new observations help versus a fixed pattern? |
| H4 / H3 / equal-weight alternatives | Use H4 alone, H3 alone, or equal-weight average instead of Induction. | How sensitive are results to recency/selection choices? |
| Best single candidate after the fact (diagnostic only) | Select best candidate retrospectively. | Upper-bound diagnostic only; not a valid deployment claim. |

An ablation is informative only if the component changes are specified before evaluation. The no-Recognition variant should not be presented as “no data”; it is a comparison with no explicit pattern gate. The no-Retention variant is a diagnostic, not necessarily a viable product model. Do not tune on test days.

## 10. Outcomes and metrics

### Time prediction

Primary metric: wrap-aware mean absolute error in minutes for event times when the event occurred and was observed. Define circular distance as `min(|ŷ−y|, 1440−|ŷ−y|)`. Also report median absolute error and a linear clock-time sensitivity analysis. Avoid MAPE because time-of-day is circular and a percentage error has no useful zero-point interpretation.[4] [8]

Summarize errors first within each participant. Then report the distribution across participants and an overall paired difference. Do not let participants with more logged days dominate the primary comparison without also showing participant-level outcomes.

### Event occurrence

For known `occurred`/`did_not_occur` days, report Brier score and calibration by broad pre-specified probability bins if the number of observations permits. Report precision/recall only as secondary descriptors and include the base event rate. Do not score an unknown day as a negative.

### Uncertainty and coverage

Report forecast coverage: the fraction of eligible dates on which the model issued a forecast. For time distributions, report the coverage and width of pre-specified predictive intervals or circular credible arcs. For event probabilities, show calibration or Brier score. Accuracy among forecasts issued must be interpreted together with abstention rate; a model can lower its error simply by refusing difficult forecasts.

### Feasibility

Report recruitment yield, percentage of enrolled participants completing 28 days, proportion of days with known behavior status, event-time completeness, late-entry and correction rates, participant-reported burden, and technical failures. A field study can have substantial missingness even with consumer devices and careful planning, so compliance is an outcome rather than an assumption.[6]

## 11. Statistical analysis and meaningful improvement

Use per-participant paired error differences because each person contributes repeated, serially dependent days. Report point estimates and uncertainty intervals for the participant-level median and mean difference. A participant-cluster bootstrap can resample participants, not individual days as if independent. With 15–20 people, intervals may remain wide; show individual results and avoid strong claims from nominal p-values. Treat week-to-week changes and drift response as exploratory.

A “meaningful” improvement has no universal minute value. It depends on what the predicted time is used for. Before registration, Corak Labs should specify the smallest reduction that would change a product decision, based on user research or a concrete use case. For planning purposes only, a **provisional pilot signal** could require both at least a 5-minute and at least a 10% reduction in participant-median wrap-aware MAE versus the strongest eligible baseline, with improvement for at least 70% of participants and no material drop in forecast coverage. These thresholds are proposed operational assumptions, not published standards. Corak Labs should confirm or replace them before data collection. They indicate a reason to replicate, not evidence of efficacy.

If the pilot does not meet that provisional rule, report the result as uncertain or negative for this implementation. Do not change thresholds or baselines after seeing outcomes. Report absolute and relative error differences, uncertainty, participant-level spread, and coverage together.

## 12. Privacy, consent, and user control

Obtain informed consent before collecting behavior logs. The consent material should state exactly what is recorded, which predictions are computed, who can access raw data, where data are stored, how long they are retained, how withdrawal works, and whether research results may be published. Digital phenotyping ethics work highlights consent, transparency, privacy/data protection, accountability, and fairness as areas requiring explicit attention.[7]

Use participant identifiers rather than names in the analysis dataset. Encrypt transfer and storage, restrict access to the research team, define deletion dates, and do not reuse data for product training or a new purpose without permission. Provide a participant-facing record of what the system inferred. Allow participants to inspect and correct logged events and to request deletion. Decide with the host research institution whether ethics review is required before recruitment; do not assume exemption.

## 13. Limitations and interpretation

The volunteer sample will be small and likely selective. Self-reported times can be inaccurate and can change when participants are asked to log. The study has only about three weeks of scored forecasts after warm-up and may not observe genuine drift. Two behaviors provide limited evidence about broader behavior modeling. The conditional task may have fewer eligible days if wake time is entered late or the second behavior does not occur. An observed improvement could reflect weekday effects, chance, or a strong recent-history baseline rather than a distinct P-RAR mechanism.

The study can support claims about feasibility and descriptive predictive performance for the tested implementation, sample, behaviors, and issue times. It cannot establish that P-RAR is scientifically validated, that recognized patterns are psychological habits, that one behavior causes another, or that Corak Rex improves user outcomes.

## 14. What can be tested now and what should wait

**Achievable immediately:** a simple self-report form, explicit status labels, locked forecast timestamps, local-time handling, retrospective model replay, naïve and moving-average baselines, the α=0.20 update, conditional-feature ablation, and feasibility reporting.

**Defer:** passive sensing, neural sequence models, automated graph discovery, causal claims, generalized drift detection, high-stakes recommendations, intervention efficacy, and public claims that P-RAR has been validated. Longer observation and more participants are needed before those questions can be answered.

## References

[1]: https://doi.org/10.1080/17437199.2013.876238 "A review and analysis of the use of habit in understanding, predicting and influencing health-related behaviour"
[2]: https://doi.org/10.3390/healthcare12232488 "Time to Form a Habit: A Systematic Review and Meta-Analysis of Health Behaviour Habit Formation and Its Determinants"
[3]: https://doi.org/10.1016/j.fertnstert.2024.01.040 "A Brief Overview of Pilot Studies and Their Sample Size Justification"
[4]: https://doi.org/10.1007/s10618-022-00894-5 "Forecast evaluation for data scientists: common pitfalls and best practices"
[5]: https://otexts.com/fpp3/toolbox.html "Forecasting: Principles and Practice, The forecaster’s toolbox"
[6]: https://doi.org/10.2196/12832 "Multimodal Human and Environmental Sensing for Longitudinal Behavioral Studies in Naturalistic Settings"
[7]: https://doi.org/10.2196/27343 "Ethical Development of Digital Phenotyping Tools for Mental Health Applications: Delphi Study"
[8]: https://doi.org/10.18637/jss.v031.i10 "CircStat: A MATLAB Toolbox for Circular Statistics"
