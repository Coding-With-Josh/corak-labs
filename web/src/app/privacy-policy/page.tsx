import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Privacy Policy",
  description:
    "How Corak Labs handles privacy and data on its website and for the unreleased Corak Rex app.",
  alternates: { canonical: "/privacy-policy" },
};

export default function PrivacyPolicyPage() {
  return (
    <main className="min-h-dvh flex-1 bg-black px-6 pb-24 pt-40 text-white">
      <div className="mx-auto max-w-5xl">
        <h1 className="text-4xl  tracking-tight">Privacy Policy</h1>
        {/* Supplied copy goes here. */}
        <section
          aria-label="Privacy policy content"
          className="mt-16 min-h-[60vh] border-t border-white/10"
        />
      </div>
    </main>
  );
}
