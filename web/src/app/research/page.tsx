import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Research",
  description:
    "Research at Corak Labs explores AI that recognizes, understands and remembers patterns in human behavior.",
  alternates: { canonical: "/research" },
};

export default function ResearchPage() {
  return (
    <main className="min-h-dvh flex-1 bg-black px-6 pb-24 pt-40 text-white">
      <div className="mx-auto max-w-5xl">
        <h1 className="text-4xl  tracking-tight">Research</h1>
        {/* Supplied copy goes here. */}
        <section
          aria-label="Research content"
          className="mt-16 min-h-[60vh] border-t border-white/10"
        />
      </div>
    </main>
  );
}
