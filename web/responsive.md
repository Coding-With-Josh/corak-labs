# Responsive Fixes — to be implemented

**Rule: desktop must not change.** Every fix below is a `max-width` override only. No desktop styles are altered.

## 1. Navbar — nav links overflow on mobile

**File:** `web/src/components/sections/navbar.tsx`

**Current:**
```tsx
<header className="absolute inset-x-0 top-0 z-20 flex h-16 items-center justify-between bg-white px-8 py-2 font-sans text-lg leading-none tracking-tight text-black md:grid md:grid-cols-[1fr_auto_1fr] md:h-20 md:px-16 md:py-0">
  <nav aria-label="Main" className="flex gap-10 order-2 md:order-0">
```

**Fix:** Add `max-md:gap-6` and `max-md:text-sm` to shrink link spacing and text size on small phones so "Research", "Company", "Privacy Policy" don't overflow.

```tsx
<nav aria-label="Main" className="flex max-md:gap-6 order-2 md:order-0">
```

Also adjust the links themselves:
```tsx
className="hover:opacity-60 transition-all active:scale-98 max-md:text-sm"
```

**Breakpoint:** `max-md` (Tailwind default ~768px)

---

## 2. Hero — top padding too large on mobile

**File:** `web/src/components/sections/hero.tsx`

**Current:**
```tsx
<section className="relative h-screen overflow-hidden bg-white font-sans text-black max-md:min-h-160">
  ...
  <div className="relative flex flex-col items-center pt-64 text-center max-md:px-6 max-md:pt-36">
```

**Fix:** Reduce `pt-64` to `max-md:pt-24` on small screens so the headline isn't pushed too far down.

```tsx
<div className="relative flex flex-col items-center pt-64 text-center max-md:px-6 max-md:pt-24">
```

**Breakpoint:** `max-md`

---

## 3. Video section — `height: 100vh` overflows on mobile address bars

**File:** `web/src/app/media-01.css`

**Current (line 84):**
```css
.media-01 {
  ...
  height: 100vh;
  ...
}
```

**Fix:** Change `height: 100vh` to `max-height: 100dvh` so the video section respects dynamic viewport units on mobile browsers with address bars. This is inside the existing `@media (max-width: 760px)` block (line 861).

```css
@media (max-width: 760px) {
  .media-01 {
    ...
    max-height: 100dvh;  /* was height: 100vh on desktop */
    ...
  }
}
```

**Breakpoint:** `max-width: 760px` (already exists in file)

---

## 4. Footer — absolute artwork images overlap content on mobile

**File:** `web/src/components/sections/footer.tsx`

**Current:**
```tsx
<div className="absolute bottom-0 left-0 h-40 w-2/7 lg:h-118">
  <Image src="/1-hero.svg" alt="" fill className="object-cover transform rotate-x-180" />
</div>
<div className="absolute bottom-0 right-0 h-32 w-1/6 lg:h-94">
  <Image src="/2-hero.svg" alt="" fill className="object-cover" />
</div>

<div className="relative z-10 mt-auto px-6 bottom-[-3rem] pb-7 pt-16 md:px-9">
  <Image src="/footer-lockup.svg" alt="Corak Labs" width={1430} height={162} className="h-auto w-full" />
</div>
```

**Fix:** Hide both artwork images on mobile (`max-md:hidden`) and remove the negative bottom margin on the lockup so it doesn't clip.

```tsx
<div className="absolute bottom-0 left-0 h-40 w-2/7 lg:h-118 max-md:hidden">
  <Image src="/1-hero.svg" alt="" fill className="object-cover transform rotate-x-180" />
</div>
<div className="absolute bottom-0 right-0 h-32 w-1/6 lg:h-94 max-md:hidden">
  <Image src="/2-hero.svg" alt="" fill className="object-cover" />
</div>

<div className="relative z-10 mt-auto px-6 max-md:bottom-0 pb-7 pt-16 md:px-9">
  <Image src="/footer-lockup.svg" alt="Corak Labs" width={1430} height={162} className="h-auto w-full" />
</div>
```

