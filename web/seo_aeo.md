# SEO / AEO audit — Corak Labs website

Audit date: 2026-12-26
Scope: `web/` (Next.js App Router codebase, `next@16.4.6`, React 19). Code-level audit only. Vercel dashboard settings, live redirect behavior, Search Console, and real crawl/index status are not verifiable from this repo.

## Site identity (from code)

- Domain: `https://coraklabs.com` (`web/src/lib/site.ts`)
- Site name: `Corak Labs`
- Default title: `Corak Labs: Pattern Recognition for AI`
- Default description: `Corak Labs is an AI research lab building systems that recognize, understand and remember patterns in human behavior. Join the waitlist for Corak Rex.` (`siteDescription`)
- X URL: `https://x.com/coraklabs`
- X handle: `@coraklabs`
- Contact email exposed in UI: `hello@coraklabs.com`

## Global SEO metadata (`web/src/app/layout.tsx`)

- `metadataBase`: `new URL("https://coraklabs.com")`
- Title:
  - default: `Corak Labs: Pattern Recognition for AI`
  - template: `%s | Corak Labs`
- Description: global `siteDescription`
- Canonical (global): `/`
- Open Graph:
  - `siteName`: `Corak Labs`
  - `type`: `website`
  - `locale`: `en_US`
  - image: `/og.png` (1200x630, alt `Corak Labs social preview`)
- Twitter:
  - `card`: `summary_large_image`
  - `site`: `@coraklabs`
  - image: `/og.png`
- Robots metadata: `index: true`, `follow: true`
- Icons: `icon: /favicon.ico` (`web/src/app/favicon.ico` present)
- HTML lang: `en`
- Body classes include `font-sans bg-white`; root layout renders site-wide `SmoothScroll`, `Analytics`, and `SpeedInsights`

## Structured data / AEO

JSON-LD in root layout (`application/ld+json`, `<` escaped as `\u003c`):

- `Organization`
  - `name`: `Corak Labs`
  - `url`: `https://coraklabs.com`
  - `logo`: `https://coraklabs.com/logo.svg`
  - `description`: site description
  - `sameAs`: [`https://x.com/coraklabs`]
- `WebSite`
  - `name`: `Corak Labs`
  - `url`: `https://coraklabs.com`

No other JSON-LD types are present in code (no FAQPage, Article, Product/SoftwareApplication, BreadcrumbList, AboutPage, ContactPage).

## Crawl / indexing controls

### Robots (`web/src/app/robots.ts`)
- Rule: `userAgent: *`, `allow: /`
- Explicit allow: `userAgent: ["GPTBot", "ClaudeBot", "PerplexityBot", "Google-Extended"]`, `allow: /`
- Sitemap: `https://coraklabs.com/sitemap.xml`

### Sitemap (`web/src/app/sitemap.ts`)
Routes included:
- `https://coraklabs.com/`
- `https://coraklabs.com/corak-rex`
- `https://coraklabs.com/company`
- `https://coraklabs.com/research`
- `https://coraklabs.com/about`
- `https://coraklabs.com/privacy-policy`
- `https://coraklabs.com/getrex`

Not in sitemap but present as a page:
- `/brand` (`web/src/app/brand/page.tsx` exists, linked in footer)

No `noindex` page metadata found in code.

## Per-page SEO

| Route | File | Title metadata | Meta description | Canonical | H1 (code-observed) | Indexable in code | In sitemap |
|---|---|---|---|---|---|---:|---:|
| `/` | `web/src/app/page.tsx` | absolute: `Corak Labs: Pattern Recognition for AI` | `Corak Labs builds AI that recognizes, understands and remembers patterns in human behavior, and is making Corak Rex for iOS first.` | `/` | `A new intelligence model for AI` | Yes | Yes |
| `/company` | `web/src/app/company/page.tsx` | `Company` | `Corak Labs is an AI research lab focused on pattern recognition, assimilation and retention for AI.` | `/company` | `An AI research lab working on intelligence that learns the patterns in human behavior.` | Yes | Yes |
| `/research` | `web/src/app/research/page.tsx` | `Research` | `Research at Corak Labs explores AI that recognizes, understands and remembers patterns in human behavior.` | `/research` | `We’re leading research across inductive reasoning, pattern assimilation, and long-term retention; systems that adapt to human behaviour, shaping intelligence that remembers.` | Yes | Yes |
| `/about` | `web/src/app/about/page.tsx` | `About` | `Corak Labs is an AI research lab building systems that understand human behavior through pattern recognition.` | `/about` | `About` (placeholder page; empty content section) | Yes | Yes |
| `/corak-rex` | `web/src/app/corak-rex/page.tsx` | `Corak Rex` | `Corak Rex is Corak Labs' unreleased AI assistant, coming to iOS first, then Mac, Windows and Android.` | `/corak-rex` | `Corak Rex` (placeholder page; empty content section) | Yes | Yes |
| `/privacy-policy` | `web/src/app/privacy-policy/page.tsx` | `Privacy Policy` | `How Corak Labs handles privacy and data on its website and for the unreleased Corak Rex app.` | `/privacy-policy` | `Privacy Policy` (placeholder page; empty content section) | Yes | Yes |
| `/getrex` | `web/src/app/getrex/page.tsx` | `Join the Waitlist` | `You have joined the waitlist for Corak Rex, coming to iOS first, then Mac, Windows and Android.` | `/getrex` | `Thanks for joining the waitlist...` (post-signup copy; CTAs without links/actions) | Yes | Yes |
| `/brand` | `web/src/app/brand/page.tsx` | `Brand assets` | `Corak Labs logos, colours, type and artwork, with guidance on using them.` | `/brand` | `Guidelines for using the Corak Labs brand.` | Yes | No |

