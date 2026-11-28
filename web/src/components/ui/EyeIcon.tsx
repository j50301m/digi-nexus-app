// Eye glyph — the "look at your own face-down card" affordance in the card
// inspector (§4-7-10: only the owner may view). Same inline-SVG convention as LockIcon:
// stroke currentColor, decorative (aria-hidden) — pair it with visible or sr-only text
// at the call site.
export default function EyeIcon({ size = 14, className }: { size?: number; className?: string }) {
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
      <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z" />
      <circle cx="12" cy="12" r="3" />
    </svg>
  );
}
