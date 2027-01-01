# P-RAR v0.1 Specification: Data Model and Forecast Rules

Corak Labs · Draft, revision 3 · 31 December 2026

This specification defines P-RAR v0.1: a three-stage method that forecasts whether and when a behavior will occur, from one person’s own history. **It is a draft: not frozen, not validated, and not yet reconciled with the Experimental Protocol.** It builds on Technical Foundation v0.1 and adds the three-stage form of Assimilation. Settings marked *(proposed)* are choices awaiting approval.

## 1. Purpose and scope

For a person, a behavior and a local day, v0.1 answers two questions: how likely is the behavior, and if it happens, at what local time? It may decline to answer either one.

There are two forecast tasks, reported separately:

- **Day-ahead:** issued at the start of the day, from earlier days only.
- **Conditional:** issued later the same day, after a chosen companion behavior has been logged.

v0.1 runs offline on logged or synthetic data. It sends nothing to users and takes no actions. It does not measure psychological habit strength, and it does not establish why a behavior happens.

### 1.1 The P-RAR process

| Stage | Function | Output |
| --- | --- | --- |
| 1. Recognition | Collect observations and describe recurring patterns | Patterns with their evidence |
| 2.1 Assimilation: Collection | Gather the patterns and context relevant to one forecast | Evidence set |
| 2.2 Assimilation: Processing | Process that evidence repeatedly, in different ways | Several candidate conclusions |
| 2.3 Assimilation: Induction | Weigh the candidates against their record and select one | Forecast with alternatives |
| 3. Retention | Store what was observed and concluded, and recall it on demand | Log, records and recallable state |

### 1.2 Version boundary

| In v0.1 | Specified but not active, or deferred |
| --- | --- |
| Five candidate conclusions | Expanding the candidate set toward 5 to 10 and beyond |
| Induction learns from actual outcomes | Induction also learning from the user’s selections |
| Calendar and companion context | User-stated reasons used in computation |
| Offline replay | Reminders, actions, passive sensing, neural models |

## 2. Data model

### 2.1 Event record

The event log is append-only. A correction is a new record.

| Field | Definition |
| --- | --- |
| record\_id | Unique, strictly increasing order of receipt |
| person, behavior | Pseudonymous identifiers |
| local\_date | Calendar day in the person’s timezone |
| status | occurred, did\_not\_occur or unobserved |
| local\_minute | Integer 0 to 1439; present only if occurred |
| occurred\_at | UTC timestamp; present only if occurred |
| timezone | IANA name in effect on local\_date |
| recorded\_at | UTC time the system received the record |
| source | self\_report, correction or synthetic |

- A day without a record is unobserved. It is never treated as did\_not\_occur.
- *(proposed)* A behavior has one outcome per day: its first occurrence.

### 2.2 Context

| Context | Definition | Use in v0.1 |
| --- | --- | --- |
| Day type | Weekday or weekend *(proposed: weekend is Saturday and Sunday)* | Computation |
| Companion event | Another behavior’s time, already received | Conditional task only |
| Stated reason | The user’s own explanation, with the time it was received | Stored for explanation only |

Logs can show what happened and when. They cannot show why. A reason is recorded only when the user states it; an inferred reason is never stored as fact.

### 2.3 Forecast record

A forecast record is written when issued and never revised. It holds: person, behavior, target date, task, issue time, specification version, every candidate conclusion with its weight, the selected candidate, the outputs or abstention reasons, and the evidence counts.

### 2.4 Visibility rule

Let τ be the issue time. A record is visible at τ only if its recorded\_at is earlier than τ. For each person, behavior and date, the visible record with the greatest (recorded\_at, record\_id) is current. A record with source=correction replaces every earlier-received record for that person, behavior and date: only visible records from the latest correction onward remain. *(proposed)* Among those records, the day’s outcome is the earliest occurrence; a later correction to did\_not\_occur or unobserved stands.

```latex
V(\tau)=\text{current records among those with } recorded\_at<\tau
```

- **Day-ahead:** τ is 00:00 local on the target day *(proposed)*. Only earlier days are used.
- **Conditional:** τ is one second after the companion record is received. History is earlier days plus that companion event.
- *(proposed)* A conditional forecast is scored only if the target had not occurred by τ, judged from records visible at τ. An outcome that occurred before τ but was logged later is excluded from scoring, not used by the engine to abstain. Without a companion event, no conditional forecast is issued.

## 3. Time representation

A time of day y, in minutes, is a point on a circle:

```latex
v(y)=(\cos\theta,\ \sin\theta),\qquad \theta=\frac{2\pi y}{1440}
```

The distance between two times wraps around midnight, so 23:59 and 00:01 are 2 minutes apart:

```latex
d(a,b)=\min(|a-b|,\ 1440-|a-b|)
```