## On-page content signals

- **Home (`/`)**: clear value proposition H1; supporting paragraph on inductive intelligence/pattern recognition, assimilation, retention; early-access CTA; newsletter subscription in footer.
- **Company (`/company`)**: entity-focused content (mission, research focus, founder Joshua Idele, founded November 2026, based in Benin City, Nigeria, hello@coraklabs.com).
- **Research (`/research`)**: research-positioning H1; releases section currently renders “No releases yet” (placeholder release data commented out in `web/src/components/sections/research/releases.tsx`).
- **Brand (`/brand`)**: brand asset guidance, logo/wordmark/artwork downloads, color/type usage.
- **About / Privacy Policy / Corak Rex**: placeholder templates with heading + empty content section.
- **Getrex**: waitlist confirmation copy; two buttons (“Download now”, “Source code”) have no `href` or action.

## Links and navigation

- Navbar (`web/src/components/sections/navbar.tsx`): Research, Company, Privacy Policy, home logo link, `mailto:hello@coraklabs.com`.
- Mobile menu (`web/src/components/mobile-menu.tsx`): same core links plus early-access modal and mailto.
- Footer (`web/src/components/sections/footer.tsx`): Pages (Research, Company, Privacy Policy, Brand assets) and Socials (LinkedIn `https://www.linkedin.com/coraklabs`, X `https://x.com/coraklabs`, Instagram `https://www.instagram.com/coraklabs`).
- Footer renders all links with `target="_blank" rel="noopener noreferrer"` (including internal pages).
- Layout contains an unused `navLinks` constant (Corak Rex, Research, About, Privacy Policy).

## Social / share assets

- Default OG/Twitter image: `/public/og.png` (1200x630).
- Logo asset referenced by JSON-LD: `/public/logo.svg`.
- Brand assets available: `/public/logo.svg`, `/public/word-mark.svg`, hero artwork SVGs.
- No page-specific `opengraph-image`/`twitter-image` files found.
- No web app manifest found.

## Technical SEO signals

- Next.js App Router static routes built successfully: `/`, `/_not-found`, `/about`, `/brand`, `/company`, `/corak-rex`, `/getrex`, `/privacy-policy`, `/research`, `/robots.txt`, `/sitemap.xml`.
- `web/next.config.ts`: `cacheComponents: true`, `experimental.partialPrefetching: true`, `reactCompiler: true`.
- Fonts: local Suisse Intl (5 weights) and Galaxie Copernicus with `display: swap`, fallback, and `adjustFontFallback`.
- `lang="en"` set on `<html>`.
- `next/image` used for site images.
- Vercel Analytics and Speed Insights components are mounted in root layout.
- Lenis smooth scroll is client-side and disabled for `prefers-reduced-motion: reduce`.
- `public/` also contains unused template assets (`next.svg`, `vercel.svg`, `file.svg`, `globe.svg`, `window.svg`) and email image files.

## AEO signals

- Present: explicit brand/entity naming, Organization/WebSite JSON-LD, crawl permission for major AI user agents, clear home/company/research descriptions, contact email and social profiles visible in UI.
- Present but limited: only X is in JSON-LD `sameAs` (LinkedIn/Instagram are not in JSON-LD).
- Not present: `llms.txt`, FAQ content/schema, article/release schema, page-specific structured data, published research release pages.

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
- `web/src/components/sections/research/releases.tsx`
- `web/src/components/subscribe-form.tsx`
- `web/src/app/actions/subscribe.ts`
- `web/next.config.ts`
- `web/package.json`
- `web/public/` (asset presence)
