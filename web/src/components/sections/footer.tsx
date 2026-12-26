import Image from "next/image";
import Link from "next/link";

import SubscribeForm from "@/components/subscribe-form";

const columns: { title: string; links: { label: string; href: string; target?: string }[] }[] = [
  {
    title: "Pages",
    links: [
      { label: "Research", href: "/research" },
      { label: "Company", href: "/company" },
      { label: "Privacy Policy", href: "/privacy-policy" },
      { label: "Brand assets", href: "/brand" },
    ],
  },
  {
    title: "Socials",
    // TODO: add the real profile URLs
    links: [
      // { label: "LinkedIn", href: "https://www.linkedin.com/company/coraklabs", target: "_blank" },
      { label: "X (formerly Twitter)", href: "https://x.com/coraklabs", target: "_blank" },
      // { label: "Instagram", href: "https://www.instagram.com/coraklabs", target: "_blank" },
    ],
  },
];

export default function CorakFooter() {
  return (
    <footer className="relative flex min-h-176 max-md:min-h-0 flex-col overflow-hidden bg-white font-sans text-black">
      <div className="relative z-10 flex flex-col gap-12 px-6 pt-16 lg:flex-row lg:justify-between lg:pl-11 lg:pr-24">
        <div className="w-full max-w-xl">
          <h2 className="text-3xl tracking-tighter font-headline">
            Subscribe to our newsletter
          </h2>
          <SubscribeForm />
        </div>

        <div className="flex gap-18 max-md:gap-10">
          {columns.map((column) => (
            <nav key={column.title} aria-label={column.title}>
              <p className="mb-8 text-md text-neutral-400">
                {column.title}
              </p>
              <ul className="space-y-2 text-lg tracking-tight">
                {column.links.map((link) => (
                  <li key={link.label}>
                    <Link
                      href={link.href}
                      className="hover:opacity-60"
                      target={link.target}
                      rel={link.target ? "noopener noreferrer" : undefined}
                    >
                      {link.label}
                    </Link>
                  </li>
                ))}
              </ul>
            </nav>
          ))}
        </div>
      </div>

      {/* artwork */}
      <div className="absolute bottom-0 left-0 h-40 w-2/7 lg:h-118 max-md:hidden">
        <Image src="/1-hero.svg" alt="" fill className="object-cover transform rotate-x-180" />
      </div>
      <div className="absolute bottom-0 right-0 h-32 w-1/6 lg:h-94 max-md:hidden">
        <Image src="/2-hero.svg" alt="" fill className="object-cover" />
      </div>

      <div className="relative z-10 mt-auto px-6 bottom-[-3rem] max-md:bottom-0 pb-7 pt-16 md:px-9">
        <Image
          src="/footer-lockup.svg"
          alt="Corak Labs"
          width={1430}
          height={162}
          className="h-auto w-full"
        />
      </div>
    </footer>
  );
}
