/** An accessible on/off switch (track + thumb). Colour and the thumb's resting position are
 * state-driven class swaps — no inline static style. */
export default function Toggle({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  /** Accessible name (the visible row label is separate; this is the switch's aria-label). */
  label: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`relative inline-flex h-6 w-11 flex-none items-center rounded-full border transition-colors outline-none focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-bg ${
        checked ? "border-accent bg-accent" : "border-border-strong bg-surface-raised"
      }`}
    >
      <span
        className={`inline-block h-4 w-4 rounded-full bg-bg transition-transform ${
          checked ? "translate-x-6" : "translate-x-1"
        }`}
      />
    </button>
  );
}
