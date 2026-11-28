// Padlock glyph — the locked-room marker in the lobby and the in-room password
// row. Same inline-SVG convention as SettingsMenu's icons: stroke currentColor, decorative
// (aria-hidden) — pair it with visible or sr-only text at the call site.
export default function LockIcon({ size = 14, className }: { size?: number; className?: string }) {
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
      <rect x="4" y="11" width="16" height="10" rx="2" />
      <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    </svg>
  );
}
