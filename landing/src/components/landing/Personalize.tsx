"use client";

import type { ReactNode } from "react";
import {
  ArrowRight,
  BookBookmark,
  Browser,
  Keyboard,
  Plus,
  Scissors,
  SlidersHorizontal,
  TextAa,
  Waveform,
} from "@phosphor-icons/react/dist/ssr";
import BlurText from "@/components/BlurText";
import DecryptedText from "@/components/DecryptedText";
import RotatingText from "@/components/RotatingText";
import SpotlightCard from "@/components/SpotlightCard";
import SplitText from "@/components/SplitText";
import Reveal from "./Reveal";

const cardStyle = { borderRadius: "24px" } as const;

const styleSamples = [
  {
    name: "Docs",
    sample: "Hello, would you be available for lunch tomorrow at 12:00?",
    tone: "bg-paper",
  },
  {
    name: "Chat",
    sample: "Hey, are you free for lunch tomorrow? Let's do 12 if that works.",
    tone: "bg-sand",
  },
  {
    name: "Terminal",
    sample: "Migration passed on staging: 0 errors in 12.4 s. Ready to ship.",
    tone: "bg-lilac",
  },
];

const WAVE = Array.from({ length: 20 }, (_, i) =>
  6 + Math.round(Math.abs(Math.sin(i * 0.9) * Math.cos(i * 0.4)) * 22),
);

function PersonalCard({
  icon,
  label,
  title,
  description,
  children,
  className = "",
  delay = 0,
}: {
  icon: ReactNode;
  label: string;
  title: string;
  description: string;
  children?: ReactNode;
  className?: string;
  delay?: number;
}) {
  return (
    <Reveal delay={delay} y={22} className={`h-full ${className}`}>
      <SpotlightCard
        spotlightColor="rgba(240, 215, 255, 0.9)"
        intensity={0.5}
        spotlightSize={400}
        softness={1}
        borderGlow={0.65}
        proximity={60}
        className="spot-card flex h-full flex-col rounded-3xl p-5 sm:p-6"
        style={cardStyle}
      >
        <div className="flex items-center justify-between gap-3">
          <span className="icon-tile h-10 w-10">{icon}</span>
          <span className="font-mono text-[10px] uppercase tracking-[0.2em] text-graphite">{label}</span>
        </div>
        <h3 className="mt-5 text-[21px] font-semibold leading-tight tracking-[-0.02em] text-ink">
          {title}
        </h3>
        <p className="mt-2.5 text-sm leading-relaxed text-graphite">{description}</p>
        {children ? <div className="mt-5">{children}</div> : null}
      </SpotlightCard>
    </Reveal>
  );
}

