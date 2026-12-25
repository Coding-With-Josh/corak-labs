"use client";

import Link from "next/link";
import { useEffect, useState } from "react";

const CSS = `
@keyframes mm-fade { from { opacity: 0 } }
@keyframes mm-card { from { opacity: 0; transform: translateY(-8px) scale(.94) } }
@keyframes mm-reveal { from { opacity: 0; filter: blur(6px) } }
.mm-fade { animation: mm-fade .2s ease-out backwards }
.mm-card { animation: mm-card .25s cubic-bezier(.2,.8,.2,1) backwards; transform-origin: top right }
.mm-reveal { animation: mm-reveal .35s ease-out backwards }
@media (prefers-reduced-motion: reduce) { .mm-card, .mm-reveal { animation: none } }
`;

// The three logo shapes: square, cut corners, octagon.
const SHAPES = [
  <rect key="a" x="2" y="2" width="12" height="12" rx="3" fill="none" stroke="#793000" strokeWidth="2" />,
  <path key="b" d="M5 2h4.5L14 6.5V11q0 3-3 3H6.5L2 9.5V5q0-3 3-3Z" fill="none" stroke="#f60" strokeWidth="2" strokeLinejoin="round" />,
  <path key="c" d="M5.5 1.5h5l4 4v5l-4 4h-5l-4-4v-5Z" fill="#f60" />,
];

const delay = (ms: number) => ({ animationDelay: `${ms}ms` });

export default function MobileMenu({ links }: { links: { label: string; href: string }[] }) {
  const [open, setOpen] = useState(false);
  const [closing, setClosing] = useState(false);

  function close() {
    setClosing(true);
    setTimeout(() => {
      setOpen(false);
      setClosing(false);
    }, 150);
  }

  useEffect(() => {
    if (!open) return;
    const desktop = window.matchMedia("(min-width: 768px)");
    const shut = () => setOpen(false);
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && shut();
    document.body.style.overflow = "hidden";
    desktop.addEventListener("change", shut);
    window.addEventListener("keydown", onKey);
    return () => {
      document.body.style.overflow = "";
      desktop.removeEventListener("change", shut);
      window.removeEventListener("keydown", onKey);
    };
  }, [open]);

  const active = open && !closing;

  return (
    <div className="order-3 md:hidden">
      {/* Square and cut shapes fold into the octagon, which becomes the close button. */}
      <button
        type="button"
        aria-label={open ? "Close menu" : "Open menu"}
        aria-expanded={open}
        onClick={open ? close : () => setOpen(true)}
        className={`relative z-50 flex size-10 cursor-pointer items-center justify-center rounded-full transition active:scale-95 ${active ? "bg-white" : "bg-black/5"}`}
      >
        {SHAPES.map((shape, i) => (
          <svg
            key={i}
            viewBox="0 0 16 16"
            aria-hidden="true"
            className={`absolute size-2 transition duration-300 ${
              i === 0 ? (active ? "opacity-0" : "-translate-y-3") : i === 1 ? (active ? "opacity-0" : "") : active ? "scale-300 rotate-45" : "translate-y-3"
            }`}
          >
            {shape}
          </svg>
        ))}
        <span className={`relative text-lg leading-none text-white transition-opacity ${active ? "opacity-100 delay-150" : "opacity-0"}`}>×</span>
      </button>

      {open && (
        <div className={`fixed inset-0 z-40 transition-opacity duration-150 ${closing ? "opacity-0" : ""}`}>
          <style>{CSS}</style>
          <div className="mm-fade absolute inset-0 bg-black/40" onClick={close} />
          <div className="mm-card absolute inset-x-3 top-16 rounded-2xl bg-white p-8 text-center shadow-sm">
            <p className="text-xs text-neutral-400">Menu</p>
            <nav aria-label="Mobile" className="my-8 flex flex-col gap-2">
              {links.map((link, i) => (
                <Link key={link.href} href={link.href} onClick={() => setOpen(false)} aria-label={link.label} className="flex items-center justify-center gap-3 rounded-full py-3 text-3xl tracking-tight active:bg-neutral-100">
                  <svg viewBox="0 0 16 16" aria-hidden="true" className="mm-reveal size-4" style={delay(100 + i * 90)}>{SHAPES[i % 3]}</svg>
                  <span aria-hidden="true" className="whitespace-pre">
                    {[...link.label].map((char, c) => (
                      <span key={c} className="mm-reveal inline-block" style={delay(130 + i * 90 + c * 12)}>{char}</span>
                    ))}
                  </span>
                </Link>
              ))}
            </nav>
            <Link href="mailto:hello@coraklabs.com" className="mm-reveal text-sm text-neutral-500" style={delay(450)}>
              hello@coraklabs.com
            </Link>
          </div>
        </div>
      )}
    </div>
  );
}
