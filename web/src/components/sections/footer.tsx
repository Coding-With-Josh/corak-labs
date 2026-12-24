import Image from "next/image";
import Link from "next/link";

async function subscribe(formData: FormData) {
  "use server";
  // TODO: save formData.get("email") to your newsletter provider
}

const columns = [
  {
    title: "Pages",
    links: [
      { label: "Research", href: "/research" },
      { label: "Company", href: "/company" },
      { label: "Privacy Policy", href: "/privacy-policy" },
      { label: "Brand", href: "/brand" },
    ],
  },
  {
    title: "Socials",
    // TODO: add the real profile URLs
    links: [
      { label: "LinkedIn", href: "https://www.linkedin.com" },
      { label: "X (formerly Twitter)", href: "https://x.com" },
      { label: "Instagram", href: "https://www.instagram.com" },
      { label: "Brand", href: "/brand" },
    ],
  },
];

export default function CorakFooter() {
  return (
    <footer className="relative flex min-h-176 flex-col overflow-hidden bg-white font-sans text-black">
      <div className="relative z-10 flex flex-col gap-12 px-6 pt-16 lg:flex-row lg:justify-between lg:pl-11 lg:pr-24">
        <div className="w-full max-w-2xl">
          <h2 className="text-4xl tracking-tighter xl:text-5xl">
            Subscribe to our newsletter
          </h2>
          <form
            action={subscribe}
            className="mt-6 flex items-center rounded-full border-2 border-neutral-300 bg-neutral-100 p-1.5"
          >
            <input
              type="email"
              name="email"
              required
              aria-label="Email address"
              placeholder="hello@coraklabs.com"
              className="min-w-0 flex-1 bg-transparent px-5 text-lg tracking-tight outline-none placeholder:text-neutral-300 md:pl-8 md:text-3xl"
            />
            <button
              type="submit"
              className="active:scale-98 transition-all flex min-w-fit h-12 px-6 items-center justify-center rounded-full bg-black text-xl tracking-tight text-white hover:bg-neutral-800 md:px-10 md:text-2xl"
            >
              Subscribe
            </button>
          </form>
        </div>

        <div className="flex gap-10 md:gap-16">
          {columns.map((column) => (
            <nav key={column.title} aria-label={column.title}>
              <p className="mb-8 text-xl text-neutral-400">
                {column.title}
              </p>
              <ul className="space-y-4 text-lg tracking-tight md:text-2xl">
                {column.links.map((link) => (
                  <li key={link.label}>
                    <Link href={link.href} className="hover:opacity-60">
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
      <div className="absolute bottom-0 left-0 h-40 w-2/7 lg:h-118">
        <Image src="/1-hero.svg" alt="" fill className="object-cover transform rotate-180" />
      </div>
      <div className="absolute bottom-0 right-0 h-32 w-1/6 lg:h-94">
        <Image src="/2-hero.svg" alt="" fill className="object-cover" />
      </div>

      <div className="relative z-10 mt-auto px-6 pb-7 pt-16 md:px-9">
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
