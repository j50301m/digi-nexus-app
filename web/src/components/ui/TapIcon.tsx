// "Open this and act" glyph — the marker on a card whose printed effect can be
// activated right now: a hand card's [Hand][Main], a board card's [Main] (a placed Delay Option
// is the clearest case), the trash pile and the cards inside it.
//
// Inline monochrome SVG rather than the 👆 emoji it replaced: every other badge in this app is a
// `currentColor` glyph (LockIcon, the link/lock marks on a board card), and a platform emoji drew
// a saturated orange hand inside a cyan HUD frame — a colour with no meaning in the token system,
// and a different shape on every OS. Decorative: pair it with visible or sr-only text.
export default function TapIcon({ size = 12, className }: { size?: number; className?: string }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className={className}
    >
      {/* An index finger pressing down, with the press ripple above it. */}
      <path d="M11 10V5a2 2 0 1 1 4 0v9" />
      <path d="M15 12a2 2 0 1 1 4 0v3a6 6 0 0 1-6 6h-1a6 6 0 0 1-5-2.7l-2-3a2 2 0 0 1 3.2-2.4L9 14" />
    </svg>
  );
}
