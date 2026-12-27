"use client";

import { useRef } from "react";
import { motion, useScroll, useSpring } from "motion/react";
import { GitBranch, Keyboard, Microphone, Sparkle } from "@phosphor-icons/react/dist/ssr";
import AnimatedContent from "@/components/AnimatedContent";
import ScrollFloat from "@/components/ScrollFloat";
import ScrollReveal from "@/components/ScrollReveal";
import Reveal from "./Reveal";

const steps = [
  {
    n: "01",
    icon: <Microphone className="h-4 w-4" weight="duotone" aria-hidden="true" />,
    title: "Capture",
    body: "CPAL grabs a 48 kHz lock-free ring buffer, normalises the level and runs waveform voice detection. No Python, no JVM — just audio in RAM.",
    meta: "CPAL · 48 kHz · lock-free",
  },
  {
    n: "02",
    icon: <GitBranch className="h-4 w-4" weight="duotone" aria-hidden="true" />,
    title: "Route",
    body: "Pick your engine. Local whisper.cpp on Metal or CUDA, Groq LPU silicon, Apple Intelligence on macOS, or Raw Reflex with no cleanup pass. One switch in your .env file.",
    meta: "local · groq · apple · none",
  },
  {
    n: "03",
    icon: <Sparkle className="h-4 w-4" weight="duotone" aria-hidden="true" />,
    title: "Refine",
    body: "Smart Mode runs Llama-3.3, Apple Intelligence or Mistral to fix stutters and grammar. Raw Reflex skips this pass for zero delay.",
    meta: "llama-3.3 · apple · mistral",
  },
  {
    n: "04",
    icon: <Keyboard className="h-4 w-4" weight="duotone" aria-hidden="true" />,
    title: "Inject",
    body: "The cleaned text goes straight into the focused app through native OS keystrokes. A tiny notch HUD shows the level while you speak.",
    meta: "CGEvent · SendInput · X11",
  },
];

const engines = ["Groq LPU", "Local whisper.cpp", "Apple Intelligence", "Raw Reflex"];

export default function Pipeline() {
  const trackRef = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({
    target: trackRef,
    offset: ["start 70%", "end 65%"],
  });
  const progress = useSpring(scrollYProgress, {
    stiffness: 120,
    damping: 30,
    restDelta: 0.001,
  });

  return (
    <section
      id="pipeline"
      className="relative scroll-mt-24 overflow-hidden border-y border-ink/10 bg-ivory py-16 sm:py-24 lg:py-32"
    >
      <div className="container-x">
        <div className="grid gap-10 lg:grid-cols-[0.9fr_1.1fr] lg:gap-16">
          {/* Sticky intro */}
          <div className="lg:sticky lg:top-28 lg:self-start">
            <Reveal y={14}>
              <span className="kicker">The pipeline</span>
            </Reveal>

            <ScrollFloat
              containerClassName="pipeline-title-wrap mt-5"
              textClassName="pipeline-title"
              scrollStart="top 88%"
              scrollEnd="top 34%"
              stagger={0.022}
              distance={28}
            >
              Hold a key. Speak. Release. That is the whole interface.
            </ScrollFloat>

            <ScrollReveal
              enableBlur
              baseOpacity={0.16}
              blurStrength={5}
              stagger={0.024}
              wordAnimationEnd="bottom 78%"
              containerClassName="pipeline-copy-wrap"
              textClassName="pipeline-copy"
            >
              No browser. No webview. No round trip through a cloud dashboard. Four native stages
              run as close to the metal as your OS allows.
            </ScrollReveal>

            <Reveal delay={0.1} className="mt-8">
              <p className="kicker">Four engines, one config file</p>
              <div className="mt-4 flex flex-wrap gap-2">
                {engines.map((engine, i) => (
                  <span key={engine} className={`chip ${i === 0 ? "chip-lilac" : ""}`}>
                    {engine}
                  </span>
                ))}
              </div>
              <p className="mt-4 font-mono text-[10px] uppercase tracking-[0.18em] text-graphite">
                Types directly at the cursor · no integrations needed
              </p>
            </Reveal>
          </div>

          {/* Steps with scroll-linked line */}
          <div ref={trackRef} className="relative pl-12 sm:pl-16">
            <div
              aria-hidden="true"
              className="absolute left-[19px] top-2 bottom-2 w-px bg-ink/12 sm:left-[23px]"
            >
              <motion.div
                className="h-full w-full origin-top bg-gradient-to-b from-ink via-coral to-violet"
                style={{ scaleY: progress }}
              />
            </div>

            <div className="space-y-4">
              {steps.map((step) => (
                <AnimatedContent
                  key={step.n}
                  distance={34}
                  duration={0.8}
                  scale={0.98}
                  blur={4}
                  threshold={0.15}
                  className="relative"
                >
                  <div className="paper-card relative p-5 transition-colors duration-300 hover:border-ink sm:p-7">
                    <span className="absolute -left-12 top-6 flex h-10 w-10 items-center justify-center rounded-full border-[1.5px] border-ink bg-lilac font-mono text-xs font-semibold text-ink sm:-left-16 sm:h-12 sm:w-12">
                      {step.n}
                    </span>
                    <div className="flex items-center gap-3">
                      <span className="icon-tile h-9 w-9">{step.icon}</span>
                      <h3 className="font-display text-[28px] font-normal leading-none tracking-[-0.02em] text-ink">
                        {step.title}
                      </h3>
                    </div>
                    <p className="mt-3 text-[15px] leading-relaxed text-graphite">{step.body}</p>
                    <div className="mt-4 border-t border-ink/10 pt-3 font-mono text-[11px] tracking-wide text-graphite">
                      {step.meta}
                    </div>
                  </div>
                </AnimatedContent>
              ))}
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
