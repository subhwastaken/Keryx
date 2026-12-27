"use client";

import { useEffect, useRef, useState } from "react";
import {
  AnimatePresence,
  motion,
  useReducedMotion,
  useScroll,
  useTransform,
} from "motion/react";
import { Check, Sparkle } from "@phosphor-icons/react/dist/ssr";
import AnimatedContent from "@/components/AnimatedContent";
import CountUp from "@/components/CountUp";

const SCENARIOS = [
  {
    raw: "Hey so um tell the team the the launch is slipping — not Friday, Monday morning. We'll have a final timeline by Thursday.",
    clean: "Let the team know the launch is slipping to Monday morning. We'll have a final timeline by Thursday.",
    chips: ["Filler removed", "Correction fixed"],
  },
  {
    raw: "Hey team the deploy is uh done and staging looks good. Um can we ship it tomorrow morning?",
    clean: "Hey team, the deploy is done and staging looks good. Can we ship it tomorrow morning?",
    chips: ["Filler removed", "Punctuation added"],
  },
  {
    raw: "Thanks for sending the numbers, can we move the review to Friday at ten? Actually, make that ten thirty.",
    clean: "Thanks for sending the numbers. Can we move the review to Friday at 10:30?",
    chips: ["Correction fixed", "Formatted"],
  },
];

type Phase = "reading" | "cleaning" | "done";

