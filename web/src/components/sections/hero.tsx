import Image from "next/image";

// Back to front, so 1-hero sits on top. Fractions approximate the original
// 1512 × 982 design proportions while scaling with the viewport.
const art = [
  { src: "/3-hero.svg", left: "w-1/6", right: "w-1/6", height: "h-1/2" },
  { src: "/2-hero.svg", left: "w-3/10", right: "w-3/10", height: "h-2/5" },
  { src: "/1-hero.svg", left: "w-1/3", right: "w-2/5", height: "h-3/10" },
];

export default function CorakHero() {
  return (
    <section className="relative h-screen h-svh overflow-hidden bg-white font-sans text-black max-md:min-h-160">
      {/* guide lines */}
      <div className="absolute inset-x-0 top-1/3 h-px bg-gray-200 max-md:hidden" />
      <div className="absolute top-0 bottom-2/5 left-3/4 w-px bg-gray-200 max-md:hidden" />

      <div className="flex flex-col items-center justify-center h-full">
        <h1 className="text-6xl font-headline">A new intelligence model for AI</h1>
      </div>

      {(["left", "right"] as const).map((side) =>
        art.map((layer) => (
          <div key={side + layer.src}
            className={`absolute bottom-0 ${side === "left" ? "left-0" : "right-0"} ${layer[side]} ${layer.height}`}>
            <Image src={layer.src} alt="" fill loading="eager" className="object-cover object-top" />
          </div>
        ))
      )}
    </section>
  );
}

// Named alias so main's existing `import { Hero }` keeps working.
export const Hero = CorakHero;