import type { Metadata, Viewport } from "next";
import { EB_Garamond, Figtree, Geist_Mono } from "next/font/google";
import "./globals.css";

const display = EB_Garamond({
  subsets: ["latin"],
  style: ["normal", "italic"],
  variable: "--font-eb-garamond",
  display: "swap",
});

const sans = Figtree({
  subsets: ["latin"],
  variable: "--font-figtree",
  display: "swap",
});

const mono = Geist_Mono({
  subsets: ["latin"],
  variable: "--font-geist-mono",
  display: "swap",
});

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  themeColor: "#034f46",
};

export const metadata: Metadata = {
  title: "Keryx | Say it. It’s written.",
  description:
    "Keryx is a featherweight, native AI voice dictation engine in pure Rust. Sub-200ms latency, ~18 MB of RAM, 100% free and open source. macOS, Windows and Linux.",
  keywords: [
    "voice dictation",
    "voice to text",
    "Rust",
    "speech to text",
    "open source",
    "Whisper",
    "Groq",
    "Apple Intelligence",
  ],
  openGraph: {
    title: "Keryx | Say it. It’s written.",
    description:
      "Voice-to-text that turns speech into clear, polished writing in every app. Free, open source, pure Rust.",
    type: "website",
  },
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html
      lang="en"
      className={`${display.variable} ${sans.variable} ${mono.variable} h-full antialiased`}
    >
      <body className="min-h-full bg-[#ffffeb] font-sans text-[#1a1a1a]">{children}</body>
    </html>
  );
}
