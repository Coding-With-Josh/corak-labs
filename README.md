# Corak Labs

Corak Labs is an AI research lab building systems that recognize, understand, and remember patterns in human behavior. This repo currently holds the marketing site, early P-RAR research scaffolding, supporting research docs, and a vendored animation starter pack.

## What's in this repo

- `web/` — the Corak Labs website (Next.js App Router). This is the only built, runnable app in the repo today.
- `core/` — Rust workspace scaffolding for P-RAR research code (`prar-core` library + `prar-bench` benchmark binary). See `core/README.md`.
- `ext-docs/` — P-RAR research artifacts (technical foundation, protocol, roadmap, gap/positioning), branding notes, and working conversation logs.
- `annnimate-starter-pack/` — vendored Annnimate component source files (JSX/Vue/HTML/CSS examples). Two components from this pack were adapted into the website (`floating-navbar`, `process-rail`).

## Website (`web/`)

The site is a static marketing/presentation app built with Next.js 16, React 19, Tailwind CSS 4, and GSAP.

Routes currently present:

- `/` — landing page (hero, goal, and "how it works" sections).
- `/corak-rex` — Corak Rex page shell (content placeholder).
- `/research` — research page shell (content placeholder).
- `/about` — about page shell (content placeholder).
- `/privacy-policy` — privacy policy page shell (content placeholder).
- `/getrex` — waitlist confirmation page.

### Run locally

From the repo root:

- `cd web`
- `pnpm install`
- `pnpm dev`

Other scripts: `pnpm build`, `pnpm start`, `pnpm lint`.

## P-RAR / core status

P-RAR (Recognition, Assimilation, Retention) is the proposed research framework described in `ext-docs/`. The docs define it as a testable personalized forecasting process, but they also state that P-RAR has not been implemented or validated.

Current spec draft: `ext-docs/P-RAR Specification v0.1.md` (draft rev 2, 2026-12-30; not frozen, not validated, not yet reconciled with the Experimental Protocol). It expands Assimilation into **Collection, Processing, and Induction** (H1–H5 candidates; Induction selects by record). Induction expands the earlier single-model plan; learning from user selections is specified but not active in v0.1.

The `core/v1` Cargo workspace is currently a placeholder:

- `prar-core` has an empty `lib.rs`.
- `prar-bench` has a placeholder `main.rs`.

The research roadmap's next technical milestone is a protocol-ready v0.1 spec plus a no-leakage forecast benchmark before any participant pilot.

## Notes

- The web app currently has no API routes, server actions, database, or auth flow in `web/src`.
- Some page routes are intentional content shells and still need supplied copy.
- `web/AGENTS.md` contains local Next.js/agent working notes for the web package.
