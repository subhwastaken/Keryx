"use client";

import { useState } from "react";
import { Plus } from "@phosphor-icons/react/dist/ssr";
import BlurText from "@/components/BlurText";
import SplitText from "@/components/SplitText";

const faqs = [
  {
    q: "Will Keryx work in my messages, notes, email or AI tools?",
    a: "Yes. Keryx types wherever your cursor is, so it works in every app on your computer with no setup or integrations. Gmail, Slack, iMessage, Notion, your terminal, your code editor, and AI tools like ChatGPT, Claude and Cursor. If you can type there, Keryx works there.",
  },
  {
    q: "How is Keryx different from built-in dictation?",
    a: "Built-in dictation transcribes what you say word for word, including every “um”, false start and mid-sentence correction. Keryx uses Smart Mode to remove filler words, fix corrections and add punctuation. Say “let's meet at 5… actually 6pm” and Keryx writes “Let's meet at 6pm.” It also uses your dictionary and snippets to get names and jargon right.",
  },
  {
    q: "Does Keryx work in other languages?",
    a: "Not yet. Keryx is English-only for now. Other languages are on the honest gap list above — see the comparison section for the full list.",
  },
  {
    q: "Does it work if I have an accent, talk fast or speak quietly?",
    a: "Keryx is built for everyday speech. Whisper mode lifts quiet input, and Smart Mode fixes slips and repeats. A microphone close to your mouth helps most in very loud rooms. Your built-in mic works fine for normal dictation.",
  },
  {
    q: "Is my voice data private?",
    a: "Keryx is open source under MIT and has zero telemetry. Choose a local engine (whisper.cpp or Apple Intelligence) and your audio never leaves your machine. If you pick Groq for speed, audio goes to Groq only to transcribe your words. There is no account and no data selling.",
  },
  {
    q: "Is Keryx free?",
    a: "Yes. Keryx is free forever under the MIT licence — no subscription, no seat limits and no word cap. Cloud engines like Groq may have their own free tier or API costs.",
  },
  {
    q: "Does Keryx have a meeting notetaker or mobile apps?",
    a: "Not yet. Keryx is desktop-only (macOS, Windows and Linux) and focuses on dictation. Wispr Flow has mobile apps and a notetaker; those are on our honest gap list.",
  },
  {
    q: "Can my whole team use it?",
    a: "Yes, everyone can install Keryx for free and share the same config. Shared dictionaries, admin controls and SSO are not built yet; those are on the gap list.",
  },
];

export default function Faq() {
  const [open, setOpen] = useState<number | null>(0);

  return (
    <section id="faq" className="relative scroll-mt-24 border-t border-ink/10 bg-ivory py-16 sm:py-24 lg:py-32">
      <div className="container-x">
        <div className="mx-auto max-w-3xl text-center">
          <span className="kicker">FAQs</span>
          <h2 className="mt-5 font-display text-[clamp(2.8rem,5.4vw,4.8rem)] font-normal leading-[0.94] tracking-[-0.035em] text-ink">
            <span className="block">
              <SplitText
                text="Good"
                tag="span"
                splitType="chars"
                delay={16}
                duration={0.8}
                ease="power3.out"
                textAlign="center"
                trigger="view"
              />
            </span>
            <span className="block italic">
              <SplitText
                text="questions."
                tag="span"
                splitType="chars"
                delay={20}
                duration={0.8}
                ease="power3.out"
                textAlign="center"
                trigger="view"
              />
            </span>
          </h2>
          <BlurText
            text="Everything else you might want to know before you install Keryx."
            animateBy="words"
            direction="bottom"
            delay={12}
            stepDuration={0.28}
            blur={6}
            distance={12}
            threshold={0.15}
            className="mx-auto mt-4 max-w-xl justify-center text-base leading-relaxed text-graphite sm:text-lg"
          />
        </div>

        <div className="mx-auto mt-10 max-w-3xl border-y border-ink/12 sm:mt-12">
          {faqs.map((item, i) => {
            const isOpen = open === i;
            return (
              <div key={item.q} className="border-b border-ink/12 last:border-b-0">
                <button
                  id={`faq-button-${i}`}
                  type="button"
                  onClick={() => setOpen(isOpen ? null : i)}
                  aria-expanded={isOpen}
                  aria-controls={`faq-panel-${i}`}
                  className="flex w-full items-center justify-between gap-4 py-4 text-left sm:gap-5 sm:py-6"
                >
                  <span className="text-[16px] font-medium leading-snug text-ink sm:text-[18px]">
                    {item.q}
                  </span>
                  <span
                    className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-full border-[1.5px] border-ink transition-colors duration-200 ${
                      isOpen ? "bg-ink text-ivory" : "bg-paper text-ink"
                    }`}
                  >
                    <Plus
                      className={`h-3.5 w-3.5 transition-transform duration-300 ${isOpen ? "rotate-45" : ""}`}
                      weight="bold"
                      aria-hidden="true"
                    />
                  </span>
                </button>
                <div
                  id={`faq-panel-${i}`}
                  role="region"
                  aria-labelledby={`faq-button-${i}`}
                  className={`grid transition-[grid-template-rows] duration-300 ease-out ${
                    isOpen ? "grid-rows-[1fr]" : "grid-rows-[0fr]"
                  }`}
                >
                  <div className="overflow-hidden">
                    <p className="max-w-2xl pb-6 pr-8 text-[15px] leading-relaxed text-graphite sm:text-base">
                      {item.a}
                    </p>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </section>
  );
}
