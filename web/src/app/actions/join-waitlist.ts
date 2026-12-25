"use server";

import { Resend } from "resend";

export async function joinWaitlist(input: { email: string; name: string; linkedin: string; heardFrom: string }) {
  const email = input.email.trim().toLowerCase();
  const [firstName = "", ...rest] = input.name.trim().slice(0, 120).split(/\s+/);

  if (!/^\S+@\S+\.\S+$/.test(email) || !firstName) return { ok: false };

  const resend = new Resend(process.env.RESEND_API_KEY);

  const sent = await resend.emails.send({
    from: "Josh from Corak Labs <hello@coraklabs.com>",
    to: email,
    template: {
      id: "55690bef-84b3-46f6-b457-edc13478b8c9",
      variables: {
        firstName: firstName,
      },
    },
  });

  if (sent.error) {
    console.error(sent.error);
    return { ok: false };
  }

  return { ok: true };
}
