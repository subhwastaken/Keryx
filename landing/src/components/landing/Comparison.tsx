import {
  DeviceMobile,
  Notebook,
  Translate,
  UsersThree,
} from "@phosphor-icons/react/dist/ssr";
import AnimatedContent from "@/components/AnimatedContent";
import Reveal from "./Reveal";
import { SectionHeading, IconCheck } from "./shared";

const columns = [
  "Capability",
  "Keryx (Rust)",
  "Wispr Flow",
  "Superwhisper",
  "Willow Voice",
  "Aqua Voice",
  "Dragon Pro 16",
];

// Verified against vendor pricing/docs (Dec 2026). "Not published" means no comparable figure is published.
const rows: {
  label: string;
  values: [string, string, string, string, string, string];
}[] = [
  {
    label: "Price",
    values: [
      "$0 · MIT license",
      "Free tier · Pro $15/mo ($12/mo annual)",
      "Free tier · Pro $8.49/mo ($249.99 life)",
      "Free tier · Pro $15/mo ($12/mo annual)",
      "Trial · Pro $12/mo ($10/mo annual)",
      "~$699 one-time",
    ],
  },
  {
    label: "Platforms",
    values: [
      "macOS · Windows · Linux",
      "Mac · Win · Linux · iOS · Android",
      "Mac · Win · Linux · iOS · Android",
      "Mac · Win · iOS · Android",
      "Mac · Win · iOS · Android",
      "Windows only",
    ],
  },
  {
    label: "Offline use",
    values: [
      "Yes · local whisper.cpp",
      "No · cloud only",
      "Yes · local models",
      "Mac/iOS Pro only · cloud on Win/Android",
      "Mostly cloud only",
      "Yes · fully local",
    ],
  },
  {
    label: "Round-trip latency",
    values: [
      "~441 ms local · ~1.0 s w/ LLM",
      "~400–900 ms · cloud",
      "~450–900 ms · local",
      "~200–230 ms · cloud",
      "~365–700 ms · cloud",
      "Not published",
    ],
  },
  {
    label: "Open source",
    values: ["Yes · MIT", "No", "No", "No", "No", "No"],
  },
  {
    label: "Custom dictionary",
    values: ["Yes · voice + CLI", "Yes", "Yes", "Yes", "Yes", "Yes"],
  },
  {
    label: "Mobile apps",
    values: ["No · desktop only", "iOS · Android", "iOS · Android", "iOS · Android", "iOS · Android", "No"],
  },
];

const gaps = [
  {
    icon: <Translate className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    title: "Other languages",
    desc: "Wispr Flow advertises 100+ dictation languages. Keryx is English-only for now.",
  },
  {
    icon: <DeviceMobile className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    title: "Mobile apps",
    desc: "Wispr Flow has iPhone and Android apps. Keryx is desktop only.",
  },
  {
    icon: <Notebook className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    title: "Wispr Notetaker",
    desc: "Wispr Flow records meetings and gives transcripts and summaries. Keryx has no meeting recorder.",
  },
  {
    icon: <UsersThree className="h-5 w-5" weight="duotone" aria-hidden="true" />,
    title: "Teams and connectors",
    desc: "Flow has team workspaces, MCP and app connectors, SAML SSO on Growth and Enterprise, and SCIM and audit logs on Enterprise. Keryx has none of these yet.",
  },
];

