import type { Metadata } from "next";
import Image from "next/image";
import CurtainLink from "@/components/curtain-link";
import Hero from "@/components/sections/hero";
import { Goal } from "@/components/sections/goal";
import { HowItWorks } from "@/components/sections/HOW-IT-WORKS";
import { siteTitle } from "@/lib/site";
import Video from "@/components/sections/video";
import LogoCloud from "@/components/sections/logo-cloud";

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
        <Hero />
        <LogoCloud />
        <Video />
        <Goal />
      </main>
    </>
  );
}
