"use client";

import CountUp from "@/components/CountUp";
import Reveal from "./Reveal";
import { IconBolt, IconFeather, IconShield, IconGlobe } from "./shared";

const stats = [
  {
    icon: <IconBolt className="h-5 w-5" />,
    to: 180,
    prefix: "~",
    suffix: "ms",
    label: "Round-trip latency",
    hint: "From release to pasted text",
    accent: "from-[#60a5fa] to-transparent",
  },
  {
    icon: <IconFeather className="h-5 w-5" />,
    to: 18,
    prefix: "~",
    suffix: "MB",
    label: "RAM footprint",
    hint: "Not 600 MB of Chromium",
    accent: "from-[#93c5fd] to-transparent",
  },
  {
    icon: <IconShield className="h-5 w-5" />,
    to: 0,
    prefix: "$",
    suffix: "",
    label: "Forever",
    hint: "MIT licence, no subscription",
    accent: "from-[#3b82f6] to-transparent",
  },
  {
    icon: <IconGlobe className="h-5 w-5" />,
    to: 3,
    prefix: "",
    suffix: "",
    label: "Native platforms",
    hint: "macOS · Windows · Linux",
    accent: "from-[#2563eb] to-transparent",
  },
];

export default function Stats() {
  return (
    <section className="relative py-20 sm:py-24">
      <div className="pointer-events-none absolute inset-x-0 top-0 -z-10 h-px bg-gradient-to-r from-transparent via-sky-400/20 to-transparent" />
      <div className="container-x">
        <div className="grid grid-cols-2 gap-4 lg:grid-cols-4 lg:gap-5">
          {stats.map((stat, index) => (
            <Reveal key={stat.label} delay={index * 0.07} className="h-full">
              <div className="premium-card hairline-top group relative h-full overflow-hidden rounded-2xl p-5 transition-colors duration-500 hover:border-sky-400/25 sm:p-6">
                <div className="pointer-events-none absolute -right-10 -top-10 h-32 w-32 rounded-full bg-[#2563EB]/20 blur-3xl transition-opacity duration-500 group-hover:opacity-100 opacity-70" />
                <div className={`pointer-events-none absolute inset-x-6 top-0 h-px bg-gradient-to-r ${stat.accent}`} />
                <div className="icon-tile h-10 w-10">{stat.icon}</div>
                <div className="mt-5 font-mono text-3xl font-semibold tracking-[-0.05em] text-white sm:text-[2.55rem] sm:leading-none">
                  <CountUp
                    to={stat.to}
                    from={0}
                    prefix={stat.prefix}
                    suffix={stat.suffix}
                    duration={1.8}
                    delay={index * 0.08}
                    trigger="view"
                    className="tabular-nums"
                  />
                </div>
                <div className="mt-3 text-sm font-medium text-slate-200">{stat.label}</div>
                <div className="mt-1 text-xs text-slate-500">{stat.hint}</div>
              </div>
            </Reveal>
          ))}
        </div>
      </div>
    </section>
  );
}
