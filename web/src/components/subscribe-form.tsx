"use client";

import { useActionState } from "react";
import { subscribe } from "@/app/actions/subscribe";

export default function SubscribeForm() {
  const [state, action, pending] = useActionState(subscribe, null);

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
          className="min-w-0 flex-1 bg-transparent px-5 text-2xl tracking-tight outline-none placeholder:text-neutral-300 md:pl-8"
        />
        <button
          type="submit"
          disabled={pending}
          className="flex h-14 min-w-fit cursor-pointer items-center justify-center rounded-full bg-black px-6 text-xl tracking-tight text-white transition-all hover:bg-neutral-800 active:scale-98 disabled:opacity-60 md:px-10 md:text-2xl"
        >
          {pending ? "Saving..." : "Subscribe"}
        </button>
      </form>
      <p
        aria-live="polite"
        className={`mt-3 px-5 text-base ${state?.ok === false ? "text-red-600" : "text-neutral-500"}`}
      >
        {state?.message}
      </p>
    </>
  );
}
