"use client";

import { ShieldCheck } from "@phosphor-icons/react/dist/ssr";
import BlurText from "@/components/BlurText";
import SplitText from "@/components/SplitText";
import StarBorder from "@/components/StarBorder";
import DictationDemo from "./DictationDemo";
import { IconArrow, IconGithub } from "./shared";

export default function Hero() {
  return (
    <section id="top" className="relative overflow-hidden bg-ivory pt-12 pb-16 sm:pt-16 sm:pb-24">
      <div aria-hidden="true" className="pointer-events-none absolute inset-0 -z-10 overflow-hidden">
        <div className="absolute left-1/2 top-[-240px] h-[520px] w-[900px] -translate-x-1/2 rounded-full bg-lilac/45 blur-[130px]" />
        <div className="absolute -left-40 top-[38%] h-[360px] w-[360px] rounded-full bg-coral/10 blur-[120px]" />
        <div className="absolute -right-32 top-[20%] h-[340px] w-[340px] rounded-full bg-violet/10 blur-[120px]" />
        <div className="absolute inset-x-0 bottom-0 h-40 bg-gradient-to-b from-transparent to-sand/40" />
      </div>

      <div className="container-x">
        <div className="relative mx-auto max-w-4xl text-center">
          <div className="flex justify-center">
            <span className="kicker">Keryx Dictation</span>
          </div>

          <h1 className="mt-5 font-display text-[clamp(3.2rem,15vw,3.7rem)] font-normal leading-[0.9] tracking-[-0.035em] text-ink sm:mt-6 sm:text-[clamp(3.7rem,9.4vw,7.9rem)]">
            <span className="block">
              <SplitText
                text="Say it."
                tag="span"
                splitType="chars"
                delay={18}
                duration={0.85}
                ease="power3.out"
                textAlign="center"
                staggerFrom="start"
                trigger="load"
              />
            </span>
            <span className="block italic">
              <SplitText
                text="It’s written."
                tag="span"
                splitType="chars"
                delay={24}
                duration={0.85}
                ease="power3.out"
                textAlign="center"
                staggerFrom="start"
                trigger="load"
              />
            </span>
          </h1>

          <BlurText
            text="The voice-to-text engine that turns speech into clear, polished writing in every app. Native Rust, ~18 MB of RAM, free and open source."
            animateBy="words"
            direction="bottom"
            delay={14}
            stepDuration={0.3}
            blur={7}
            distance={16}
            threshold={0.1}
            className="mx-auto mt-5 max-w-2xl justify-center text-[17px] leading-relaxed text-ink/65 sm:mt-6 sm:text-xl"
          />

          <div className="mt-7 flex flex-wrap items-center justify-center gap-3 sm:mt-8">
            <StarBorder
              as="a"
              href="#install"
              theme="light"
              backgroundColor="#F0D7FF"
              textColor="#1A1A1A"
              borderColor="#1A1A1A"
              color="#034F46"
              trailColor="#34D399"
              radius={10}
              thickness={2}
              duration={5}
              stars={1}
              trailLength={0.28}
              glow={0.35}
              hover="lap"
              className="px-6 py-3.5 text-[15px] font-semibold sm:text-base"
            >
              Install for free
              <IconArrow className="h-4 w-4" />
            </StarBorder>
            <a
              href="https://github.com/subhwastaken/Keryx"
              target="_blank"
              rel="noreferrer"
              className="btn-outline"
            >
              <IconGithub className="h-[18px] w-[18px]" />
              View on GitHub
            </a>
          </div>

          <p className="mt-5 text-sm text-graphite">
            Available on macOS, Windows and Linux · No account needed
          </p>
        </div>

        {/* Speaking → typing demo */}
        <div className="relative mx-auto mt-6 max-w-5xl sm:mt-8">
          <div className="mx-auto mb-6 flex w-fit items-center gap-2.5 rounded-full border-[1.5px] border-ink bg-ink px-4 py-2 text-ivory shadow-[0_14px_30px_-20px_rgba(26,26,26,0.7)]">
            <span className="flex h-3.5 items-center gap-[3px]" aria-hidden="true">
              <span className="eq-bar bg-[#a589db]" style={{ animationDelay: "0ms" }} />
              <span className="eq-bar bg-lilac" style={{ animationDelay: "140ms" }} />
              <span className="eq-bar bg-[#f7e8ff]" style={{ animationDelay: "280ms" }} />
              <span className="eq-bar bg-ivory" style={{ animationDelay: "80ms" }} />
            </span>
            <span className="flex items-center gap-1.5 text-xs font-medium">
              Hold
              <kbd className="rounded border border-ivory/25 bg-ivory/10 px-1.5 py-0.5 font-mono text-[10px] font-medium text-ivory shadow-[inset_0_-1px_0_rgba(255,255,255,0.18)]">
                ⌥ Right Option
              </kbd>
              and just yap
            </span>
          </div>

          {/* Decorative floating transcripts, like Wispr Flow's text ribbons */}
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -left-48 top-[34%] hidden w-44 -rotate-3 rounded-2xl border border-ink/15 bg-paper p-4 min-[1440px]:block"
          >
            <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-graphite/70">Message…</p>
            <p className="mt-2 font-display text-[15px] italic leading-snug text-graphite/80">
              “Hey so um can you tell the team the launch is gonna slip…”
            </p>
          </div>
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -right-48 top-[16%] hidden w-44 rotate-2 rounded-2xl border border-ink/15 bg-lilac/60 p-4 min-[1440px]:block"
          >
            <p className="font-mono text-[10px] uppercase tracking-[0.16em] text-ink/50">Ready to send</p>
            <p className="mt-2 text-[13px] font-medium leading-snug text-ink">
              Can you let the team know the launch is slipping to Monday?
            </p>
          </div>

          <div
            aria-hidden="true"
            className="pointer-events-none absolute -top-9 right-0 z-10 hidden w-60 -rotate-1 items-center gap-3 rounded-2xl border-[1.5px] border-ink bg-lilac p-3.5 shadow-[0_18px_36px_-24px_rgba(26,26,26,0.55)] xl:flex"
          >
            <span className="icon-tile h-9 w-9 shrink-0">
              <ShieldCheck className="h-[18px] w-[18px]" weight="duotone" aria-hidden="true" />
            </span>
            <div>
              <p className="text-[13px] font-semibold leading-tight text-ink">Private by design</p>
              <p className="mt-0.5 text-[11px] leading-snug text-ink/65">
                Local whisper.cpp option. No account needed.
              </p>
            </div>
          </div>

          <DictationDemo />

          <p className="mt-5 text-center font-mono text-[10px] uppercase tracking-[0.2em] text-graphite/75">
            Live simulation · hold a key, speak, release
          </p>
        </div>
      </div>
    </section>
  );
}
