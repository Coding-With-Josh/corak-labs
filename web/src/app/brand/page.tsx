import type { Metadata } from "next";
import BrandKit from "@/components/sections/brand/brand-kit";
import CorakFooter from "@/components/sections/footer";
import Navbar from "@/components/sections/navbar";

export const metadata: Metadata = {
  title: "Brand assets",
  description: "Corak Labs logos, colours, type and artwork, with guidance on using them.",
  alternates: { canonical: "/brand" },
};

export default function BrandPage() {
  return (
    <>
      <Navbar />
      <main className="bg-white pt-16 font-sans text-black md:pt-20">
        <BrandKit />
      </main>

      <CorakFooter />

      {["top-blur", "bottom-blur"].map((edge) => (
        <div key={edge} className={`progressive-blur ${edge}`} aria-hidden="true">
          {[1, 2, 3, 4, 5, 6, 7, 8].map((n) => (
            <div key={n} className={`layer blur-${n}`} />
          ))}
        </div>
      ))}
    </>
  );
}