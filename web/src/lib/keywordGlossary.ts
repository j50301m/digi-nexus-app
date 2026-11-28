// The keyword-glossary lookup layer: official keyword / timing-tag descriptions in all four
// languages, resolved from the literal token text EffectText renders. Pure module (no React)
// so `tools/check-keyword-glossary.mjs` can esbuild-bundle THIS file and run the exact
// tokenizer + normalizer the frontend ships — the pipeline checker and the runtime can
// never drift.
import glossaryData from "./keyword-glossary.json";

// ── Tokenizer (moved from EffectText so the checker shares it) ─────────────────
// DCG effect text marks two kinds of tag, each with its own bracket family per language
// (verified against storage/cards.jsonl across en / ja / zh-Hant / zh-Hans):
//   KEYWORD (names an ability):  ≪…≫ ja · 《…》 zh · ＜…＞/<…> en · 〔…〕 digivolve (CJK)
//   TIMING  (when / condition):  【…】 CJK · […] en + CJK condition labels
// English has no dedicated digivolve bracket — [Digivolve] / [DNA Digivolve] / [Burst
// Digivolve] ride the square brackets, so a square tag ending in "digivolve" is reclassified
// as a keyword. This must NOT catch the timing [When Digivolving] or the labels
// [Special Digivolution Condition] / [DNA Digivolution] — hence the suffix anchor.
export const TOKEN_SPLIT =
  /(≪[^≫]+≫|《[^》]+》|＜[^＞]+＞|<[^<>]+>|〔[^〕]+〕|〈[^〉]+〉|【[^】]+】|\[[^\]]+\])/g;
const KEYWORD = /^(≪[^≫]+≫|《[^》]+》|＜[^＞]+＞|<[^<>]+>|〔[^〕]+〕|〈[^〉]+〉)$/;
const TIMING = /^(【[^】]+】|\[[^\]]+\])$/;
const SQUARE_KEYWORD = /(digivolve|app fusion)\s*\]$/i;

export type TokenKind = "kw" | "timing" | null;

export function classifyToken(part: string): TokenKind {
  if (KEYWORD.test(part)) return "kw";
  if (TIMING.test(part)) return SQUARE_KEYWORD.test(part) ? "kw" : "timing";
  return null;
}

// ── Glossary data model ────────────────────────────────────────────────────────

export type GlossaryLang = "en" | "ja" | "zh-Hant" | "zh-Hans";
export type GlossarySource = "glossary-pdf" | "reminder" | "manual";

export interface GlossaryDesc {
  text: string;
  source: GlossarySource;
}

export interface GlossaryEntry {
  id: string;
  kind: "keyword" | "timing" | "digivolve" | "marker";
  names: Record<GlossaryLang, string>;
  aliases?: Partial<Record<GlossaryLang, string[]>>;
  desc: Partial<Record<GlossaryLang, GlossaryDesc>>;
  notes?: string;
}

interface GlossaryFile {
  version: number;
  entries: GlossaryEntry[];
  /** Tokens the tokenizer mis-classifies as keywords (truncated-bracket debris, zh-Hans
   * digivolve-requirement prose) — the checker accepts them without a glossary entry. */
  ignore: { exact: string[]; patterns: string[] };
}

export const GLOSSARY: GlossaryFile = glossaryData as GlossaryFile;
export const GLOSSARY_LANGS: GlossaryLang[] = ["en", "ja", "zh-Hant", "zh-Hans"];

// ── Normalizer ─────────────────────────────────────────────────────────────────
// Maps a literal tag token (brackets included) to a lookup key. The rules digest every
// surface variant the corpus produces: value-bearing forms (《退化2》/＜De-Digivolve 2＞),
// nested parameters (＜Overflow《-3》＞ — the zh regex truncates at the INNER 》, so the
// token arrives as `《數據溢位《-4》`), digivolve-cost lines (`〔進化〕:…`/`ジョグレス:…`),
// abbreviation spacing (＜Security A. +1＞ vs ＜Security A.+1＞) and full-width digits.

