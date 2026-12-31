# P-RAR v0.1 Build Plan

Source spec: `ext-docs/P-RAR Specification v0.1.md` (draft rev 2, 2026-12-30). This is a working checklist, not a frozen/validated claim.

## Rules (apply to every phase)

- [ ] No forecast may use information received at or after its issue time (`recorded_at < τ` only).
- [ ] Synthetic data only. No participants or real user data.
- [ ] Don't tune on test days or change the spec to improve results.
- [ ] Keep "(proposed)" values configurable and versioned (do not hardcode as fixed truth).
- [ ] Never describe P-RAR as validated or novel.
- [ ] Ask before adding dependencies.
- [ ] Open decisions in spec section 11 are the owner's. If one blocks work, stop and ask.

## Open decisions to confirm before blocked work (spec §11)

- [x] Confirm Q1: add Induction + 5 candidates (H1–H5) to v0.1, with H1 as the test Induction must beat. (approved)
- [x] Confirm/configure proposed defaults (keep configurable + versioned): (approved "defaults ok"; implemented as configurable defaults)
  - [x] `η = 2` (Induction learning rate)
  - [x] `λ = 1` (H5 ridge penalty; intercept not penalized)
  - [x] `α = 0.2` (H4 smoothing)
  - [x] Beta prior `a = b = 1`
  - [x] Readiness: occurrence >= 7 known days; timing >= 5 occurrence times
  - [x] Candidate activation (proposed): occurrence >= 3 known days; timing >= 3 occurrence times and `R >= 0.5`; H5 needs 5 training days
  - [x] Interval: selected time ± 80th percentile (nearest rank) of selected candidate evidence distances (H5 uses training residuals)
  - [x] Day-ahead `τ = 00:00` local on target day (caller supplies τ; visibility/day filter enforces rule)
  - [x] Conditional `τ = recorded_at + 1s` after companion record received; score only if target had not occurred by `τ` (enforced)
  - [x] One outcome per day: first occurrence (configurable)
  - [x] Weekend = Saturday/Sunday
- [x] Confirm synthetic-data handling for midnight-crossing routines: avoid except dedicated midnight-crossing scenario. (approved)
- [x] Confirm dependency policy (default: none/std-only unless approved). (approved std-only; none added)

## Phase 1 — Docs (STOP for approval after this phase)

### 1.1 Read and audit

- [x] Read `README.md`.
- [x] Read `core/README.md`.
- [x] Read everything in `ext-docs/`.
- [x] Read everything in `handover/`.
- [x] List every conflict between the attached spec and existing docs (before editing).
- [x] Call out conflicts explicitly for: `ext-docs/P-RAR Experimental Protocol v0.1.md`.
- [x] Call out conflicts explicitly for: `ext-docs/P-RAR Technical Foundation v0.1.md`.
- [x] Call out conflicts explicitly for: `ext-docs/P-RAR Research Roadmap.md`.
- [x] Do not resolve conflicts silently.

### 1.2 Add the spec

- [x] Create/add `ext-docs/P-RAR Specification v0.1.md` with the attached spec content.
- [x] Preserve spec status text: draft, not frozen, not validated, not yet reconciled with the Experimental Protocol.

### 1.3 Update existing docs to match spec

- [x] Update `ext-docs/P-RAR Technical Foundation v0.1.md`.
  - [x] Add short revision note (date + what changed).
  - [x] Align Assimilation to 3-stage form: Collection / Processing / Induction (keep name "Induction").
  - [x] Note that Induction expands the earlier single-model plan.
  - [x] Align Recognition/Retention/data-model/visibility/replay details to spec where needed.
  - [x] Keep existing content and history; do not delete historical context without labeling.
- [x] Update `ext-docs/P-RAR Experimental Protocol v0.1.md`.
  - [x] Add short revision note.
  - [x] Reconcile baselines/ablations/evaluation with spec (Induction vs H1 primary; 7-day window, H4 alone, equal-weight average).
  - [x] Align data/forecast-timing rules with spec visibility and conditional-eligibility rules.
  - [x] Keep feasibility/ethics/participant-safety content intact.
- [x] Update `ext-docs/P-RAR Research Roadmap.md`.
  - [x] Add short revision note.
  - [x] Update milestones/gates to include spec conformance tests and Induction/H1–H5 candidate structure.
  - [x] Keep "freeze protocol-ready v0.1 spec + no-leakage benchmark" as milestone (not marked complete).
  - [x] Note Induction expands the earlier single-model plan.
- [x] Update `ext-docs/P-RAR Research Gap and Positioning.md`.
  - [x] Add short revision note.
  - [x] Align terminology (Assimilation includes Collection/Processing/Induction; 80/20 remains known EMA form).
  - [x] Preserve positioning cautions (not novel/validated/causal claim).
