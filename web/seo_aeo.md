# SEO / AEO audit — Corak Labs website

Audit date: 2026-12-26
Scope: `web/` (Next.js App Router codebase, `next@16.4.6`, React 19). This is a code-level audit; Vercel dashboard settings, live redirect behavior, Search Console, and real crawl/index status are not verifiable from this repo.

## Snapshot

- Domain (in code): `https://coraklabs.com` (`web/src/lib/site.ts`)
- Brand/site name: `Corak Labs`
- Default title: `Corak Labs: Pattern Recognition for AI`
- Stack signals relevant to SEO: Next.js App Router metadata API, static prerendered routes (`pnpm build` shows static routes), local fonts with `display: swap`, Vercel Analytics + Speed Insights wired in root layout.
- Main AEO surface today: Organization/WebSite JSON-LD, clear homepage H1/description, and crawlable static HTML. No FAQ/Article/Product schema, no `llms.txt`.

## What is working

### Global metadata (`web/src/app/layout.tsx`)
- `metadataBase` is set to `https://coraklabs.com`.
- Title template is set: default `Corak Labs: Pattern Recognition for AI`, template `%s | Corak Labs`.
- Global `description` is set.
- Canonical is set globally to `/` (resolved against `metadataBase`).
- Open Graph defaults are set: `siteName`, `type: website`, `locale: en_US`, default image `/og.png` (1200x630, alt "Corak Labs social preview").
- Twitter defaults are set: `summary_large_image`, `site: @coraklabs`, image `/og.png`.
- Robots metadata allows indexing/following (`index: true`, `follow: true`).
- `lang="en"` on `<html>`.
- Favicon is declared (`/favicon.ico`) and present.

### Structured data (AEO/SEO)
- JSON-LD is injected in root layout as `Organization` + `WebSite`:
  - Organization: name, url, logo (`https://coraklabs.com/logo.svg`), description, `sameAs` (`https://x.com/coraklabs`).
  - WebSite: name, url.
- JSON-LD is serialized with `<` escaped as `\u003c` before `dangerouslySetInnerHTML` (safe script embedding practice).

### Crawl/index controls
- `web/src/app/robots.ts` allows all user agents (`*`) for `/` and explicitly allows `GPTBot`, `ClaudeBot`, `PerplexityBot`, `Google-Extended`.
- Robots references sitemap at `https://coraklabs.com/sitemap.xml`.
- `web/src/app/sitemap.ts` includes: `/`, `/corak-rex`, `/company`, `/research`, `/about`, `/privacy-policy`, `/getrex`.
- No `noindex` page is defined in code.

### Per-page metadata coverage
- `/` (`web/src/app/page.tsx`): absolute title (`siteTitle`), custom description, canonical `/`.
- `/company` (`web/src/app/company/page.tsx`): title `Company`, custom description, canonical `/company`.
- `/research` (`web/src/app/research/page.tsx`): title `Research`, custom description, canonical `/research`.
- `/about` (`web/src/app/about/page.tsx`): title `About`, custom description, canonical `/about`.
- `/corak-rex` (`web/src/app/corak-rex/page.tsx`): title `Corak Rex`, custom description, canonical `/corak-rex`.
- `/privacy-policy` (`web/src/app/privacy-policy/page.tsx`): title `Privacy Policy`, custom description, canonical `/privacy-policy`.
- `/getrex` (`web/src/app/getrex/page.tsx`): title `Join the Waitlist`, custom description, canonical `/getrex`.
- `/brand` (`web/src/app/brand/page.tsx`): title `Brand assets`, custom description, canonical `/brand`.

### Content / semantics signals observed
- Home has one clear H1: "A new intelligence model for AI" (`web/src/components/sections/hero.tsx`), with supporting descriptive paragraph.
- Company page has a clear H1 and substantive company/founder/founded/location/contact content (`web/src/app/company/page.tsx`).
- Research page has a topical H1 and research-focus statement (`web/src/app/research/page.tsx`).
- Brand page has an H1 and descriptive copy plus downloadable brand assets (`web/src/app/brand/page.tsx`).
- Internal navigation exists via Navbar/Footer/Mobile menu to Research, Company, Privacy Policy, Brand assets (and mailto CTA). Footer also exposes social profiles.
- Images generally use `next/image`; decorative art images use empty alt (`alt=""`) in several places, which is appropriate when decorative.
- Root layout uses local fonts with `display: swap` and fallback/adjustment settings (CLS/LCP-conscious).

