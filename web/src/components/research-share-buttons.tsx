"use client";

import { useCallback } from "react";

const URL = "https://coraklabs.com/research/week-1-development";
const TITLE = "Corak Labs — Development update: Week 1";
const TEXT =
  "Our first tests of P-RAR on synthetic data: what worked, what didn’t and what comes next.";

function ShareIcon() {
  return (
    <svg
      width={18}
      height={18}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <circle cx="18" cy="9" r="3" />
      <path d="M21 15a9 9 0 0 0-9-9" />
      <path d="M22 4a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z" />
    </svg>
  );
}

function XIcon() {
  return (
    <svg
      width={18}
      height={18}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M18 6L6 18M6 6l12 12" />
    </svg>
  );
}

const buttonStyles =
  "flex h-10 w-10 items-center justify-center rounded-full border border-neutral-200 bg-white text-neutral-600 hover:bg-neutral-100 transition-all active:scale-95";

export function ResearchShareButtons() {
  const handleShare = useCallback(() => {
    if (typeof navigator !== "undefined" && navigator.share) {
      navigator.share({ title: TITLE, text: TEXT, url: URL });
    } else if (typeof navigator !== "undefined" && navigator.clipboard) {
      navigator.clipboard.writeText(URL);
    }
  }, [URL, TITLE, TEXT]);

  return (
    <div className="flex items-center gap-2">
      <button
        onClick={handleShare}
        className={buttonStyles}
        aria-label="Share"
      >
        <ShareIcon />
      </button>
      <a
        href="https://x.com/coraklabs"
        target="_blank"
        rel="noopener noreferrer"
        className={buttonStyles}
        aria-label="Follow on X"
      >
        <XIcon />
      </a>
    </div>
  );
}
