/** Card-colour → background utility (the 6 DCG colours + white). Uses the theme-independent
 * `--color-card-*` tokens (defined in index.css), so swatches read correctly in both themes.
 * Single source of truth — shared by the search grid (CardCell) and the deck builder colour bar. */
const CARD_COLOR_BG: Record<string, string> = {
  red: "bg-card-red",
  blue: "bg-card-blue",
  yellow: "bg-card-yellow",
  green: "bg-card-green",
  black: "bg-card-black",
  purple: "bg-card-purple",
  // White is near-invisible on a light surface — give it a border so the swatch reads.
  white: "bg-card-white border border-border-strong",
};

/** Background utility class for a card colour; a neutral swatch for any unknown colour. */
export const cardColorBg = (color: string): string => CARD_COLOR_BG[color] ?? "bg-border-strong";

/** Per-colour gradient/glow recipe for board cards + hand cost bubbles.
 *
 * These are *visual derivations* of the 6 DCG colours (brightened ramps + gradient stops +
 * readable ink), NOT semantic UI tokens: a card's red is red in both themes, so they do not
 * belong in the light/dark `--color-*` token system. They are consumed as composed CSS strings
 * (radial/linear gradients, glow shadows) handed to classes via CSS custom properties
 * (`--glow`/`--c1`/`--c2`/`--ink`), keeping the recipe in one TS table while the visual rule
 * stays in the stylesheet. Ported from web-design/ver2 (card.tsx THEME). */
export interface CardTheme {
  glow: string;
  c1: string;
  c2: string;
  ink: string;
}

const CARD_THEME: Record<string, CardTheme> = {
  red: { glow: "#ff6b5b", c1: "#ff5a4d", c2: "#c41818", ink: "#fff" },
  blue: { glow: "#46b4ff", c1: "#3aa0ff", c2: "#1452c4", ink: "#fff" },
  yellow: { glow: "#ffe06b", c1: "#ffd23d", c2: "#f0a020", ink: "#3a2a00" },
  green: { glow: "#5fe07d", c1: "#4fd16b", c2: "#1f9a45", ink: "#06340f" },
  black: { glow: "#8b97a8", c1: "#5b6472", c2: "#2a2f38", ink: "#fff" },
  purple: { glow: "#c07bff", c1: "#b266ff", c2: "#7a23c9", ink: "#fff" },
  white: { glow: "#cfe0ff", c1: "#f4f6fb", c2: "#c6cdd9", ink: "#2a2f38" },
};

/** Gradient/glow recipe for a card colour; falls back to blue for unknown colours. */
export const cardTheme = (color: string): CardTheme => CARD_THEME[color] ?? CARD_THEME.blue;

/** Fill for the hand digivolve-cost ring (`.dc-evo-num`): a single colour reads as the themed
 * radial gradient (matching the cost bubble), multiple colours as equal conic segments. Reuses the
 * `CARD_THEME` ramp (single source) and is handed to the class via the `--evo-fill` CSS var, so the
 * recipe stays in TS while the visual rule stays in the stylesheet (no inline static style). */
export const evoRingFill = (colors: string[]): string => {
  const list = colors.length ? colors : ["blue"];
  if (list.length === 1) {
    const t = cardTheme(list[0]);
    return `radial-gradient(circle at 34% 28%, ${t.c1}, ${t.c2})`;
  }
  const step = 360 / list.length;
  const stops = list
    .map((c, i) => `${cardTheme(c).c1} ${(i * step).toFixed(2)}deg ${((i + 1) * step).toFixed(2)}deg`)
    .join(", ");
  return `conic-gradient(from -90deg, ${stops})`;
};

/** Brightened board-edge glow per colour (reads on the dark board). A lighter ramp than the flat
 * `--color-card-*` swatches — used for the board-card DP tint + selection glow. Ported from
 * web-design/ver2 (BoardCard.tsx BOARD_HEX). */
const BOARD_GLOW: Record<string, string> = {
  red: "#ff6b5b",
  blue: "#46b4ff",
  yellow: "#ffe06b",
  green: "#5fe07d",
  black: "#9aa7b8",
  purple: "#c07bff",
  white: "#eaf2ff",
};

/** Board-edge glow hex for a card colour; falls back to a neutral light for unknown colours. */
const boardGlow = (color: string): string => BOARD_GLOW[color] ?? "#eaf2ff";

/** DP readout fill for a board card, tinted by its colour(s). Always a gradient (a single colour
 * becomes a flat two-stop gradient) so the `.bc-dp-num` class can use one uniform background-clip
 * path. The caller hands the result to the `--dp-fill` CSS var. */
export const boardDpFill = (colors: string[]): string => {
  const hexes = (colors.length ? colors : ["white"]).map(boardGlow);
  const stops = hexes.length === 1 ? [hexes[0], hexes[0]] : hexes;
  return `linear-gradient(90deg, ${stops.join(", ")})`;
};
