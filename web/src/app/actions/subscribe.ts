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

export async function subscribe(
  _previous: SubscribeState,
  formData: FormData,
): Promise<SubscribeState> {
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

  const saved = await resend.contacts.create({
    email,
    firstName: firstName || undefined,
  });
  if (saved.error) {
    console.error(saved.error);
    return { ok: false, message: "Something went wrong. Please try again." };
  }

  // The contact is already saved, so a failed welcome email only gets logged.
  const sent = await resend.emails.send({
    from: FROM,
    to: email,
    ...EMAILS[source],
  });
  if (sent.error) console.error(sent.error);

  return success;
}