## 4. Stage 1: Recognition

Recognition records what happened and when, and describes what recurs. It uses only V(τ).

**Occurrence.** With N known days and n occurrences, the probability has a Beta posterior. Its mean is the estimate *(proposed prior: a = b = 1)*.

```latex
q\mid data\sim\mathrm{Beta}(a+n,\ b+N-n),\qquad \hat q=\frac{a+n}{a+b+N}
```

**Timing.** The mean vector of the occurrence times gives a typical time μ and a concentration R between 0 and 1.

```latex
\bar r=\frac{1}{n}\sum_{k=1}^{n}v(y_k),\qquad \mu=\frac{1440}{2\pi}\big(\mathrm{atan2}(\bar r_{\sin},\bar r_{\cos})\bmod 2\pi\big),\qquad R=\lVert\bar r\rVert
```

**Readiness.** Occurrence forecasts need at least 7 known days. Timing forecasts also need at least 5 occurrence times. These thresholds are design assumptions to be tested.

**Output.** For each pattern: behavior, subset of days, N, n, probability, μ, R and readiness. A low R signals spread or several modes, so it must not be presented as one typical time.

## 5. Stage 2: Assimilation

Assimilation turns recognized patterns into a conclusion in three steps: Collection, Processing and Induction.

### 5.1 Collection

Collection builds the evidence set for one person, behavior, date, task and τ. It admits only:

1. the target behavior’s visible history;
2. the patterns Recognition derived from that history;
3. the target day’s type;
4. for the conditional task, the companion history and today’s companion time.

Nothing received at or after τ may enter.

### 5.2 Processing

Processing passes over the evidence several times. **Each pass tests a different explanation** and yields one candidate conclusion: a probability, a time, or an abstention. Repeating the same calculation on the same data adds no evidence.

| Candidate | Explanation tested | Evidence used |
| --- | --- | --- |
| H1 Usual | The behavior follows its long-run pattern | All earlier days |
| H2 Day type | Weekdays and weekends differ | Earlier days of the target’s type |
| H3 Recent | The routine has changed lately | Last 7 known days for occurrence; last 7 occurrence times for timing |
| H4 Smoothed | Recent days matter gradually more | Times smoothed with α = 0.2; all days for occurrence |
| H5 After companion | Timing follows the companion behavior | Days with both events; conditional task only |

H1 to H3 apply the Recognition formulas to their subset. H4 starts at the first time’s vector and then updates:

```latex
r_t=(1-\alpha)\,r_{t-1}+\alpha\,v(y_t)
```

The state r is stored without normalizing; it is normalized only to read the time.

H5 fits a ridge regression over earlier days with both events. Let \bar\phi be the circular mean companion time of those training days, and let \Delta\phi_k be the companion time’s wrapped difference, in minutes, from \bar\phi (in (−720, 720]); the feature is \Delta h_k=\Delta\phi_k/60 in hours, w is 1 on weekends, and the intercept is not penalized *(proposed: λ = 0.1)*:

```latex
\hat B=\arg\min_B\sum_k\lVert v(y_k)-Bx_k\rVert^2+\lambda\sum_{j\ge1}\lVert B_j\rVert^2,\qquad x_k=(1,\Delta h_k,w_k)
```

The predicted time is the direction of the fitted vector for the target day, evaluated at \Delta h = (\phi_{\text{today}}-\bar\phi)_{\text{wrapped}}/60. H5 estimates occurrence from earlier days with a companion event. Rev 2 used x_k=(1,\cos\phi_k,\sin\phi_k,w_k) with λ=1; rev 3 replaces the cos/sin pair with the centered wrapped difference in hours and lowers λ to 0.1.

*(proposed)* A candidate is active for occurrence with at least 3 known days in its subset. A candidate is active for timing only if it has at least 3 occurrence times, **R ≥ 0.5 and nR² ≥ 3**, where n is the number of timing observations used by that candidate and R is its resultant length. For H1–H3, R and n are the circular concentration and count of that candidate’s occurrence times. For H4, R is the resultant length of the smoothed state vector and n is the count of occurrence times smoothed. For H5, R is the circular concentration of its training residuals (between each training target time and the fitted prediction at that training row) and n is the number of training days with both events; the fitted prediction vector must also be finite. H5 also needs 5 training days. The nR² ≥ 3 condition rejects concentrated-looking fits built from too few observations.

### 5.3 Induction

Induction weighs the candidate conclusions against their record with this person and selects the best supported one. Weights are kept separately for each person, behavior, task, and for occurrence and timing.

**Loss.** After an outcome is known, each active candidate receives a loss from 0 (exact) to 1 (worst). Here o is 1 if the behavior occurred and 0 if not. Timing is scored only when it occurred.

