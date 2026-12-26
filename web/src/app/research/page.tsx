import CorakFooter from "@/components/sections/footer";
import Navbar from "@/components/sections/navbar";
import Releases from "@/components/sections/research/releases";
import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Research",
  description:
    "Research at Corak Labs explores AI that recognizes, understands and remembers patterns in human behavior.",
  alternates: { canonical: "/research" },
};

export default function ResearchPage() {
  return (
      <>
      <main>
        <Navbar/>
        <div className="w-full mt-50 flex flex-col items-center justify-center">
          <h1 className="text-2xl font-headline tracking-tighter max-w-4xl text-black text-center opacity-80">We’re leading research across inductive reasoning, pattern assimilation, and long-term retention; systems that adapt to human behaviour, shaping intelligence that remembers.</h1>
        </div>
        <Releases />
        <CorakFooter/>
      </main>

       <div className="progressive-blur top-blur" aria-hidden="true">
        <div className="layer blur-1" />
        <div className="layer blur-2" />
        <div className="layer blur-3" />
        <div className="layer blur-4" />
        <div className="layer blur-5" />
        <div className="layer blur-6" />
        <div className="layer blur-7" />
        <div className="layer blur-8" />
      </div>

      <div className="progressive-blur bottom-blur" aria-hidden="true">
        <div className="layer blur-1" />
        <div className="layer blur-2" />
        <div className="layer blur-3" />
        <div className="layer blur-4" />
        <div className="layer blur-5" />
        <div className="layer blur-6" />
        <div className="layer blur-7" />
        <div className="layer blur-8" />
      </div>
    </>
  );
}