**Breakpoint:** `max-md`

---

## 5. Logo Cloud — excessive bottom padding on mobile

**File:** `web/src/components/sections/logo-cloud.tsx`

**Current:**
```tsx
<section className="w-full flex items-center justify-center bg-background pb-8">
```

**Fix:** Reduce `pb-8` to `max-md:pb-4`.

```tsx
<section className="w-full flex items-center justify-center bg-background pb-8 max-md:pb-4">
```

**Breakpoint:** `max-md`

---

## 6. Subscribe form — button cramped on mobile

**File:** `web/src/components/subscribe-form.tsx`

**Current:**
```tsx
<button ... className="flex h-14 min-w-fit cursor-pointer items-center justify-center rounded-full bg-black px-6 text-xl tracking-tight text-white transition-all hover:bg-neutral-800 active:scale-98 disabled:opacity-60 md:px-10 md:text-2xl">
```

**Fix:** Add `max-md:px-4` and `max-md:text-lg` so the button doesn't overflow on small screens.

```tsx
<button ... className="flex h-14 min-w-fit cursor-pointer items-center justify-center rounded-full bg-black max-md:px-4 text-xl max-md:text-lg tracking-tight text-white transition-all hover:bg-neutral-800 active:scale-98 disabled:opacity-60 md:px-10 md:text-2xl">
```

Also tighten input padding:
```tsx
className="min-w-0 flex-1 bg-transparent px-5 max-md:px-3 text-2xl tracking-tight outline-none placeholder:text-neutral-300 md:pl-8"
```

**Breakpoint:** `max-md`

---

## 7. Early Access modal — prev/next buttons cramped on mobile

**File:** `web/src/components/early-access-modal.tsx`

**Current (line 157-158):**
```tsx
<button type="button" className={round} aria-label="Previous" disabled={step === 0 || done || sending} onClick={() => go(step - 1)}><Icon d="M15 18l-6-6 6-6" /></button>
<button type="button" className={round} aria-label="Next" disabled={done || !valid || step === STEPS.length - 1} onClick={next}><Icon d="M9 18l6-6-6-6" /></button>
```

These sit at `absolute left-8 top-8` inside the modal container which already has `p-4`. On small phones, `left-8` (32px) plus two 32px buttons overflows.

**Fix:** Move buttons closer to the edge on mobile: `max-md:left-4 max-md:top-4`.

```tsx
<div className="absolute max-md:left-4 max-md:top-4 left-8 top-8 flex gap-2">
```

**Breakpoint:** `max-md`

---

## 8. Page layout — no container max-width

**Decision:** No change needed. All sections already have horizontal padding (`px-6`, `px-8`, `px-16`, etc.) and the hero art is constrained by `absolute` positioning. Mobile already looks acceptable here.

---

## Implementation checklist

- [ ] `web/src/components/sections/navbar.tsx` — `max-md:gap-6`, `max-md:text-sm`
- [ ] `web/src/components/sections/hero.tsx` — `max-md:pt-24`
- [ ] `web/src/app/media-01.css` — `max-height: 100dvh` in existing `@media (max-width: 760px)` block
- [ ] `web/src/components/sections/footer.tsx` — `max-md:hidden` on both artwork images, `max-md:bottom-0` on lockup
- [ ] `web/src/components/sections/logo-cloud.tsx` — `max-md:pb-4`
- [ ] `web/src/components/subscribe-form.tsx` — `max-md:px-4 max-md:text-lg` on button, `max-md:px-3` on input
- [ ] `web/src/components/early-access-modal.tsx` — `max-md:left-4 max-md:top-4` on prev/next button wrapper

---

**Verification:** After implementing, run `npx tsc --noEmit` and `npx next build`, then test on mobile Safari / Chrome DevTools device toolbar at iPhone SE (375px), iPhone 12 (390px), and iPad (768px) breakpoints. Desktop (1024px+) must look identical to before.

Merry Christmas! 🎄