"use client";

import { useState } from "react";
import {
  BookOpen,
  Browser,
  ChatCircleDots,
  Check,
  Code,
  CursorClick,
  EnvelopeSimple,
  Hammer,
  Keyboard,
  NotePencil,
  PenNib,
  Sparkle,
  Stack,
  TerminalWindow,
  Waveform,
} from "@phosphor-icons/react/dist/ssr";
import AnimatedContent from "@/components/AnimatedContent";
import BlurText from "@/components/BlurText";
import DecryptedText from "@/components/DecryptedText";
import SplitText from "@/components/SplitText";

const tabs = [
  { label: "Speak naturally", icon: <Waveform className="h-4 w-4" weight="duotone" aria-hidden="true" /> },
  { label: "Edits as you speak", icon: <Sparkle className="h-4 w-4" weight="duotone" aria-hidden="true" /> },
  { label: "Use it anywhere", icon: <Keyboard className="h-4 w-4" weight="duotone" aria-hidden="true" /> },
];

const apps = [
  { name: "VS Code", icon: Code },
  { name: "Terminal", icon: TerminalWindow },
  { name: "Slack", icon: ChatCircleDots },
  { name: "Gmail", icon: EnvelopeSimple },
  { name: "Notion", icon: NotePencil },
  { name: "Obsidian", icon: BookOpen },
  { name: "Cursor", icon: CursorClick },
  { name: "Chrome", icon: Browser },
  { name: "Xcode", icon: Hammer },
  { name: "Linear", icon: Stack },
  { name: "Figma", icon: PenNib },
  { name: "Discord", icon: ChatCircleDots },
];

const cleanupPoints = [
  "Filler words removed",
  "Punctuation added",
  "Lists and paragraphs formatted",
  "Tone kept natural",
];