- [x] Update `README.md`.
  - [x] Point to `ext-docs/P-RAR Specification v0.1.md`.
  - [x] Reflect 3-stage Assimilation / Induction expansion accurately.
  - [x] Keep "not implemented or validated" status.
- [x] Update `core/README.md`.
  - [x] Point to spec and clarify current engine target.
  - [x] Reflect 3-stage Assimilation / Induction expansion accurately.
  - [x] Keep "scaffolding / not working model" status.
- [x] Leave `handover/1.md` unchanged (historical). Add new handover only if requested.

### 1.4 Phase 1 stop gate

- [x] Show conflicts and doc changes.
- [x] Wait for owner approval before Phase 2. (approved; Phase 2 executed)

## Phase 2 — Engine (`core/v1/crates/prar-core`) (STOP after test results)

### 2.1 Setup / constraints

- [x] Confirm Rust workspace target: `core/v1` (edition 2024, `prar-core` + `prar-bench`).
- [x] Inspect `core/v1/crates/prar-core/src/lib.rs`; if code exists, build on it (was empty).
- [x] Ask before adding dependencies.
- [x] Keep proposed values configurable and versioned.

### 2.2 Data model and visibility (spec §2, §7)

- [x] Implement event record types (`record_id`, person, behavior, local_date, status, local_minute, occurred_at, timezone, recorded_at, source).
- [x] Enforce/represent status rules: `occurred`, `did_not_occur`, `unobserved`.
- [x] Represent correction as a new record (append-only log).
- [x] Implement "current record" selection by greatest (`recorded_at`, `record_id`) per person/behavior/date.
- [x] Implement visibility rule `V(τ)`: only records with `recorded_at < τ`.
- [x] Implement day-ahead issue time rule (`τ = 00:00` local target day, proposed/configurable).
- [x] Implement conditional issue time rule (`τ = recorded_at + 1s` after companion received, proposed/configurable).
- [x] Enforce conditional eligibility: score only if target had not occurred by `τ`; no companion event => no conditional forecast.
- [x] Implement forecast record (written when issued, never revised) with candidates, weights, selected candidate, outputs/abstention reasons, evidence counts, spec version.

### 2.3 Recognition (spec §4)

- [x] Implement occurrence posterior/counts over known days (`N`, `n`) with Beta prior (configurable, default `a=b=1`).
- [x] Exclude `unobserved` days from occurrence/timing evidence.
- [x] Implement circular time vector mapping (`v(y)`, `θ = 2πy/1440`).
- [x] Implement mean vector / typical time `μ` / concentration `R`.
- [x] Implement readiness checks (occurrence >= 7 known days; timing >= 5 occurrence times; configurable).
- [x] Output pattern fields: behavior, subset, `N`, `n`, probability, `μ`, `R`, readiness.
- [x] Ensure low `R` is represented as spread/multimodal risk (not presented as one typical time).

### 2.4 Assimilation — Collection (spec §5.1)

- [x] Build evidence set per person/behavior/date/task/`τ`.
- [x] Admit only: target visible history, Recognition patterns from that history, target day type, and (conditional only) companion history + today's companion time.
- [x] Reject anything received at/after `τ`.

### 2.5 Assimilation — Processing / candidates H1–H5 (spec §5.2)

- [x] Implement candidate result shape (probability, time, or abstention; active/inactive reason).
- [x] H1 Usual: all earlier days (Recognition formulas on full eligible subset).
- [x] H2 Day type: earlier days matching target day type (weekday/weekend, configurable weekend rule).
- [x] H3 Recent: last 7 known days for occurrence; last 7 occurrence times for timing.
- [x] H4 Smoothed: time vector smoothing `r_t = (1-α) r_{t-1} + α v(y_t)`, `α` configurable (default 0.2); store unnormalized state; normalize only to read time; occurrence uses all days (no decay).
- [x] H5 After companion (conditional task only): ridge regression over earlier days with both events; features `x=(1, cosφ, sinφ, w)`; intercept not penalized; `λ` configurable (default 1).
- [x] H5 prediction: direction of fitted vector for target day.
- [x] H5 occurrence: estimate from earlier days with a companion event.
- [x] Implement activation gates (configurable): occurrence >= 3 known days; timing >= 3 occurrence times and vector length >= 0.5; H5 needs 5 training days.
- [x] Ensure each candidate tests a different explanation (no duplicate-pass logic).

### 2.6 Assimilation — Induction (spec §5.3)

