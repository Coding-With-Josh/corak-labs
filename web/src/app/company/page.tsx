import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import Navbar from "@/components/sections/navbar";

export const metadata: Metadata = {
  title: "Company",
  description:
    "Corak Labs is an AI research lab focused on pattern recognition, assimilation and retention for AI.",
  alternates: { canonical: "/company" },
};

const socials = [
  { label: "LinkedIn", href: "https://www.linkedin.com/coraklabs" },
  { label: "X", href: "https://x.com/coraklabs" },
  { label: "Instagram", href: "https://www.instagram.com/coraklabs" },
];

export default function CompanyPage() {
  return (
    <>
      <Navbar />
      <main className="bg-white font-sans text-black">
        {/* Big picture; spacer matches the absolute Navbar height (h-16 / h-20). */}
        <div className="pt-16 md:pt-20">
          <div className="relative h-[62vh] min-h-80 w-full overflow-hidden bg-neutral-100 max-md:h-[52vh]">
            <Image
              src="/bg-2.png"
              alt=""
              fill
              priority
              sizes="100vw"
              className="object-cover"
            />
          </div>
        </div>

        <div className="mx-auto max-w-5xl px-6 pb-32 pt-16 md:px-9 md:pt-24">
          <h1 className="font-headline text-6xl leading-none tracking-tighter max-md:text-4xl">
            Corak Labs
          </h1>

          {/* Three-line description. */}
          <p className="mt-8 text-xl leading-relaxed tracking-tight max-md:mt-6 max-md:text-base">
            <span className="block">
              We build AI that recognizes, understands and remembers patterns in
              human behavior.
            </span>
            <span className="block">
              Our research focuses on inductive reasoning, pattern assimilation
              and long-term retention.
            </span>
            <span className="block">
              Pattern recognition, assimilation and retention for AI.
            </span>
          </p>

          <dl className="mt-20 grid grid-cols-2 gap-8 border-t border-black/10 pt-8 max-md:mt-14 max-md:grid-cols-1 max-md:gap-6">
            <div>
              <dt className="text-sm text-black opacity-50">Founder</dt>
              <dd className="mt-2 text-lg tracking-tight">Joshua Idele</dd>
            </div>
            <div>
              <dt className="text-sm text-black opacity-50">Date founded</dt>
              <dd className="mt-2 text-lg tracking-tight">November 2026</dd>
            </div>
          </dl>

          <div className="mt-20 flex flex-wrap items-center justify-between gap-6 border-t border-black/10 pt-8 max-md:mt-14">
            <Link
              href="mailto:hello@coraklabs.com"
              className="text-lg tracking-tight underline underline-offset-4 transition-opacity hover:opacity-60 active:scale-98"
            >
              hello@coraklabs.com
            </Link>
            <nav aria-label="Social links" className="flex flex-wrap gap-6">
              {socials.map((social) => (
                <Link
                  key={social.label}
                  href={social.href}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-lg tracking-tight transition-opacity hover:opacity-60 active:scale-98"
                >
                  {social.label}
                </Link>
              ))}
            </nav>
          </div>
        </div>
      </main>
    </>
  );
}
