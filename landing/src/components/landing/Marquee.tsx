"use client";

import ScrollVelocity from "@/components/ScrollVelocity";

// Non-breaking spaces keep the spacing around each mark even, including the
// seam where one copy of the row ends and the next copy starts.
const S = "\u00A0\u00A0\u00A0";
const TAIL = "\u00A0\u00A0";

const ROWS = [
  `Say it. It’s written.${S}✦${S}Edits as you speak.${S}✦${S}No account. No subscription.${S}✦${TAIL}`,
  `Hold a key and talk.${S}✧${S}Native Rust.${S}✧${S}~18 MB of RAM.${S}✧${S}Free and open source.${S}✧${TAIL}`,
];

export default function Marquee() {
  return (
    <section
      aria-hidden="true"
      className="relative overflow-hidden border-y border-ink/10 bg-sand py-5 sm:py-7"
    >
      <div className="mask-fade-x marquee-stack">
        <ScrollVelocity
          texts={ROWS}
          velocity={40}
          numCopies={4}
          gap={0}
          outlineAlternate
          fadeEdges={false}
          skewWithVelocity={2}
          scaleWithVelocity={0.01}
          fontSize="clamp(1.25rem, 2.8vw, 2.05rem)"
          fontWeight={400}
          color="#1A1A1A"
          scrollerStyle={{
            fontFamily: "var(--font-eb-garamond), Georgia, serif",
            letterSpacing: "-0.02em",
          }}
        />
      </div>
    </section>
  );
}
