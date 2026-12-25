import Image from "next/image";
import EarlyAccess from "@/components/early-access-modal";

// Back to front, so 1-hero sits on top. Fractions approximate the original
// 1512 × 982 design proportions while scaling with the viewport.
const art = [
  { src: "/3-hero.svg", left: "w-1/6", right: "w-1/6", height: "h-1/2" },
  { src: "/2-hero.svg", left: "w-3/10", right: "w-3/10", height: "h-2/5" },
  { src: "/1-hero.svg", left: "w-1/3", right: "w-2/5", height: "h-3/10" },
];

const delay = (ms: number) => ({ animationDelay: `${ms}ms` });
const headline = "A new intelligence model for AI";

export default function CorakHero() {
  let letter = 0;

  return (
    <section className="relative h-screen overflow-hidden bg-white font-sans text-black max-md:min-h-160">
      {/* guide lines */}
      <div className="absolute inset-x-0 top-1/3 h-px bg-gray-200 max-md:hidden" />
      <div className="absolute top-0 bottom-2/5 left-3/4 w-px bg-gray-200 max-md:hidden" />

      <div className="relative flex flex-col items-center pt-64 text-center max-md:px-6 max-md:pt-24">
        <h1 className="whitespace-nowrap font-headline text-7xl leading-none tracking-tighter max-md:whitespace-normal max-md:text-5xl">
          <span className="sr-only">{headline}</span>
          {headline.split(" ").map((word, w) => (
            <span key={w} aria-hidden="true">
              <span className="inline-block">
                {[...word].map((char, c) => (
                  <span key={c} className="intro-letter inline-block" style={delay(200 + letter++ * 15)}>{char}</span>
                ))}
              </span>{" "}
            </span>
          ))}
        </h1>
        <p style={delay(700)} className="intro-letter mt-4 text-xl leading-7 tracking-tight max-md:mt-4 max-md:text-base max-md:leading-snug">
          Inductive intelligence that ensures proactivity and personality in AI{" "}
          <br className="max-md:hidden" />
          systems through pattern recognition, assimilation and retention.
        </p>
        <div className="intro-letter flex flex-col items-center" style={delay(850)}>
          <EarlyAccess />
        </div>
      </div>

      {(["left", "right"] as const).map((side) =>
        art.map((layer, i) => (
          <div
            key={side + layer.src}
            style={delay(100 + i * 120)}
            className={`intro-rise absolute bottom-0 ${side === "left" ? "left-0" : "right-0"} ${layer[side]} ${layer.height}`}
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
    </section>
  );
}

// Named alias so main's existing `import { Hero }` keeps working.
export const Hero = CorakHero;