export default function HowItWorks() {
  const [active, setActive] = useState(0);

  return (
    <section id="how" className="relative scroll-mt-24 bg-ivory py-16 sm:py-24 lg:py-32">
      <div className="container-x">
        <div className="mx-auto max-w-4xl text-center">
          <span className="kicker">How it works</span>
          <h2 className="mt-5 font-display text-[clamp(2.7rem,5.8vw,5.3rem)] font-normal leading-[0.94] tracking-[-0.035em] text-ink">
            <span className="block">
              <SplitText
                text="Speak at the speed you think,"
                tag="span"
                splitType="chars"
                delay={14}
                duration={0.8}
                ease="power3.out"
                textAlign="center"
                staggerFrom="start"
                trigger="view"
              />
            </span>
            <span className="block italic">
              <SplitText
                text="in every app you type in."
                tag="span"
                splitType="chars"
                delay={18}
                duration={0.8}
                ease="power3.out"
                textAlign="center"
                staggerFrom="start"
                trigger="view"
              />
            </span>
          </h2>
          <BlurText
            text="Ramble, pause, or change your mind mid-sentence. Keryx understands what you mean, not just what you say — then types it wherever your cursor is."
            animateBy="words"
            direction="bottom"
            delay={12}
            stepDuration={0.28}
            blur={6}
            distance={14}
            threshold={0.15}
            className="mx-auto mt-6 max-w-2xl justify-center text-base leading-relaxed text-graphite sm:text-lg"
          />
        </div>

        <div className="mt-8 flex flex-wrap justify-center gap-2 sm:mt-10 sm:gap-2.5">
          {tabs.map((tab, i) => (
            <button
              key={tab.label}
              type="button"
              onClick={() => setActive(i)}
              aria-pressed={active === i}
              className={`inline-flex min-h-11 items-center gap-2 rounded-full border-[1.5px] px-4 py-2 text-[13px] font-medium transition-colors duration-200 sm:px-5 sm:text-sm ${
                active === i
                  ? "border-ink bg-ink text-ivory"
                  : "border-ink/20 bg-transparent text-ink/70 hover:bg-sand/60 hover:text-ink"
              }`}
            >
              {tab.icon}
              {tab.label}
            </button>
          ))}
        </div>

        <AnimatedContent
          key={active}
          trigger="mount"
          distance={22}
          duration={0.6}
          blur={2}
          className="mt-8"
        >
          <div className="paper-card min-h-0 p-5 sm:min-h-[460px] sm:p-10">
            {active === 0 ? (
              <div className="grid gap-8 lg:grid-cols-2 lg:gap-12">
                <div>
                  <div className="flex items-center justify-between">
                    <span className="kicker">You say</span>
                    <span className="chip chip-coral">Raw speech</span>
                  </div>
                  <p className="mt-5 font-display text-[clamp(1.5rem,2.4vw,2.15rem)] italic leading-[1.25] text-ink/80">
                    “Hey so um can you tell the team the the launch is gonna slip — not Friday,
                    the following Monday… we're still waiting on uh legal to sign off…”
                  </p>
                  <div className="mt-6 flex flex-wrap gap-2">
                    <span className="chip chip-coral">filler</span>
                    <span className="chip chip-coral">repetition</span>
                    <span className="chip chip-coral">mid-sentence correction</span>
                  </div>
                </div>
                <div className="rounded-2xl border border-ink/12 bg-ivory p-6 sm:p-7">
                  <div className="flex items-center justify-between">
                    <span className="kicker">Keryx writes</span>
                    <span className="chip chip-mint">Ready to send</span>
                  </div>
                  <p className="mt-5 text-xl font-medium leading-relaxed text-ink sm:text-[1.4rem] sm:leading-[1.55]">
                    Can you let the team know the launch is slipping to Monday? We're still
                    waiting on legal to sign off on the new terms page. We'll have a firm timeline
                    by end of day Thursday.
                  </p>
                </div>
              </div>
            ) : null}

            {active === 1 ? (
              <div className="grid items-center gap-8 lg:grid-cols-2 lg:gap-12">
                <div>
                  <div className="flex items-center gap-2">
                    <span className="kicker">Edits as you speak</span>
                  </div>
                  <h3 className="mt-5 font-display text-[clamp(2rem,3.6vw,3rem)] font-normal leading-[1.02] tracking-[-0.03em] text-ink">
                    Text that reads like you wrote it, <span className="italic">not like you spoke it.</span>
                  </h3>
                  <p className="mt-4 text-base leading-relaxed text-graphite sm:text-lg">
                    Keryx automatically removes filler words, adds punctuation and formats your
                    writing — while keeping your voice.
                  </p>
                  <ul className="mt-6 space-y-3">
                    {cleanupPoints.map((point) => (
                      <li key={point} className="flex items-center gap-3 text-[15px] font-medium text-ink">
                        <span className="icon-tile h-6 w-6 rounded-lg">
                          <Check className="h-3.5 w-3.5" weight="bold" aria-hidden="true" />
                        </span>
                        {point}
                      </li>
                    ))}
                  </ul>
                </div>
                <div className="rounded-2xl border border-ink/12 bg-ivory p-5 sm:p-7">
                  <div className="font-mono text-[10px] uppercase tracking-[0.18em] text-graphite/80">
                    Before
                  </div>
                  <p className="mt-2.5 font-display text-[19px] italic leading-snug text-graphite sm:text-[21px]">
                    um, so let's meet at two… actually three pm tomorrow to review the gRPC
                    migration
                  </p>
                  <div className="my-5 flex items-center gap-3">
                    <span className="h-px flex-1 bg-ink/10" />
                    <span className="chip chip-coral">Cleaning up</span>
                    <span className="h-px flex-1 bg-ink/10" />
                  </div>
                  <div className="font-mono text-[10px] uppercase tracking-[0.18em] text-graphite/80">
                    After
                  </div>
                  <p className="mt-2.5 text-xl font-medium leading-snug tracking-[-0.01em] text-ink sm:text-[25px] sm:leading-[1.4]">
                    Let's meet at 3:00 PM tomorrow to review the gRPC migration.
                  </p>
                  <div className="mt-5">
                    <DecryptedText
                      text="Ready to send."
                      animateOn="view"
                      effect="fade"
                      speed={32}
                      maxIterations={6}
                      className="font-mono text-[11px] uppercase tracking-[0.16em] text-forest"
                      encryptedClassName="font-mono text-[11px] uppercase tracking-[0.16em] text-graphite/40"
                      parentClassName="inline-block"
                    />
                  </div>
                </div>
              </div>
            ) : null}

            {active === 2 ? (
              <div>
                <div className="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-center">
                  <div>
                    <span className="kicker">Use it anywhere</span>
                    <h3 className="mt-4 max-w-xl font-display text-[clamp(2rem,3.6vw,3rem)] font-normal leading-[1.02] tracking-[-0.03em] text-ink">
                      If you can type there, <span className="italic">Keryx works there.</span>
                    </h3>
                  </div>
                  <span className="chip chip-mint shrink-0">
                    <Check className="h-3 w-3" weight="bold" aria-hidden="true" />
                    Inserted at cursor · 182 ms
                  </span>
                </div>
                <p className="mt-4 max-w-2xl text-base leading-relaxed text-graphite sm:text-lg">
                  No plugins, no browser extension, no integrations. Keryx types with native OS
                  keystrokes at your cursor — in your editor, terminal, inbox, chat and AI tools.
                </p>
                <div className="mt-8 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4">
                  {apps.map((app) => {
                    const Icon = app.icon;
                    return (
                      <div
                        key={app.name}
                        className="flex items-center gap-3 rounded-xl border border-ink/12 bg-ivory px-4 py-3.5"
                      >
                        <span className="icon-tile-plain h-9 w-9">
                          <Icon className="h-[18px] w-[18px]" weight="duotone" aria-hidden="true" />
                        </span>
                        <span className="text-sm font-medium text-ink">{app.name}</span>
                      </div>
                    );
                  })}
                </div>
              </div>
            ) : null}
          </div>
        </AnimatedContent>
      </div>
    </section>
  );
}