export default function Personalize() {
  return (
    <section
      id="personalize"
      className="relative scroll-mt-24 overflow-hidden border-y border-ink/10 bg-paper py-16 sm:py-24 lg:py-32"
    >
      <div className="container-x">
        <div className="mx-auto max-w-3xl text-center">
          <Reveal y={12}>
            <span className="kicker">Built around how you work</span>
          </Reveal>
          <h2 className="mt-5 font-display text-[clamp(2.7rem,5.6vw,5rem)] font-normal leading-[0.94] tracking-[-0.035em] text-ink">
            <span className="block">
              <SplitText
                text="Built around"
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
                text="how you work."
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
            text="A tone for each app, a dictionary for your names and jargon, and snippets for the things you type every day. Keryx adapts to you — not the other way round."
            animateBy="words"
            direction="bottom"
            delay={12}
            stepDuration={0.28}
            blur={6}
            distance={14}
            threshold={0.15}
            className="mx-auto mt-5 max-w-2xl justify-center text-base leading-relaxed text-graphite sm:text-lg"
          />
        </div>

        <div className="mt-10 grid gap-4 sm:mt-14 md:grid-cols-2 lg:grid-cols-6">
          <PersonalCard
            icon={<SlidersHorizontal className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Styles"
            title="Make Keryx sound like you."
            description="Keryx adjusts the tone by app: formal in documents, casual in chat, enthusiastic in email, technical in code. Or fix one style for everything."
            className="md:col-span-2 lg:col-span-3"
          >
            <div className="flex flex-wrap items-center gap-2 text-sm text-graphite">
              <span>Writing style:</span>
              <RotatingText
                texts={["Neutral", "Formal", "Casual", "Enthusiastic", "Concise", "Technical"]}
                rotationInterval={2200}
                staggerDuration={0.02}
                staggerFrom="last"
                mainClassName="rounded-lg border-[1.5px] border-ink bg-lilac px-2.5 py-1 text-xs font-semibold text-ink"
              />
            </div>
            <div className="mt-4 grid gap-3 sm:grid-cols-3">
              {styleSamples.map((style) => (
                <div
                  key={style.name}
                  className={`rounded-xl border border-ink/15 p-3.5 ${style.tone}`}
                >
                  <div className="font-mono text-[10px] uppercase tracking-[0.16em] text-graphite">
                    {style.name}
                  </div>
                  <p className="mt-2 text-[13px] leading-relaxed text-ink">{style.sample}</p>
                </div>
              ))}
            </div>
          </PersonalCard>

          <PersonalCard
            icon={<BookBookmark className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Vocabulary"
            title="Keryx learns your vocabulary."
            description="Add names, client words and company jargon once. Keryx spells them correctly from then on."
            className="md:col-span-2 lg:col-span-3"
            delay={0.06}
          >
            <div className="rounded-xl border border-ink/12 bg-ivory p-4">
              <div className="flex flex-wrap items-baseline gap-x-2 gap-y-1 text-sm">
                <span className="text-graphite">Say “my LinkedIn”</span>
                <ArrowRight className="h-3.5 w-3.5 text-coral" weight="bold" aria-hidden="true" />
                <span className="break-all font-medium text-violet underline decoration-violet/40 underline-offset-4">
                  https://www.linkedin.com/in/subharup
                </span>
              </div>
              <div className="mt-4 flex flex-wrap items-center gap-2">
                {["Sarah", "Aditya", "Dillon"].map((name) => (
                  <span key={name} className="chip">
                    {name}
                  </span>
                ))}
                <span className="chip chip-lilac">
                  <DecryptedText
                    text="Keryx"
                    animateOn="view"
                    speed={36}
                    maxIterations={8}
                    loop
                    loopDelay={4200}
                    className="font-mono text-[0.68rem] text-ink"
                    encryptedClassName="font-mono text-[0.68rem] text-ink/35"
                    parentClassName="inline-block"
                  />
                </span>
              </div>
              <div className="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-dashed border-ink/25 bg-paper px-3.5 py-2.5">
                <span className="text-sm text-graphite/80">Add a new word…</span>
                <span className="chip chip-lilac">
                  <Plus className="h-3 w-3" weight="bold" aria-hidden="true" />
                  Add to vocabulary
                </span>
              </div>
            </div>
          </PersonalCard>

          <PersonalCard
            icon={<Scissors className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Snippets"
            title="Save your most used text."
            description="Create snippets for the things you type all the time, like emails, links, addresses and bios."
            className="lg:col-span-2"
            delay={0.04}
          >
            <div className="rounded-xl border border-ink/12 bg-ivory p-4 font-mono text-xs">
              <div className="flex items-center gap-2 text-ink">
                <span className="rounded-md border border-ink bg-lilac px-2 py-0.5">:intro</span>
                <ArrowRight className="h-3 w-3 text-coral" weight="bold" aria-hidden="true" />
              </div>
              <p className="mt-3 leading-relaxed text-ink/80">
                <DecryptedText
                  text="Hi, I'm Subharup — happy to help."
                  animateOn="view"
                  speed={28}
                  maxIterations={10}
                  className="text-ink"
                  encryptedClassName="text-graphite/50"
                  parentClassName="inline"
                />
              </p>
            </div>
          </PersonalCard>

          <PersonalCard
            icon={<Waveform className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Whisper mode"
            title="Speak softly. Still heard."
            description="In an open office or at midnight, Keryx lifts quiet speech and removes room rumble."
            className="lg:col-span-2"
            delay={0.08}
          >
            <div className="flex h-16 items-center justify-between gap-1.5 rounded-xl border border-ink/12 bg-ivory px-4">
              {WAVE.map((h, i) => (
                <span
                  key={i}
                  className="wave-bar w-[3px] rounded-full bg-ink"
                  style={{
                    height: `${h}px`,
                    animationDelay: `${(i * 73) % 620}ms`,
                    animationDuration: `${760 + ((i * 47) % 480)}ms`,
                  }}
                />
              ))}
            </div>
            <p className="mt-3 font-mono text-[10px] uppercase tracking-[0.18em] text-graphite">
              Extra gain + high-pass filter
            </p>
          </PersonalCard>

          <PersonalCard
            icon={<Browser className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Context"
            title="It reads the room."
            description="Keryx sees the app in focus and reads nearby text as spelling hints. You can turn it off."
            className="lg:col-span-2"
            delay={0.12}
          >
            <ul className="space-y-2 font-mono text-[11px]">
              {["#design-review · Slack", "VS Code · TypeScript", "Mail · to Sarah", "Obsidian · daily note"].map(
                (ctx, i) => (
                  <li
                    key={ctx}
                    className="flex items-center gap-2.5 rounded-lg border border-ink/10 bg-ivory px-3 py-2 text-graphite"
                  >
                    <span
                      className={`h-1.5 w-1.5 rounded-full ${i === 0 ? "bg-coral" : "bg-stone"}`}
                    />
                    {ctx}
                  </li>
                ),
              )}
            </ul>
          </PersonalCard>

          <PersonalCard
            icon={<Keyboard className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Hotkeys"
            title="Your key. Your muscle memory."
            description="Hold Right Option to talk, or pick Right Shift, Right Ctrl or Fn. Use the hotkey you already reach for."
            className="lg:col-span-3"
            delay={0.16}
          >
            <div className="rounded-xl border border-ink/12 bg-ivory p-4">
              <div className="flex flex-wrap gap-2 font-mono text-[11px]">
                {["Right Option", "Right Shift", "Right Ctrl", "Fn"].map((key, i) => (
                  <span
                    key={key}
                    className={`rounded-lg border px-2.5 py-1.5 ${
                      i === 0
                        ? "border-ink bg-lilac font-semibold text-ink"
                        : "border-ink/15 bg-paper text-graphite"
                    }`}
                  >
                    {key}
                  </span>
                ))}
              </div>
              <p className="mt-3 font-mono text-[10px] uppercase tracking-[0.16em] text-graphite">
                Hold = talk · double-tap = hands-free
              </p>
            </div>
          </PersonalCard>

          <PersonalCard
            icon={<TextAa className="h-5 w-5" weight="duotone" aria-hidden="true" />}
            label="Spacing"
            title="No glued-together words."
            description="Quick follow-up sentences get the right gap between them, so back-to-back dictations never run into each other."
            className="md:col-span-2 lg:col-span-3"
            delay={0.2}
          >
            <div className="rounded-xl border border-ink/12 bg-ivory p-4">
              <div className="flex flex-wrap items-center gap-2 font-mono text-xs">
                <span className="chip">“Ship it.”</span>
                <span className="text-graphite/50">+</span>
                <span className="chip">“On it.”</span>
                <ArrowRight className="h-3.5 w-3.5 text-coral" weight="bold" aria-hidden="true" />
                <span className="chip chip-lilac">“Ship it. On it.”</span>
              </div>
              <p className="mt-3 text-xs leading-relaxed text-graphite">
                Keryx checks the character before your cursor, then picks a space, punctuation, or
                nothing.
              </p>
            </div>
          </PersonalCard>
        </div>
      </div>
    </section>
  );
}
