"use client";

import { useEffect, type ReactNode } from "react";
import Lenis from "lenis";
import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";

gsap.registerPlugin(ScrollTrigger);

// Lower lerp = more lag before scroll catches up; tune these to change the glide.
const LERP = 0.4;
const WHEEL_MULTIPLIER = 1;

export default function SmoothScroll({ children }: { children: ReactNode }) {
  useEffect(() => {
    // Fail closed for users who asked for reduced motion.
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    // autoRaf is off: GSAP's ticker drives raf so ScrollTrigger stays in sync.
    const lenis = new Lenis({
      lerp: LERP,
      wheelMultiplier: WHEEL_MULTIPLIER,
      smoothWheel: true,
      syncTouch: false,
      autoRaf: false,
    });

    lenis.on("scroll", ScrollTrigger.update);
    const tick = (time: number) => lenis.raf(time * 1000);
    gsap.ticker.add(tick);
    gsap.ticker.lagSmoothing(0);

    return () => {
      gsap.ticker.remove(tick);
      lenis.off("scroll", ScrollTrigger.update);
      lenis.destroy();
    };
  }, []);

  return <>{children}</>;
}
