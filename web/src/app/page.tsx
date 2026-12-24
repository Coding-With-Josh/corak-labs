import type { Metadata } from "next";
import Image from "next/image";
import CurtainLink from "@/components/curtain-link";
import Hero from "@/components/sections/hero";
import { Goal } from "@/components/sections/goal";
import { HowItWorks } from "@/components/sections/HOW-IT-WORKS";
import { siteTitle } from "@/lib/site";
import Video from "@/components/sections/video";
import LogoCloud from "@/components/sections/logo-cloud";
import CorakFooter from "@/components/sections/footer";
import Navbar from "@/components/sections/navbar";
import Intro from "@/components/intro";

export const metadata: Metadata = {
  title: { absolute: siteTitle },
  description:
    "Corak Labs builds AI that recognizes, understands and remembers patterns in human behavior, and is making Corak Rex for iOS first.",
  alternates: { canonical: "/" },
};

const pageLinks = [
  { label: "Corak Rex", href: "/corak-rex" },
  { label: "Research", href: "/research" },
  { label: "About", href: "/about" },
  { label: "Privacy Policy", href: "/privacy-policy" },
];

export default function Home() {
  return (
    <>
      <main>
        <Intro />
        <Navbar/>
        <Hero />
        <LogoCloud />
        <Video />
        <Goal />
        <CorakFooter />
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
