"use client";

import Image from "next/image";
import Link from "next/link";
import { EarlyAccessModal } from "@/components/early-access-modal";
import { useEffect, useState } from "react";

const CSS = `
@keyframes mm-fade { from { opacity: 0 } }
@keyframes mm-card { from { opacity: 0; transform: translateY(-8px) scale(.94) } }
@keyframes mm-rise { from { transform: translateY(100%) } }
@keyframes mm-reveal { from { opacity: 0; filter: blur(6px) } }
.mm-fade { animation: mm-fade .2s ease-out backwards }
.mm-card { animation: mm-card .25s cubic-bezier(.2,.8,.2,1) backwards; transform-origin: top right }
.mm-rise { animation: mm-rise .6s cubic-bezier(.2,.8,.2,1) backwards }
.mm-reveal { animation: mm-reveal .35s ease-out backwards }
@media (prefers-reduced-motion: reduce) { .mm-card, .mm-rise, .mm-reveal { animation: none } }
`;

// Back to front, like the hero.
const art = [
  { src: "/3-hero.svg", size: "h-28 w-1/6" },
  { src: "/2-hero.svg", size: "h-20 w-3/10" },
  { src: "/1-hero.svg", size: "h-12 w-1/3" },
];

const delay = (ms: number) => ({ animationDelay: `${ms}ms` });

export default function MobileMenu({ links }: { links: { label: string; href: string }[] }) {
  const [open, setOpen] = useState(false);
  const [closing, setClosing] = useState(false);
  const [signup, setSignup] = useState(false);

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
      <button
        type="button"
        aria-label={open ? "Close menu" : "Open menu"}
        aria-expanded={open}
        onClick={open ? close : () => setOpen(true)}
        className="relative z-50 flex size-10 cursor-pointer items-center justify-center rounded-full bg-transparent outline-none transition focus-visible:ring-2 focus-visible:ring-black/20 active:scale-95"
      >
        {/* two lines that cross into an X */}
        <span className={`absolute h-0.5 w-6 rounded-full bg-black transition duration-300 ${active ? "rotate-45" : "-translate-y-1"}`} />
        <span className={`absolute h-0.5 w-6 rounded-full bg-black transition duration-300 ${active ? "-rotate-45" : "translate-y-1"}`} />
      </button>

      {open && (
        <div className={`fixed inset-0 z-40 transition-opacity duration-150 ${closing ? "opacity-0" : ""}`}>
          <style>{CSS}</style>
          <div className="mm-fade absolute inset-0 bg-black/40" onClick={close} />
          <div className="mm-card absolute inset-x-3 top-16 overflow-hidden rounded-2xl bg-white shadow-sm">
            <nav aria-label="Mobile" className="flex flex-col items-center px-6 pt-10 text-center">
              {links.map((link, i) => (
                <Link key={link.href} href={link.href} onClick={() => setOpen(false)} aria-label={link.label} className="py-3 text-center text-lg tracking-tight active:opacity-60">
                  <span aria-hidden="true" className="whitespace-pre">
                    {[...link.label].map((char, c) => (
                      <span key={c} className="mm-reveal inline-block" style={delay(100 + i * 90 + c * 12)}>{char}</span>
                    ))}
                  </span>
                </Link>
              ))}
            </nav>
            <div className="mm-reveal flex flex-col items-center" style={delay(350)}>
              <button
                type="button"
                onClick={() => {
                  setOpen(false);
                  setSignup(true);
                }}
                className="mt-7 flex h-14 w-56 cursor-pointer items-center justify-center rounded-full bg-black text-base tracking-tight text-white active:scale-98"
              >
                Join early access
              </button>
              <Link href="mailto:hello@coraklabs.com" className="mt-4 text-xs text-neutral-500">
                hello@coraklabs.com
              </Link>
            </div>
            <div className="relative mt-4 h-28">
              {(["left-0", "right-0"] as const).map((side) =>
                art.map((layer, i) => (
                  <div key={side + layer.src} className={`mm-rise absolute bottom-0 ${side} ${layer.size}`} style={delay(150 + i * 120)}>
                    <Image src={layer.src} alt="" fill className="object-cover object-top" />
                  </div>
                )),
              )}
            </div>
          </div>
        </div>
      )}

      {/* Outside the menu, so closing the menu leaves it open. */}
      {signup && <EarlyAccessModal onClose={() => setSignup(false)} />}
    </div>
  );
}