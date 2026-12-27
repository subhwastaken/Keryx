import ShinyText from "@/components/ShinyText";
import CurvedWords, { VoicePill } from "./CurvedWords";
import { LogoMark } from "./shared";

const groups = [
  {
    title: "Product",
    links: [
      { label: "How it works", href: "#how" },
      { label: "Personalize", href: "#personalize" },
      { label: "Under the hood", href: "#features" },
      { label: "Pipeline", href: "#pipeline" },
      { label: "Compare", href: "#compare" },
    ],
  },
  {
    title: "Build",
    links: [
      { label: "Quick start", href: "#install" },
      { label: "Source on GitHub", href: "https://github.com/subhwastaken/Keryx" },
      {
        label: "Design system",
        href: "https://github.com/subhwastaken/Keryx/blob/main/DESIGN.md",
      },
    ],
  },
  {
    title: "Docs",
    links: [
      { label: "README", href: "https://github.com/subhwastaken/Keryx/blob/main/README.md" },
      { label: "MIT licence", href: "https://github.com/subhwastaken/Keryx/blob/main/LICENSE" },
    ],
  },
];

export default function Footer() {
  return (
    <footer className="relative overflow-hidden border-t border-ink/10 bg-ivory">
      <div className="container-x relative z-10 pt-12 pb-8 sm:pt-16 sm:pb-10">
        <div className="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-3 md:grid-cols-[1.4fr_repeat(3,1fr)] md:gap-12">
          <div className="col-span-2 sm:col-span-3 md:col-span-1">
            <a href="#top" className="inline-flex items-center gap-3">
              <LogoMark className="h-9 w-9" />
              <span className="font-display text-[32px] font-medium leading-none tracking-[-0.02em] text-ink">
                keryx
              </span>
            </a>
            <p className="mt-4 max-w-xs text-sm leading-relaxed text-graphite">
              The herald of Ancient Greece, rebuilt as a native Rust dictation engine. Engineered
              for people who speak at the speed of thought.
            </p>
            <div className="mt-5 inline-flex items-center gap-2 whitespace-nowrap rounded-full border border-ink/15 bg-paper px-3 py-1.5 font-mono text-[11px] text-graphite">
              <span className="h-1.5 w-1.5 rounded-full bg-coral" />
              v0.1.0 · MIT · pure Rust
            </div>
          </div>

          {groups.map((group) => (
            <div key={group.title}>
              <div className="font-mono text-[10px] uppercase tracking-[0.2em] text-graphite">
                {group.title}
              </div>
              <ul className="mt-3 space-y-1.5">
                {group.links.map((link) => (
                  <li key={link.label}>
                    <a
                      href={link.href}
                      target={link.href.startsWith("http") ? "_blank" : undefined}
                      rel={link.href.startsWith("http") ? "noreferrer" : undefined}
                      className="inline-block py-1.5 text-sm text-ink/75 transition-colors hover:text-ink"
                    >
                      {link.label}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>

        <div className="relative mt-10 h-[130px] overflow-hidden rounded-[28px] border border-ivory/10 bg-forest text-ivory sm:mt-14 sm:h-[150px]">
          <CurvedWords
            text="Hold a key. Speak. Release. Your words land at the cursor. "
            variant="strip"
            speed={18}
            textFill="#ffffeb"
            opacity={0.88}
          />
          <div className="pointer-events-none absolute inset-x-0 bottom-4 z-10 flex justify-center">
            <VoicePill className="h-9" />
          </div>
        </div>

        <div className="mt-8 flex flex-col items-center justify-between gap-3 border-t border-ink/10 pt-6 text-xs text-graphite sm:flex-row">
          <span>© 2026 Keryx contributors. MIT licensed.</span>
          <ShinyText
            text="zero telemetry · local audio buffers · your words stay yours"
            speed={4}
            color="#71716e"
            shineColor="#1a1a1a"
            className="font-mono text-[11px]"
          />
        </div>
      </div>
    </footer>
  );
}