### Technical/performance signals (indirect SEO)
- `cacheComponents: true`, React compiler enabled, Turbopack CSS rule configured (`web/next.config.ts`).
- Vercel Analytics and Speed Insights are mounted in root layout for all routes.
- Lenis smooth scroll is gated behind `prefers-reduced-motion: reduce` check.
- Static generation succeeds for all current routes (`/`, `/about`, `/brand`, `/company`, `/corak-rex`, `/getrex`, `/privacy-policy`, `/research`, `/robots.txt`, `/sitemap.xml`).

## Issues and gaps (priority order)

### High priority

1. **Thin/placeholder pages are indexable.**
   - `/about`, `/privacy-policy`, and `/corak-rex` contain only an H1 and an empty content section (`min-h-[60vh]` placeholder). They are in the sitemap and indexable.
   - Impact: thin content can weaken site quality signals and creates poor landing pages for branded/product queries.
   - Action: publish real copy, or set `robots: { index: false, follow: true }` temporarily until content is ready (and remove from sitemap while noindex).

2. **`/getrex` is indexed and in sitemap but behaves like a post-conversion/thanks page.**
   - Title is "Join the Waitlist" but content says "Thanks for joining the waitlist..." and canonical is `/getrex`.
   - It also includes "Download now" and "Source code" buttons with no links/actions.
   - Impact: confusing search intent match; users landing from search may see a dead-end/incorrect state.
   - Action: either make it a real waitlist landing page with working CTAs, or noindex it and keep it out of sitemap.

3. **Brand page is missing from sitemap.**
   - `/brand` exists, has metadata/canonical, and is linked from footer, but is not listed in `web/src/app/sitemap.ts`.
   - Impact: weaker discovery signal for a real indexable page.
   - Action: add `"/brand"` to sitemap routes.

4. **Canonical/host consistency needs verification outside code.**
   - Code uses `https://coraklabs.com` everywhere. Prior project context notes `coraklabs.com` 308-redirects to `www.coraklabs.com`.
   - Impact: if live host/canonical mismatch exists, it splits canonical signals and can confuse crawlers.
   - Action: verify Vercel/domain settings. Pick one primary host (apex or www) and make `siteUrl`, canonicals, sitemap, robots, OG URLs, and 308 redirects all match it.

5. **Privacy policy is placeholder but analytics are live in code.**
   - Root layout mounts Vercel Analytics and Speed Insights. `/privacy-policy` is still placeholder content.
   - Impact: compliance/trust risk; also weak E-E-A-T trust signal.
   - Action: publish actual privacy policy covering site analytics, waitlist/newsletter data handling, Resend, and contact channel.

### Medium priority

6. **Only basic structured data (Organization/WebSite).**
   - No `WebPage`/`AboutPage`/`ContactPage`/`BreadcrumbList` schema. No `Article`/`TechArticle` schema for research releases (none published yet). No `FAQPage`.
   - Impact: limits rich-result/AEO eligibility.
   - Action: add page-appropriate JSON-LD (at least Organization + WebSite + WebPage; add AboutPage/ContactPoint on company/contact surfaces; add Article schema when releases go live).

7. **AEO surfaces are thin.**
   - No `llms.txt` / `llms-full.txt`. No FAQ content. No concise Q&A blocks for common queries ("What is Corak Labs?", "What is P-RAR?", "Is Corak Rex available?").
   - Impact: answer engines have less structured, citable context.
   - Action: add an AEO-friendly facts/FAQ section (or `/faq`) with clear, factual answers; consider `public/llms.txt` with canonical company facts and key URLs.

8. **Social/profile metadata is incomplete.**
   - JSON-LD `sameAs` only includes X (`https://x.com/coraklabs`). Footer also links LinkedIn and Instagram.
   - Impact: weaker entity reconciliation across platforms.
   - Action: add verified LinkedIn/Instagram profile URLs to `sameAs` (only if canonical/official).

9. **`og.png` is generic and reused everywhere.**
   - A single 1200x630 image is used for all pages.
   - Impact: lower CTR/context in shares; page intent is unclear.
   - Action: keep default for now, but add page-specific OG images for key pages (`/company`, `/research`, `/corak-rex` when real).

10. **Homepage copy mentions "Corak Rex" but there is no dedicated product landing content.**
    - Home description/copy references Corak Rex; `/corak-rex` page is a placeholder.
    - Impact: query mismatch for "Corak Rex" product intent.
    - Action: either publish a real Corak Rex page or reduce product claims until page is ready.

11. **Nav/footer/link consistency gaps.**
    - Navbar links: Research, Company, Privacy Policy. Footer adds Brand assets. Layout contains an unused `navLinks` array (includes About/Corak Rex) that is not rendered.
    - Footer marks every link as `target="_blank"` including internal pages (Research/Company/Privacy Policy/Brand assets) — this is a UX issue and unnecessary.
    - Action: make nav sources consistent; remove dead `navLinks` from layout; only use `target="_blank"` for external links.

