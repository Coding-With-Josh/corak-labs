"use client";

import { useCallback, useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { joinWaitlist } from "@/app/actions/join-waitlist";

const STEPS = [
  { key: "email", title: "What's your email?", placeholder: "you@company.com" },
  { key: "name", title: "What's your first name?", placeholder: "Barry Allen" },
  { key: "linkedin", title: "What's your LinkedIn?", placeholder: "username (optional)" },
  { key: "heardFrom", title: "How did you hear about Corak Labs?", placeholder: "Select an option" },
] as const;

const OPTIONS = ["Directory", "Search engine", "Social media", "Friend or colleague", "Other"];
const round = "flex size-8 cursor-pointer items-center justify-center rounded-full bg-black/5 text-black/60 transition hover:bg-black/10 active:scale-95 disabled:cursor-default disabled:opacity-40";

// Timings taken from the reference video.
const CSS = `
@keyframes ea-mark { from { clip-path: inset(0 100% 0 0) } to { clip-path: inset(0 0 0 0) } }
@keyframes ea-fade { from { opacity: 0 } }
@keyframes ea-panel { from { opacity: 0; transform: scale(.96) } }
@keyframes ea-reveal { from { opacity: 0; filter: blur(6px) } }
@keyframes ea-exit { to { opacity: 0; filter: blur(6px); transform: translateY(-6px) } }
@keyframes ea-pop { from { opacity: 0; filter: blur(4px); transform: scale(.6) } }
@keyframes ea-menu { from { opacity: 0; transform: translateY(-4px) scale(.98) } }
@keyframes ea-spin { to { transform: rotate(1turn) } }
@keyframes ea-glow { 20%, 60% { opacity: .85 } }
.ea-mark { animation: ea-mark .6s steps(3) backwards }
.ea-octagon { clip-path: polygon(30% 0, 70% 0, 100% 30%, 100% 70%, 70% 100%, 30% 100%, 0 70%, 0 30%) }
.ea-fade { animation: ea-fade .2s ease-out backwards }
.ea-panel { animation: ea-panel .22s cubic-bezier(.2,.8,.2,1) backwards }
.ea-reveal { animation: ea-reveal .35s ease-out backwards }
.ea-exit { animation: ea-exit .25s ease-in forwards }
.ea-pop { animation: ea-pop .3s cubic-bezier(.2,.9,.3,1.3) backwards }
.ea-menu { animation: ea-menu .15s ease-out backwards; transform-origin: top }
.ea-close { opacity: 0; transition: opacity .15s }
.ea-close .ea-panel { transform: scale(.97); transition: transform .15s }
.ea-glow { opacity: 0; animation: ea-glow 1.8s ease-in-out }
.ea-wheel { position: absolute; inset: -50%; filter: blur(60px); animation: ea-spin 1.8s linear;
  background: conic-gradient(#c4b5fd, #d9f99d, #60a5fa, #22d3ee, #34d399, #fcd34d, #c4b5fd) }
@media (prefers-reduced-motion: reduce) { .ea-mark, .ea-reveal, .ea-panel, .ea-pop, .ea-menu, .ea-wheel { animation: none } }
`;

const delay = (ms: number) => ({ animationDelay: `${ms}ms` });

/** Letters blur in one after another, left to right. */
function Reveal({ text, start }: { text: string; start: number }) {
  let i = 0;
  return (
    <span aria-label={text}>
      {text.split(" ").map((word, w) => (
        <span key={w} aria-hidden="true">
          <span className="inline-block whitespace-nowrap">
            {[...word].map((char, c) => (
              <span key={c} className="ea-reveal inline-block" style={delay(start + i++ * 10)}>{char}</span>
            ))}
          </span>{" "}
        </span>
      ))}
    </span>
  );
}

function Icon({ d }: { d: string }) {
  return (
    <svg className="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}

// The button owns the open state, so the page only needs <EarlyAccess />.
export default function EarlyAccess() {
  const [open, setOpen] = useState(false);

  return (
    <>
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="mt-10 flex h-12 min-w-fit cursor-pointer items-center justify-center rounded-full bg-black px-6 text-xl tracking-tight text-white transition-all hover:bg-neutral-800 active:scale-98 max-md:mt-7 max-md:h-14 max-md:w-56 max-md:scale-85"
      >
        Get early access
      </button>
      {open && <EarlyAccessModal onClose={() => setOpen(false)} />}
    </>
  );
}

export function EarlyAccessModal({ onClose }: { onClose: () => void }) {
  const [step, setStep] = useState(0);
  const [leaving, setLeaving] = useState(false);
  const [closing, setClosing] = useState(false);
  const [menu, setMenu] = useState(false);
  const [sending, setSending] = useState(false);
  const [error, setError] = useState("");
  const [answers, setAnswers] = useState({ email: "", name: "", linkedin: "", heardFrom: "" });

  const done = step === STEPS.length;
  const field = STEPS[Math.min(step, STEPS.length - 1)];
  const value = answers[field.key];
  const valid =
    field.key === "email" ? /^\S+@\S+\.\S+$/.test(value) : field.key === "linkedin" || value.trim().length > 1;

  const close = useCallback(() => {
    setClosing(true);
    setTimeout(onClose, 150);
  }, [onClose]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && close();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close]);

  // Old step blurs up and out, a short pause, then the next one reveals.
  function go(to: number) {
    setLeaving(true);
    setMenu(false);
    setError("");
    setTimeout(() => {
      setStep(to);
      setLeaving(false);
    }, 350);
  }

  async function next() {
    if (!valid || sending || leaving) return;
    if (step < STEPS.length - 1) return go(step + 1);
    setSending(true);
    const result = await joinWaitlist(answers).catch(() => ({ ok: false }));
    if (result.ok) return go(STEPS.length);
    setSending(false);
    setError("Something went wrong. Please try again.");
  }

  const set = (v: string) => setAnswers((a) => ({ ...a, [field.key]: v }));
  const border = valid && value
    ? "border-orange-400 ring-3 ring-orange-100"
    : "border-neutral-200 focus-within:border-blue-300 focus-within:ring-4 focus-within:ring-blue-100";
  const joined = done || (sending && leaving); // drives the glow and footer

  // Render on <body>, and keep clicks from reaching whatever opened the modal.
  return createPortal(
    <div data-lenis-prevent onClick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" aria-label="Get early access" className={`fixed inset-0 z-50 flex items-center justify-center p-4 max-md:h-dvh max-md:items-start max-md:overflow-y-auto ${closing ? "ea-close" : ""}`}>
      <style>{CSS}</style>
      <div className="ea-fade absolute inset-0 bg-black/40" onClick={close} />
      {joined && (
        <div className="ea-glow pointer-events-none absolute inset-0 overflow-hidden">
          <div className="ea-wheel" />
        </div>
      )}

      {/* Mobile: auto height + scroll so short viewports never clip controls; desktop keeps h-160. */}
      <div className="ea-panel relative flex h-160 max-h-full w-full max-w-2xl flex-col items-center rounded-2xl bg-white p-8 text-center text-black shadow-sm max-md:my-auto max-md:h-auto max-md:min-h-96 max-md:overflow-y-auto max-md:p-5">
        <div className="absolute left-8 top-8 flex gap-2 max-md:left-5 max-md:top-5">
          <button type="button" className={round} aria-label="Previous" disabled={step === 0 || done || sending} onClick={() => go(step - 1)}><Icon d="M15 18l-6-6 6-6" /></button>
          <button type="button" className={round} aria-label="Next" disabled={done || !valid || step === STEPS.length - 1} onClick={next}><Icon d="M9 18l6-6-6-6" /></button>
        </div>
        <button type="button" className={`absolute right-8 top-8 ${round} max-md:right-5 max-md:top-5`} aria-label="Close" onClick={close}><Icon d="M18 6L6 18M6 6l12 12" /></button>

        {/* Clear the nav row and truncate long emails so they cannot collide or overflow on narrow phones. */}
        <div className="h-8 text-xs text-neutral-400 max-md:mt-9 max-md:text-[11px]">
          {step > 0 && (
            <div className="ea-reveal">
              Joining as
              <span className="block text-neutral-700 max-md:truncate">{answers.email}</span>
            </div>
          )}
        </div>

        <div key={step} className={`flex w-full flex-1 flex-col items-center justify-center ${leaving ? "ea-exit" : ""}`}>
          {done ? (
            <>
              <div className="ea-pop flex size-10 items-center justify-center rounded-full bg-green-500 text-white" style={delay(500)}>
                <Icon d="M5 13l4 4L19 7" />
              </div>
              <h2 className="mt-4 text-2xl tracking-tight max-md:mt-3 max-md:text-lg"><Reveal text="Woohoo!" start={700} /></h2>
              <p className="ea-reveal mt-3 max-w-sm text-sm text-neutral-500 max-md:mt-2 max-md:text-xs" style={delay(850)}>
                You&apos;re on the waitlist now. If you don&apos;t see an email from us, check spam or search for hello@coraklabs.com.
              </p>
              <button type="button" onClick={close} className="ea-reveal mt-6 cursor-pointer rounded-full bg-neutral-100 px-6 py-3 hover:bg-neutral-200 max-md:mt-4 max-md:px-5 max-md:py-2.5 max-md:text-sm" style={delay(950)}>Continue</button>
            </>
          ) : (
            <form className="w-full max-w-md" onSubmit={(e) => { e.preventDefault(); next(); }}>
              <h2 className="mb-6 text-2xl tracking-tight max-md:mb-4 max-md:text-lg max-md:leading-snug"><Reveal text={field.title} start={step === 0 ? 300 : 0} /></h2>
              <div className="ea-reveal relative flex items-center gap-2 max-md:gap-1.5" style={delay(step === 0 ? 420 : 120)}>
                {field.key === "heardFrom" ? (
                  <button type="button" aria-expanded={menu} onClick={() => setMenu(!menu)} className={`flex h-12 flex-1 cursor-pointer items-center justify-between rounded-full border px-5 max-md:px-4 max-md:text-sm ${border}`}>
                    <span className={value ? "" : "text-neutral-400"}>{value || field.placeholder}</span>
                    <span className="text-neutral-400"><Icon d="M6 9l6 6 6-6" /></span>
                  </button>
                ) : (
                  <label className={`flex h-12 flex-1 items-center rounded-full border px-5 transition-colors max-md:px-4 ${border}`}>
                    {field.key === "linkedin" && <span className="max-md:shrink-0">linkedin.com/in/</span>}
                    <input
                      key={field.key}
                      autoFocus
                      type={field.key === "email" ? "email" : "text"}
                      // Chrome often ignores "off"; this value stops its suggestions.
                      autoComplete="one-time-code"
                      data-1p-ignore
                      data-lpignore="true"
                      spellCheck={false}
                      aria-label={field.title}
                      placeholder={field.placeholder}
                      value={value}
                      onChange={(e) => set(e.target.value.replace(/^.*linkedin\.com\/in\//, ""))}
                      className={`min-w-0 flex-1 bg-transparent text-base max-md:text-sm outline-none ${field.key === "linkedin" ? "max-md:max-w-24" : ""}`}
                    />
                  </label>
                )}
                {valid && (
                  <button type="submit" disabled={sending} aria-label="Continue" className="ea-pop flex size-10 shrink-0 cursor-pointer items-center justify-center rounded-full bg-neutral-100 hover:bg-neutral-200">
                    {sending ? <span className="size-4 animate-spin rounded-full border-2 border-neutral-300 border-t-neutral-700" /> : <Icon d="M5 12h14M13 6l6 6-6 6" />}
                  </button>
                )}
                {menu && (
                  <ul data-lenis-prevent className="ea-menu absolute inset-x-0 top-14 z-10 rounded-2xl border border-neutral-200 bg-white p-2 text-left shadow-lg max-md:max-h-52 max-md:overflow-y-auto">
                    {OPTIONS.map((option) => (
                      <li key={option}>
                        <button type="button" onClick={() => { set(option); setMenu(false); }} className="w-full cursor-pointer rounded-lg px-3 py-2 text-left text-sm hover:bg-neutral-100 max-md:py-2.5">{option}</button>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
              <p aria-live="polite" className="mt-3 h-5 text-sm text-red-600 max-md:mt-2 max-md:h-auto max-md:min-h-5 max-md:text-xs">{error}</p>
            </form>
          )}
        </div>

        <p className="flex items-center gap-2 text-xs text-neutral-500">
          {done ? (
            <span className="ea-pop flex size-4 items-center justify-center rounded-full bg-green-500 text-white">
              <Icon d="M5 13l4 4L19 7" />
            </span>
          ) : (
            <svg viewBox="0 0 16 16" className={`size-4 -rotate-90 ${sending ? "animate-spin" : ""}`} fill="none" strokeWidth="2" aria-hidden="true">
              <circle cx="8" cy="8" r="6" className="stroke-neutral-200" />
              <circle cx="8" cy="8" r="6" className="stroke-neutral-500 transition-all duration-500" pathLength="100" strokeDasharray={`${sending ? 25 : (step / STEPS.length) * 100} 100`} />
            </svg>
          )}
          {joined ? "Joined waitlist" : "Your info"}
        </p>
      </div>
    </div>,
    document.body,
  );
}