'use client';

import { useEffect, useRef } from 'react';
import type { ReactNode } from 'react';
import { usePathname } from 'next/navigation';
import gsap from 'gsap';
import { textReveal02 } from '@/lib/text-reveal-02';

const FONT_WAIT_LIMIT = 800;

// Scoped runner: the helper is re-applied to the current route's container on
// every client-side page swap (the site navigates through router.push).
export default function TextReveal02Runner({ children }: { children: ReactNode }) {
  const containerRef = useRef<HTMLDivElement>(null);
  const pathname = usePathname();

  useEffect(() => {
    // Capture the element at setup: cleanup must revert the container that was
    // initialized, not the new DOM React may have already committed.
    const container = containerRef.current;
    if (!container) return undefined;

    let cancelled = false;
    let didInit = false;
    let ctx: ReturnType<typeof gsap.context> | undefined;

    const revealStatically = () => {
      container.querySelectorAll<HTMLElement>('[data-reveal-02]').forEach((el) => {
        el.style.visibility = 'visible';
      });
    };

    const reveal = () => {
      // Phase 1: reject stale font promises and duplicate init calls.
      if (cancelled || didInit) return;
      didInit = true;

      const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      if (reduced) {
        // Phase 2: motion-sensitive users get readable text, no split.
        revealStatically();
        return;
      }

      try {
        // Phase 3: the context owns the tween, ScrollTrigger and SplitText
        // instance, so one revert cleans up all three on unmount/route swap.
        ctx = gsap.context(() => {
          textReveal02(container);
        }, container);
      } catch {
        // Phase 2 fail-safe: never leave content hidden because a plugin threw.
        ctx?.revert();
        ctx = undefined;
        revealStatically();
      }
    };

    const fallback = window.setTimeout(reveal, FONT_WAIT_LIMIT);
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready
        .then(() => {
          window.clearTimeout(fallback);
          reveal();
        })
        .catch(() => {
          window.clearTimeout(fallback);
          reveal();
        });
    }

    return () => {
      // Phase 1/3: always release triggers and restore original text nodes.
      cancelled = true;
      window.clearTimeout(fallback);
      ctx?.revert();
    };
  }, [pathname]);

  return (
    <div ref={containerRef} className="contents">
      {children}
    </div>
  );
}