### Lower priority / hygiene

12. **No `manifest` / app icons beyond favicon.**
    - No `manifest.ts`/`manifest.webmanifest`, no apple-touch icon metadata.
    - Impact: minor PWA/mobile polish; not core SEO.

13. **No `not-found` page customization.**
    - `/_not-found` is prerendered (default). A branded 404 with internal links helps recovery.

14. **Unused/legacy assets and metadata drift.**
    - `public/` contains template assets (`next.svg`, `vercel.svg`, `file.svg`, `globe.svg`, `window.svg`) and email images not used by site pages.
    - `web/src/lib/site.ts` `siteDescription` mentions "Join the waitlist for Corak Rex" and is used globally; page-specific descriptions sometimes differ in tone.

15. **Accessibility/semantics nits that can affect SEO quality.**
    - Some external links open new tabs (footer) including internal routes.
    - Several sections use decorative images with empty alt correctly, but key brand imagery should be reviewed as content evolves.
    - `/getrex` has two buttons styled as CTAs but no behavior/link.

## AEO readiness (answer engines)

Current state: **basic**.

- Good: clear brand name, explicit homepage H1, plain-language company/research descriptions, Organization/WebSite schema, robots explicitly allows major AI crawlers.
- Missing for stronger AEO: canonical "about" facts block (who/what/where/founded/founder/contact), FAQ schema/content, product/status facts with dates, article schema for research releases, `llms.txt`, and non-placeholder About/Privacy/Rex pages.

Suggested canonical facts to keep consistent everywhere:
- Name: Corak Labs
- What: AI research lab focused on pattern recognition, assimilation and retention for AI / human-behavior patterns
- Founder: Joshua Idele
- Founded: November 2026
- Location: Benin City, Nigeria
- Contact: hello@coraklabs.com
- Socials: X https://x.com/coraklabs, LinkedIn https://www.linkedin.com/coraklabs, Instagram https://www.instagram.com/coraklabs
- Website: https://coraklabs.com (confirm apex vs www as canonical host)

## Route-by-route index recommendation

| Route | In sitemap | Recommended index state | Notes |
|---|---:|---|---|
| `/` | Yes | Index | Primary landing page. |
| `/company` | Yes | Index | Strongest entity/about page right now. |
| `/research` | Yes | Index | Good topical page; add release content/schema when available. |
| `/brand` | No | Index | Add to sitemap. |
| `/about` | Yes | Noindex until real copy (or merge into `/company`) | Currently placeholder/thin. |
| `/privacy-policy` | Yes | Index after real policy is published | Must be real legal/policy content. |
| `/corak-rex` | Yes | Noindex until real product page is published | Currently placeholder/thin. |
| `/getrex` | Yes | Noindex (or convert to real waitlist landing page) | Currently post-signup/thanks state with dead CTAs. |

## Recommended next actions (concrete)

1. Add `/brand` to `web/src/app/sitemap.ts`.
2. Decide canonical host (apex vs www) and align code + Vercel redirect.
3. Publish real `/privacy-policy` copy before/alongside analytics collection disclosure.
4. Either publish real `/about` and `/corak-rex` content or mark them `noindex` and remove from sitemap temporarily.
5. Fix `/getrex`: make it a real waitlist page or make it noindex and non-sitemap.
6. Add `sameAs` entries for LinkedIn/Instagram in JSON-LD (verified URLs only).
7. Add FAQ/AEO block (home or company) answering core entity questions in plain text.
8. Add page-specific JSON-LD where appropriate (`WebPage`/`AboutPage`/`ContactPoint`).
9. Fix footer external-link behavior (`target="_blank"` only for off-site links).
10. Add `public/llms.txt` with canonical facts and key URLs once facts are finalized.

## Evidence (files inspected)

- `web/src/app/layout.tsx`
- `web/src/app/page.tsx`
- `web/src/app/company/page.tsx`
- `web/src/app/research/page.tsx`
- `web/src/app/about/page.tsx`
- `web/src/app/privacy-policy/page.tsx`
- `web/src/app/corak-rex/page.tsx`
- `web/src/app/getrex/page.tsx`
- `web/src/app/brand/page.tsx`
- `web/src/app/robots.ts`
- `web/src/app/sitemap.ts`
- `web/src/lib/site.ts`
- `web/src/components/sections/hero.tsx`
- `web/src/components/sections/navbar.tsx`
- `web/src/components/sections/footer.tsx`
- `web/src/components/sections/brand/brand-kit.tsx`
- `web/src/components/subscribe-form.tsx`
- `web/src/app/actions/subscribe.ts`
- `web/next.config.ts`
- `web/package.json`
- `web/public/` (asset presence)