- [x] Keep weights/losses separately per person, behavior, task, and for occurrence vs timing.
- [x] Implement loss functions: `ℓ_occ = (q_i - o)^2`; `ℓ_time = d(μ_i, y) / 720` (timing only when occurred).
- [x] Initialize every candidate loss `L = 0`.
- [x] Implement active-set softmax weights `p_i = exp(-η L_i) / Σ exp(-η L_j)`.
- [x] Update losses only for active candidates: `L_i <- L_i + ℓ_i - Σ p_j ℓ_j`.
- [x] Ensure abstaining candidates are neither rewarded nor penalized.
- [x] Select candidate with greatest weight; tie -> lowest candidate number.
- [x] Keep alternatives (do not discard non-selected active candidates).
- [x] Do not average times across candidates.
- [x] Implement interval: selected time ± 80th percentile (nearest rank) of distances between selected candidate's evidence and its time; H5 uses training residuals.
- [x] Implement abstention when readiness not met or no candidate active (record reason).

### 2.7 Retention and replay (spec §6, §7)

- [x] Store/represent permanent records: event log, forecast records, user picks (placeholder/not active), spec versions.
- [x] Make derived state rebuildable from records (counts, time states, Induction losses).
- [x] Implement recall for person/behavior/task/`τ` returning visible history, patterns, candidate weights, past forecasts.
- [x] Ensure same recall request returns same result.
- [x] Apply update table: occurred -> update occurrence+timing; did_not_occur -> update occurrence only; unobserved -> no state change.
- [x] Support forget/delete: deleting a person removes records and derived results.
- [x] Implement replay procedure (spec §7 steps 1–6) in order.
- [x] Ensure late logs/corrections/deletions handled by replay; issued forecast records not changed.

### 2.8 Conformance tests (spec §9, all required)

- [x] Test 1: records received at or after `τ` do not change the forecast.
- [x] Test 2: a later correction does not alter an issued forecast.
- [x] Test 3: a day-ahead forecast ignores everything about the target day.
- [x] Test 4: shuffling the input log changes nothing.
- [x] Test 5: an unobserved day changes no state.
- [x] Test 6: `did_not_occur` changes occurrence but not timing.
- [x] Test 7: `d(23:59, 00:01) == 2`.
- [x] Test 8: active candidate weights sum to 1.
- [x] Test 9: identical candidates keep equal weights.
- [x] Test 10: an abstaining candidate's loss is unchanged.
- [x] Test 11: same log and version give identical output.
- [x] Test 12: deleting a person leaves no record or derived result.

### 2.9 Phase 2 stop gate

- [x] Run `cargo check` from `core/v1`.
- [x] Run `cargo test` from `core/v1`.
- [x] Report test results (pass/fail, counts, any failures).
- [ ] STOP and wait before Phase 3.

## Phase 3 — Benchmark (`core/v1/crates/prar-bench`) (after Phase 2 approval)

### 3.1 Setup

- [ ] Confirm `prar-bench` depends on `prar-core`.
- [ ] Ask before adding dependencies.
- [ ] Keep benchmark deterministic (seeded).

### 3.2 Synthetic data (spec §8)

- [ ] Build seeded synthetic generator(s) with explicit scenario labels.
- [ ] Scenario: stable routine.
- [ ] Scenario: weekday and weekend differences.
- [ ] Scenario: sudden shift.
- [ ] Scenario: gradual drift.
- [ ] Scenario: two time modes.
- [ ] Scenario: missing logs.
- [ ] Scenario: midnight crossing.
- [ ] Scenario: companion dependence.
- [ ] Scenario: no pattern at all.
- [ ] Ensure synthetic data only (no real/user data).

### 3.3 Walk-forward evaluation

- [ ] Implement walk-forward replay/evaluation (no future leakage).
- [ ] Compare Induction with H1 (primary) on same days where both forecast.
- [ ] Compare Induction with 7-day window on same days.
- [ ] Compare Induction with H4 alone on same days.
- [ ] Compare Induction with equal-weight average of candidates on same days.
- [ ] Do not tune on test days.
- [ ] Do not select best single candidate after the fact except as diagnostic (clearly labeled).

### 3.4 Reporting

- [ ] Report timing error (median and mean of `d(predicted, actual)` minutes).
- [ ] Report Brier score (and calibration where feasible).
- [ ] Report 80% interval coverage.
- [ ] Report abstention/forecast coverage rate.
- [ ] Include cases where Induction does worse (not only wins).
- [ ] Label synthetic results as simulations, not evidence of user performance.

### 3.5 Phase 3 stop gate

- [ ] Run `cargo check` from `core/v1`.
- [ ] Run `cargo test` from `core/v1`.
- [ ] Run benchmark command (`cargo run -p prar-bench`) and capture/report output summary.
- [ ] Report results and any blockers/open §11 decisions encountered.

## Final handoff checklist

- [ ] Confirm no docs claim P-RAR is validated or novel.
- [ ] Confirm spec status remains draft/not frozen/not reconciled where stated.
- [ ] Confirm all proposed values remain configurable/versioned.
- [ ] Confirm no real user/participant data was used.
- [ ] Summarize what was done, what passed, and what remains blocked by owner decisions.
