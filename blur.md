# Spec: CSS-Only Progressive Blur (Viewport Edges)

## 1. Overview

The resource places a fixed progressive backdrop blur along the **top** and **bottom** edges of the viewport. Each edge uses **eight overlapping, masked `backdrop-filter` layers**. Blur strength doubles from one layer to the next, creating a gradual transition from clear page content to a strong edge blur.

The effect is decorative and non-interactive:
- Stays fixed to the viewport while the page scrolls.
- Does not block clicks or pointer input (`pointer-events: none`).
- Top and bottom use the same layers with mirrored mask directions (`--blur-direction`).
- CSS-only; no scroll listeners, `requestAnimationFrame`, observers, or theme listeners.

## 2. Required Markup

Placed once near the end of the page shell, outside scrolling content:

```html
<div class="progressive-blur top-blur" aria-hidden="true">
  <div class="layer blur-1"></div>
  <div class="layer blur-2"></div>
  <div class="layer blur-3"></div>
  <div class="layer blur-4"></div>
  <div class="layer blur-5"></div>
  <div class="layer blur-6"></div>
  <div class="layer blur-7"></div>
  <div class="layer blur-8"></div>
</div>

<div class="progressive-blur bottom-blur" aria-hidden="true">
  <div class="layer blur-1"></div>
  <div class="layer blur-2"></div>
  <div class="layer blur-3"></div>
  <div class="layer blur-4"></div>
  <div class="layer blur-5"></div>
  <div class="layer blur-6"></div>
  <div class="layer blur-7"></div>
  <div class="layer blur-8"></div>
</div>
```

Invariants:
- Both containers carry `.progressive-blur`.
- Each container has exactly **eight** direct `.layer` children.
- Layer classes ordered `.blur-1` through `.blur-8`.
- `aria-hidden="true"` on both containers.

## 3. Complete CSS (Exact Values — Do Not Alter)

### Container

```css
.progressive-blur {
  position: fixed;
  z-index: 10;
  right: 0;
  left: 0;
  height: 200px;
  overflow: hidden;
  pointer-events: none;
}

.progressive-blur.top-blur {
  --blur-direction: to bottom;
  top: -32px;
}

.progressive-blur.bottom-blur {
  --blur-direction: to top;
  bottom: -32px;
}

.progressive-blur .layer {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

@media (max-width: 680px) {
  .progressive-blur {
    height: 160px;
  }
}
```

### Layers (blur-1 → blur-8)

