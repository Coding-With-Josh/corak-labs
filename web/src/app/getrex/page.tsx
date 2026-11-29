import type { Metadata } from "next";
import Image from "next/image";
import CurtainLink from "@/components/curtain-link";

export const metadata: Metadata = {
  title: "Join the Waitlist",
  description:
    "You have joined the waitlist for Corak Rex, coming to iOS first, then Mac, Windows and Android.",
  alternates: { canonical: "/getrex" },
};

const pageLinks = [
  { label: "Corak Rex", href: "/corak-rex" },
  { label: "Research", href: "/research" },
  { label: "About", href: "/about" },
  { label: "Privacy Policy", href: "/privacy-policy" },
];

export default function Home() {
  return (
    <main className="relative flex h-screen w-full flex-1 flex-col bg-black text-white overflow-x-hidden">
      <div className="mx-auto flex w-full max-w-fit flex-1 flex-col items-start justify-center gap-8 px-6 py-32">
        <h1 className="max-w-2xl font-sans text-3xl  tracking-tight">
          Thanks for joining the waitlist. We’re excited to bring to you the
          future of Artificial intelligence. Using Corak Rex, users could
          finally have an AI assistant that speaks their language, both in lingo
          and in habits.
        </h1>
        <div className="flex items-center justify-start gap-4">
          <button className="cursor-pointer bg-white text-black text-[25.88px] tracking-tight h-[56px] px-[30px] rounded-full">
            Download now
          </button>
          <button className="cursor-pointer bg-transparent hover:bg-accent/10 transition-all duration-500 text-accent text-[25.88px] tracking-tight h-[54px] px-[30px] rounded-full">
            Source code
          </button>
        </div>
      </div>

      {/* <nav
        aria-label="Site pages"
        className="mx-auto flex w-full max-w-5xl flex-wrap gap-x-8 gap-y-3 border-t border-white/10 px-6 py-10 text-sm text-white/60"
      >
        {pageLinks.map((link) => (
          <CurtainLink
            key={link.href}
            href={link.href}
            className="transition-colors duration-150 hover:text-white"
          >
            {link.label}
          </CurtainLink>
        ))}
      </nav> */}

      <Image
        src="/logo.svg"
        className="absolute bottom-6 right-6 w-[10rem]"
        width={100}
        height={100}
        alt="Corak Labs"
      />
    </main>
  );
}
