"use client";

import { useEffect, useRef, useState } from "react";

const DRAWN = 1700; // ms before the logo flies to the navbar

const ease = (v: number) => (v < 0.5 ? 4 * v ** 3 : 1 - (-2 * v + 2) ** 3 / 2);
const progress = (t: number, from: number, to: number) => ease(Math.min(1, Math.max(0, (t - from) / (to - from))));
const mix = (a: number, b: number, p: number) => a + (b - a) * p;

/** A rounded square whose chosen corners flatten into diagonal cuts as p goes 0 → 1. */
function shape(x: number, y: number, size: number, cuts: number[], p: number) {
  // corner x, y, then the direction of each edge leaving that corner
  const corners = [
    [x, y, 0, 1, 1, 0],
    [x + size, y, -1, 0, 0, 1],
    [x + size, y + size, 0, -1, -1, 0],
    [x, y + size, 1, 0, 0, -1],
  ];
  return corners
    .map(([cx, cy, ax, ay, bx, by], i) => {
      const q = cuts[i] * p;
      const d = mix(6, 9, q);
      const [x1, y1, x2, y2] = [cx + ax * d, cy + ay * d, cx + bx * d, cy + by * d];
      return `${i ? "L" : "M"}${x1} ${y1} Q${mix(cx, (x1 + x2) / 2, q)} ${mix(cy, (y1 + y2) / 2, q)} ${x2} ${y2}`;
    })
    .join(" ") + "Z";
}

export default function Intro() {
  const [t, setT] = useState(0);
  const [phase, setPhase] = useState<"play" | "fly" | "done">("play");
  const mark = useRef<SVGSVGElement>(null);

  const finish = () => {
    // sessionStorage.setItem("corak-intro", "seen");
    setPhase("done");
  };

  useEffect(() => {
    if (sessionStorage.getItem("corak-intro") || matchMedia("(prefers-reduced-motion: reduce)").matches) {
      setPhase("done");
      return;
    }
    const start = performance.now();
    let frame = requestAnimationFrame(function tick(now) {
      setT(now - start);
      if (now - start < DRAWN) frame = requestAnimationFrame(tick);
      else setPhase("fly");
    });
    return () => cancelAnimationFrame(frame);
  }, []);

  useEffect(() => {
    if (phase !== "fly") return;
    const target = document.querySelector<HTMLElement>("[data-intro-logo]");
    if (target && mark.current) {
      const a = mark.current.getBoundingClientRect();
      const b = target.getBoundingClientRect();
      const dx = b.left + b.width / 2 - (a.left + a.width / 2);
      const dy = b.top + b.height / 2 - (a.top + a.height / 2);
      target.style.opacity = "0"; // avoid seeing two logos
      mark.current.style.transform = `translate(${dx}px, ${dy}px) scale(${b.width / a.width})`;
    }
    const timer = setTimeout(finish, 700);
    return () => {
      clearTimeout(timer);
      if (target) target.style.opacity = "";
    };
  }, [phase]);

  if (phase === "done") return null;

  const second = progress(t, 500, 900);
  const third = progress(t, 900, 1400);

  return (
    <div data-intro-overlay={phase === "play" ? "" : undefined} onClick={finish} aria-hidden="true" className="fixed inset-0 z-50 flex items-center justify-center">
      <div className={`absolute inset-0 bg-white transition-opacity duration-700 ${phase === "fly" ? "opacity-0" : ""}`} />
      <svg ref={mark} viewBox="0 0 109 34" fill="none" strokeWidth="2.33" strokeLinejoin="round" className="relative w-80 overflow-visible transition-transform duration-700 ease-in-out md:w-96">
        {t < 1400 ? (
          <>
            <path d={shape(1.31, 1.89, 29.9, [0, 0, 0, 0], 0)} stroke="#793000" pathLength={1} strokeDasharray="1 1" strokeDashoffset={1 - progress(t, 0, 500)} />
            {t > 500 && <path d={shape(mix(1.31, 38.9, second), 1.89, 29.9, [0, 1, 0, 1], second)} stroke="#FF6600" />}
            {t > 900 && (
              <path d={shape(mix(38.9, 76.5, third), mix(1.89, 1.31, third), mix(29.9, 31.05, third), [1, 1, 1, 1], third)} stroke="#FF6600" fill="#FF6600" fillOpacity={progress(t, 1150, 1400)} />
            )}
          </>
        ) : (
          <image href="/logo.svg" width="109" height="34" />
        )}
      </svg>
    </div>
  );
}