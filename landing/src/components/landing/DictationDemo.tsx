"use client";

import { useEffect, useState } from "react";
import { motion, useReducedMotion } from "motion/react";
import { IconCheck, IconSparkles } from "./shared";
import { EASE } from "./Reveal";

type Phase = "listening" | "refining" | "typing" | "done";

type Scenario = {
  app: string;
  raw: string;
  final: string;
};

const SCENARIOS: Scenario[] = [
  {
    app: "Message · to the team",
    raw: "hey so um can you tell the team the the launch is gonna slip — not Friday, the following Monday",
    final: "Can you let the team know the launch is slipping to Monday?",
  },
  {
    app: "Slack · #backend",
    raw: "hey team the deploy is uh done and staging looks good",
    final: "Hey team, the deploy is done and staging looks good.",
  },
  {
    app: "Mail · to Sarah",
    raw: "thanks for sending the numbers can we move the review to friday at ten",
    final: "Thanks for sending the numbers. Can we move the review to Friday at 10?",
  },
];

// Deterministic waveform: a smooth centre-weighted envelope with fine texture.
const WAVE = Array.from({ length: 72 }, (_, i) => {
  const x = i / 71;
  const envelope = Math.pow(Math.sin(Math.PI * x), 0.62);
  const texture =
    0.62 + 0.38 * Math.abs(Math.sin(i * 0.93 + 0.5) * Math.cos(i * 0.33 + 0.7));
  return Math.max(4, Math.round(4 + envelope * texture * 24));
});

