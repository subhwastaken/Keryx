"use client";

import { useState } from "react";
import AnimatedContent from "@/components/AnimatedContent";
import DecryptedText from "@/components/DecryptedText";
import ElectricBorder from "@/components/ElectricBorder";
import Reveal from "./Reveal";
import { SectionHeading, IconCopy, IconCheck, IconTerminal } from "./shared";

const INSTALL_CMD =
  "curl -fsSL https://raw.githubusercontent.com/subhwastaken/Keryx/main/install.sh | bash";

const RELEASES_URL =
  "https://github.com/subhwastaken/Keryx/releases/latest";

const downloads = [
  { label: "macOS", sub: "Tested · Unsigned", href: RELEASES_URL },
  { label: "Windows", sub: "Beta · .exe", href: RELEASES_URL },
  { label: "Linux", sub: "Beta · tar.gz", href: RELEASES_URL },
];

const steps = [
  {
    n: "1",
    title: "Install in one line (macOS / Linux)",
    body: "Clones the repo, installs Rust if needed, and compiles a native release binary.",
    code: INSTALL_CMD,
  },
  {
    n: "2",
    title: "Or build from source",
    body: "Rust 1.75+ is the only requirement. Run make run to build and launch with live logs.",
    code: "git clone https://github.com/subhwastaken/Keryx.git\ncd Keryx && make run",
  },
  {
    n: "3",
    title: "Optional: offline STT",
    body: "Downloads and compiles whisper.cpp with Metal GPU or CUDA, then updates your config.",
    code: "make setup",
  },
];

const config = [
  { key: "HOTKEY", value: "right_alt" },
  { key: "TRANSCRIPTION_PROVIDER", value: "groq" },
  { key: "LLM_PROVIDER", value: "apple" },
  { key: "GROQ_API_KEY", value: "gsk_..." },
];

function StepCode({
  n,
  title,
  body,
  code,
}: {
  n: string;
  title: string;
  body: string;
  code: string;
}) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  return (
    <div className="min-w-0 flex-1">
      <div className="flex items-start justify-between gap-3">
        <h3 className="pt-0.5 text-base font-semibold tracking-[-0.01em] text-ink">
          {title}
        </h3>
        <button
          type="button"
          onClick={copy}
          aria-label={copied ? "Copied" : `Copy step ${n} command`}
          className="inline-flex h-9 shrink-0 items-center gap-1 rounded-md border border-ink/15 bg-paper px-2.5 font-mono text-[11px] text-graphite transition-colors hover:border-ink hover:text-ink sm:text-[10px]"
        >
          {copied ? (
            <>
              <IconCheck className="h-3 w-3 text-forest" />
              Copied
            </>
          ) : (
            <>
              <IconCopy className="h-3 w-3" />
              Copy
            </>
          )}
        </button>
      </div>
      <p className="mt-1.5 text-sm leading-relaxed text-graphite">{body}</p>
      <pre className="mt-3 overflow-x-auto whitespace-pre-wrap break-words rounded-lg border border-ink/10 bg-ivory px-3 py-2.5 font-mono text-[11px] leading-relaxed text-ink sm:px-3.5">
        {n === "1" ? `$ ${code}` : code}
      </pre>
    </div>
  );
}

