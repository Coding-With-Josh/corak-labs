"use client";

import { useActionState } from "react";
import { subscribe } from "@/app/actions/subscribe";

export default function SubscribeForm() {
  const [state, action, pending] = useActionState(subscribe, null);

  return (
    <>
      <form action={action} className="mt-6 flex items-center rounded-full border-2 border-neutral-300 bg-neutral-100 px-1 py-1">
        <input type="hidden" name="source" value="newsletter" />
        <input type="text" name="website" tabIndex={-1} autoComplete="off" aria-hidden="true" className="hidden" />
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
      <p aria-live="polite" className={`mt-3 px-5 text-base ${state?.ok === false ? "text-red-600" : "text-neutral-500"}`}>
        {state?.message}
      </p>
    </>
  );
}

"use server";

import { Resend } from "resend";

export type SubscribeState = { ok: boolean; message: string } | null;

const FROM = "Josh from Corak Labs <hello@coraklabs.com>";

const EMAILS = {
  newsletter: {
    subject: "You're subscribed to Corak Labs",
    text: "Hi there,\n\nThanks for subscribing to the Corak Labs newsletter. Reply to this email any time, it comes straight to us.\n\nJosh",
  },
  waitlist: {
    subject: "You've joined the Corak Labs waitlist",
    text: "Hi there,\n\nYou're on the Corak Labs waitlist. We'll email you as soon as your seat is ready.\n\nJosh",
  },
};

export async function subscribe(_previous: SubscribeState, formData: FormData): Promise<SubscribeState> {
  const email = String(formData.get("email") ?? "").trim().toLowerCase();
  const firstName = String(formData.get("name") ?? "").trim().slice(0, 80);
  const source = formData.get("source") === "waitlist" ? "waitlist" : "newsletter";
  const success = { ok: true, message: "Thanks, you're on the list." };

  // Hidden field that only bots fill in.
  if (formData.get("website")) return success;

  if (!/^\S+@\S+\.\S+$/.test(email)) {
    return { ok: false, message: "Please enter a valid email address." };
  }

  const resend = new Resend(process.env.RESEND_API_KEY);

  // Don't email someone who is already on the list.
  const existing = await resend.contacts.get({ email });
  if (existing.data) return success;

  const saved = await resend.contacts.create({ email, firstName: firstName || undefined });
  if (saved.error) {
    console.error(saved.error);
    return { ok: false, message: "Something went wrong. Please try again." };
  }

  // The contact is already saved, so a failed welcome email only gets logged.
  const sent = await resend.emails.send({ from: FROM, to: email, ...EMAILS[source] });
  if (sent.error) console.error(sent.error);

  return success;
}

