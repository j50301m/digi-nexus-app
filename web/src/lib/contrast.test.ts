/**
 * The contrast guard. Every semantic colour in `index.css` has three roles with
 * different WCAG floors, and nothing in the toolchain noticed when a value drifted below one —
 * `npm run build`, `vitest` and `scripts/check.sh` all stayed green while the light theme shipped
 * 2.86:1 text. This test reads the token values straight out of the stylesheet and does the WCAG
 * arithmetic, so a regression fails here instead of in someone's eyes.
 */
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// Read the stylesheet off disk rather than importing it: Tailwind's Vite plugin owns `.css`
// imports and compiles them, `?raw` included, so the token block would not survive. Reading the
// file keeps `index.css` the single source of truth — a fixture copy of the hexes would let the
// guard pass while the real values drifted, which is the failure this test exists to prevent.
const CSS = readFileSync(fileURLToPath(new URL("../index.css", import.meta.url)), "utf8");

/** The `:root` (dark) and `[data-theme="light"]` blocks, as name → hex maps. */
function tokens(theme: "dark" | "light"): Record<string, string> {
  const start = theme === "dark" ? CSS.indexOf(":root {") : CSS.indexOf('[data-theme="light"] {');
  if (start < 0) throw new Error(`no ${theme} block`);
  const block = CSS.slice(start, CSS.indexOf("\n}", start));
  const out: Record<string, string> = {};
  for (const [, name, hex] of block.matchAll(/--([\w-]+):\s*(#[0-9a-fA-F]{6})/g)) out[name] = hex;
  return out;
}

const srgb = (hex: string) =>
  [1, 3, 5].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
const lum = (hex: string) => {
  const [r, g, b] = srgb(hex);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a: string, b: string) => {
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
/** `bg-<c>/<pct>` — the tinted chip background, composited over an opaque surface. */
const tint = (fg: string, bg: string, pct: number) => {
  const px = (h: string, i: number) => parseInt(h.slice(i, i + 2), 16);
  const mix = [1, 3, 5].map((i) => Math.round(px(fg, i) * pct + px(bg, i) * (1 - pct)));
  return `#${mix.map((v) => v.toString(16).padStart(2, "0")).join("")}`;
};

const AA = 4.5;

describe.each(["dark", "light"] as const)("%s theme", (theme) => {
  const t = tokens(theme);
  /**
   * Every opaque background a label actually lands on — INCLUDING the decision dialog's gradient
   * top stop (`.dm`, battle-overlays.css), which is where review found a live AA failure
   * the flat-surface list missed. A surface that exists only inside a `linear-gradient` is still a
   * surface; leaving it out is how the first pass shipped a 4.41:1 warning.
   */
  const surfaces: Record<string, string> = {
    surface: t.surface,
    bg: t.bg,
    "surface-raised": t["surface-raised"],
    "dm-gradient-top": tint(t.accent, t["surface-raised"], 0.08),
  };

  // Role 2: the colour AS TEXT, on a plain surface and on a 10% tint of itself.
  it.each(["accent-text", "accent-2-text", "danger-text", "warning-text", "you-text", "opp-text"])(
    "--%s clears AA as text on every surface",
    (name) => {
      for (const [label, bg] of Object.entries(surfaces)) {
        expect(ratio(t[name], bg), `${name} on ${label}`).toBeGreaterThanOrEqual(AA);
        // Chips and notes paint a 9–10% wash of their own colour before the text lands on it.
        expect(ratio(t[name], tint(t[name], bg, 0.1)), `${name} on its own tint over ${label}`)
          .toBeGreaterThanOrEqual(AA);
      }
    },
  );

  // Role 3: the colour AS A FILL, under near-`--bg` text.
  it.each(["accent-fill", "accent-2-fill", "danger-fill", "warning-fill"])(
    "--%s clears AA under near-bg text",
    (name) => {
      expect(ratio(t.bg, t[name]), `--bg text on --${name}`).toBeGreaterThanOrEqual(AA);
    },
  );

  // The weakest colour a label may use. `--fg-subtle` is deliberately NOT in this list: it is for
  // placeholders and decorative glyphs, and asserting it here would be asserting the wrong rule.
  it("--fg-muted is readable on every surface", () => {
    for (const [label, bg] of Object.entries(surfaces)) {
      expect(ratio(t["fg-muted"], bg), `fg-muted on ${label}`).toBeGreaterThanOrEqual(AA);
    }
  });
});
