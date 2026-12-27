"use client";

import { useEffect, useRef, useState } from "react";
import { motion, useReducedMotion, useScroll, useTransform } from "motion/react";
import BlurText from "@/components/BlurText";
import CountUp from "@/components/CountUp";
import SplitText from "@/components/SplitText";
import CurvedWords, { VoicePill } from "./CurvedWords";

const RIBBON_TEXT =
  "How would you like to set up the file? I can create a new one from scratch. ";

export default function VoiceStage() {
  const reduce = useReducedMotion();
  const gridRef = useRef<HTMLDivElement>(null);
  const [desktop, setDesktop] = useState(false);

  useEffect(() => {
    if (reduce) {
      setDesktop(false);
      return;
    }
    const mq = window.matchMedia("(min-width: 1024px)");
    const sync = () => setDesktop(mq.matches);
    sync();
    mq.addEventListener("change", sync);
    return () => mq.removeEventListener("change", sync);
  }, [reduce]);

  // Tug of war: as the cards scroll up, the keyboard card gets narrow and the
  // speaking card gets wide. Scrolling back reverses it.
  const { scrollYProgress } = useScroll({
    target: gridRef,
    offset: ["start end", "center 30%"],
  });
  const leftFr = useTransform(scrollYProgress, [0, 1], [0.46, 0.2]);
  const gridColumns = useTransform(leftFr, (v) => `${v}fr ${(1 - v).toFixed(3)}fr`);

  return (
    <section id="voice-speed" className="relative scroll-mt-24 bg-ivory py-10 sm:py-14">
      <div className="container-x">
        <div className="slab relative overflow-hidden bg-forest px-5 py-12 text-ivory sm:px-12 sm:py-20">
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -right-24 -top-24 h-80 w-80 rounded-full bg-lilac/10 blur-3xl"
          />
          <div
            aria-hidden="true"
            className="pointer-events-none absolute -bottom-24 -left-20 h-72 w-72 rounded-full bg-coral/10 blur-3xl"
          />

          <div className="relative mx-auto max-w-3xl text-center">
            <span className="kicker kicker-light">Speech vs. typing</span>
            <h2 className="mt-5 font-display text-[clamp(2.7rem,5.6vw,5rem)] font-normal leading-[0.94] tracking-[-0.035em] text-ivory">
              <span className="block">
                <SplitText
                  text="Your voice is"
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
              <span className="block italic text-lilac">
                <SplitText
                  text="the faster keyboard."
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
              text="Fast speech runs near 220 words a minute. Average typing sits around 45. Keryx turns the faster one into clean, ready-to-send text in every app."
              animateBy="words"
              direction="bottom"
              delay={12}
              stepDuration={0.28}
              blur={6}
              distance={14}
              threshold={0.15}
              color="rgba(255,255,235,0.7)"
              className="mx-auto mt-5 max-w-2xl justify-center text-base leading-relaxed sm:text-lg"
            />
          </div>

          <motion.div
            ref={gridRef}
            style={desktop ? { gridTemplateColumns: gridColumns } : undefined}
            className="relative mt-10 grid gap-4 sm:mt-12 lg:grid-cols-[0.46fr_0.54fr]"
          >
            {/* Keyboard card: slow, flat line */}
            <div className="relative flex min-h-[250px] flex-col items-center overflow-hidden rounded-[32px] border border-ivory/15 bg-ivory/[0.05] px-5 py-8 sm:min-h-[300px] sm:px-6 sm:py-9 lg:min-h-[460px]">
              <div className="text-center">
                <p className="text-base font-medium text-ivory/80">Keyboard</p>
                <p className="mt-1 font-display text-5xl font-normal leading-none tracking-[-0.03em] text-ivory sm:text-6xl">
                  <CountUp to={45} from={0} duration={1.5} trigger="view" className="tabular-nums" />{" "}
                  wpm
                </p>
              </div>

              <div
                aria-hidden="true"
                className="mask-fade-x absolute inset-x-0 top-[58%] -translate-y-1/2 overflow-hidden py-2"
              >
                <div className="ribbon-drift flex w-max whitespace-nowrap font-display text-[15px] italic text-ivory/40 sm:text-[17px]">
                  <span className="pr-10">{RIBBON_TEXT}</span>
                  <span className="pr-10">{RIBBON_TEXT}</span>
                </div>
              </div>

              <p className="mt-auto text-center font-mono text-[10px] uppercase tracking-[0.18em] text-ivory/40">
                Average typing speed
              </p>
            </div>

            {/* Speaking card: blurred scene, curved ribbon and voice pill */}
            <div className="relative min-h-[380px] overflow-hidden rounded-[32px] border border-ivory/15 sm:min-h-[440px] lg:min-h-[460px]">
              <div aria-hidden="true" className="absolute inset-0 bg-[#173029]">
                <motion.div
                  animate={desktop ? { x: [0, 14, 0], y: [0, -8, 0] } : undefined}
                  transition={desktop ? { duration: 16, repeat: Infinity, ease: "easeInOut" } : undefined}
                  className="absolute -left-10 top-0 h-[60%] w-[35%] rounded-full bg-[#6f9bb5] opacity-60 blur-[38px]"
                />
                <motion.div
                  animate={desktop ? { x: [0, -16, 0], y: [0, 8, 0] } : undefined}
                  transition={desktop ? { duration: 19, repeat: Infinity, ease: "easeInOut" } : undefined}
                  className="absolute -right-[8%] -top-[12%] h-[65%] w-[60%] rounded-full bg-[#5a9bc9] opacity-85 blur-[40px]"
                />
                <motion.div
                  animate={desktop ? { x: [0, 18, 0], y: [0, -6, 0] } : undefined}
                  transition={desktop ? { duration: 22, repeat: Infinity, ease: "easeInOut" } : undefined}
                  className="absolute -bottom-[18%] -right-[10%] h-[55%] w-[65%] rounded-full bg-[#b8692c] opacity-80 blur-[46px]"
                />
                <motion.div
                  animate={desktop ? { x: [0, -12, 0] } : undefined}
                  transition={desktop ? { duration: 18, repeat: Infinity, ease: "easeInOut" } : undefined}
                  className="absolute -bottom-[10%] left-[8%] h-[50%] w-[55%] rounded-full bg-[#2e4c34] opacity-80 blur-[40px]"
                />
                <motion.div
                  animate={desktop ? { y: [0, -8, 0], rotate: [-6, -4, -6] } : undefined}
                  transition={desktop ? { duration: 14, repeat: Infinity, ease: "easeInOut" } : undefined}
                  className="absolute left-[36%] top-[38%] h-[64%] w-[26%] rounded-[45%] bg-[#ead7bd] opacity-90 blur-[22px]"
                />
                <motion.div
                  animate={desktop ? { y: [0, -5, 0] } : undefined}
                  transition={desktop ? { duration: 12, repeat: Infinity, ease: "easeInOut" } : undefined}
                  className="absolute left-[43%] top-[22%] h-[30%] w-[21%] rounded-full bg-[#2a160f] opacity-90 blur-[18px]"
                />
                <div className="absolute inset-0 bg-gradient-to-b from-forest/40 via-forest/5 to-forest/60" />
              </div>

              <div className="relative z-10 flex flex-col items-center px-5 py-8 text-center sm:px-6 sm:py-9">
                <p className="text-base font-medium text-ivory/85">Speaking</p>
                <p className="mt-1 font-display text-5xl font-normal leading-none tracking-[-0.03em] text-ivory sm:text-6xl">
                  <CountUp
                    to={220}
                    from={0}
                    duration={1.8}
                    delay={0.15}
                    trigger="view"
                    className="tabular-nums"
                  />{" "}
                  wpm
                </p>
              </div>

              <CurvedWords
                text={RIBBON_TEXT}
                variant="card"
                speed={46}
                textFill="#ffffeb"
                opacity={0.95}
                className="z-[5]"
              />

              <div className="absolute inset-x-0 bottom-6 z-10 flex justify-center">
                <VoicePill />
              </div>
            </div>
          </motion.div>

          <p className="relative mt-6 text-center font-mono text-[10px] uppercase leading-relaxed tracking-[0.14em] text-ivory/40">
            Typical rates, not a timed benchmark · fast speech ~220 wpm · average typing ~45 wpm
          </p>
        </div>
      </div>
    </section>
  );
}
