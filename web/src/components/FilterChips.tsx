import type { ReactNode } from "react";

/** A labeled row of toggle chips for one multi-select facet. */
export default function FilterChips({
  label,
  options,
  selected,
  onToggle,
  capitalize = false,
  renderDot,
}: {
  label: string;
  options: string[];
  selected: string[];
  onToggle: (value: string) => void;
  capitalize?: boolean;
  /** Optional leading adornment per option (e.g. a card-colour dot) — kept generic so this
   *  component stays free of any card-domain dependency. */
  renderDot?: (value: string) => ReactNode;
}) {
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      <span className="w-12 flex-none text-xs font-semibold text-fg-muted">{label}</span>
      {options.map((o) => {
        const active = selected.includes(o);
        return (
          <button
            key={o}
            type="button"
            onClick={() => onToggle(o)}
            className={`chip inline-flex items-center gap-1 ${capitalize ? "capitalize" : ""} ${active ? "chip-active" : ""}`}
          >
            {renderDot?.(o)}
            {o}
          </button>
        );
      })}
    </div>
  );
}
