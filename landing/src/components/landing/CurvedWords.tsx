"use client";

import { useEffect, useId, useRef } from "react";

type CurveVariant = "card" | "strip";

const CURVES: Record<CurveVariant, { viewBox: string; d: string; fontSize: number }> = {
  card: {
    viewBox: "0 0 900 430",
    d: "M -1230 255 C -1187.5 303 -1102.5 303 -1060 255 C -1017.5 207 -932.5 207 -890 255 C -847.5 303 -762.5 303 -720 255 C -677.5 207 -592.5 207 -550 255 C -507.5 303 -422.5 303 -380 255 C -337.5 207 -252.5 207 -210 255 C -167.5 303 -82.5 303 -40 255 C 2.5 207 87.5 207 130 255 C 172.5 303 257.5 303 300 255 C 342.5 207 427.5 207 470 255 C 512.5 303 597.5 303 640 255 C 682.5 207 767.5 207 810 255 C 852.5 303 937.5 303 980 255 C 1022.5 207 1107.5 207 1150 255 C 1192.5 303 1277.5 303 1320 255 C 1362.5 207 1447.5 207 1490 255 C 1532.5 303 1617.5 303 1660 255 C 1702.5 207 1787.5 207 1830 255 C 1872.5 303 1957.5 303 2000 255",
    fontSize: 27,
  },
  strip: {
    viewBox: "0 0 900 140",
    d: "M -787.5 70 C -731.25 116 -618.75 116 -562.5 70 C -506.25 24 -393.75 24 -337.5 70 C -281.25 116 -168.75 116 -112.5 70 C -56.25 24 56.25 24 112.5 70 C 168.75 116 281.25 116 337.5 70 C 393.75 24 506.25 24 562.5 70 C 618.75 116 731.25 116 787.5 70 C 843.75 24 956.25 24 1012.5 70 C 1068.75 116 1181.25 116 1237.5 70 C 1293.75 24 1406.25 24 1462.5 70",
    fontSize: 21,
  },
};

/**
 * A sentence that flows along a soft curve. It drifts slowly at rest and
 * speeds up while the page is scrolling. Deterministic for SSR: the offset
 * only starts moving inside useEffect.
 */
export default function CurvedWords({
  text,
  variant = "card",
  speed = 26,
  repeats = 7,
  textFill = "#ffffeb",
  opacity = 0.92,
  className = "",
}: {
  text: string;
  variant?: CurveVariant;
  speed?: number;
  repeats?: number;
  textFill?: string;
  opacity?: number;
  className?: string;
}) {
  const pathId = `ribbon-${useId().replace(/[^a-zA-Z0-9_-]/g, "")}`;
  const pathRef = useRef<SVGPathElement>(null);
  const textRef = useRef<SVGTextElement>(null);
  const textPathRef = useRef<SVGTextPathElement>(null);
  const curve = CURVES[variant];
  const phrase = text.endsWith(" ") ? text : `${text} `;
  const stream = phrase.repeat(repeats);

  useEffect(() => {
    const textPath = textPathRef.current;
    const textEl = textRef.current;
    const pathEl = pathRef.current;
    if (!textPath || !textEl || !pathEl) return;

    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let period = 0;
    let offset = 0;

    const measure = () => {
      const total = textEl.getComputedTextLength();
      const next = total / repeats;
      if (!next || !Number.isFinite(next)) return;
      if (period > 0) offset = (offset / period) * next;
      period = next;
      textPath.setAttribute("startOffset", `${-offset}`);
    };
    measure();
    // Web fonts can change the text length after first paint.
    document.fonts?.ready.then(measure).catch(() => {});
    if (reduce) return;

    let raf = 0;
    let last = performance.now();
    let lastScroll = window.scrollY;
    let boost = 1;

    const frame = (now: number) => {
      const dt = Math.min(now - last, 64) / 1000;
      last = now;

      const scroll = window.scrollY;
      const velocity = Math.abs(scroll - lastScroll) / Math.max(dt, 0.001);
      lastScroll = scroll;
      const targetBoost = 1 + Math.min(4, velocity / 1100);
      boost += (targetBoost - boost) * (1 - Math.exp(-dt * 4));

      if (period > 0) {
        offset = (offset + speed * boost * dt) % period;
        textPath.setAttribute("startOffset", `${-offset}`);
      }
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);

    return () => cancelAnimationFrame(raf);
  }, [repeats, speed, stream]);

  return (
    <div className={`pointer-events-none absolute inset-0 mask-fade-x ${className}`} aria-hidden="true">
      <svg
        viewBox={curve.viewBox}
        preserveAspectRatio="xMidYMid slice"
        className="h-full w-full"
        focusable="false"
      >
        <defs>
          <path ref={pathRef} id={pathId} d={curve.d} fill="none" />
        </defs>
        <text
          ref={textRef}
          fill={textFill}
          opacity={opacity}
          style={{
            fontFamily: "var(--font-eb-garamond), Georgia, serif",
            fontSize: curve.fontSize,
            fontWeight: 400,
            letterSpacing: "-0.01em",
          }}
        >
          <textPath ref={textPathRef} href={`#${pathId}`} startOffset="0">
            {stream}
          </textPath>
        </text>
      </svg>
    </div>
  );
}

export function VoicePill({ className = "" }: { className?: string }) {
  const delays = [0, 140, 280, 80, 200, 60, 240];
  return (
    <div
      aria-hidden="true"
      className={`inline-flex h-10 items-center gap-[3px] rounded-full border-2 border-ivory bg-ink/85 px-3.5 shadow-[0_12px_30px_-14px_rgba(0,0,0,0.85)] backdrop-blur-sm ${className}`}
    >
      {delays.map((delay, i) => (
        <span
          key={i}
          className="eq-bar bg-ivory"
          style={{ animationDelay: `${delay}ms`, height: i === 3 ? "16px" : "11px" }}
        />
      ))}
    </div>
  );
}
