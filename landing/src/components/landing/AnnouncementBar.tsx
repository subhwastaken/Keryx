import { IconArrow } from "./shared";

export default function AnnouncementBar() {
  return (
    <div className="relative z-[55] bg-forest text-ivory">
      <div className="container-x flex min-h-9 flex-wrap items-center justify-center gap-x-2 gap-y-1 py-2 text-center text-[12px] font-medium sm:text-[13px]">
        <span className="hidden sm:inline">
          Keryx is free, open source, and native on macOS, Windows and Linux.
        </span>
        <span className="sm:hidden">Free · open source · native dictation</span>
        <a
          href="#install"
          className="inline-flex min-h-9 items-center gap-1 px-1 font-semibold underline decoration-ivory/40 underline-offset-4 transition-colors hover:decoration-ivory"
        >
          Install in one line
          <IconArrow className="h-3.5 w-3.5" />
        </a>
      </div>
    </div>
  );
}
