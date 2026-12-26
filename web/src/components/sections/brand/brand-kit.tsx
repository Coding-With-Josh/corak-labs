"use client";

import Image from "next/image";
import { useState, type ReactNode } from "react";
import Backgrounds from "./backgrounds";

const logos = [
  { name: "Logo", src: "/logo.svg", w: 109, h: 34 },
  { name: "Wordmark", src: "/word-mark.svg", w: 1430, h: 162 },
];

const art = [1, 2, 3].map((n) => ({ name: `Artwork ${n}`, src: `/${n}-hero.svg` }));

const colours = [
  { name: "Corak orange", hex: "#FF6600", swatch: "bg-[#FF6600] text-black" },
  { name: "Corak brown", hex: "#793000", swatch: "bg-[#793000] text-white" },
  { name: "Corak peach", hex: "#FFD0B1", swatch: "bg-[#FFD0B1] text-black" },
  { name: "Black", hex: "#000000", swatch: "bg-black text-white" },
  { name: "White", hex: "#FFFFFF", swatch: "border border-black/10 bg-white text-black" },
];

const misuse = [
  { rule: "Do not stretch or compress the logo.", style: "scale-x-150" },
  { rule: "Do not rotate the logo.", style: "-rotate-12" },
  { rule: "Do not change its colours.", style: "hue-rotate-180" },
  { rule: "Do not add shadows or effects.", style: "drop-shadow-[0_10px_6px_rgba(0,0,0,0.5)]" },
  { rule: "Do not reduce its opacity.", style: "opacity-20" },
  { rule: "Do not place it on busy imagery.", style: "", busy: true },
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
  const [notice, setNotice] = useState({ key: "", text: "" });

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
      <header className="pb-16 pt-20 md:pb-24 md:pt-32">
        <p className="text-sm text-neutral-500">Brand assets</p>
        <h1 className="intro-letter mt-6 max-w-4xl text-4xl leading-tight tracking-tighter md:text-6xl">
          Guidelines for using the Corak Labs brand.
        </h1>
        <p className="mt-6 max-w-2xl text-lg leading-relaxed text-neutral-600">
          Our logo, colours and name, with the rules for using them. Please use the files as they
          are provided.
        </p>
      </header>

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

      <Section title="Clear space">
        <div className="flex h-80 items-center justify-center rounded-2xl border border-black/10">
          <div className="border border-dashed border-black/30 p-8 md:p-10">
            <Image src="/logo.svg" alt="Corak Labs logo" width={109} height={34} className="h-auto w-48 md:w-64" />
          </div>
        </div>
        <p className="mt-4 max-w-2xl text-lg leading-relaxed">
          Keep a margin of at least half the logo’s height on every side.
        </p>
      </Section>

      <Section title="Incorrect usage">
        <ul className="grid gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-3">
          {misuse.map((item) => (
            <li key={item.rule}>
              <div className="relative flex h-48 items-center justify-center overflow-hidden rounded-2xl border border-black/10">
                {item.busy && <Image src="/1-hero.svg" alt="" fill className="object-cover" />}
                <Image src="/logo.svg" alt="" width={109} height={34} className={`relative h-auto w-32 ${item.style}`} />
              </div>
              <p className="mt-3 text-base">{item.rule}</p>
            </li>
          ))}
        </ul>
      </Section>

      <Section title="Backgrounds">
        <Backgrounds />
      </Section>

      <Section title="Colour">
        <div className="grid grid-cols-2 gap-4 md:grid-cols-5">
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