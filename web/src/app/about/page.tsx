import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "About",
  description:
    "Corak Labs is an AI research lab building systems that understand human behavior through pattern recognition.",
  alternates: { canonical: "/about" },
};

export default function AboutPage() {
  return (
    <main className="min-h-dvh flex-1 bg-black px-6 pb-24 pt-40 text-white">
      <div className="mx-auto max-w-5xl">
        <h1 className="text-4xl  tracking-tight">About</h1>
        {/* Supplied copy goes here. */}
        <section
          aria-label="About content"
          className="mt-16 min-h-[60vh] border-t border-white/10"
        />
      </div>
    </main>
  );
}