export default function Comparison() {
  return (
    <section
      id="compare"
      className="relative scroll-mt-24 overflow-hidden bg-paper py-16 sm:py-24 lg:py-32"
    >
      <div className="container-x">
        <Reveal>
          <SectionHeading
            eyebrow="Comparison"
            title={
              <>
                Keryx against the <span className="italic">closed-source playbook.</span>
              </>
            }
            description="Same job. A different engineering choice: compile it natively, keep it local and give it away under MIT. Every row below is based on public sources; unverified numbers are marked."
          />
        </Reveal>

        {/* Comparison table */}
        <AnimatedContent
          className="mt-10 sm:mt-14"
          distance={40}
          duration={0.9}
          scale={0.98}
          blur={4}
          threshold={0.12}
        >
          <div className="paper-card overflow-hidden">
            <p className="flex items-center justify-between border-b border-ink/10 bg-paper px-4 py-2.5 font-mono text-[10px] uppercase tracking-[0.14em] text-graphite xl:hidden">
              Swipe the table to compare
              <span aria-hidden="true">← →</span>
            </p>
            <div
              className="overflow-x-auto overscroll-x-contain"
              tabIndex={0}
              role="region"
              aria-label="Comparison table"
            >
              <table className="w-full min-w-[1040px] border-collapse text-left">
                <thead>
                  <tr className="border-b border-ink/15 bg-sand/45">
                    {columns.map((col, i) => (
                      <th
                        key={col}
                        scope="col"
                        className={`px-5 py-5 text-sm font-semibold sm:px-6 ${
                          i === 0 ? "sticky left-0 z-[2] bg-[#f3f2e7] text-graphite" : ""
                        } ${i === 1 ? "bg-lilac/70 text-ink" : i === 0 ? "" : "text-graphite"}`}
                      >
                        {i === 1 ? (
                          <span className="inline-flex items-center gap-2">
                            <span className="h-1.5 w-1.5 rounded-full bg-coral" />
                            {col}
                          </span>
                        ) : (
                          col
                        )}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {rows.map((row) => (
                    <tr key={row.label} className="border-b border-ink/10 last:border-b-0">
                      <th
                        scope="row"
                        className="sticky left-0 z-[1] whitespace-nowrap bg-paper px-5 py-4 text-sm font-medium text-ink sm:px-6"
                      >
                        {row.label}
                      </th>
                      {row.values.map((value, i) => (
                        <td
                          key={i}
                          className={`px-5 py-4 text-[13px] leading-relaxed sm:px-6 sm:text-sm ${
                            i === 0 ? "bg-lilac/35 font-medium text-ink" : "text-graphite"
                          }`}
                        >
                          {i === 0 ? (
                            <span className="inline-flex items-start gap-2">
                              {!value.startsWith("No") && (
                                <IconCheck className="mt-0.5 h-3.5 w-3.5 shrink-0 text-forest" />
                              )}
                              {value}
                            </span>
                          ) : (
                            value
                          )}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </AnimatedContent>

        {/* Honest gap list */}
        <div className="mt-16 sm:mt-24">
          <Reveal>
            <div className="mx-auto max-w-2xl text-center">
              <span className="kicker">The gap list</span>
              <h2 className="mt-5 font-display text-[clamp(2.3rem,4.6vw,3.8rem)] font-normal leading-[0.98] tracking-[-0.03em] text-ink">
                What Wispr Flow has that <span className="italic">Keryx does not yet.</span>
              </h2>
              <p className="mt-5 text-base leading-relaxed text-graphite sm:text-lg">
                Keryx already has a personal dictionary, snippets, app-aware styles, context
                awareness and whisper mode. Wispr Flow still leads in four areas. Here is the
                honest list.
              </p>
            </div>
          </Reveal>

          <div className="mt-10 grid gap-4 sm:mt-12 sm:grid-cols-2">
            {gaps.map((gap, i) => (
              <Reveal key={gap.title} delay={(i % 2) * 0.06} y={18} className="h-full">
                <div className="paper-card h-full p-5 sm:p-6">
                  <div className="flex items-start justify-between gap-4">
                    <span className="icon-tile h-10 w-10">{gap.icon}</span>
                    <span className="font-mono text-[10px] uppercase tracking-[0.2em] text-graphite">
                      Gap {String(i + 1).padStart(2, "0")}
                    </span>
                  </div>
                  <h3 className="mt-4 text-base font-semibold tracking-[-0.01em] text-ink">
                    {gap.title}
                  </h3>
                  <p className="mt-2 text-sm leading-relaxed text-graphite">{gap.desc}</p>
                </div>
              </Reveal>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
