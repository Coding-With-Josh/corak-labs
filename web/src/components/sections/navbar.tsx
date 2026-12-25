import Image from "next/image";
import Link from "next/link";
import MobileMenu from "@/components/mobile-menu";

const links = [
  { label: "Research", href: "/research" },
  { label: "Company", href: "/company" },
  { label: "Privacy Policy", href: "/privacy-policy" },
];

export default function Navbar() {
  return (
    <header className="absolute inset-x-0 top-0 z-20 flex h-16 items-center justify-between bg-white px-5 py-2 font-sans leading-none tracking-tight text-black md:grid md:grid-cols-[1fr_auto_1fr] md:h-20 md:px-8 md:py-0 md:text-base lg:px-16 lg:text-lg">
      <nav aria-label="Main" className="hidden gap-10 max-lg:gap-4 md:flex">
        {links.map((link) => (
          <Link key={link.href} href={link.href} className="hover:opacity-60 transition-all active:scale-98">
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
        className="hidden justify-self-end items-center gap-2 underline underline-offset-2 hover:opacity-60 transition-all active:scale-98 md:inline-flex"
      >
        hello@coraklabs.com
      </Link>
      <MobileMenu links={links} />
    </header>
  );
}
