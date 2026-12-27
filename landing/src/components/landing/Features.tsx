"use client";

import type { CSSProperties, ReactNode } from "react";
import {
  Code,
  Feather,
  GlobeHemisphereWest,
  Keyboard,
  Lightning,
  ShieldCheck,
  Sparkle,
} from "@phosphor-icons/react/dist/ssr";
import BlurText from "@/components/BlurText";
import MagicBento, { type MagicBentoItem } from "@/components/MagicBento";
import SplitText from "@/components/SplitText";

function BentoBody({
  icon,
  label,
  title,
  description,
  children,
}: {
  icon: ReactNode;
  label: string;
  title: string;
  description: string;
  children?: ReactNode;
}) {
  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex items-center justify-between gap-3">
        <span className="icon-tile-dark h-10 w-10">{icon}</span>
        <span className="font-mono text-[10px] uppercase tracking-[0.2em] text-ivory/45">{label}</span>
      </div>
      <h3 className="mt-4 text-lg font-semibold tracking-[-0.02em] text-ivory sm:text-xl">{title}</h3>
      <p className="mt-2 text-[13px] leading-relaxed text-ivory/60">{description}</p>
      {children ? <div className="mt-auto pt-4">{children}</div> : null}
    </div>
  );
}

const items: MagicBentoItem[] = [
  {
    id: "latency",
    colSpan: 2,
    content: (
      <BentoBody
        icon={<Lightning className="h-5 w-5" weight="duotone" aria-hidden="true" />}
        label="Latency"
        title="Sub-200ms, end to end"
        description="Groq LPU transcribes in ~120ms and Llama-3.3 cleans it in ~80ms. The text lands before your finger leaves the key."
      >
        <div className="flex flex-wrap items-center gap-1.5">
          <span className="chip chip-dark">Release</span>
          <span className="text-ivory/30">→</span>
          <span className="chip chip-dark">Transcribe ~120ms</span>
          <span className="text-ivory/30">→</span>
          <span className="chip chip-dark">Refine ~80ms</span>
          <span className="text-ivory/30">→</span>
          <span className="inline-flex items-center rounded-full border border-lilac/60 bg-lilac/15 px-2.5 py-1 font-mono text-[0.68rem] text-lilac">
            Paste
          </span>
        </div>
      </BentoBody>
    ),
  },
  {
    id: "ram",
    colSpan: 1,
    content: (
      <BentoBody
        icon={<Feather className="h-5 w-5" weight="duotone" aria-hidden="true" />}
        label="Footprint"
        title="~18 MB of RAM"
        description="No Electron. No Chromium. No Node runtime. A compiled Rust binary that talks straight to your audio hardware."
      />
    ),
  },
  {
    id: "privacy",
    colSpan: 1,
    content: (
      <BentoBody
        icon={<ShieldCheck className="h-5 w-5" weight="duotone" aria-hidden="true" />}
        label="Privacy"
        title="100% local option"
        description="Run whisper.cpp on Metal or CUDA, or use the on-device Apple model. Audio never leaves your machine."
      />
    ),
  },
  {
    id: "smart",
    colSpan: 2,
    content: (
      <BentoBody
        icon={<Sparkle className="h-5 w-5" weight="duotone" aria-hidden="true" />}
        label="Refinement"
        title="Self-correcting prose"
        description="Say “let's meet at two—actually three PM” and get “Let's meet at 3:00 PM”. Keryx fixes stutters, slips and grammar, and keeps your voice."
      >
        <div className="flex flex-wrap items-center gap-2.5 font-mono text-[11px]">
          <span className="text-ivory/40 line-through decoration-ivory/25">
            meet at two—actually three PM
          </span>
          <span className="text-ivory/30">→</span>
          <span className="inline-flex items-center rounded-full border border-lilac/60 bg-lilac/15 px-2.5 py-1 font-mono text-[0.68rem] text-lilac">
            meet at 3:00 PM
          </span>
        </div>
      </BentoBody>
    ),
  },
  {
    id: "inject",
    colSpan: 2,
    content: (
      <BentoBody
        icon={<Keyboard className="h-5 w-5" weight="duotone" aria-hidden="true" />}
        label="Injection"
        title="Types wherever you type"
        description="VS Code, Terminal, Obsidian, Notion, Slack, Chrome, Discord, Xcode. Direct OS keystroke injection, no webview tricks."
      >
        <div className="flex flex-wrap gap-1.5">
          {["VS Code", "Terminal", "Obsidian", "Notion", "Slack", "Chrome", "Discord", "Xcode"].map(
            (app) => (
              <span key={app} className="chip chip-dark">
                {app}
              </span>
            ),
          )}
        </div>
      </BentoBody>
    ),
  },
  {
    id: "open",
    colSpan: 1,
    content: (
      <BentoBody
        icon={<Code className="h-5 w-5" weight="duotone" aria-hidden="true" />}
        label="Open source"
        title="Free forever · MIT"
        description="No subscription, no seat limits, no telemetry. Read every line, build it yourself, or install in one line."
      />
    ),
  },
];

