import Image from "next/image";
import Link from "next/link";
import { RiExternalLinkLine } from "@remixicon/react";

const links = [
  { label: "Research", href: "/research" },
  { label: "Company", href: "/company" },
  { label: "Privacy Policy", href: "/privacy-policy" },
];

export default function Navbar() {
  return (
    <header className="absolute inset-x-0 top-0 z-20 flex h-16 items-center justify-between bg-white px-8 py-2 font-sans text-lg leading-none tracking-tight text-black md:grid md:grid-cols-[1fr_auto_1fr] md:h-20 md:px-16 md:py-0">
      <nav aria-label="Main" className="flex max-md:gap-6 order-2 md:order-0">
        {links.map((link) => (
          <Link key={link.href} href={link.href} className="hover:opacity-60 transition-all active:scale-98 max-md:text-sm">
            {link.label}
          </Link>
        ))}
      </nav>
      <Link href="/" className="order-1 md:order-0">
        <Image
          src="/logo.svg"
          alt="Corak Labs home"
          width={108}
          height={32}
          loading="eager"
          data-intro-logo
          className="h-auto w-24 md:w-20 max-md:w-16"
        />
      </Link>
      <Link
        href="mailto:hello@coraklabs.com"
        className="hidden justify-self-end flex items-center gap-2 underline underline-offset-2 hover:opacity-60 transition-all active:scale-98 md:inline-flex"
      >
        hello@coraklabs.com
        {/* <RiExternalLinkLine size={18} className="shrink-0" /> */}
      </Link>
    </header>
  );
}
