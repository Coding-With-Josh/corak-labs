"use client";

import Image from "next/image";
import { useState } from "react";

// Square, cut square, octagon: the same geometry the intro animation draws.
const SQUARE = "M1.31 7.89 Q1.31 1.89 7.31 1.89 L25.21 1.89 Q31.21 1.89 31.21 7.89 L31.21 25.79 Q31.21 31.79 25.21 31.79 L7.31 31.79 Q1.31 31.79 1.31 25.79Z";
const CUT = "M38.9 7.89 Q38.9 1.89 44.9 1.89 L59.8 1.89 Q64.3 6.39 68.8 10.89 L68.8 25.79 Q68.8 31.79 62.8 31.79 L47.9 31.79 Q43.4 27.29 38.9 22.79Z";
const OCTAGON = "M76.5 10.31 Q81 5.81 85.5 1.31 L98.55 1.31 Q103.05 5.81 107.55 10.31 L107.55 23.36 Q103.05 27.86 98.55 32.36 L85.5 32.36 Q81 27.86 76.5 23.36Z";

const themes = [
  { name: "On white", note: "Recommended", box: "border border-black/10 bg-white", first: "#793000", rest: "#FF6600", file: "corak-logo-on-white" },
  { name: "On black", note: "Recommended", box: "bg-black", first: "#FFD0B1", rest: "#FF6600", file: "corak-logo-on-black" },
  { name: "On orange", note: "Allowed", box: "bg-[#FF6600]", first: "#FFD0B1", rest: "#000000", file: "corak-logo-on-orange" },
];

const logoSvg = (first: string, rest: string) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="1090" height="340" viewBox="0 0 109 34" fill="none" stroke-width="2.33" stroke-linejoin="round"><path d="${SQUARE}" stroke="${first}"/><path d="${CUT}" stroke="${rest}"/><path d="${OCTAGON}" stroke="${rest}" fill="${rest}"/></svg>`;

const toUrl = (svg: string) => `data:image/svg+xml,${encodeURIComponent(svg)}`;

const pill = "cursor-pointer rounded-full bg-black/5 px-4 py-2 text-sm transition hover:bg-black/10 active:scale-95";

function savePng(src: string, file: string) {
  const img = new window.Image();
  img.onload = () => {
    const canvas = document.createElement("canvas");
    canvas.width = 2180;
    canvas.height = 680;
    canvas.getContext("2d")?.drawImage(img, 0, 0, canvas.width, canvas.height);
    const link = document.createElement("a");
    link.href = canvas.toDataURL("image/png");
    link.download = `${file}.png`;
    link.click();
  };
  img.src = src;
}

export default function Backgrounds() {
  const [copied, setCopied] = useState("");

  async function copy(file: string, svg: string) {
    try {
      await navigator.clipboard.writeText(svg);
      setCopied(file);
      setTimeout(() => setCopied(""), 1500);
    } catch {
      setCopied("");
    }
  }

  return (
    <>
      <p className="mb-10 max-w-2xl text-lg leading-relaxed">
        Use white or black wherever you can, with orange on top. An orange background is allowed
        when the piece calls for it.
      </p>
      <div className="grid gap-8 md:grid-cols-3">
        {themes.map((theme) => {
          const svg = logoSvg(theme.first, theme.rest);
          const url = toUrl(svg);
          return (
            <div key={theme.file}>
              <div className={`flex h-64 items-center justify-center rounded-2xl ${theme.box}`}>
                <Image src={url} alt={`Corak Labs logo ${theme.name.toLowerCase()}`} width={109} height={34} className="h-auto w-48" />
              </div>
              <h3 className="mt-4 text-lg tracking-tight">{theme.name}</h3>
              <p className="text-sm text-neutral-500">
                {theme.note}. Square in {theme.first}.
              </p>
              <div className="mt-3 flex flex-wrap gap-2">
                <button type="button" className={pill} onClick={() => copy(theme.file, svg)}>
                  {copied === theme.file ? "Copied" : "Copy SVG"}
                </button>
                <a href={url} download={`${theme.file}.svg`} className={pill}>
                  SVG
                </a>
                <button type="button" className={pill} onClick={() => savePng(url, theme.file)}>
                  PNG
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </>
  );
}