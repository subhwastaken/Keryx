import LogoLoop from "@/components/LogoLoop";

const APPS = [
  "VS Code",
  "Slack",
  "Gmail",
  "Notion",
  "Cursor",
  "Chrome",
  "Obsidian",
  "Linear",
  "Terminal",
  "Xcode",
  "Discord",
  "Figma",
];

const logos = APPS.map((app) => ({
  node: (
    <span className="whitespace-nowrap font-display text-[27px] italic leading-none tracking-[-0.02em] text-ink/55">
      {app}
    </span>
  ),
  title: app,
}));

export default function LogoStrip() {
  return (
    <section
      aria-label="Apps Keryx works in"
      className="border-y border-ink/10 bg-ivory py-8 sm:py-10"
    >
      <div className="container-x">
        <div className="flex justify-center">
          <span className="kicker">Types directly into</span>
        </div>
        <div className="mt-5">
          <LogoLoop
            logos={logos}
            speed={42}
            direction="left"
            gap={44}
            fadeOut
            fadeOutWidth={0.12}
            fadeOutColor="#FFFFEB"
            layout="line"
            scaleOnHover={false}
            intro={false}
            ariaLabel="Apps Keryx types in"
          />
        </div>
        <p className="mt-4 text-center font-mono text-[11px] uppercase tracking-[0.16em] text-graphite/80">
          No plugins · no browser extensions · native keystrokes at your cursor
        </p>
      </div>
    </section>
  );
}