const bentoTheme = {
  "--mb-surface": "linear-gradient(180deg, #242424 0%, #1d1d1d 100%)",
  "--mb-edge": "rgba(255, 255, 235, 0.12)",
  "--mb-highlight": "rgba(255, 255, 235, 0.06)",
  "--mb-shadow": "0 22px 46px -30px rgba(0, 0, 0, 0.8)",
  "--mb-tile": "linear-gradient(180deg, #2e2e2e 0%, #252525 100%)",
  "--mb-tile-edge": "rgba(255, 255, 235, 0.12)",
  "--mb-highlight-tile": "rgba(255, 255, 235, 0.08)",
  "--mb-well": "rgba(240, 215, 255, 0.08)",
  "--mb-well-edge": "rgba(240, 215, 255, 0.14)",
  "--mb-ink": "#ffffeb",
  "--mb-muted": "rgba(255, 255, 235, 0.58)",
  "--mb-faint": "rgba(255, 255, 235, 0.35)",
  "--mb-line": "rgba(255, 255, 235, 0.1)",
  "--mb-secondary": "#f0d7ff",
  "--mb-secondary-ink": "#1a1a1a",
  "--mb-ring": "rgba(26, 26, 26, 0.85)",
  "--mb-focus": "rgba(240, 215, 255, 0.55)",
  "--mb-cursor-stroke": "rgba(26, 26, 26, 0.9)",
} as CSSProperties;

export default function Features() {
  return (
    <section id="features" className="relative scroll-mt-24 bg-ivory py-10 sm:py-14">
      <div className="container-x">
        <div className="slab bg-ink px-4 py-12 text-ivory sm:px-12 sm:py-20">
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -right-24 -top-24 h-80 w-80 rounded-full bg-violet/20 blur-3xl"
          />
          <div className="relative mx-auto max-w-3xl text-center">
            <span className="kicker kicker-light">Under the hood</span>
            <h2 className="mt-5 font-display text-[clamp(2.7rem,5.6vw,5rem)] font-normal leading-[0.94] tracking-[-0.035em] text-ivory">
              <span className="block">
                <SplitText
                  text="Not a browser"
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
                  text="in disguise."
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
              text="Keryx compiles to native machine code. It skips the browser fork, the closed cloud and the subscription, and keeps only what makes dictation feel like telepathy."
              animateBy="words"
              direction="bottom"
              delay={12}
              stepDuration={0.28}
              blur={6}
              distance={14}
              threshold={0.15}
              color="rgba(255, 255, 235, 0.68)"
              className="mx-auto mt-5 max-w-2xl justify-center text-base leading-relaxed sm:text-lg"
            />
          </div>

          <div className="relative mt-10 sm:mt-12">
            <MagicBento
              items={items}
              columns={3}
              rowHeight={256}
              gap={16}
              radius={22}
              theme="dark"
              glowColor="#f0d7ff"
              textAutoHide={false}
              enableBorderGlow
              enableSpotlight
              spotlightRadius={330}
              enableStars
              particleCount={12}
              enableTilt={false}
              enableMagnetism={false}
              clickEffect
              intro
              style={bentoTheme}
            />
          </div>
        </div>
      </div>
    </section>
  );
}
