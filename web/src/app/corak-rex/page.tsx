import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Corak Rex",
  description:
    "Corak Rex is Corak Labs' unreleased AI assistant, coming to iOS first, then Mac, Windows and Android.",
  alternates: { canonical: "/corak-rex" },
};

export default function CorakRexPage() {
  return (
    <main className="min-h-dvh flex-1 bg-black px-6 pb-24 pt-40 text-white">
      <div className="mx-auto max-w-5xl">
        <h1 className="text-4xl  tracking-tight">Corak Rex</h1>
        {/* Supplied copy goes here. */}
        <section
          aria-label="Corak Rex content"
          className="mt-16 min-h-[60vh] border-t border-white/10"
        />
      </div>
    </main>
  );
}