/** Normalize the INNER text of a tag (no surrounding brackets). */
export function normalizeInner(inner: string): string {
  let s = inner;
  // Full-width ASCII → half-width, ideographic space → space.
  s = s
    .replace(/[！-～]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0xfee0))
    .replace(/　/g, " ");
  // Cut at the first PARAMETER opening bracket (`Overflow (-4)`, `超頻《「玩偶型」特徵`,
  // `恢复+1〈卡组〉`, `Decoy (Black)`) — parameters never distinguish entries.
  const cut = s.search(/[《≪〈⟨«<([{]/);
  if (cut >= 0) s = s.slice(0, cut);
  // Cut at the first ':' — digivolve-cost lines (`ジョグレス:紫Lv.6+…`, `合體進化:由Lv.4+…`).
  const colon = s.indexOf(":");
  if (colon >= 0) s = s.slice(0, colon);
  // Drop every ASCII digit — one rule digests all four languages' value placements
  // (`退化2`, `De-Digivolve 2`, `1ドロー`, `抽1张卡`).
  s = s.replace(/[0-9]/g, "");
  // Whitespace-insensitive, case-insensitive.
  s = s.replace(/\s+/g, "").toLowerCase();
  // Collapse a trailing +/- run to its single sign — keeps `Link+` (LinkPlus) distinct
  // from `Link` (the section marker) while merging `+1`-stripped variants.
  s = s.replace(/[+-]+$/, (m) => m[0] as string);
  return s;
}

/** Normalize a full tag token (brackets included) to its lookup key. */
export function normalizeToken(token: string): string {
  if (token.length < 2) return "";
  return normalizeInner(token.slice(1, -1));
}

// ── Lookup map (all four languages merged) ─────────────────────────────────────
// Merged on purpose: the CARD language is not the UI language (`pickLocalized` falls back
// to English when a locale is missing, so an en token must resolve under a zh UI), and the
// CJK same-form keywords (退化 / 突進 / 速攻…) naturally share one entry. The checker
// treats a same-key-different-id collision as a hard error, so the merge stays safe.

let lookupMap: Map<string, GlossaryEntry> | null = null;

function buildLookupMap(): Map<string, GlossaryEntry> {
  const map = new Map<string, GlossaryEntry>();
  for (const entry of GLOSSARY.entries) {
    for (const lang of GLOSSARY_LANGS) {
      const surfaces = [entry.names[lang], ...(entry.aliases?.[lang] ?? [])];
      for (const surface of surfaces) {
        if (!surface) continue;
        const key = normalizeInner(surface);
        if (!key) continue;
        // First entry wins on collision — the checker fails the build before a
        // different-id collision can ever ship, so this branch is defensive only.
        if (!map.has(key)) map.set(key, entry);
      }
    }
  }
  return map;
}

/** The glossary entry for a literal tag token, or null (= render without a link). */
export function glossaryLookup(token: string): GlossaryEntry | null {
  if (!lookupMap) lookupMap = buildLookupMap();
  const key = normalizeToken(token);
  if (!key) return null;
  return lookupMap.get(key) ?? null;
}

/** The glossary entry for a keyword id (e.g. "Fragment") — used to explain a §16 prevent
 * keyword activation, which the engine reports by its `play.kw.*` tag rather than a card token. */
export function glossaryById(id: string): GlossaryEntry | null {
  return GLOSSARY.entries.find((e) => e.id === id) ?? null;
}

/** The entry's display name/description for the active UI language, falling back to en. */
export function glossaryName(entry: GlossaryEntry, lang: string): string {
  return entry.names[lang as GlossaryLang] || entry.names.en;
}

export function glossaryDesc(entry: GlossaryEntry, lang: string): GlossaryDesc | null {
  return entry.desc[lang as GlossaryLang] ?? entry.desc.en ?? null;
}
