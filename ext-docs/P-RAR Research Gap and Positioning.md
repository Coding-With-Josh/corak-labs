# P-RAR Research Gap and Positioning

**Corak Labs · Research artifact B · Version 0.1 · 14 December 2026**  
**Author:** Manus AI

P-RAR should not be positioned as the first framework to recognize behavioral regularities, relate actions to context, or update personalized predictions. Those components have substantial prior art. Its defensible opportunity is narrower: to define and test an inspectable, privacy-conscious, small-data lifecycle for personal behavior timing, with Recognition, Assimilation, and Retention as distinct and ablatable functions. Whether that combination is scientifically distinct or useful remains untested.

> **Revision note (2026-12-30, aligned to Specification v0.1 draft rev 2):** Terminology aligned to spec draft rev 2: Assimilation is specified as **Collection, Processing, Induction** (H1–H5 candidates; Induction selects by record). **Induction expands the earlier single-model plan** and is not claimed as new (it uses established forecaster-combination methods). Retention includes store/recall/replay/update-table/forget. 80/20 remains a known exponential-smoothing form (H4). No novelty/validation claim added.

## Scope and source documents

This assessment follows the [Corak Labs Company Profile](https://docs.google.com/document/d/1Zexy-XNFWpjthqs3Yn8B_Ls3JPk975ClnDE5HgzfltU/edit) and [P-RAR Concept Document](https://docs.google.com/document/d/1QQ8ZI8BJbuqxG_FxPYi_BSmKVi27Wb4FMVX3uO0DlrQ/edit). The documents place Corak Labs at the research stage, describe P-RAR as conceptual, and name Corak Rex as the proposed first product. No implementation or experiment results are claimed.

The comparison below evaluates representative, verified work from habit science, activity recognition, computational habit modeling, temporal action prediction, personalized prediction, and concept-drift adaptation. It is a focused literature comparison, not a formal systematic review, patent search, or priority determination. The phrase “no exact match identified” means only that the reviewed sources did not yield a stage-for-stage match; it does not establish that no such work exists.

## Comparison matrix

| Existing approach | Core mechanism | Similarity to P-RAR | Limitations for the proposed Corak Labs task | Potential distinction for P-RAR |
|---|---|---|---|---|
| Psychological habit theory and measurement | Repeated behavior in stable context forms cue–response associations; habit strength is commonly measured by self-report automaticity scales.[1] [2] | Supports context-sensitive Recognition and a notion of behavior strength. | Psychological habit is not the same thing as a repeated timestamp. A log alone does not measure automaticity or causal habit strength.[2] | Keep observable regularity separate from psychological habit claims; later test whether behavioral estimates correspond to validated habit measures. |
| Lally et al. real-world habit formation | Models change in self-reported automaticity as behavior is repeated in everyday contexts.[1] | Links repeated observations and temporal development. | It studies automaticity development, not a general-purpose AI behavior prediction pipeline. Formation times vary across people and behaviors.[1] [3] | P-RAR could focus on prediction of existing behavior rather than inducing new habits, provided it makes that outcome distinction explicit. |
| Activity recognition and sequential pattern mining in smart homes | Sensor recognition feeds frequent/sequential pattern discovery and conditional future-action prediction.[4] | Overlaps Recognition and the route from recognized behavior to prediction. | Ambient sensors and activity classifications differ from sparse self-logged event times. Reported performance is specific to those datasets/tasks. | A lean, user-owned implementation on manually logged daily routine times may be a new application context, not a new general recognition method. |
| Dynamic/Markov human behavior models | Multiple dynamic processes and Markov state transitions recognize and predict action sequences.[5] | Overlaps recognition, latent state, and short-term prediction. | The demonstration concerns sensor-rich driver behavior over seconds, not sparse multi-day routines. | An interpretable individual routine model could target longer horizons and explain forecasts in terms of prior observations. |
| TIPAS multivariate temporal point process | Personalized point processes model time-varying propensities, action-to-action excitation, and long-term periodicity.[6] | Direct precedent for Assimilation, periodicity, personalized action timing, and joint modeling. | Requires much richer datasets and a different modeling scale; it does not make P-RAR’s smaller task novel. | P-RAR could test whether a transparent low-data model captures useful dependencies with substantially less data and complexity. |
| Theory-based habit strength in behavior-change support systems | A computational context–behavior habit model predicts brushing occurrence in two field studies.[7] | Direct precedent for turning observed behavior/context into a personalized latent habit estimate and predicting future behavior. | Its outcome is brushing occurrence, not time-of-day error. It did not outperform models using past behavior in those studies.[7] | P-RAR may test timing prediction and explicit cross-behavior conditional value, but must retain past-history baselines. |
| Personalized digital phenotyping | Individualized models map longitudinal phone/wearable signals to personal states or outcomes.[8] | Supports personal rather than population-average modeling and longer-term adaptation. | Target variables are mood/clinical measures; data are sensor-rich and collected for months, not four-week manual event logs. | P-RAR could emphasize user-inspected event patterns and a bounded, nonclinical, routine-timing task. |
| Online learning and concept-drift adaptation | Uses recency windows, forgetting, change detection, ensembles, or adaptive updates as data distributions change.[9] | Overlaps Retention and the need to balance stability with adaptation. | “Retention” is a broad label and does not specify an update algorithm. Many drift methods assume streams and labels unlike sparse voluntary logs. | A clearly specified retention policy with explicit outlier resistance, user-visible history, and measured lag after genuine change could be a usable design contribution. |
| Forecasting benchmarks and evaluation | Compares with mean, naïve, seasonal naïve, drift, exponential smoothing and rolling-origin evaluation.[10] [11] | Gives established methods and standards needed to test P-RAR. | A complex model can appear useful if forecasts leak future information or use weak baselines. | Pre-registered, forecast-time-matched evaluation of both day-ahead and conditional predictions would strengthen evidence quality, not alone establish algorithmic novelty. |

## Are there already similar three-stage frameworks?

The reviewed literature contains systems that connect activity recognition, pattern mining, context-sensitive modeling, future-action prediction, and online updating. Fatima and colleagues describe activity recognition, sequential behavior analysis, and action prediction as connected components.[4] TIPAS jointly models changing action propensities, dependencies, and periodicity.[6] Concept-drift research treats adaptation and forgetting as explicit parts of online model maintenance.[9]

No exact same-name framework with the same three definitions—Recognition, Assimilation, and Retention—was verified in the sources examined for this review. That finding is not evidence of originality by itself. The names describe functional stages that can be found across ordinary machine-learning pipelines: estimate a pattern from observations, condition predictions on related variables, then update state as new data arrive. P-RAR needs operational definitions and a comparison against these established mechanisms before the stage names can support a scientific contribution.

## Assimilation has clear precedents

The proposed idea that one habit’s timing may inform another is not a new general mechanism. TIPAS directly models interdependent real-world action sequences and periodicity.[6] Earlier smart-home behavior models also mine sequential patterns and use them to predict future actions.[4] Contextual conditional models are an established way to test whether a variable adds predictive information.

The unresolved P-RAR question is narrower: with a small number of self-reported daily observations from one person, do contextual features such as weekday/weekend and another habit’s already-observed time produce a useful reduction in forecast error over an independent-history model? “Useful” depends on forecast timing and user purpose. A same-day workout estimate after wake time is known must be evaluated separately from a day-ahead forecast made before the next day begins. These are different information sets and should never be combined into one score.

Even if a cross-habit feature improves prediction, it supports conditional association, not the claim that one habit causes the other to shift. The first pilot should use “predictive dependency” or “conditional relationship” in its analysis. Causal language should wait for a design that can identify causal effects.

## The 80/20 rule is a known smoothing form, not yet a contribution

If the proposed update is `new_state = 0.8 × old_state + 0.2 × newest_observation`, it is equivalent to simple exponential smoothing with α = 0.2. This rule has a long history in forecasting.[10] It assigns geometrically declining weights to the past and is not a unique retention principle. In spec draft rev 2 this appears as candidate H4 (time smoothing; occurrence uses all days), not as a standalone validated retention mechanism. P-RAR must specify what “stored pattern” means, when observations enter the update, whether absences count, how missing logs are handled, and how exceptions are protected without blocking real change.

A credible comparison would include a fixed 80/20 smoother (H4), recent-window (H3), expanding-history (H1), and Induction selection over candidates, under leakage-free evaluation. The four-week pilot can compare simple versions descriptively. It cannot support wide parameter searches or validate a general drift detector.

## What can and cannot be claimed as a contribution

| Contribution category | Assessment | Evidence needed |
|---|---|---|
| Entirely new contribution | Not established. Pattern recognition, contextual action dependency, personalized behavior prediction, and online adaptation already exist in related research.[4] [6] [7] [9] | A systematic review, operationally distinct mechanism, and controlled comparison showing an effect that existing approaches do not capture. |
| Novel combination of established methods | Plausible as a hypothesis, not a current claim. The combination might be a user-inspectable three-stage lifecycle for sparse personal routine timing. | Define each stage mathematically; compare integrated model against standalone and ablated alternatives; show the combination adds value over each component alone. |
| New application of existing methods | Plausible. Predicting the timing of self-logged personal routines for an adaptive assistant is narrower than broad activity prediction or clinical digital phenotyping. | Demonstrate a target population, data regime, and use case not already served by comparable work; measure practical utility and consent/trust outcomes. |
| Idea requiring investigation | Established conclusion. The value of Assimilation, the retention trade-off, minimum evidence for Recognition, and user acceptance are open questions in Corak Labs’ own proposal. | Conduct the feasibility pilot, pre-register forecast tasks and baselines, then replicate with a larger sample and longer observation. |

## Defensible positioning for Corak Labs

A defensible current description is: **P-RAR is a proposed research framework that organizes personal behavior modeling into three testable functions—Recognition of recurring observed patterns, Assimilation of contextual and cross-behavior relationships, and Retention through conservative updates as new observations arrive.** In spec draft rev 2, Assimilation is operationalized as **Collection, Processing, and Induction** (candidate conclusions H1–H5 selected by record); this expands the earlier single-model plan and remains unvalidated. Its scientific purpose is to test whether this organization helps a personalized assistant make more accurate, calibrated, and user-controllable predictions from sparse behavioral logs.

A stronger future contribution could be a validated low-data method for personal routine-time prediction that demonstrates incremental value from a cross-habit relationship, adapts to real changes without overreacting to isolated days, and exposes its evidence to the user. That contribution would be about the tested mechanism and user-centered implementation, not merely the P-RAR label.

## What Corak Labs should investigate first

First, define the target as behavior timing, event occurrence, psychological habit strength, or a combination. The present proposal should begin with timing and occurrence because its measurements are timestamps. Second, lock the information available at prediction time. Third, specify the simplest Recognition threshold, Assimilation model, and Retention update that can be compared against history-only forecasts. Fourth, choose an operational improvement threshold with a user-facing interpretation before seeing results. Fifth, run a feasibility study that reports per-person outcomes and uncertainty instead of treating a small pilot as confirmatory proof.

The greatest positioning risk is to call regularity “habit” and to imply novelty from the three-stage naming. The greatest technical risk is that all three stages collapse into a weighted average with a conditional feature, while the study fails to demonstrate that either the cross-habit feature or the retention rule adds value. Corak Labs should not build passive sensing, high-capacity models, or user-facing autonomous actions until data quality, predictive benefit, uncertainty, and user control have been established.

## References

[1]: https://doi.org/10.1002/ejsp.674 "How are habits formed: Modelling habit formation in the real world"
[2]: https://doi.org/10.1080/17437199.2013.876238 "A review and analysis of the use of habit in understanding, predicting and influencing health-related behaviour"
[3]: https://doi.org/10.3390/healthcare12232488 "Time to Form a Habit: A Systematic Review and Meta-Analysis of Health Behaviour Habit Formation and Its Determinants"
[4]: https://doi.org/10.3390/s130202682 "A Unified Framework for Activity Recognition-Based Behavior Analysis and Action Prediction in Smart Homes"
[5]: https://web.mit.edu/amliu/www/Papers/PentlandLiu_NeuralComp99_v11n2.pdf "Modeling and Prediction of Human Behavior"
[6]: https://doi.org/10.1145/3178876.3186161 "Modeling Interdependent and Periodic Real-World Action Sequences"
[7]: https://doi.org/10.1007/s11257-022-09326-x "Theory-based habit modeling for enhancing behavior prediction in behavior change support systems"
[8]: https://doi.org/10.1038/s41746-024-01035-6 "Personalized mood prediction from patterns of behavior collected with smartphones"
[9]: https://doi.org/10.1145/2523813 "A survey on concept drift adaptation"
[10]: https://otexts.com/fpp3/toolbox.html "Forecasting: Principles and Practice, The forecaster’s toolbox"
[11]: https://doi.org/10.1007/s10618-022-00894-5 "Forecast evaluation for data scientists: common pitfalls and best practices"
