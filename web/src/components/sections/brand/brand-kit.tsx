"use client";

import Image from "next/image";
import { useState, type ReactNode } from "react";

const logos = [
  { name: "Logo", src: "/logo.svg", w: 109, h: 34 },
  { name: "Wordmark", src: "/word-mark.svg", w: 1430, h: 162 },
];

const art = [1, 2, 3].map((n) => ({ name: `Artwork ${n}`, src: `/${n}-hero.svg` }));

const colours = [
  { name: "Corak orange", hex: "#FF6600", swatch: "bg-[#FF6600] text-black" },
  { name: "Corak brown", hex: "#793000", swatch: "bg-[#793000] text-white" },
  { name: "Black", hex: "#000000", swatch: "bg-black text-white" },
  { name: "White", hex: "#FFFFFF", swatch: "border border-black/10 bg-white text-black" },
];

const mistakes = [
  { label: "Stretch it", why: "Scale width and height together.", style: "scale-x-150" },
  { label: "Tilt it", why: "The logo always sits level.", style: "-rotate-12" },
  { label: "Recolour it", why: "Use the colours that come in the file.", style: "hue-rotate-180" },
  { label: "Add a shadow", why: "Keep it flat.", style: "drop-shadow-[0_14px_8px_rgba(0,0,0,0.5)]" },
  { label: "Fade it", why: "Show it at full strength.", style: "opacity-20" },
  { label: "Bury it", why: "Give it a calm, plain background.", style: "", busy: true },
];

const pill =
  "cursor-pointer rounded-full bg-black/5 px-4 py-2 text-sm transition hover:bg-black/10 active:scale-95";

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="border-t border-black/10 py-16 md:py-24">
      <h2 className="mb-10 font-headline text-3xl tracking-tighter md:text-4xl">{title}</h2>
      {children}
    </section>
  );
}

function savePng({ name, src, w, h }: (typeof logos)[number]) {
  const img = new window.Image();
  img.onload = () => {
    const canvas = document.createElement("canvas");
    canvas.width = 2400;
    canvas.height = Math.round((2400 * h) / w);
    canvas.getContext("2d")?.drawImage(img, 0, 0, canvas.width, canvas.height);
    const link = document.createElement("a");
    link.href = canvas.toDataURL("image/png");
    link.download = `corak-${name.toLowerCase()}.png`;
    link.click();
  };
  img.src = src;
}

