"use client";

import { useEffect, useState } from "react";
import { List, X } from "@phosphor-icons/react/dist/ssr";
import { LogoMark, IconGithub } from "./shared";

const items = [
  { label: "How it works", href: "#how" },
  { label: "Personalize", href: "#personalize" },
  { label: "Under the hood", href: "#features" },
  { label: "Pipeline", href: "#pipeline" },
  { label: "Compare", href: "#compare" },
  { label: "FAQ", href: "#faq" },
];

export default function Nav() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 24);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    const onResize = () => {
      if (window.matchMedia("(min-width: 1024px)").matches) setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    window.addEventListener("resize", onResize);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", onResize);
    };
  }, [open]);

  return (
    <header className="sticky top-0 z-50 py-2.5 sm:py-3">
      <div className="container-x">
        <div
          className={`relative flex h-14 items-center justify-between gap-3 rounded-full border border-ink/15 bg-paper/92 px-2.5 pl-3 backdrop-blur-xl transition-shadow duration-300 sm:gap-4 sm:px-4 sm:pl-5 ${
            scrolled
              ? "shadow-[0_14px_40px_-24px_rgba(26,26,26,0.45)]"
              : "shadow-[0_8px_30px_-24px_rgba(26,26,26,0.3)]"
          }`}
        >
          <a href="#top" className="flex min-h-10 items-center gap-2.5">
            <LogoMark className="h-8 w-8" />
            <span className="font-display text-[27px] font-medium leading-none tracking-[-0.02em] text-ink">
              keryx
            </span>
          </a>

          <nav aria-label="Main" className="hidden items-center gap-1 lg:flex">
            {items.map((item) => (
              <a
                key={item.href}
                href={item.href}
                className="rounded-full px-3 py-2 text-[13.5px] font-medium text-ink/70 transition-colors duration-200 hover:bg-sand/70 hover:text-ink"
              >
                {item.label}
              </a>
            ))}
          </nav>

          <div className="flex items-center gap-1.5 sm:gap-2">
            <a
              href="https://github.com/subhwastaken/Keryx"
              target="_blank"
              rel="noreferrer"
              aria-label="Keryx on GitHub"
              className="hidden h-9 w-9 items-center justify-center rounded-[10px] border-[1.5px] border-ink/25 text-ink transition-colors duration-200 hover:border-ink hover:bg-sand/60 sm:inline-flex"
            >
              <IconGithub className="h-4 w-4" />
            </a>
            <a
              href="#install"
              className="inline-flex h-10 items-center rounded-[10px] border-2 border-ink bg-lilac px-3 text-sm font-semibold text-ink transition-colors duration-200 hover:bg-[#e6c8fb] sm:h-9 sm:px-4"
            >
              Install<span className="hidden sm:inline">&nbsp;Keryx</span>
            </a>
            <button
              type="button"
              onClick={() => setOpen((v) => !v)}
              aria-expanded={open}
              aria-controls="mobile-menu"
              aria-label={open ? "Close menu" : "Open menu"}
              className="inline-flex h-10 w-10 items-center justify-center rounded-[10px] border-[1.5px] border-ink/25 text-ink transition-colors duration-200 hover:border-ink hover:bg-sand/60 lg:hidden"
            >
              {open ? (
                <X className="h-5 w-5" weight="bold" aria-hidden="true" />
              ) : (
                <List className="h-5 w-5" weight="bold" aria-hidden="true" />
              )}
            </button>
          </div>

          {open ? (
            <nav
              id="mobile-menu"
              aria-label="Mobile"
              className="absolute inset-x-0 top-[calc(100%+0.5rem)] rounded-3xl border border-ink/15 bg-paper p-2 shadow-[0_24px_50px_-28px_rgba(26,26,26,0.5)] lg:hidden"
            >
              {items.map((item) => (
                <a
                  key={item.href}
                  href={item.href}
                  onClick={() => setOpen(false)}
                  className="flex min-h-12 items-center justify-between rounded-2xl px-4 text-[15px] font-medium text-ink/80 transition-colors hover:bg-sand/60 hover:text-ink"
                >
                  {item.label}
                </a>
              ))}
              <a
                href="https://github.com/subhwastaken/Keryx"
                target="_blank"
                rel="noreferrer"
                onClick={() => setOpen(false)}
                className="flex min-h-12 items-center gap-2 rounded-2xl px-4 text-[15px] font-medium text-ink/80 transition-colors hover:bg-sand/60 hover:text-ink"
              >
                <IconGithub className="h-4 w-4" />
                Keryx on GitHub
              </a>
            </nav>
          ) : null}
        </div>
      </div>
    </header>
  );
}
