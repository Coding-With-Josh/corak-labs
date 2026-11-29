'use client';

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
} from 'react';
import type { ReactNode } from 'react';
import { usePathname, useRouter } from 'next/navigation';
import gsap from 'gsap';
import { CustomEase } from 'gsap/CustomEase';
import './curtain-transition.css';

// Adapted from the starter pack's curtain-slider: same 12 columns, now a
// straight flip with no stagger (the old stagger read as a diagonal sweep).
const COLUMNS = 12;
const PHASE_DURATION = 0.42;
const CLOSE_TIMEOUT = 1200;
const NAV_TIMEOUT = 2500;
const OPEN_TIMEOUT = 1200;

if (typeof window !== 'undefined') {
  gsap.registerPlugin(CustomEase);
  if (!CustomEase.get('annnimateCurtain')) {
    CustomEase.create('annnimateCurtain', 'M0,0 C0.3,0.9 0.1,1 1,1');
  }
}

type Phase = 'idle' | 'closing' | 'navigating' | 'opening';

type CurtainContextValue = {
  navigate: (href: string) => void;
};

const CurtainContext = createContext<CurtainContextValue | null>(null);

export function useCurtain() {
  return useContext(CurtainContext);
}

export function isInternalHref(href: string) {
  return /^\/(?!\/)/.test(href);
}

export default function CurtainTransitionProvider({ children }: { children: ReactNode }) {
  const router = useRouter();
  const pathname = usePathname();
  const overlayRef = useRef<HTMLDivElement>(null);
  const columnsRef = useRef<HTMLDivElement[]>([]);
  const phaseRef = useRef<Phase>('idle');
  const targetRef = useRef<string | null>(null);
  const closeTlRef = useRef<ReturnType<typeof gsap.timeline> | null>(null);
  const openTlRef = useRef<ReturnType<typeof gsap.timeline> | null>(null);
  const closeTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const navTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const openTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const previousPathRef = useRef(pathname);

  const columns = useCallback(() => columnsRef.current.filter(Boolean), []);

  // Phase 2/3: every exit path funnels here so a throw or timeout can never
  // leave a full-screen overlay swallowing input.
  const reset = useCallback(() => {
    closeTlRef.current?.kill();
    openTlRef.current?.kill();
    closeTlRef.current = null;
    openTlRef.current = null;

    if (closeTimerRef.current) clearTimeout(closeTimerRef.current);
    if (navTimerRef.current) clearTimeout(navTimerRef.current);
    if (openTimerRef.current) clearTimeout(openTimerRef.current);
    closeTimerRef.current = null;
    navTimerRef.current = null;
    openTimerRef.current = null;

    gsap.set(columns(), { rotationY: -90 });
    overlayRef.current?.classList.remove('is-active');
    overlayRef.current?.setAttribute('data-phase', 'idle');
    phaseRef.current = 'idle';
    targetRef.current = null;
  }, [columns]);

  const finishClose = useCallback(() => {
    if (phaseRef.current !== 'closing') return;
    if (closeTimerRef.current) clearTimeout(closeTimerRef.current);
    closeTimerRef.current = null;

    const target = targetRef.current;
    if (!target) {
      reset();
      return;
    }

    phaseRef.current = 'navigating';
    overlayRef.current?.setAttribute('data-phase', 'navigating');

    try {
      router.push(target);
    } catch {
      // Last-resort navigation: never drop the user's intent because GSAP or
      // the App Router threw.
      window.location.assign(target);
      return;
    }

    navTimerRef.current = setTimeout(() => {
      // Phase 1: the navigating state always has an edge back to idle.
      if (phaseRef.current === 'navigating') reset();
    }, NAV_TIMEOUT);
  }, [reset, router]);

  const playOpen = useCallback(() => {
    if (phaseRef.current !== 'navigating') return;
    if (navTimerRef.current) clearTimeout(navTimerRef.current);
    navTimerRef.current = null;

    phaseRef.current = 'opening';
    overlayRef.current?.setAttribute('data-phase', 'opening');

    try {
      // Close may have been cut short by its timeout; guarantee a full cover
      // before sweeping it away so no new-page content flashes mid-wipe.
      gsap.set(columns(), { rotationY: 0 });
      openTlRef.current = gsap.timeline({
        onComplete: () => {
          if (phaseRef.current === 'opening') reset();
        },
      });
      openTlRef.current.to(columns(), {
        rotationY: 90,
        duration: PHASE_DURATION,
        ease: 'annnimateCurtain',
        force3D: true,
      });
      openTimerRef.current = setTimeout(() => {
        if (phaseRef.current === 'opening') reset();
      }, OPEN_TIMEOUT);
    } catch {
      reset();
    }
  }, [columns, reset]);

  const navigate = useCallback((href: string) => {
    if (typeof href !== 'string' || !isInternalHref(href)) return;
    if (phaseRef.current !== 'idle') return;
    if (href === pathname) return;

    const reduce = typeof window !== 'undefined'
      && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduce) {
      router.push(href);
      return;
    }

    const cols = columns();
    if (!cols.length) {
      router.push(href);
      return;
    }

    phaseRef.current = 'closing';
    targetRef.current = href;
    overlayRef.current?.setAttribute('data-phase', 'closing');

    try {
      // Set the edge-on transform before revealing the overlay so idle
      // sub-pixel blades never flash as it becomes visible.
      gsap.set(cols, { rotationY: -90 });
      overlayRef.current?.classList.add('is-active');
      closeTlRef.current = gsap.timeline({ onComplete: finishClose });
      closeTlRef.current.to(cols, {
        rotationY: 0,
        duration: PHASE_DURATION,
        ease: 'annnimateCurtain',
        force3D: true,
      });
      closeTimerRef.current = setTimeout(finishClose, CLOSE_TIMEOUT);
    } catch {
      finishClose();
    }
  }, [columns, finishClose, pathname, router]);

  // Phase 1: only a confirmed pathname match opens the curtain. Browser
  // back/forward happens while idle, so it never activates the overlay.
  useEffect(() => {
    if (previousPathRef.current === pathname) return;
    previousPathRef.current = pathname;

    if (phaseRef.current === 'navigating' && targetRef.current === pathname) {
      playOpen();
    } else if (phaseRef.current !== 'idle') {
      reset();
    }
  }, [pathname, playOpen, reset]);

  useEffect(() => () => {
    // Phase 3: unmount mid-animation must not keep mutating detached nodes.
    closeTlRef.current?.kill();
    openTlRef.current?.kill();
    if (closeTimerRef.current) clearTimeout(closeTimerRef.current);
    if (navTimerRef.current) clearTimeout(navTimerRef.current);
    if (openTimerRef.current) clearTimeout(openTimerRef.current);
  }, []);

  return (
    <CurtainContext.Provider value={{ navigate }}>
      <div
        ref={overlayRef}
        className="ct_overlay"
        data-phase="idle"
        aria-hidden="true"
      >
        <div className="ct_columns">
          {Array.from({ length: COLUMNS }, (_, index) => (
            <div
              key={index}
              className="ct_col"
              ref={(element) => {
                if (element) columnsRef.current[index] = element;
              }}
            />
          ))}
        </div>
      </div>
      {children}
    </CurtainContext.Provider>
  );
}
