import type { Metadata } from "next";
import { Analytics } from "@vercel/analytics/next";
import { SpeedInsights } from "@vercel/speed-insights/next";
import { Geist_Mono } from "next/font/google";
import localFont from "next/font/local";
import CurtainTransitionProvider from "@/components/curtain-transition";
import Navbar from "@/components/sections/navbar";

import TextReveal02Runner from "@/components/text-reveal-02-runner";
import {
  siteDescription,
  siteName,
  siteTitle,
  siteUrl,
  xHandle,
  xUrl,
} from "@/lib/site";
import "./globals.css";
import "lenis/dist/lenis.css";
import SmoothScroll from "@/components/smooth-scroll";

// All five static weights are registered at build time (Phase 3: missing weight
// would force synthetic bolding for  used on the landing page).
const suisseIntl = localFont({
  src: [
    { path: "../fonts/SuisseIntl-Light.ttf", weight: "300", style: "normal" },
    { path: "../fonts/SuisseIntl-Regular.ttf", weight: "400", style: "normal" },
    { path: "../fonts/SuisseIntl-Medium.ttf", weight: "500", style: "normal" },
    {
      path: "../fonts/SuisseIntl-SemiBold.ttf",
      weight: "600",
      style: "normal",
    },
    { path: "../fonts/SuisseIntl-Bold.ttf", weight: "700", style: "normal" },
  ],
  // Renamed so Tailwind's --font-sans mapping is not self-referential.
  variable: "--font-suisse-intl",
  display: "swap", // Phase 2: never paint invisible text while fonts load.
  fallback: ["Arial", "Helvetica", "sans-serif"], // Phase 2: runtime asset failure.
  adjustFontFallback: "Arial", // Phase 2: limit CLS during swap.
});

// Book weight of Galaxie Copernicus, registered so Tailwind's font-headline
// utility has a real self-hosted @font-face behind its CSS variable.
const galaxieCopernicus = localFont({
  src: "../fonts/GalaxieCopernicus-Book.ttf",
  weight: "400",
  style: "normal",
  // Distinct from Tailwind's --font-headline theme token (avoids a circular var).
  variable: "--font-galaxie-copernicus",
  display: "swap", // Phase 2: never paint invisible text while fonts load.
  fallback: ["Georgia", "Times New Roman", "serif"], // Phase 2: runtime asset failure.
  adjustFontFallback: "Times New Roman", // Phase 2: limit CLS during swap.
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

const navLinks = [
  { label: "Corak Rex", href: "/corak-rex" },
  { label: "Research", href: "/research" },
  { label: "About", href: "/about" },
  { label: "Privacy Policy", href: "/privacy-policy" },
];

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title: {
    default: siteTitle,
    template: `%s | ${siteName}`,
  },
  description: siteDescription,
  alternates: { canonical: "/" },
  openGraph: {
    siteName,
    type: "website",
    locale: "en_US",
    images: [
      {
        url: "/og.jpg",
        width: 1200,
        height: 630,
        alt: siteTitle,
      },
    ],
  },
  twitter: {
    card: "summary_large_image",
    site: xHandle,
    images: ["/og.jpg"],
  },
  robots: {
    index: true,
    follow: true,
  },
  icons: {
    icon: "/favicon.ico",
  },
};

const jsonLd = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "Organization",
      name: siteName,
      url: siteUrl,
      logo: `${siteUrl}/logo.svg`,
      description: `Corak Labs is an AI research lab building a new intelligence model for AI. ${siteDescription}`,
      sameAs: [xUrl],
    },
    {
      "@type": "WebSite",
      name: siteName,
      url: siteUrl,
    },
  ],
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      // className keeps Suisse applied even if the Tailwind variable mapping
      // regresses; variable feeds @theme inline --font-sans.
      className={`${suisseIntl.variable} ${suisseIntl.className} ${galaxieCopernicus.variable} ${geistMono.variable} h-full antialiased`}
    >
      <head>
        <script
          type="application/ld+json"
          // Replace < so a value can never close this script tag (script injection).
          dangerouslySetInnerHTML={{
            __html: JSON.stringify(jsonLd).replace(/</g, "\\u003c"),
          }}
        />
      </head>
      <body className="min-h-full flex flex-col font-sans bg-white">
        {/* <Navbar />
        <CurtainTransitionProvider>
          <TextReveal02Runner>{children}</TextReveal02Runner>
        </CurtainTransitionProvider> */}
        {/* Site-wide lagged Lenis scroll, including the root page. */}
        <SmoothScroll>{children}</SmoothScroll>
        {/* First-party Vercel telemetry (client components); all routes inherit via root layout. */}
        <Analytics />
        <SpeedInsights />
      </body>
    </html>
  );
}