export default function BrandKit() {
  const [broken, setBroken] = useState<number | null>(null);
  const [notice, setNotice] = useState({ key: "", text: "" });
  const mistake = broken === null ? null : mistakes[broken];

  async function copy(key: string, value: string, isFile = false) {
    let text = "Copied";
    try {
      let content = value;
      if (isFile) {
        const response = await fetch(value);
        if (!response.ok) throw new Error();
        content = await response.text();
      }
      await navigator.clipboard.writeText(content);
    } catch {
      text = "Copy failed";
    }
    setNotice({ key, text });
    setTimeout(() => setNotice({ key: "", text: "" }), 1500);
  }

  const label = (key: string, idle: string) => (notice.key === key ? notice.text : idle);

  const actions = (src: string) => (
    <>
      <button type="button" className={pill} onClick={() => copy(src, src, true)}>
        {label(src, "Copy SVG")}
      </button>
      <a href={src} download className={pill}>
        Download SVG
      </a>
    </>
  );

  return (
    <div className="px-6 md:px-16">
      <header className="pb-10 pt-20 md:pt-32">
        <p className="text-sm text-neutral-500">Brand assets</p>
        <h1 className="intro-letter mt-6 text-5xl leading-none tracking-tighter md:text-8xl">
          Go on, try to break our logo.
        </h1>
      </header>

      <div className="pb-20">
        <div
          className={`relative flex h-80 items-center justify-center overflow-hidden rounded-2xl border transition-colors md:h-112 ${mistake ? "border-red-500" : "border-black/10"}`}
        >
          {mistake?.busy && <Image src="/1-hero.svg" alt="" fill className="object-cover" />}
          {/* The dashed box shows the clear space: half the logo's height on every side. */}
          <div className={`relative border border-dashed p-8 md:p-10 ${mistake ? "border-transparent" : "border-black/20"}`}>
            <Image
              src="/logo.svg"
              alt="Corak Labs logo"
              width={109}
              height={34}
              className={`h-auto w-48 transition-all duration-500 motion-reduce:transition-none md:w-64 ${mistake?.style ?? ""}`}
            />
          </div>
        </div>

        <p aria-live="polite" className={`mt-4 min-h-12 text-lg tracking-tight ${mistake ? "text-red-600" : ""}`}>
          {mistake ? `Please don’t. ${mistake.why}` : "This is how it should look, with room to breathe."}
        </p>

        <div className="mt-2 flex flex-wrap gap-2">
          {mistakes.map((item, i) => (
            <button
              key={item.label}
              type="button"
              aria-pressed={broken === i}
              onClick={() => setBroken(broken === i ? null : i)}
              className={`${pill} ${broken === i ? "!bg-black text-white" : ""}`}
            >
              {item.label}
            </button>
          ))}
          <button type="button" className={pill} onClick={() => setBroken(null)}>
            Fix it
          </button>
        </div>
      </div>

      <Section title="Logos">
        <div className="grid gap-8 lg:grid-cols-2">
          {logos.map((logo) => (
            <div key={logo.src}>
              <div className="flex h-56 items-center justify-center rounded-2xl border border-black/10 p-10">
                <Image src={logo.src} alt={logo.name} width={logo.w} height={logo.h} className="h-auto w-full max-w-sm" />
              </div>
              <div className="mt-4 flex flex-wrap items-center gap-2">
                <h3 className="mr-auto text-lg tracking-tight">{logo.name}</h3>
                {actions(logo.src)}
                <button type="button" className={pill} onClick={() => savePng(logo)}>
                  Download PNG
                </button>
              </div>
            </div>
          ))}
        </div>
      </Section>

      <Section title="Colour">
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          {colours.map((colour) => (
            <button
              key={colour.hex}
              type="button"
              onClick={() => copy(colour.hex, colour.hex)}
              className={`flex h-56 cursor-pointer flex-col justify-end rounded-2xl p-5 text-left ${colour.swatch}`}
            >
              <span className="text-lg tracking-tight">{colour.name}</span>
              <span className="text-sm">{label(colour.hex, colour.hex)}</span>
            </button>
          ))}
        </div>
      </Section>

      {/* <Section title="Type">
        <div className="space-y-10">
          <div>
            <p className="font-headline text-5xl tracking-tighter md:text-7xl">Galaxie Copernicus</p>
            <p className="mt-3 text-neutral-500">For headlines.</p>
          </div>
          <div>
            <p className="text-5xl tracking-tighter md:text-7xl">Suisse</p>
            <p className="mt-3 text-neutral-500">For everything else.</p>
          </div>
        </div>
      </Section>

      <Section title="Artwork">
        <div className="grid gap-8 md:grid-cols-3">
          {art.map((item) => (
            <div key={item.src}>
              <div className="relative h-56 overflow-hidden rounded-2xl">
                <Image src={item.src} alt={item.name} fill className="object-cover" />
              </div>
              <div className="mt-4 flex flex-wrap gap-2">{actions(item.src)}</div>
            </div>
          ))}
        </div>
      </Section> */}

      <Section title="Our name">
        <div className="grid gap-8 text-2xl tracking-tight md:grid-cols-2">
          <p>
            <span className="mb-2 block text-sm text-neutral-500">Write</span>
            Corak Labs
          </p>
          <p className="text-neutral-400 line-through">
            <span className="mb-2 block text-sm">Don’t write</span>
            CorakLabs, CORAK labs
          </p>
        </div>
      </Section>
    </div>
  );
}