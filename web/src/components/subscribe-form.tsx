"use client";

import { useActionState, useEffect, useRef, useState } from "react";
import { subscribe } from "@/app/actions/subscribe";

import { Spinner } from "@/components/ui/spinner";
import { TextMorph } from "@/components/core/text-morph";

export default function SubscribeForm() {
  const [state, action, pending] = useActionState(subscribe, null);
  const [showSuccess, setShowSuccess] = useState(false);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    if (timerRef.current) {
      clearTimeout(timerRef.current);
      timerRef.current = null;
    }

    if (state?.ok === true) {
      setShowSuccess(true);
      timerRef.current = setTimeout(() => {
        setShowSuccess(false);
        timerRef.current = null;
      }, 3000);
    } else if (state?.ok === false) {
      setShowSuccess(false);
    }
  }, [state]);

  useEffect(() => {
    return () => {
      if (timerRef.current) {
        clearTimeout(timerRef.current);
      }
    };
  }, []);

  return (
    <>
      <form
        action={action}
        className="mt-6 flex items-center rounded-full border-2 border-neutral-300 bg-neutral-100 px-1 py-1"
      >
        <input type="hidden" name="source" value="newsletter" />
        <input
          type="text"
          name="website"
          tabIndex={-1}
          autoComplete="off"
          aria-hidden="true"
          className="hidden"
        />
        <input
          type="email"
          name="email"
          required
          aria-label="Email address"
          placeholder="hello@coraklabs.com"
          className="min-w-0 flex-1 bg-transparent px-5 max-md:px-3 text-2xl tracking-tight outline-none placeholder:text-neutral-300 md:pl-8"
        />
        <button
          type="submit"
          disabled={pending || showSuccess}
          className="flex h-14 min-w-fit cursor-pointer items-center justify-center rounded-full bg-black px-6 max-md:px-4 text-xl max-md:text-lg tracking-tight text-white transition-all hover:bg-neutral-800 active:scale-98 disabled:opacity-60 md:px-10 md:text-2xl"
        >
          {pending ? (
            <Spinner type="apple" size="lg" variant="chrome" />
          ) : showSuccess ? (
            <TextMorph>Done</TextMorph>
          ) : (
            <TextMorph>Subscribe</TextMorph>
          )}
        </button>
      </form>
      {state?.ok === false && (
        <p aria-live="polite" className="mt-3 px-5 text-base text-red-600">
          {state.message}
        </p>
      )}
    </>
  );
}