function CleanupDemo() {
  const reduce = useReducedMotion();
  const [index, setIndex] = useState(0);
  const [phase, setPhase] = useState<Phase>("reading");
  const scenario = SCENARIOS[index];

  useEffect(() => {
    if (reduce) {
      setPhase("done");
      return;
    }
    setPhase("reading");
    const toCleaning = window.setTimeout(() => setPhase("cleaning"), 1300);
    const toDone = window.setTimeout(() => setPhase("done"), 2700);
    const next = window.setTimeout(() => setIndex((i) => (i + 1) % SCENARIOS.length), 7600);
    return () => {
      window.clearTimeout(toCleaning);
      window.clearTimeout(toDone);
      window.clearTimeout(next);
    };
  }, [index, reduce]);

  const words = scenario.clean.split(" ");

  return (
    <div className="relative rounded-[22px] border-[1.5px] border-ink bg-paper p-4 text-ink shadow-[0_32px_70px_-46px_rgba(0,0,0,0.65)] sm:rounded-[26px] sm:p-7">
      <div className="flex items-center justify-between gap-3">
        <span className="font-mono text-[11px] tracking-wide text-graphite">Message…</span>
        <span
          className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1 font-mono text-[10px] uppercase tracking-[0.14em] transition-colors ${phase === "done"
            ? "border-forest/25 bg-mint/20 text-forest"
            : "border-ink bg-ink text-ivory"
            }`}
        >
          {phase === "done" ? (
            <Check className="h-3 w-3" weight="bold" aria-hidden="true" />
          ) : (
            <Sparkle
              className={`h-3 w-3 text-lilac ${phase === "cleaning" ? "animate-pulse" : ""}`}
              weight="fill"
              aria-hidden="true"
            />
          )}
          {phase === "reading" ? "Listening…" : phase === "cleaning" ? "Cleaning up…" : "Ready to send"}
        </span>
      </div>

      <div className="mt-5 h-[9rem] overflow-hidden rounded-2xl border border-ink/10 bg-ivory p-4 sm:h-[8.5rem] sm:p-5">
        <div className="font-mono text-[10px] uppercase tracking-[0.18em] text-graphite/80">
          You said
        </div>
        <p className="mt-2.5 font-display text-[17px] italic leading-snug text-graphite sm:text-[18px]">
          {scenario.raw}
        </p>
      </div>

      <div className="mt-4 flex h-[2rem] flex-wrap items-center gap-2 overflow-hidden">
        {scenario.chips.map((chip, i) => (
          <span
            key={chip}
            className={`inline-flex h-fit items-center gap-1.5 rounded-full border border-ink/15 bg-paper px-2.5 py-1 font-mono text-[10px] text-ink transition-all duration-500 ${phase === "reading" ? "opacity-0" : "opacity-100"
              }`}
            style={{ transitionDelay: `${i * 110}ms` }}
          >
            <Check className="h-3 w-3 text-coral" weight="bold" aria-hidden="true" />
            {chip}
          </span>
        ))}
      </div>

      <div className="mt-4 h-[9.25rem] overflow-hidden rounded-2xl border border-ink/10 bg-paper p-4 sm:h-[8.75rem] sm:p-5">
        <div className="flex items-center justify-between">
          <span className="font-mono text-[10px] uppercase tracking-[0.18em] text-graphite/80">
            Keryx writes
          </span>
          <span className="font-mono text-[10px] text-violet">4× faster</span>
        </div>
        <AnimatePresence mode="wait">
          {phase === "done" ? (
            <motion.p
              key={`clean-${index}`}
              initial="hidden"
              animate="show"
              exit={{ opacity: 0, transition: { duration: 0.2 } }}
              variants={{ hidden: {}, show: { transition: { staggerChildren: 0.018 } } }}
              className="mt-3 text-[18px] font-medium leading-snug tracking-[-0.01em] text-ink sm:text-[21px] sm:leading-[1.45]"
            >
              {words.map((word, i) => (
                <motion.span
                  key={`${word}-${i}`}
                  variants={{
                    hidden: { opacity: 0, y: 8 },
                    show: { opacity: 1, y: 0, transition: { duration: 0.32, ease: [0.22, 1, 0.36, 1] } },
                  }}
                  className="mr-[0.26em] inline-block"
                >
                  {word}
                </motion.span>
              ))}
            </motion.p>
          ) : (
            <motion.div
              key={`waiting-${index}`}
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0, transition: { duration: 0.2 } }}
              className="mt-4 flex items-center gap-2"
            >
              <span className="h-2 w-2 animate-pulse rounded-full bg-coral" />
              <span className="h-2 w-2 animate-pulse rounded-full bg-violet [animation-delay:160ms]" />
              <span className="h-2 w-2 animate-pulse rounded-full bg-lilac [animation-delay:320ms]" />
              <span className="ml-1 font-display text-lg italic text-graphite/70">
                shaping your words…
              </span>
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}

export default function SpeedSection() {
  const trackRef = useRef<HTMLElement | null>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const contentRef = useRef<HTMLDivElement>(null);
  const reduce = useReducedMotion();
  const [float, setFloat] = useState(false);
  const [metrics, setMetrics] = useState({ vw: 1440, vh: 900, finalW: 1184 });
  const [finalH, setFinalH] = useState(760);

  // On desktop the green panel starts full-screen, then shrinks to the normal
  // slab size as the section scrolls. Mobile and reduced-motion keep the static slab.
  useEffect(() => {
    if (reduce) {
      setFloat(false);
      return;
    }
    const mq = window.matchMedia("(min-width: 1024px)");
    const sync = () => {
      const on = mq.matches;
      setFloat(on);
      if (on) {
        const vw = document.documentElement.clientWidth;
        const vh = document.documentElement.clientHeight;
        setMetrics({ vw, vh, finalW: Math.min(vw, 78 * 16) - 64 });
      }
    };
    sync();
    mq.addEventListener("change", sync);
    window.addEventListener("resize", sync);
    return () => {
      mq.removeEventListener("change", sync);
      window.removeEventListener("resize", sync);
    };
  }, [reduce]);

  // Measure the panel's natural height at the final column width. The cleanup
  // demo changes height as its scenarios change, so keep this in sync.
  useEffect(() => {
    if (!float) return;
    const measure = () => {
      const content = contentRef.current;
      const panel = panelRef.current;
      if (!content || !panel) return;
      const cs = getComputedStyle(panel);
      const next = Math.ceil(
        content.offsetHeight + parseFloat(cs.paddingTop) + parseFloat(cs.paddingBottom),
      );
      setFinalH(next);
    };
    measure();
    const observer = new ResizeObserver(measure);
    if (contentRef.current) observer.observe(contentRef.current);
    return () => observer.disconnect();
  }, [float, metrics.finalW]);

  const { scrollYProgress } = useScroll({
    target: trackRef,
    offset: ["start start", "end end"],
  });
  const panelWidth = useTransform(scrollYProgress, [0, 0.62], [metrics.vw, metrics.finalW]);
  const panelHeight = useTransform(scrollYProgress, [0, 0.62], [metrics.vh, finalH]);
  const panelRadius = useTransform(scrollYProgress, [0, 0.62], [0, 48]);
  const panelStyle = float
    ? { width: panelWidth, height: panelHeight, borderRadius: panelRadius }
    : undefined;
  const contentWidth = float ? Math.max(240, metrics.finalW - 96) : undefined;

  return (
    <section
      ref={trackRef}
      className={`relative bg-ivory ${float ? "lg:h-[175vh]" : "py-10 sm:py-14"}`}
    >
      <div
        className={
          float
            ? "lg:sticky lg:top-0 lg:flex lg:h-screen lg:items-center lg:justify-center lg:overflow-hidden"
            : "container-x"
        }
      >
        <motion.div
          ref={panelRef}
          style={panelStyle}
          className="slab relative flex flex-col justify-center overflow-hidden bg-forest px-5 py-12 text-ivory sm:px-12 sm:py-20"
        >
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -right-24 -top-24 h-80 w-80 rounded-full bg-lilac/12 blur-3xl"
          />
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -bottom-24 -left-20 h-72 w-72 rounded-full bg-coral/10 blur-3xl"
          />

          <div
            ref={contentRef}
            style={{ maxWidth: contentWidth }}
            className="relative mx-auto grid w-full items-center gap-10 sm:gap-12 lg:grid-cols-[1fr_1.05fr] lg:gap-16"
          >
            <div>
              <span className="kicker kicker-light">Voice that finally works</span>
              <h2 className="mt-5 font-display text-[clamp(2.6rem,6.4vw,5.4rem)] font-normal leading-[0.9] tracking-[-0.035em] text-ivory">
                <span className="flex items-baseline gap-2 sm:gap-3">
                  <CountUp
                    to={4}
                    from={0}
                    duration={1.4}
                    trigger="view"
                    className="tabular-nums"
                  />
                  <span>× faster</span>
                </span>
                <span className="block italic text-lilac">than typing.</span>
              </h2>
              <p className="mt-6 max-w-md text-base leading-relaxed text-ivory/75 sm:text-lg">
                Keryx lets you create, code, message and write at the speed of thought. Speak
                naturally — it cleans up the rest before your fingers reach the keys.
              </p>

              <div className="mt-9 space-y-6">
                <div>
                  <div className="flex items-baseline justify-between text-sm text-ivory/80">
                    <span className="font-medium">Keyboard</span>
                    <span className="font-mono tabular-nums text-ivory/65">
                      <CountUp to={45} from={0} duration={1.5} trigger="view" className="tabular-nums" /> wpm
                    </span>
                  </div>
                  <div className="mt-2.5 h-3 overflow-hidden rounded-full bg-ivory/12">
                    <motion.div
                      initial={{ width: 0 }}
                      whileInView={{ width: "20%" }}
                      viewport={{ once: true, amount: 0.6 }}
                      transition={{ duration: 0.9, ease: [0.22, 1, 0.36, 1] }}
                      className="h-full rounded-full bg-ivory/40"
                    />
                  </div>
                </div>
                <div>
                  <div className="flex items-baseline justify-between text-sm">
                    <span className="font-medium text-ivory">Keryx</span>
                    <span className="font-mono tabular-nums text-lilac">
                      <CountUp to={220} from={0} duration={1.8} delay={0.15} trigger="view" className="tabular-nums" /> wpm
                    </span>
                  </div>
                  <div className="mt-2.5 h-3 overflow-hidden rounded-full bg-ivory/12">
                    <motion.div
                      initial={{ width: 0 }}
                      whileInView={{ width: "100%" }}
                      viewport={{ once: true, amount: 0.6 }}
                      transition={{ duration: 1.2, delay: 0.15, ease: [0.22, 1, 0.36, 1] }}
                      className="h-full rounded-full bg-gradient-to-r from-lilac via-[#f7c9ff] to-coral"
                    />
                  </div>
                </div>
              </div>

              <div className="mt-8 flex flex-wrap gap-x-6 gap-y-2 font-mono text-[11px] uppercase tracking-[0.14em] text-ivory/55">
                <span>~441 ms local warm</span>
                <span>~18 MB RAM</span>
                <span>$0 forever</span>
                <span>MIT</span>
              </div>
              <p className="mt-4 max-w-md font-mono text-[10px] uppercase leading-relaxed tracking-[0.12em] text-ivory/40">
                Speaking vs typing estimate: fast speech ~220 wpm, average typing ~45 wpm. Keryx
                latency measured on Apple Silicon with local whisper.cpp small.en.
              </p>
            </div>

            <AnimatedContent distance={36} duration={0.9} blur={3} threshold={0.15}>
              <CleanupDemo />
            </AnimatedContent>
          </div>
        </motion.div>
      </div>
    </section>
  );
}