export default function DictationDemo() {
  const reduce = useReducedMotion();
  const [index, setIndex] = useState(0);
  const [phase, setPhase] = useState<Phase>("listening");
  const [spoken, setSpoken] = useState("");
  const [typed, setTyped] = useState("");
  const [elapsed, setElapsed] = useState(0);

  const scenario = SCENARIOS[index];

  useEffect(() => {
    if (reduce) {
      setPhase("done");
      setSpoken(scenario.raw);
      setTyped(scenario.final);
      return;
    }

    let cancelled = false;
    let timer: ReturnType<typeof setTimeout>;

    const sleep = (ms: number) =>
      new Promise<void>((resolve) => {
        timer = setTimeout(resolve, ms);
      });

    async function run() {
      setPhase("listening");
      setSpoken("");
      setTyped("");
      setElapsed(0);
      await sleep(550);

      const words = scenario.raw.split(" ");
      for (let i = 1; i <= words.length; i++) {
        if (cancelled) return;
        setSpoken(words.slice(0, i).join(" "));
        setElapsed(Number(((i / words.length) * 2.4).toFixed(1)));
        await sleep(85 + ((i * 37) % 70));
      }

      if (cancelled) return;
      await sleep(650);
      if (cancelled) return;
      setPhase("refining");
      await sleep(900);

      if (cancelled) return;
      setPhase("typing");
      const chars = Array.from(scenario.final);
      for (let i = 1; i <= chars.length; i++) {
        if (cancelled) return;
        setTyped(chars.slice(0, i).join(""));
        await sleep(chars[i - 1] === " " ? 42 : 21);
      }

      if (cancelled) return;
      setPhase("done");
      await sleep(3800);
      if (cancelled) return;
      setIndex((n) => (n + 1) % SCENARIOS.length);
    }

    run();

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [index, reduce, scenario.raw, scenario.final]);

  const status =
    phase === "listening"
      ? `Listening… ${elapsed.toFixed(1)}s`
      : phase === "refining"
        ? "Cleaning up…"
        : phase === "typing"
          ? "Typing…"
          : "Typed in 182 ms";

  const finished = phase === "typing" || phase === "done";

  return (
    <motion.div
      initial={{ opacity: 0, y: 26 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.9, delay: 0.25, ease: EASE }}
      className="relative"
    >
      <div className="pointer-events-none absolute -inset-4 -z-10 rounded-[36px] bg-lilac/55 blur-3xl" />

      <div className="relative overflow-hidden rounded-[26px] border-[1.5px] border-ink bg-paper shadow-[0_32px_70px_-50px_rgba(26,26,26,0.5)]">
        {/* Window chrome */}
        <div className="flex items-center justify-between gap-3 border-b border-ink/10 bg-ivory/60 px-4 py-3 sm:px-5 sm:py-3.5">
          <div className="flex min-w-0 items-center gap-2 font-mono text-[11px] text-graphite">
            <span className="h-2.5 w-2.5 shrink-0 rounded-full border border-ink bg-coral" />
            <span className="h-2.5 w-2.5 shrink-0 rounded-full border border-ink bg-mint" />
            <span className="h-2.5 w-2.5 shrink-0 rounded-full border border-ink bg-violet" />
            <span className="ml-2 truncate tracking-wide text-ink/75">{scenario.app}</span>
          </div>
          <span className="hidden shrink-0 font-mono text-[10px] uppercase tracking-[0.16em] text-graphite min-[420px]:inline">
            keryx · smart mode
          </span>
        </div>

        <div className="px-4 py-5 sm:px-8 sm:py-7">
          {/* Status pill */}
          <div className="flex justify-center">
            <div className="flex min-w-[190px] items-center justify-center gap-2.5 rounded-full border border-ink bg-ink px-4 py-2 text-ivory">
              {phase === "listening" ? (
                <span className="flex h-3.5 items-center gap-[3px]" aria-hidden="true">
                  <span className="eq-bar bg-[#a589db]" style={{ animationDelay: "0ms" }} />
                  <span className="eq-bar bg-lilac" style={{ animationDelay: "140ms" }} />
                  <span className="eq-bar bg-[#f7e8ff]" style={{ animationDelay: "280ms" }} />
                  <span className="eq-bar bg-ivory" style={{ animationDelay: "80ms" }} />
                </span>
              ) : phase === "refining" ? (
                <IconSparkles className="h-3.5 w-3.5 text-lilac" />
              ) : phase === "typing" ? (
                <span className="h-2 w-2 animate-pulse rounded-full bg-coral" />
              ) : (
                <IconCheck className="h-3.5 w-3.5 text-mint" />
              )}
              <span className="font-mono text-[11px] tabular-nums tracking-wide">
                {status}
              </span>
            </div>
          </div>

          {/* Transcript + output */}
                      <div className="mt-5 rounded-2xl border border-ink/12 bg-ivory p-3.5 sm:mt-6 sm:p-5">
            <div className="flex items-center justify-between font-mono text-[10px] uppercase tracking-[0.2em] text-graphite">
              <span>Voice → Keystrokes</span>
              <span className="text-violet">~180 ms</span>
            </div>

            {/* Word-by-word speech recognition */}
            <div className="mt-4 min-h-[4.6rem] sm:min-h-[3.4rem]">
              {spoken ? (
                <p
                  className={`font-display text-[17px] italic leading-snug transition-colors duration-500 sm:text-[21px] ${
                    finished ? "text-graphite/70" : "text-ink/80"
                  }`}
                >
                  &ldquo;{spoken}
                  {phase === "listening" ? (
                    <span className="ml-0.5 inline-block h-[1em] w-[2px] translate-y-[2px] animate-[caret_1s_steps(1)_infinite] bg-coral align-baseline" />
                  ) : (
                    "”"
                  )}
                </p>
              ) : (
                <p className="font-display text-[19px] italic leading-snug text-graphite/55">
                  start speaking…
                </p>
              )}
            </div>

            {/* Typed output */}
            <div className="mt-4 min-h-[6.8rem] border-t border-ink/10 pt-4 sm:min-h-[6.2rem]">
              <p className="text-[21px] font-medium leading-snug tracking-[-0.015em] text-ink sm:text-[27px] sm:leading-[1.4]">
                {typed}
                {finished ? (
                  <span
                    className={`ml-0.5 inline-block h-[1.02em] w-[2px] translate-y-[3px] bg-coral align-baseline ${
                      phase === "typing"
                        ? "animate-[caret_0.85s_steps(1)_infinite]"
                        : "opacity-0"
                    }`}
                  />
                ) : (
                  <span className="inline-block h-[1.02em] w-[2px] translate-y-[3px] animate-[caret_1s_steps(1)_infinite] bg-coral/70 align-baseline" />
                )}
              </p>
            </div>
          </div>
        </div>

        {/* Waveform + key hint */}
        <div className="flex items-center gap-4 border-t border-ink/10 bg-ivory/70 px-4 py-4 sm:gap-5 sm:px-5 sm:py-5">
          <div
            className="flex h-8 flex-1 items-center justify-between gap-[1px] sm:gap-[2px]"
            aria-hidden="true"
          >
            {WAVE.map((h, i) => {
              const active = phase === "listening";
              return (
                <span
                  key={i}
                  className={`block w-[2px] shrink-0 rounded-full transition-all duration-500 ease-out sm:w-[3px] ${
                    active
                      ? "wave-bar bg-gradient-to-t from-violet via-[#b982e0] to-coral"
                      : "bg-ink/15"
                  }`}
                  style={{
                    height: `${active ? h : Math.max(3, Math.round(h * 0.18))}px`,
                    animationDelay: `${(i * 43) % 720}ms`,
                    animationDuration: `${820 + ((i * 59) % 460)}ms`,
                  }}
                />
              );
            })}
          </div>
          <div className="hidden shrink-0 items-center gap-2 font-mono text-[10px] text-graphite sm:flex">
            <kbd className="rounded-md border border-ink/20 bg-paper px-1.5 py-0.5 font-mono text-ink">
              Right Option
            </kbd>
            hold to talk
          </div>
        </div>
      </div>
    </motion.div>
  );
}
