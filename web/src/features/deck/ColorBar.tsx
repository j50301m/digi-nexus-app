import { cardColorBg } from "../../lib/cardColors";

/** A set of cards' colour distribution: a segmented bar + "n Color" labels. Each segment's width
 * is a runtime value handed to the `.colorbar-track > i` class via the --seg CSS var. */
export function ColorBar({ colors }: { colors: [string, number][] }) {
  if (colors.length === 0) return null;
  const sum = colors.reduce((s, [, n]) => s + n, 0) || 1;
  return (
    <div className="flex items-center gap-2">
      <div className="colorbar-track">
        {colors.map(([col, n]) => (
          <i key={col} className={cardColorBg(col)} style={{ ["--seg" as string]: `${(n / sum) * 100}%` }} />
        ))}
      </div>
      <span className="text-[10px] text-fg-muted">
        {colors.map(([col, n]) => `${n} ${col.charAt(0).toUpperCase()}${col.slice(1)}`).join(", ")}
      </span>
    </div>
  );
}
