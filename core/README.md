# Core

This directory is the Rust side of the Corak Labs repo: the intended home for a P-RAR (Pattern Recognition, Assimilation, Retention) research implementation. It is early scaffolding, not a working model.

## Status

- `core/v1/` is a Cargo workspace (`resolver = "2"`, Rust edition 2024, `publish = false`).
- `core/v1/crates/prar-core` (`prar-core`) is an empty library crate: no dependencies, and `src/lib.rs` is currently empty.
- `core/v1/crates/prar-bench` (`prar-bench`) is a binary crate that depends on `prar-core`; `src/main.rs` is a placeholder.
- There is no implemented P-RAR algorithm, dataset pipeline, or benchmark yet.

The research docs in this repo are explicit that P-RAR has not been implemented or validated. Treat this workspace as the place to implement the specs, not as evidence of a finished method.

## Layout

- `core/v1/Cargo.toml` — workspace root/manifest.
- `core/v1/crates/prar-core/` — library crate for P-RAR logic (observation handling, recognition, assimilation, retention, evaluation primitives).
- `core/v1/crates/prar-bench/` — binary crate for benchmark/evaluation runs.

## Research context

P-RAR is defined in the repo's research docs as a three-stage personalized forecasting process:

- **Recognition** — identify recurring behavioral patterns in observed data.
- **Assimilation** — estimate contextual / cross-behavior relationships that may improve predictions.
- **Retention** — preserve and update learned quantities as new observations arrive.

The current target is event-occurrence and event-time prediction (not psychological habit strength). The roadmap's next milestone is a protocol-ready v0.1 specification plus a no-leakage forecast benchmark before any participant pilot.

Relevant docs (from repo root):

- `ext-docs/P-RAR Technical Foundation v0.1.md` — definitions, observation model, stage candidates, and v0.1 implementation boundary.
- `ext-docs/P-RAR Experimental Protocol v0.1.md` — study/protocol design.
- `ext-docs/P-RAR Research Roadmap.md` — sequencing, decision gates, and what not to build yet.
- `ext-docs/P-RAR Research Gap and Positioning.md` — positioning against prior work.

## Working here

Run Cargo commands from the workspace root:

- `cd core/v1`
- `cargo check` — type-check the workspace.
- `cargo test` — run tests (none yet).
- `cargo run -p prar-bench` — run the benchmark binary (placeholder).

Add new implementation code under `core/v1/crates/prar-core/src/` and keep benchmark/evaluation entry points in `core/v1/crates/prar-bench/`.
