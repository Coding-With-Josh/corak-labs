"use client";

import Image from "next/image";
import { useState } from "react";

// Back to front, so 1-hero sits on top. Fractions approximate the original
// 1512 × 982 design proportions while scaling with the viewport.
const art = [
  { src: "/3-hero.svg", left: "w-1/6", right: "w-1/6", height: "h-1/2" },
  { src: "/2-hero.svg", left: "w-3/10", right: "w-3/10", height: "h-2/5" },
  { src: "/1-hero.svg", left: "w-1/3", right: "w-2/5", height: "h-3/10" },
];

export default function CorakHero() {
  const [isModalOpen, setIsModalOpen] = useState(false);

  return (
    <section className="relative h-screen overflow-hidden bg-white font-sans text-black max-md:min-h-160">
      {/* guide lines */}
      <div className="absolute inset-x-0 top-1/3 h-px bg-gray-200 max-md:hidden" />
      <div className="absolute top-0 bottom-2/5 left-3/4 w-px bg-gray-200 max-md:hidden" />

      <div className="relative flex flex-col items-center pt-64 text-center max-md:px-6 max-md:pt-36">
        <h1 className="whitespace-nowrap font-headline text-7xl leading-none tracking-tighter max-md:whitespace-normal max-md:text-5xl">
          A new intelligence model for AI
        </h1>
        <p className="mt-4 text-xl leading-7 tracking-tight max-md:mt-4 max-md:text-base max-md:leading-snug">
          Inductive intelligence that ensures proactivity and personality in AI{" "}
          <br className="max-md:hidden" />
          systems through pattern recognition, assimilation and retention.
        </p>
        <button
          type="button"
          onClick={() => setIsModalOpen(true)}
          className="active:scale-98 transition-all mt-10 flex h-12 min-w-fit px-6 items-center justify-center rounded-full bg-black text-xl tracking-tight text-white hover:bg-neutral-800 max-md:mt-7 max-md:h-14 max-md:w-56 max-md:text-base"
        >
          Get early access
        </button>
      </div>

      {(["left", "right"] as const).map((side) =>
        art.map((layer) => (
          <div
            key={side + layer.src}
            className={`absolute bottom-0 ${side === "left" ? "left-0" : "right-0"} ${layer[side]} ${layer.height}`}
          >
            <Image
              src={layer.src}
              alt=""
              fill
              loading="eager"
              className="object-cover object-top"
            />
          </div>
        )),
      )}

      {/* Early access modal */}
      {isModalOpen && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center"
          onClick={() => setIsModalOpen(false)}
        >
          <div
            className="fixed inset-0 bg-black/20 backdrop-blur-xs transition-opacity"
            onClick={(e) => e.stopPropagation()}
          />
          <div
            className="relative w-[70vw] max-w-[700px] aspect-square bg-white rounded-2xl shadow-sm z-10 flex items-center justify-center"
            onClick={(e) => e.stopPropagation()}
          >
            <button
              type="button"
              onClick={() => setIsModalOpen(false)}
              className="absolute top-8 right-8 w-8 h-8 rounded-full bg-black/5 text-black/60 flex items-center justify-center cursor-pointer hover:opacity-80 active:scale-98 transition-colors"
              aria-label="Close modal"
            >
              <svg
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <path d="M18 6L6 18M6 6l12 12" />
              </svg>
            </button>
            <div className="absolute top-8 left-8 flex items-center justify-center gap-2 opacity-80">
              <button
                type="button"
                onClick={() => setIsModalOpen(false)}
                className="w-8 h-8 rounded-full bg-black/5 text-black/60 flex items-center justify-center cursor-pointer hover:opacity-80 active:scale-98 transition-colors"
                aria-label="Previous"
              >
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M15 18l-6-6 6-6" />
                </svg>
              </button>
              <button
                type="button"
                onClick={() => setIsModalOpen(false)}
                className="w-8 h-8 rounded-full bg-black/5 text-black/60 flex items-center justify-center cursor-pointer hover:opacity-80 active:scale-98 transition-colors"
                aria-label="Next"
              >
                <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M9 18l6-6-6-6" />
                </svg>
              </button>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}

// Named alias so main's existing `import { Hero }` keeps working.
export const Hero = CorakHero;
