import type { Metadata } from "next";
import Link from "next/link";
import type { ReactNode } from "react";
import Navbar from "@/components/sections/navbar";
import CorakFooter from "@/components/sections/footer";

export const metadata: Metadata = {
  title: "Company",
  description:
    "Corak Labs is an AI research lab focused on pattern recognition, assimilation and retention for AI.",
  alternates: { canonical: "/company" },
};

const areas = [
  {
    title: "Pattern recognition",
    text: "Noticing what repeats in the way a person speaks, works and decides, not only what they state outright.",
  },
  {
    title: "Assimilation",
    text: "Folding new examples and experience into what a system already understands about someone.",
  },
  {
    title: "Retention",
    text: "Keeping what has been learned over time, so people do not have to repeat themselves.",
  },
];

const facts = [
  { label: "Founder", value: "Joshua Idele" },
  { label: "Founded", value: "November 2026" },
  { label: "Based in", value: "Benin City, Nigeria" },
];

/** A ruled section: label on the left, content on the right. */
function Section({ label, children }: { label: string; children: ReactNode }) {
  return (
    <section className="grid gap-6 border-t border-black/10 py-16 md:grid-cols-4 md:gap-8 md:py-24">
      <h2 className="text-sm text-neutral-500">{label}</h2>
      <div className="md:col-span-3">{children}</div>
    </section>
  );
}

export default function CompanyPage() {
  return (
    <>
      <Navbar />
      <main className="bg-white px-6 pt-16 font-sans text-black md:px-16 md:pt-20">
        <header className="py-20 md:py-32">
          <p className="text-sm text-neutral-500">Corak Labs</p>
          <h1 className="intro-letter mt-6 max-w-4xl text-4xl leading-tight tracking-tighter md:text-6xl">
            An AI research lab working on intelligence that learns the patterns in human behavior.
          </h1>
        </header>

        <Section label="Our mission">
          <p className="max-w-3xl text-2xl leading-snug tracking-tight md:text-3xl">
            To create artificial intelligence that can observe, understand and remember the patterns in human behavior. AI that adapts to each person, instead of making people adapt to it.
          </p>
        </Section>

        <Section label="Research focus">
          <p className="max-w-2xl text-lg leading-relaxed">
            Our work is built around inductive reasoning: learning from patterns, examples and experience.
          </p>
          <div className="mt-12 grid gap-8 md:grid-cols-3">
            {areas.map((area) => (
              <div key={area.title} className="border-t border-black pt-4">
                <h3 className="text-xl tracking-tight">{area.title}</h3>
                <p className="mt-3 text-base leading-relaxed text-neutral-600">{area.text}</p>
              </div>
            ))}
          </div>
        </Section>

        {/* <Section label="Why we started">
          <div className="max-w-2xl space-y-5 text-lg leading-relaxed">
            <p>
              Corak began with a frustration. Moving between AI tools, our founder kept repeating what he meant, how he works and what he actually wanted.
            </p>
            <p>
              That led to a question: what if AI could understand us not just from what we say, but from the patterns in how we say and do things?
            </p>
          </div>
        </Section> */}

        <Section label="Company">
          <dl className="grid gap-8 md:grid-cols-3">
            {facts.map((fact) => (
              <div key={fact.label}>
                <dt className="text-sm text-neutral-500">{fact.label}</dt>
                <dd className="mt-2 text-lg tracking-tight">{fact.value}</dd>
              </div>
            ))}
          </dl>
        </Section>

        <Section label="Get in touch">
          <p className="max-w-2xl text-lg leading-relaxed">
            For research, partnership and investor enquiries, write to us.
          </p>
          <Link href="mailto:hello@coraklabs.com" className="mt-4 inline-block text-2xl tracking-tight underline underline-offset-4 hover:opacity-60 md:text-3xl">
            hello@coraklabs.com
          </Link>
        </Section>
      </main>

      <CorakFooter />

      {["top-blur", "bottom-blur"].map((edge) => (
        <div key={edge} className={`progressive-blur ${edge}`} aria-hidden="true">
          {[1, 2, 3, 4, 5, 6, 7, 8].map((n) => (
            <div key={n} className={`layer blur-${n}`} />
          ))}
        </div>
      ))}
    </>
  );
}