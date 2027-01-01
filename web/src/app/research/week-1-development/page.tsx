import type { Metadata } from "next";
import Image from "next/image";
import type { ReactNode } from "react";
import Navbar from "@/components/sections/navbar";
import CorakFooter from "@/components/sections/footer";
import EarlyAccess from "@/components/early-access-modal";

export const metadata: Metadata = {
  title: "Development update: Week 1",
  description: "Early results from testing P-RAR on computer-generated data.",
  alternates: { canonical: "/research/week-1-development" },
};

const toc = [
  ["what", "What is P-RAR?"],
  ["testing", "How we tested it"],
  ["results", "What worked"],
  ["limits", "What doesn’t work yet"],
  ["next", "What’s next"],
];

const results = [
  ["Weekends vs weekdays", "about 6 min", "about 50 min"],
  ["Sudden change of habit", "about 26 min", "about 95 min"],
  ["Slow drift in timing", "about 18 min", "about 70 min"],
  ["Steady daily routine", "about 4 min", "about 4 min"],
];

function Section({ id, title, children }: { id: string; title: string; children: ReactNode }) {
  return (
    <section id={id} className="scroll-mt-24 space-y-5 pt-16">
      <h2 className="font-headline text-3xl tracking-tight md:text-4xl">{title}</h2>
      {children}
    </section>
  );
}

export default function WeekOnePage() {
  return (
    <>
      <Navbar />
      <main className="bg-white px-6 pt-16 font-sans text-black md:px-16 md:pt-20">
        <header className="mx-auto max-w-4xl py-20 text-center md:py-28">
          <h1 className="font-headline text-5xl leading-none tracking-tighter md:text-7xl">Development update: week 1</h1>
          <p className="mx-auto mt-6 max-w-2xl text-xl leading-relaxed text-neutral-600">
            Our first tests of P-RAR: what improved, what didn’t and next steps.
          </p>
          <a href="#results" className="mt-8 inline-block rounded-full bg-black px-6 py-3 text-white hover:bg-neutral-800">
            Read the results
          </a>
        </header>

        {/* <div className="relative aspect-video w-[50vw] overflow-hidden rounded-2xl border border-neutral-300 mx-auto">
          <Image src="/week-1.webp" alt="" fill loading="eager" sizes="100vw" className="object-contain" />
        </div> */}

        <div className="grid gap-10 pb-32 pt-16 lg:grid-cols-4">
          <aside className="h-fit space-y-8 text-sm lg:sticky lg:top-28">
            <nav aria-label="On this page">
              <ol className="space-y-3">
                {toc.map(([id, label], i) => (
                  <li key={id}>
                    <a href={`#${id}`} className="flex gap-3 hover:opacity-60">
                      <span className="text-neutral-400">0{i + 1}</span>
                      {label}
                    </a>
                  </li>
                ))}
              </ol>
            </nav>
            <dl className="space-y-4 border-t border-black/10 pt-6">
              <div>
                <dt className="text-neutral-500">Published</dt>
                <dd>1 January 2027</dd>
              </div>
              <div>
                <dt className="text-neutral-500">Category</dt>
                <dd>Research and development</dd>
              </div>
              <div>
                <dt className="text-neutral-500">Author</dt>
                <dd>Joshua Idele</dd>
              </div>
            </dl>
          </aside>

          <article className="max-w-2xl text-lg leading-relaxed lg:col-span-3 lg:ml-16">
            <p className="border-l-2 border-orange-500 pl-5">
              All results here come from computer-generated data, not real people. P-RAR is not yet validated.
            </p>

            <Section id="what" title="What is P-RAR?">
              <p>P-RAR learns the patterns in a routine to estimate whether something will happen today, and when. It works in three stages.</p>
              <ol className="list-decimal space-y-3 pl-6">
                <li><span className="font-medium">Recognition:</span> collect what happened and notice what repeats.</li>
                <li><span className="font-medium">Assimilation:</span> gather the relevant patterns, form several possible answers, then choose between them. We call that last step Induction.</li>
                <li><span className="font-medium">Retention:</span> remember what happened and recall it when needed.</li>
              </ol>
            </Section>

            <Section id="testing" title="How we tested it">
              <p>We invented routines with known patterns, such as weekends that differ from weekdays or a sudden change of habit. Each guess could only use information available at the time it was made.</p>
              <p>We built two versions and compared them side by side.</p>
            </Section>

            <Section id="results" title="What worked">
              <p>Typical timing error, compared with always guessing your usual time:<sup>1</sup></p>
              <div className="overflow-x-auto">
                <table className="w-full text-left text-base">
                  <thead>
                    <tr className="border-b border-black">
                      <th className="py-3 pr-4 font-normal">Situation</th>
                      <th className="py-3 pr-4 font-normal">P-RAR</th>
                      <th className="py-3 font-normal">Usual time</th>
                    </tr>
                  </thead>
                  <tbody>
                    {results.map(([situation, ours, usual]) => (
                      <tr key={situation} className="border-b border-black/10">
                        <td className="py-3 pr-4">{situation}</td>
                        <td className="py-3 pr-4">{ours}</td>
                        <td className="py-3 text-neutral-500">{usual}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <p>Using only the past week did about as well after sudden changes and drift. Learning from a related event, such as when you woke up, improved from about 14 minutes off to under 4.<sup>2</sup></p>
            </Section>

            <Section id="limits" title="What doesn’t work yet">
              <ul className="list-disc space-y-3 pl-6">
                <li>Judging whether something will happen is slightly worse than a simple average.</li>
                <li>Time ranges aim to be right 80% of the time, but were mostly right 67–76% of the time.</li>
                <li>With no real pattern, it still sometimes gives a time instead of saying “not sure”.</li>
              </ul>
              <p>We set 38 checks before the final test and passed 14.</p>
            </Section>

            <Section id="next" title="What’s next">
              <p>Next is a closed pilot with an app (platform not decided), tested first by me and people close to me. A public pilot for up to 10–50 people will follow, and the link will be shared with the waitlist.</p>
              <div className="flex flex-col items-start">
                <EarlyAccess />
              </div>
            </Section>

            <ol className="mt-20 list-decimal space-y-2 border-t border-black/10 pl-5 pt-6 text-sm text-neutral-500">
              <li>Timing error in minutes, averaged over 40 reserved test seeds (50 simulated days each). Lower is better.</li>
              <li>On the companion-dependence scenario, predicting from a related event improved from about 14 minutes off to under 4.</li>
            </ol>
          </article>
        </div>
      </main>
      <CorakFooter />

      <div className="progressive-blur bottom-blur" aria-hidden="true">
        {[1, 2, 3, 4, 5, 6, 7, 8].map((n) => (
          <div key={n} className={`layer blur-${n}`} />
        ))}
      </div>
    </>
  );
}