```latex
\ell^{occ}_i=(q_i-o)^2,\qquad \ell^{time}_i=\frac{d(\mu_i,y)}{720}
```

**Weights.** Among the active candidates A, weight falls exponentially with accumulated relative loss L. Every candidate starts at L = 0 *(proposed: η = 2)*.

```latex
p_i=\frac{e^{-\eta L_i}}{\sum_{j\in A}e^{-\eta L_j}}
```

**Learning.** Each active candidate is compared with the weighted average of the active set. An abstaining candidate is neither rewarded nor penalized.

```latex
L_i\leftarrow L_i+\ell_i-\sum_{j\in A}p_j\,\ell_j\qquad(i\in A)
```

**Selection.** The time is the conclusion of the timing candidate with the greatest weight; ties go to the lowest number. The others are kept as alternatives. Times are not averaged, because an average of two real routines can fall where neither occurs. **Occurrence probability** is the Induction-weighted average of the active occurrence candidates:

```latex
\hat q=\sum_{i\in A_{\text{occ}}}p_i\,q_i
```

where p_i are the occurrence weights above and A_occ is the active occurrence set. `selected_occurrence` remains the highest-weight candidate for the record; it no longer determines the reported probability by itself. If the active occurrence set is empty, or any weight or probability is not finite, the probability is withheld.

**Interval.** *(proposed)* Once the selected timing candidate has at least 10 past walk-forward timing errors (its circular distances d(μ_i, y) on earlier days when it was active and the outcome was known, recorded before this forecast’s τ), the forecast interval is the selected time plus or minus the 80th percentile (nearest rank) of those errors. Until it has 10 such errors, use the revision 2 method: the 80th percentile of the distances between that candidate’s evidence and its time (for H5, its training residuals). Coverage must be measured, not assumed.

**Abstention.** If readiness is not met, or no candidate is active, record the reason and give no value.

A weight ranks candidates. It is not the probability that a candidate is correct. This weighting follows established methods for combining forecasters \[1\]\[2\] and is not claimed as new.

### 5.4 Learning from the user’s selections

In a later version, the user may be shown candidate conclusions and pick one. Each pick will be stored with what was shown and when. Picks will be counted separately from accuracy weights, because a preferred answer may differ from what happens. Seeing a suggestion may also change behavior. Picks will influence selection only after a study supports it. v0.1 shows nothing and collects no picks.

## 6. Stage 3: Retention

Retention stores what was observed and concluded, and recalls it whenever needed.

**Store.** The event log, forecast records, any user picks and the specification versions are permanent records. Counts, time states and Induction losses are derived from them and can be rebuilt.

**Recall.** For a person, behavior, task and τ, recall returns the visible history, patterns, candidate weights and past forecasts. The same request returns the same result.

**Update.**

| Day’s status | Occurrence | Timing |
| --- | --- | --- |
| occurred | Updates | Updates |
| did\_not\_occur | Updates | Unchanged |
| unobserved | Unchanged | Unchanged |

**Forget.** H3 and H4 give recent behavior more influence without erasing the log. Deleting a person removes their records and everything derived from them.

## 7. Replay procedure

Each forecast is computed as if no later information existed.

1. Fix the specification version and τ.
2. For each earlier day in date order, rebuild the candidate conclusions using only what was visible at that day’s own issue time.
3. Score them against outcomes visible at τ, and update L. Skip the loss update for a past day if the target occurred before that day’s own issue time, even if the outcome was logged later; such a day is excluded from scoring rather than learned from.
4. Build today’s evidence set with Collection.
5. Run Processing, then Induction.
6. Write the forecast record.

Late logs, corrections and deletions are handled by replaying. Issued forecast records are not changed.

## 8. Evaluation

| Measure | Definition |
| --- | --- |
| Timing error | Median and mean of d(predicted, actual), in minutes |
| Occurrence accuracy | Brier score \[3\] and calibration |
| Interval coverage | Share of actual times inside the 80% interval |
| Forecast coverage | Share of eligible forecasts not abstained |

The primary comparison is Induction against H1 alone, on days where both forecast, for timing error and Brier score. Further baselines are a 7-calendar-day window, H4 alone, and an equal-weight average of the candidates. The best single candidate chosen afterwards is a diagnostic only.

Settings are fixed on synthetic data and locked before real data. No setting is tuned on test days. Synthetic scenarios cover a stable routine, weekday and weekend differences, a sudden shift, gradual drift, two time modes, missing logs, midnight crossing, companion dependence and no pattern at all.

**Reporting (rev 3).** Every scenario/task reports two explicitly separated day-set conventions:

1. *Common-day sets:* as above, all six universal methods must emit the quantity being compared (Brier, a time, or an interval) on that day; H5 is scored on its own active subset of those exact days with Induction re-scored on the identical paired subset.
2. *Own-forecast days:* each method is scored on all occurred days with a known minute where **that method itself** emitted a time (and, for coverage/width, an interval), with day counts printed.

