import type { ReactNode } from "react";
import {
  ArrowRight,
  Check,
  Copy,
  Cpu,
  Feather,
  GithubLogo,
  GlobeHemisphereWest,
  Keyboard,
  Lightning,
  Microphone,
  Sparkle,
  TerminalWindow,
} from "@phosphor-icons/react/dist/ssr";

type IconProps = { className?: string };

export function LogoMark({ className = "" }: { className?: string }) {
  return (
    <svg viewBox="0 0 32 32" className={className} aria-hidden="true">
      <rect x="1" y="1" width="30" height="30" rx="9" fill="#F0D7FF" stroke="#1A1A1A" strokeWidth="1.6" />
      <rect x="6.8" y="14" width="1.6" height="4" rx="0.8" fill="#1A1A1A" />
      <rect x="9.6" y="9.5" width="1.6" height="13" rx="0.8" fill="#1A1A1A" />
      <rect x="12.4" y="11.5" width="1.6" height="9" rx="0.8" fill="#1A1A1A" />
      <rect x="15.2" y="6" width="1.6" height="20" rx="0.8" fill="#1A1A1A" />
      <rect x="18.0" y="11.5" width="1.6" height="9" rx="0.8" fill="#1A1A1A" />
      <rect x="20.8" y="9.5" width="1.6" height="13" rx="0.8" fill="#1A1A1A" />
      <rect x="23.6" y="14" width="1.6" height="4" rx="0.8" fill="#1A1A1A" />
    </svg>
  );
}

export function IconBolt({ className }: IconProps) {
  return <Lightning className={className} weight="duotone" aria-hidden="true" />;
}

export function IconFeather({ className }: IconProps) {
  return <Feather className={className} weight="duotone" aria-hidden="true" />;
}

export function IconShield({ className }: IconProps) {
  return <Check className={className} weight="duotone" aria-hidden="true" />;
}

export function IconSparkles({ className }: IconProps) {
  return <Sparkle className={className} weight="duotone" aria-hidden="true" />;
}

export function IconKeyboard({ className }: IconProps) {
  return <Keyboard className={className} weight="duotone" aria-hidden="true" />;
}

export function IconGlobe({ className }: IconProps) {
  return <GlobeHemisphereWest className={className} weight="duotone" aria-hidden="true" />;
}

export function IconCpu({ className }: IconProps) {
  return <Cpu className={className} weight="duotone" aria-hidden="true" />;
}

export function IconMic({ className }: IconProps) {
  return <Microphone className={className} weight="duotone" aria-hidden="true" />;
}

export function IconTerminal({ className }: IconProps) {
  return <TerminalWindow className={className} weight="duotone" aria-hidden="true" />;
}

export function IconCopy({ className }: IconProps) {
  return <Copy className={className} weight="duotone" aria-hidden="true" />;
}

export function IconCheck({ className }: IconProps) {
  return <Check className={className} weight="bold" aria-hidden="true" />;
}

export function IconArrow({ className }: IconProps) {
  return <ArrowRight className={className} weight="bold" aria-hidden="true" />;
}

export function IconGithub({ className }: IconProps) {
  return <GithubLogo className={className} weight="fill" aria-hidden="true" />;
}

export function SectionHeading({
  eyebrow,
  title,
  description,
  align = "center",
  light = false,
  className = "",
}: {
  eyebrow: string;
  title: ReactNode;
  description?: ReactNode;
  align?: "center" | "left";
  light?: boolean;
  className?: string;
}) {
  const isCenter = align === "center";
  return (
    <div
      className={`${isCenter ? "mx-auto max-w-3xl text-center" : "max-w-xl text-left"} ${className}`}
    >
      <span className={`kicker ${light ? "kicker-light" : ""}`}>{eyebrow}</span>
      <h2
        className={`mt-5 text-balance font-display text-[clamp(2.4rem,5vw,4rem)] font-normal leading-[0.98] tracking-[-0.03em] ${
          light ? "text-ivory" : "text-ink"
        }`}
      >
        {title}
      </h2>
      {description ? (
        <p
          className={`mt-5 text-base leading-relaxed sm:text-lg ${
            light ? "text-ivory/70" : "text-graphite"
          }`}
        >
          {description}
        </p>
      ) : null}
    </div>
  );
}
