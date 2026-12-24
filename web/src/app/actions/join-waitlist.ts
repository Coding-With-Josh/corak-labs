"use server";

import { Resend } from "resend";

export async function joinWaitlist(input: { email: string; name: string; linkedin: string; heardFrom: string }) {
  const email = input.email.trim().toLowerCase();
  const [firstName = "", ...rest] = input.name.trim().slice(0, 120).split(/\s+/);
  const segmentId = process.env.RESEND_WAITLIST_SEGMENT_ID;
  if (!segmentId) console.error("Waitlist: RESEND_WAITLIST_SEGMENT_ID is not set");
  if (!/^\S+@\S+\.\S+$/.test(email) || !firstName || !segmentId) return { ok: false };

  const resend = new Resend(process.env.RESEND_API_KEY);
  const details = {
    email,
    firstName,
    lastName: rest.join(" "),
    properties: {
      linkedin: input.linkedin.slice(0, 100) || "-",
      heard_from: input.heardFrom.slice(0, 50),
    },
  };

  // Newsletter subscribers may already exist, so update instead of creating.
  const existing = await resend.contacts.get({ email });
  if (existing.data) {
    const joined = await resend.contacts.segments.list({ email });
    if (joined.data?.data.some((segment) => segment.id === segmentId)) return { ok: true };
  }

  const saved = existing.data ? await resend.contacts.update(details) : await resend.contacts.create(details);
  const added = saved.error ? saved : await resend.contacts.segments.add({ email, segmentId });
  if (added.error) {
    console.error(added.error);
    return { ok: false };
  }

  const sent = await resend.emails.send({
    from: "Josh from Corak Labs <hello@coraklabs.com>",
    to: email,
    subject: "You've joined the Corak Labs waitlist",
    text: `Hi ${firstName},\n\nYou're on the Corak Labs waitlist. We'll email you as soon as your seat is ready.\n\nJosh`,
  });
  if (sent.error) console.error(sent.error);
  return { ok: true };
}