Both conventions report the **share of days answered**: the share of eligible scored days on which the method emitted a probability, a time, or both, alongside the abstention counts. The two conventions are never mixed in one denominator.

### 8.1 Revision 3 success criteria

Fixed in writing before any revision 3 run. Evaluated on the reserved test seeds 101..=140, once, with revision 2 and revision 3 side by side under default settings, the same synthetic logs, and the same skip rule; development seeds 1..=40 are used only to catch implementation bugs, never to adjust the rules. Every miss is reported; no engine or spec change is made to improve results.

| # | Criterion | Decision rule |
| --- | --- | --- |
| 1 | `no_pattern`: Induction gives a time on under 10% of days | Rev 3 timing answered share over eligible scored days < 0.10, in both tasks separately. |
| 2 | `stable_routine`, `sudden_shift`, `gradual_drift`: coverage 75–85% | Rev 3 Induction interval coverage on its own forecast occurred days within [0.75, 0.85] inclusive, in both tasks separately; common-day coverage reported alongside. |
| 3 | Brier within 0.001 of H1, or better, in every scenario | Rev 3 Induction common-day Brier ≤ H1 common-day Brier + 0.001 in every scenario/task block; own-forecast Brier reported alongside. |
| 4 | Weekend, shift and drift timing no more than 2 min worse than now, with at least 95% of the current days answered | For `weekday_weekend_differences`, `sudden_shift` and `gradual_drift`: mean timing error on days where both rev 2 and rev 3 emitted a time satisfies rev3 − rev2 ≤ +2.0 min, and rev 3’s count of days with a timing forecast is ≥ 0.95 × rev 2’s count over the identical eligible scored days, in both tasks separately. |

Aggregation: each criterion is evaluated per scenario and task separately, pooling all comparable days across the 40 test seeds (coverage = summed hits / summed coverage days; Brier = mean per-day squared error; answered share = summed answered days / summed eligible days; timing difference = mean over paired days of rev3 error − rev2 error). Per-seed spread is reported alongside.

These criteria are falsifiable checks on synthetic data only. Passing them does not validate P-RAR for people.

## 9. Conformance tests

An implementation conforms only if all of these pass.

1. Records received at or after τ do not change the forecast.
2. A later correction does not alter an issued forecast.
3. A day-ahead forecast ignores everything about the target day.
4. Shuffling the input log changes nothing.
5. An unobserved day changes no state.
6. did\_not\_occur changes occurrence but not timing.
7. d(23:59, 00:01) equals 2.
8. Active candidate weights sum to 1.
9. Identical candidates keep equal weights.
10. An abstaining candidate’s loss is unchanged.
11. The same log and version give identical output.
12. Deleting a person leaves no record or derived result.

## 10. Limitations

- Short histories give weak estimates, and Induction will separate candidates slowly.
- Selecting one of several candidates adds ways to fit noise. It may do no better than H1.
- Self-reported logs may be late, missing or wrong, and missing days may not be random.
- Results on synthetic data say nothing about performance for people.

## 11. Decisions needed before freezing

| Question | Recommendation |
| --- | --- |
| Add Induction and five candidates to v0.1, beyond the Foundation’s single conditional model? | Yes, with H1 as the test it must beat |
| Routines that cross midnight split across two days | Use pilot behaviors away from midnight |
| η, λ, minimum vector length and counts | Set on synthetic data, then lock |
| Should occurrence estimates decay under H4? | No, so only timing differs |
| Which behaviors, and which is the companion | Decide from the Experimental Protocol |
| Differences from the Protocol and Roadmap | Reconcile before freezing |

## 12. Revision log

| Version | Date | Changes |
| --- | --- | --- |
| `prar-v0.1-draft-rev2` | 30 December 2026 | Five candidates H1–H5, Induction weights, λ=1, evidence-percentile intervals, skip rule, evaluation protocol. |
| `prar-v0.1-draft-rev3` | 31 December 2026 | (1) Candidate timing gate R ≥ 0.5 and nR² ≥ 3. (2) H5 companion feature = wrapped difference in hours from training mean, λ=0.1. (3) Occurrence probability = Induction-weighted average of active candidates; time still the selected candidate’s. (4) Interval = 80th percentile of the selected candidate’s past walk-forward errors once it has 10, else the rev 2 evidence method. (5) Report common-day and own-forecast days with share of days answered; §8.1 fixes success criteria before testing. |

## References

1. Freund and Schapire (1997), A decision-theoretic generalization of on-line learning and an application to boosting.
2. Freund, Schapire, Singer and Warmuth (1997), Using and combining predictors that specialize.
3. Brier (1950), Verification of forecasts expressed in terms of probability.
