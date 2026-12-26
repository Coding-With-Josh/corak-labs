import Image from "next/image";
import Link from "next/link";

type Release = {
  title: string;
  author: string;
  image: string;
  href: string;
};

// Placeholder releases — swap titles, authors, cover art, and hrefs with real publications.
const RELEASES: Release[] = [
  // {
  //   title: "P-RAR technical foundation v0.1",
  //   author: "Corak Labs",
  //   image: "/bg.png",
  //   href: "/research",
  // },
  // {
  //   title: "Experimental protocol v0.1",
  //   author: "Corak Labs",
  //   image: "/step-2.png",
  //   href: "/research",
  // },
  // {
  //   title: "Research gap and positioning",
  //   author: "Corak Labs",
  //   image: "/step-3.png",
  //   href: "/research",
  // },
  // {
  //   title: "Research roadmap",
  //   author: "Corak Labs",
  //   image: "/bg-2.png",
  //   href: "/research",
  // },
];

export default function Releases() {
  return (
    <section aria-labelledby="releases-heading" className=" flex flex-col items-center my-32 w-full px-6 max-md:mt-20 md:px-9">
      <h2 id="releases-heading" className="text-3xl tracking-tight text-black max-md:text-2xl">
        No releases yet
      </h2>

      {/* Native horizontal scroll: no JS, snap points for touch and trackpad. */}
      <div
        data-lenis-prevent
        role="region"
        aria-label="Releases"
        tabIndex={0}
        className="no-scrollbar mt-8 flex snap-x snap-mandatory gap-6 overflow-x-auto pb-4 max-md:gap-4"
      >
        {RELEASES.map((release) => (
          <article key={release.title} className="w-96 shrink-0 snap-start max-sm:w-[70vw]">
            <div className="relative aspect-[2/3] w-full overflow-hidden rounded-md bg-neutral-100">
              <Image
                src={release.image}
                alt=""
                fill
                sizes="(max-width: 640px) 70vw, 288px"
                className="object-cover"
              />
            </div>

            <div className="mt-4 flex items-start justify-between gap-3">
              <div className="min-w-0">
                <h3 className="text-lg leading-snug tracking-tight text-black">{release.title}</h3>
                {/* Low-opacity author line, as specified. */}
                <p className="mt-1 text-sm text-black opacity-50">{release.author}</p>
              </div>
              {/* Same pill treatment as the early-access trigger button, sized for cards. */}
              <Link
                href={release.href}
                className="flex h-11 shrink-0 cursor-pointer items-center justify-center rounded-full bg-black px-5 text-base tracking-tight text-white transition-all hover:bg-neutral-800 active:scale-98 max-sm:px-4 max-sm:text-sm"
              >
                Read more
              </Link>
            </div>
          </article>
        ))}
      </div>
    </section>
  );
}
