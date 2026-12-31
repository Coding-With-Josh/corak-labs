# P-RAR v0.1 Specification: Data Model and Forecast Rules

Corak Labs · Draft, revision 2 · 30 December 2026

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

H5 fits a ridge regression over earlier days, where φ is the companion’s angle, w is 1 on weekends, and the intercept is not penalized *(proposed: λ = 1)*:

```latex
\hat B=\arg\min_B\sum_k\lVert v(y_k)-Bx_k\rVert^2+\lambda\sum_{j\ge1}\lVert B_j\rVert^2,\qquad x_k=(1,\cos\phi_k,\sin\phi_k,w_k)
```

The predicted time is the direction of the fitted vector for the target day. H5 estimates occurrence from earlier days with a companion event.

*(proposed)* A candidate is active for occurrence with at least 3 known days in its subset. It is active for timing with at least 3 occurrence times and a vector length of at least 0.5. H5 also needs 5 training days.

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

**Selection.** The forecast is the conclusion of the candidate with the greatest weight; ties go to the lowest number. The others are kept as alternatives. Times are not averaged, because an average of two real routines can fall where neither occurs.

**Interval.** *(proposed)* The selected time plus or minus the 80th percentile (nearest rank) of the distances between that candidate’s evidence and its time. For H5, use its training residuals. Coverage must be measured, not assumed.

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

## References

1. Freund and Schapire (1997), A decision-theoretic generalization of on-line learning and an application to boosting.
2. Freund, Schapire, Singer and Warmuth (1997), Using and combining predictors that specialize.
3. Brier (1950), Verification of forecasts expressed in terms of probability.