| Layer | z-index | `-webkit-backdrop-filter` / `backdrop-filter` | Mask Stops (transparent → #000 → transparent) |
|-------|---------|-----------------------------------------------|-----------------------------------------------|
| blur-1 | 1 | blur(0.078125px) | transparent 87.5%, #000 100% |
| blur-2 | 2 | blur(0.15625px) | transparent 75%, #000 87.5% 100% |
| blur-3 | 3 | blur(0.3125px) | transparent 62.5%, #000 75% 87.5%, transparent 100% |
| blur-4 | 4 | blur(0.625px) | transparent 50%, #000 62.5% 75%, transparent 87.5% |
| blur-5 | 5 | blur(1.25px) | transparent 37.5%, #000 50% 62.5%, transparent 75% |
| blur-6 | 6 | blur(2.5px) | transparent 25%, #000 37.5% 50%, transparent 62.5% |
| blur-7 | 7 | blur(5px) | transparent 12.5%, #000 25% 37.5%, transparent 50% |
| blur-8 | 8 | blur(10px) | transparent 0%, #000 12.5% 25%, transparent 37.5% |

### Full CSS Block

```css
.progressive-blur .blur-1 {
  z-index: 1;
  -webkit-backdrop-filter: blur(0.078125px);
  backdrop-filter: blur(0.078125px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 87.5%,
    #000 100%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 87.5%,
    #000 100%
  );
}
.progressive-blur .blur-2 {
  z-index: 2;
  -webkit-backdrop-filter: blur(0.15625px);
  backdrop-filter: blur(0.15625px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 75%,
    #000 87.5% 100%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 75%,
    #000 87.5% 100%
  );
}
.progressive-blur .blur-3 {
  z-index: 3;
  -webkit-backdrop-filter: blur(0.3125px);
  backdrop-filter: blur(0.3125px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 62.5%,
    #000 75% 87.5%,
    transparent 100%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 62.5%,
    #000 75% 87.5%,
    transparent 100%
  );
}
.progressive-blur .blur-4 {
  z-index: 4;
  -webkit-backdrop-filter: blur(0.625px);
  backdrop-filter: blur(0.625px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 50%,
    #000 62.5% 75%,
    transparent 87.5%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 50%,
    #000 62.5% 75%,
    transparent 87.5%
  );
}
.progressive-blur .blur-5 {
  z-index: 5;
  -webkit-backdrop-filter: blur(1.25px);
  backdrop-filter: blur(1.25px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 37.5%,
    #000 50% 62.5%,
    transparent 75%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 37.5%,
    #000 50% 62.5%,
    transparent 75%
  );
}
.progressive-blur .blur-6 {
  z-index: 6;
  -webkit-backdrop-filter: blur(2.5px);
  backdrop-filter: blur(2.5px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 25%,
    #000 37.5% 50%,
    transparent 62.5%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 25%,
    #000 37.5% 50%,
    transparent 62.5%
  );
}
.progressive-blur .blur-7 {
  z-index: 7;
  -webkit-backdrop-filter: blur(5px);
  backdrop-filter: blur(5px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 12.5%,
    #000 25% 37.5%,
    transparent 50%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 12.5%,
    #000 25% 37.5%,
    transparent 50%
  );
}
.progressive-blur .blur-8 {
  z-index: 8;
  -webkit-backdrop-filter: blur(10px);
  backdrop-filter: blur(10px);
  -webkit-mask-image: linear-gradient(
    var(--blur-direction),
    transparent 0%,
    #000 12.5% 25%,
    transparent 37.5%
  );
  mask-image: linear-gradient(
    var(--blur-direction),
    transparent 0%,
    #000 12.5% 25%,
    transparent 37.5%
  );
}
```

## 4. Project Integration (Corak Labs Web / Next.js 16)

### Files Changed
- `web/src/app/globals.css` — Full CSS block appended after the existing Tailwind v4 directives and `[data-reveal-02]` rule.
- `web/src/app/page.tsx` — Two containers appended after `</main>`, before the closing fragment tag `</>`.

### Host-Specific Adjustments
- **Stylesheet:** `globals.css` is the project's global stylesheet, imported by `layout.tsx`. The blur selectors are global (not component-scoped) because they must reach markup rendered in `page.tsx`.
- **Markup syntax:** JSX self-closing `<div className="layer blur-1" />` instead of HTML `<div class="layer blur-1"></div>`.
- **Placement:** Containers are siblings of `<main>`, outside scrolling content, near the end of the page shell.
- **Stacking:** `z-index: 10` on containers. The media-01 video player uses `z-index: 20` and the navbar uses `z-index: 20` (absolute, top), so the blur sits below those interactive controls but above page content.
- **No transformed ancestors:** The containers are direct children of the page fragment; `layout.tsx` wraps everything in `<body>` with no CSS `transform` on the root that would alter the fixed-position containing block.

## 5. Why It Lags (Performance Analysis)

The implementation is faithful to the source resource, but that faithfulness is exactly what causes scroll lag. Below is a breakdown of the cost per frame.

### 5.1 Sixteen Backdrop-Filter Composites Per Frame

There are **8 layers per edge × 2 edges = 16 total `backdrop-filter` layers**. Every time the page scrolls:

1. The browser must read the pixels *behind* each layer (the page content scrolled into position behind the fixed edge).
2. Apply a Gaussian blur at the layer's radius.
3. Composite the blurred result through the layer's `mask-image`.
4. Composite all 16 masked layers into the stacking context.
5. Composite the stacking context over the page content.

`backdrop-filter` is one of the most expensive CSS properties because it requires an offscreen texture read + blur + composite for **each** element, **each frame**. At 60fps on a 4K or Retina display, that is 16 full-resolution blur passes per scroll tick.

### 5.2 Mask-Image Adds a Second Compositing Pass

Each layer also has a `mask-image` (linear gradient). The browser must:
1. Generate the mask gradient texture.
2. Use it as an alpha source when compositing the blurred layer.

This doubles the per-layer compositing work (blur composite + mask composite). With 16 layers, that is 32 compositing operations per frame just for the blur edges.

### 5.3 Fixed Positioning Forces Repaint on Scroll

`position: fixed` elements are pinned to the viewport. As the page scrolls, the content **behind** them changes, but the fixed elements themselves do not move in screen space. Browsers typically cannot reuse a cached paint layer for `backdrop-filter` content because the source pixels behind the element change every frame. This forces a full repaint of the 16 layers on every scroll event, even if the user is just flick-scrolling.

### 5.4 `overflow: hidden` Creates Additional Clipping

Each `.progressive-blur` container has `overflow: hidden`. This means the browser must compute a clip region for every layer inside, adding another per-layer clipping test during paint.

### 5.5 No `will-change` or Containment Hints

None of the 16 layers declare:
- `will-change: transform` or `will-change: backdrop-filter`
- `contain: paint` or `contain: strict`

Without these hints, the browser cannot isolate the blur layers into separate compositor layers or skip paint work when the page content behind them hasn't meaningfully changed.

### 5.6 High-DPI Display Multiplier

On Retina / high-DPI screens, the browser renders backdrop-filter at device-pixel-ratio resolution. A 10px blur on a 3× display is effectively a 30px blur pass across more pixels. With 8 layers per edge, the pixel cost scales non-linearly with screen density.

### 5.7 Interaction With the Media-01 Player

The page also hosts a full-screen-ish video player (`media-01`, `z-index: 20`, `position: fixed`/`relative` with `backdrop-filter` on its own controls). The browser must composite the blur edges, the video player, the navbar, and the hero art in the same stacking context. The blur edges at `z-index: 10` paint below the player, but the browser still computes the full paint tree including all 16 blur layers before deciding visibility.

## 6. What Needs to Stay (Non-Negotiable for Claude)

If Claude suggests changes, these must remain untouched:
- Both edge containers (top + bottom).
- Eight ordered layers per edge (`.blur-1` through `.blur-8`).
- Exact blur values: 0.078125px, 0.15625px, 0.3125px, 0.625px, 1.25px, 2.5px, 5px, 10px.
- Exact mask stops per layer (do not collapse to fewer stops).
- Both `-webkit-` and unprefixed `backdrop-filter` and `mask-image` declarations.
- `position: fixed`, `pointer-events: none`, `overflow: hidden`.
- `aria-hidden="true"`.
- CSS-only, no JavaScript.
- Theme neutrality (no background color on layers).

## 7. Safe Optimization Levers (What Claude May Change)

These are acceptable to adjust to reduce lag without changing the visual blur structure:

- `will-change: transform` or `will-change: backdrop-filter` on `.layer` elements (promote to compositor layers).
- `contain: paint` or `contain: strict` on `.progressive-blur` containers.
- Reduce container `height` from 200px to a smaller value (e.g., 120px) to shrink the paint region.
- Add `transform: translateZ(0)` to force layer promotion (if `will-change` is unsupported).
- Split blur edges into a separate subtree with `content-visibility: auto` (only if they can be offscreen — but they are viewport-fixed, so this may not help).
- Use `@supports` to gracefully drop the effect on low-end or unsupported browsers.
- Consider reducing layer count **only if the user explicitly accepts** a less gradual effect (this changes the visual spec, so flag it).

## 8. Compatibility Boundary

The target browser must support:
- `backdrop-filter`
- CSS `mask-image`
- Fixed positioning

If any of these are missing, the effect degrades gracefully to unblurred content (no fallback gradient or foreground `filter: blur()` should be substituted).

## 9. Deliverable for Claude

Given this spec and the current implementation in `web/src/app/globals.css` and `web/src/app/page.tsx`, suggest specific CSS changes that reduce scroll lag while preserving all 8 layers per edge, all blur values, all mask stops, and the CSS-only constraint. Prioritize compositor-layer promotion, paint containment, and reduced backdrop-filter sampling cost.
