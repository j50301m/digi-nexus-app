/** A targeting arrow drawn over the board (viewport-pixel coordinates): used for the drag arrow
 * (source → cursor) and the block indicator (attacker → original target). A gently curved Bezier
 * with a glow, a colour-tinted arrowhead, and an optional label chip near the head. */
export type ArrowTone = "accent" | "danger" | "accent-2";

export interface BoardLine {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  label?: string;
  tone?: ArrowTone;
}

// Explicit class strings (not interpolated) so Tailwind's scanner picks up the fill/stroke utils.
const FILL: Record<ArrowTone, string> = { accent: "fill-accent", danger: "fill-danger", "accent-2": "fill-accent-2" };
const STROKE: Record<ArrowTone, string> = {
  accent: "stroke-accent",
  danger: "stroke-danger",
  "accent-2": "stroke-accent-2",
};
const TONES: ArrowTone[] = ["accent", "danger", "accent-2"];

/** The quadratic path (bowed perpendicular to the line) + the label anchor (a quarter of the way
 * to the head, on the curve). */
function geom(l: BoardLine) {
  const mx = (l.x1 + l.x2) / 2;
  const my = (l.y1 + l.y2) / 2;
  const dx = l.x2 - l.x1;
  const dy = l.y2 - l.y1;
  const len = Math.hypot(dx, dy) || 1;
  const nx = -dy / len;
  const ny = dx / len;
  const bow = Math.min(120, len * 0.18);
  const cx = mx + nx * bow;
  const cy = my + ny * bow;
  const lx = (l.x1 + 2 * cx + l.x2) / 4;
  const ly = (l.y1 + 2 * cy + l.y2) / 4;
  return { d: `M ${l.x1} ${l.y1} Q ${cx} ${cy} ${l.x2} ${l.y2}`, lx, ly };
}

/** A fixed, click-through SVG layer (viewport pixels, no viewBox → 1:1). `markerId` must be unique
 * per mounted overlay; `z` lets the block line sit above a decision modal's backdrop. */
export default function BoardOverlay({
  lines,
  markerId = "board-line",
  z = "z-40",
}: {
  lines: BoardLine[];
  markerId?: string;
  z?: string;
}) {
  if (lines.length === 0) return null;
  return (
    <svg className={`pointer-events-none fixed inset-0 h-full w-full ${z}`} aria-hidden="true">
      <defs>
        {TONES.map((tone) => (
          <marker key={tone} id={`${markerId}-${tone}`} markerWidth="9" markerHeight="9" refX="6" refY="4" orient="auto">
            <path d="M0,0 L7,4 L0,8 Z" className={FILL[tone]} />
          </marker>
        ))}
      </defs>
      {lines.map((l, i) => {
        const tone = l.tone ?? "accent";
        const { d, lx, ly } = geom(l);
        return (
          <g key={i}>
            <path d={d} className={`board-arrow board-arrow--${tone}`} markerEnd={`url(#${markerId}-${tone})`} />
            {l.label && (
              <g transform={`translate(${lx}, ${ly})`}>
                <rect x={-30} y={-12} width={60} height={24} rx={7} className={`fill-bg ${STROKE[tone]}`} strokeWidth={1.5} />
                <text
                  x={0}
                  y={4}
                  textAnchor="middle"
                  fontSize={12}
                  fontWeight={800}
                  fontFamily="JetBrains Mono, monospace"
                  className={`arrow-label ${FILL[tone]}`}
                >
                  {l.label}
                </text>
              </g>
            )}
          </g>
        );
      })}
    </svg>
  );
}
