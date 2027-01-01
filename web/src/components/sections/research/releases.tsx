import Image from "next/image";
import Link from "next/link";

const FEATURED = {
  title: "Development update: Week 1",
  date: "1 January 2027",
  summary:
    "Our first tests of P-RAR on computer-generated data: what worked, what didn’t and what comes next.",
  image: "/week-1.webp",
  href: "/research/week-1-development",
};

// Add an href once a document is published.
const DOCUMENTS: { title: string; image: string; href?: string }[] = [
  // { title: "P-RAR technical foundation v0.1", image: "/bg.png" },
  // { title: "Experimental protocol v0.1", image: "/step-2.png" },
  // { title: "Research gap and positioning", image: "/step-3.png" },
  // { title: "Research roadmap", image: "/bg-2.png" },
];

const pill =
  "flex h-11 shrink-0 items-center justify-center rounded-full px-5 text-base tracking-tight max-sm:px-4 max-sm:text-sm";
const button = `${pill} bg-black text-white transition-all hover:bg-neutral-800 active:scale-98`;

export default function Releases() {
  return (
    <section
      aria-label="Releases"
      className="mx-auto mb-32 mt-26 w-full max-w-6xl px-6 text-black md:px-9"
    >
      <article className="grid items-center gap-8 md:grid-cols-2 md:gap-14">
        <div className="relative aspect-[1251/816] w-full overflow-hidden border rounded-md border-neutral-300">
          <Image
            src={FEATURED.image}
            alt=""
            width={1251}
            height={816}
            loading="eager"
            sizes="(min-width: 768px) 50vw, 100vw"
            className="object-contain"
          />
        </div>
        <div className="flex flex-col items-start">
          <p className="text-sm text-neutral-500">Latest, {FEATURED.date}</p>
          <h2 className="mt-3 text-3xl leading-tight tracking-tight md:text-5xl">
            {FEATURED.title}
          </h2>
          <p className="mt-4 text-lg leading-relaxed text-neutral-600">
            {FEATURED.summary}
          </p>
          <Link href={FEATURED.href} className={`${button} mt-8`}>
            Read more
          </Link>
        </div>
      </article>

      {DOCUMENTS.length > 0 ? (
        <>
          <h2 className="mt-28 border-b border-black pb-4 text-xl tracking-tight">
            Documents
          </h2>
          <ul>
            {DOCUMENTS.map((doc) => (
              <li
                key={doc.title}
                className="flex items-center gap-5 border-b border-black/10 py-5"
              >
                <div className="relative size-16 shrink-0 overflow-hidden rounded-md bg-neutral-100 md:size-20">
                  <Image
                    src={doc.image}
                    alt=""
                    fill
                    sizes="80px"
                    className="object-cover"
                  />
                </div>
                <div className="min-w-0 flex-1">
                  <h3 className="text-lg leading-snug tracking-tight md:text-2xl">
                    {doc.title}
                  </h3>
                  <p className="mt-1 text-sm opacity-50">Corak Labs</p>
                </div>
                {doc.href ? (
                  <Link href={doc.href} className={button}>
                    Read more
                  </Link>
                ) : (
                  <span className={`${pill} bg-neutral-100 text-neutral-500`}>
                    Coming soon
                  </span>
                )}
              </li>
            ))}
          </ul>
        </>
      ) : (
        <div className="mt-28 flex items-end justify-between border-b border-black pb-4">
          <h2 className="text-xl tracking-tight">Documents</h2>
          <span className="text-xl tracking-tight">Coming soon</span>
        </div>
      )}
    </section>
  );
}