export default function QuickStart() {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(INSTALL_CMD);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  return (
    <section
      id="install"
      className="relative scroll-mt-24 border-t border-ink/10 bg-ivory py-16 sm:py-24 lg:py-32"
    >
      <div className="container-x">
        <Reveal>
          <SectionHeading
            eyebrow="Quick start"
            title={
              <>
                From zero to dictating <span className="italic">in under a minute.</span>
              </>
            }
            description="One command on macOS or Linux. No account, no licence key, no trial timer."
          />
        </Reveal>

        <div className="mt-10 grid grid-cols-1 gap-6 sm:mt-14 lg:grid-cols-2 lg:gap-8">
          {/* Terminal + direct downloads */}
          <Reveal y={26} className="flex min-w-0 flex-col justify-between gap-5">
            <ElectricBorder
              color="#F0D7FF"
              glowColor="#886DC2"
              speed={1}
              chaos={0.6}
              spread={0.55}
              thickness={1.25}
              strands={3}
              glow={0.75}
              intensity={0.8}
              arcs={1}
              borderRadius={26}
              theme="dark"
              className="w-full min-w-0 rounded-[26px]"
            >
            <div className="relative w-full min-w-0 overflow-hidden rounded-[26px] border-[1.5px] border-ink bg-ink text-ivory shadow-[0_32px_70px_-46px_rgba(26,26,26,0.65)]">
              <div className="flex items-center justify-between gap-3 border-b border-ivory/10 px-4 py-3.5 sm:px-5">
                <div className="flex items-center gap-2 font-mono text-xs text-ivory/60">
                  <IconTerminal className="h-3.5 w-3.5 text-lilac" />
                  <span>keryx — zsh</span>
                </div>
                <button
                  type="button"
                  onClick={copy}
                  className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-ivory/15 bg-ivory/5 px-3 py-1 font-mono text-[11px] text-ivory/80 transition-colors hover:border-lilac/50 hover:text-ivory"
                  aria-label="Copy install command"
                >
                  {copied ? (
                    <>
                      <IconCheck className="h-3.5 w-3.5 text-mint" />
                      Copied
                    </>
                  ) : (
                    <>
                      <IconCopy className="h-3.5 w-3.5" />
                      Copy
                    </>
                  )}
                </button>
              </div>

              <div className="px-4 py-5 font-mono text-[12px] leading-relaxed sm:px-5 sm:py-6 sm:text-sm">
                <div className="flex min-w-0 gap-2 overflow-x-auto">
                  <span className="shrink-0 select-none text-lilac">$</span>
                  <code className="min-w-0 break-all whitespace-pre-wrap text-ivory">{INSTALL_CMD}</code>
                </div>
                <div className="mt-5 space-y-1 text-xs text-ivory/55">
                  <Reveal delay={0.15} y={8} amount={0.5}>
                    <div>→ detected macOS · Apple Silicon</div>
                  </Reveal>
                  <Reveal delay={0.3} y={8} amount={0.5}>
                    <div>→ installed /usr/local/bin/keryx</div>
                  </Reveal>
                  <Reveal delay={0.45} y={8} amount={0.5}>
                    <div className="text-mint">
                      ✓{" "}
                      <DecryptedText
                        text="ready — hold Right Option to talk"
                        animateOn="view"
                        effect="fade"
                        speed={28}
                        maxIterations={8}
                        className="text-mint"
                        encryptedClassName="text-mint/35"
                        parentClassName="inline-block"
                      />
                    </div>
                  </Reveal>
                </div>
              </div>

              <div className="border-t border-ivory/10 bg-[#151515] px-4 py-5 sm:px-5">
                <div className="font-mono text-[10px] uppercase tracking-[0.2em] text-ivory/45">
                  ~/.config/keryx/.env
                </div>
                <div className="mt-3 space-y-1.5 font-mono text-xs sm:text-[13px]">
                  {config.map((line) => (
                    <div key={line.key} className="flex gap-1">
                      <span className="text-lilac">{line.key}</span>
                      <span className="text-ivory/35">=</span>
                      <span className="text-ivory/85">{line.value}</span>
                    </div>
                  ))}
                </div>
              </div>
            </div>
            </ElectricBorder>

            <div className="paper-card p-5 sm:p-6">
              <div className="font-mono text-[10px] uppercase tracking-[0.2em] text-graphite">
                Direct downloads
              </div>
              <div className="mt-3 divide-y divide-ink/10">
                {downloads.map((d) => (
                  <a
                    key={d.label}
                    href={d.href}
                    target="_blank"
                    rel="noreferrer"
                    className="group flex items-center justify-between gap-3 py-3 text-sm"
                  >
                    <div className="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5">
                      <span className="font-semibold text-ink">{d.label}</span>
                      <span className="whitespace-nowrap font-mono text-[10px] uppercase tracking-[0.12em] text-graphite">
                        {d.sub}
                      </span>
                    </div>
                    <span className="inline-flex shrink-0 items-center gap-1 rounded-full bg-forest px-3.5 py-1.5 font-mono text-[11px] font-medium text-ivory transition-colors group-hover:bg-ink">
                      Download →
                    </span>
                  </a>
                ))}
              </div>
              <p className="mt-3 border-t border-ink/10 pt-3 text-[11px] leading-relaxed text-graphite">
                macOS build is unsigned (right-click → Open, or{" "}
                <code className="font-mono">xattr -cr keryx</code>) · Windows &amp; Linux are beta.
              </p>
            </div>
          </Reveal>

          {/* Steps */}
          <div className="flex min-w-0 flex-col gap-4">
            {steps.map((step) => (
              <AnimatedContent
                key={step.n}
                distance={30}
                duration={0.75}
                scale={0.98}
                blur={3}
                threshold={0.12}
                className="flex-1"
              >
                <div className="paper-card flex h-full gap-4 p-5 sm:p-6">
                  <span className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full border-[1.5px] border-ink bg-lilac font-mono text-xs font-semibold text-ink">
                    {step.n}
                  </span>
                  <StepCode n={step.n} title={step.title} body={step.body} code={step.code} />
                </div>
              </AnimatedContent>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
