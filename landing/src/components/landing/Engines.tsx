import { AppleLogo, Gauge, HardDrives, Lightning } from "@phosphor-icons/react/dist/ssr";
import SpotlightCard from "@/components/SpotlightCard";
import Reveal from "./Reveal";
import { SectionHeading } from "./shared";

const engines = [
  {
    tag: "Cloud · fastest",
    title: "Groq LPU",
    icon: <Lightning className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    desc: "Whisper Large v3 transcribes in ~120ms. Llama-3.3-70B cleans it in ~80ms. Under 300 tokens per second on dedicated silicon.",
    stats: ["~120 ms STT", "~80 ms cleanup", "~200 ms total"],
    env: "TRANSCRIPTION_PROVIDER=groq",
  },
  {
    tag: "Air-gapped",
    title: "Local Whisper",
    icon: <HardDrives className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    desc: "Compile whisper.cpp with Metal GPU or CUDA. Works on a plane at 35,000 feet. No API key and no per-word cost, ever.",
    stats: ["150–250 ms", "Metal / CUDA", "$0 per word"],
    env: "TRANSCRIPTION_PROVIDER=local",
  },
  {
    tag: "macOS 15+ · Apple Silicon",
    title: "Apple Intelligence",
    icon: <AppleLogo className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    desc: "Use the 3B foundation model already inside macOS. No weights to download, no Ollama runtime, no key. Just one line of config.",
    stats: ["0 MB download", "On-device 3B", "No API key"],
    env: "LLM_PROVIDER=apple",
  },
  {
    tag: "Zero overhead",
    title: "Raw Reflex",
    icon: <Gauge className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    desc: "Dictating code, a URL or a clear sentence? Skip the LLM pass and send the transcript straight to your cursor.",
    stats: ["0 ms LLM delay", "Direct paste", "Any provider"],
    env: "LLM_PROVIDER=none",
  },
];

export default function Engines() {
  return (
    <section id="engines" className="relative scroll-mt-24 overflow-hidden py-24 sm:py-32">
      <div
        aria-hidden="true"
        className="pointer-events-none absolute right-0 top-1/4 -z-10 h-[380px] w-[380px] rounded-full bg-[#2563EB]/12 blur-[130px]"
      />
      <div
        aria-hidden="true"
        className="pointer-events-none absolute -left-24 bottom-0 -z-10 h-[320px] w-[320px] rounded-full bg-[#3b82f6]/10 blur-[120px]"
      />
      <div className="container-x">
        <Reveal>
          <SectionHeading
            eyebrow="Engines"
            title="Four ways to run it. One config file."
            description="Switch between cloud speed, air-gapped privacy and on-device Apple silicon by editing a single line in ~/.config/keryx/.env."
          />
        </Reveal>

        <div className="mt-14 grid gap-5 md:grid-cols-2">
          {engines.map((engine, i) => (
            <Reveal key={engine.title} delay={(i % 2) * 0.08} y={22} className="h-full">
              <SpotlightCard
                spotlightColor="rgba(96, 165, 250, 0.24)"
                intensity={0.34}
                spotlightSize={420}
                softness={1}
                borderGlow={0.5}
                proximity={70}
                className="spot-card flex h-full flex-col rounded-2xl"
                style={{ padding: "1.75rem", borderRadius: "1.25rem" }}
              >
                <div className="flex items-start justify-between gap-4">
                  <span className="icon-tile h-11 w-11">{engine.icon}</span>
                  <span className="inline-flex w-fit items-center rounded-full border border-sky-400/25 bg-sky-400/10 px-3 py-1 text-center font-mono text-[10px] font-medium uppercase tracking-[0.16em] text-sky-300">
                    {engine.tag}
                  </span>
                </div>
                <h3 className="mt-5 text-2xl font-semibold tracking-[-0.03em] text-slate-50">
                  {engine.title}
                </h3>
                <p className="mt-3 flex-1 text-sm leading-relaxed text-slate-400">{engine.desc}</p>
                <div className="mt-6 flex flex-wrap gap-2">
                  {engine.stats.map((stat) => (
                    <span key={stat} className="chip">
                      {stat}
                    </span>
                  ))}
                </div>
                <div className="mt-5 overflow-x-auto rounded-xl border border-white/[0.06] bg-[#05070c]/85 px-4 py-3 font-mono text-xs text-sky-200/90">
                  <span className="text-slate-500">$</span> {engine.env}
                </div>
              </SpotlightCard>
            </Reveal>
          ))}
        </div>
      </div>
    </section>
  );
}
