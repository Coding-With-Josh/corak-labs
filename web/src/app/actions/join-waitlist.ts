"use server";

import { Resend } from "resend";

export async function joinWaitlist(input: { email: string; name: string; linkedin: string; heardFrom: string }) {
  const email = input.email.trim().toLowerCase();
  const [firstName = "", ...rest] = input.name.trim().slice(0, 120).split(/\s+/);

  if (!/^\S+@\S+\.\S+$/.test(email) || !firstName) return { ok: false };

  const resend = new Resend(process.env.RESEND_API_KEY);

  const template = await resend.templates.get("5e4d5e4d-5e4d-5e4d-5e4d-5e4d5e4d5e4d");
  if (template.error) {
    console.error(template.error);
    return { ok: false };
  }

  return { ok: true };
}
