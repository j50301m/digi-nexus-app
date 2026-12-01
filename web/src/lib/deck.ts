// Deck editing, codec conversion and construction rules.
import { aliasesFromMetas, cardNumbers, countCopies, type CardNumberAliases } from "./cardNumbers";

/** One card line in a deck zone. */
export interface DeckCard {
  number: string;
  count: number;
  parallelId?: number;
}

/** A deck, split into egg / main / sideboard zones. */
export interface DeckData {
  name: string;
  language: string;
  icon?: string;
  eggs: DeckCard[];
  main: DeckCard[];
  sideboard: DeckCard[];
}

/** An editable deck snapshot. */
export interface DeckEntry {
  id: string;
  data: DeckData;
  updatedAt: number;
}

export function isEmptyDeck(deck: DeckEntry): boolean {
  return !deck.data.eggs.length && !deck.data.main.length && !deck.data.sideboard.length;
}

/** Minimal card info the builder needs to display + validate (per number). */
export interface CardMeta {
  number: string;
  cardType: string;
  level?: number | null;
  colors: string[];
  langs: Record<string, { name: string; image_path?: string | null }>;
  /** §2-3-4-6: the copy cap this card prints for its own card number. A number = the printed
   * cap; `null` = resolved, nothing printed; absent = not known yet. Both of the last two fall
   * back to the §1-4-1-2 default — an unknown cap is never guessed upward. */
  deckCopyLimit?: number | null;
  alsoCardNumbers?: readonly string[];
}

/** The card's name in `lang` (English when that language has none), or undefined while the
 * card's meta is not loaded. */
export function cardName(number: string, metas: Record<string, CardMeta>, lang: string): string | undefined {
  const m = metas[number];
  return m?.langs[lang]?.name ?? m?.langs.en?.name;
}

export function emptyDeck(name = "New Deck"): DeckData {
  return { name, language: "en", eggs: [], main: [], sideboard: [] };
}

// ---- codec JSON interop (matches backend deck-codec: digi-eggs / parallel-id) ----

interface CodecCard {
  number: string;
  count: number;
  "parallel-id"?: number;
}
export interface CodecDeck {
  name: string;
  language?: string;
  icon?: string;
  "digi-eggs"?: CodecCard[];
  deck?: CodecCard[];
  sideboard?: CodecCard[];
}

const toCodecCard = (c: DeckCard): CodecCard =>
  c.parallelId ? { number: c.number, count: c.count, "parallel-id": c.parallelId } : { number: c.number, count: c.count };

const fromCodecCard = (c: CodecCard): DeckCard => ({
  number: c.number,
  count: c.count,
  parallelId: c["parallel-id"] ?? 0,
});

export function toCodec(d: DeckData): CodecDeck {
  return {
    name: d.name,
    language: d.language,
    ...(d.icon ? { icon: d.icon } : {}),
    "digi-eggs": d.eggs.map(toCodecCard),
    deck: d.main.map(toCodecCard),
    sideboard: d.sideboard.map(toCodecCard),
  };
}

export function fromCodec(j: CodecDeck): DeckData {
  return {
    name: j.name ?? "",
    language: j.language ?? "en",
    icon: j.icon,
    eggs: (j["digi-eggs"] ?? []).map(fromCodecCard),
    main: (j.deck ?? []).map(fromCodecCard),
    sideboard: (j.sideboard ?? []).map(fromCodecCard),
  };
}

// ---- rules ----

/** §1-4-1-2 / §1-4-1-3: copies of one card number a pile may hold unless the card itself prints
 * a different cap (§2-3-4-6). */
export const DEFAULT_COPY_LIMIT = 4;

/** The copy cap for `number` in a pile: its printed cap, else the default. Fail-closed — a card
 * whose meta has not loaded, or loaded without a printed cap, gets the default. */
export function copyLimit(number: string, metas: Record<string, CardMeta>): number {
  return metas[number]?.deckCopyLimit ?? DEFAULT_COPY_LIMIT;
}

/** True when `number` is known to print a cap other than the default — the case worth telling
 * the player about (a chip, an explanation), since the ordinary cap carries no information. */
export function printsOwnCopyLimit(number: string, metas: Record<string, CardMeta>): boolean {
  return copyLimit(number, metas) !== DEFAULT_COPY_LIMIT;
}

/** The two piles the copy cap is counted in — §1-4-1-2 (deck) and §1-4-1-3 (Digi-Egg deck) each
 * carry their own cap, so a card number is counted per pile, never across both. */
export type Pile = "eggs" | "main";

const DIGI_EGG = "digi-egg";

/** §2-2-3…2-2-6: the card category decides which pile a card builds. */
export function pileFor(cardType: string): Pile {
  return cardType === DIGI_EGG ? "eggs" : "main";
}

function contributingNumbers(list: DeckCard[], number: string, aliases: CardNumberAliases): string[] {
  return [...new Set([number, ...list.filter((card) => cardNumbers(card.number, aliases).includes(number)).map((card) => card.number)])].sort();
}

/** Why one more copy of `number` cannot go into `pile`, or null when it can. The ONE place the
 * cap is compared: `addCard` / `changeCount` refuse through it, and the builder reads it to tell
 * the player what was refused and which cap applied. */
export interface CopyCapHit {
  number: string;
  numbers?: string[];
  pile: Pile;
  limit: number;
  /** The cap is the card's own printed rule, not the default — say so, or the player reads a
   * 50-copy card stopping at 50 as a bug. */
  printed: boolean;
  /** The card's printed cap is known (present or absent). False while its meta has not
   * arrived: the default applied because nothing better was known, not as a fact about the
   * card — the player must not be told the 4-copy rule as one. */
  resolved: boolean;
}

export function copyCapHit(
  d: DeckData,
  pile: Pile,
  number: string,
  metas: Record<string, CardMeta>,
  knownAliases: CardNumberAliases = {},
): CopyCapHit | null {
  const aliases = aliasesFromMetas(metas, knownAliases);
  const counts = countCopies(d[pile], aliases);
  const ruleNumbers = cardNumbers(number, aliases).sort((a, b) =>
    Number(metas[b]?.deckCopyLimit !== undefined) - Number(metas[a]?.deckCopyLimit !== undefined)
    || a.localeCompare(b));
  for (const ruleNumber of ruleNumbers) {
    const limit = copyLimit(ruleNumber, metas);
    if ((counts.get(ruleNumber) ?? 0) < limit) continue;
    const numbers = contributingNumbers([...d[pile], { number, count: 0 }], ruleNumber, aliases);
    return {
      number,
      ...(numbers.length > 1 ? { numbers } : {}),
      pile,
      limit,
      printed: printsOwnCopyLimit(ruleNumber, metas),
      resolved: metas[ruleNumber]?.deckCopyLimit !== undefined,
    };
  }
  return null;
}

/** A card number over its cap in one pile. */
export interface OverCopy {
  number: string;
  numbers?: string[];
  pile: Pile;
  count: number;
  limit: number;
}

/** Card numbers whose copy count is not judged at all: their data could not be read, so the
 * default is a stand-in rather than a fact, and a count against it is no finding. Empty in every
 * other reading — an unknown cap otherwise stays fail-closed. */
const NO_NUMBERS: ReadonlySet<string> = new Set();

function overCopiesIn(
  d: DeckData,
  metas: Record<string, CardMeta>,
  skipCaps: ReadonlySet<string> = NO_NUMBERS,
  knownAliases: CardNumberAliases = {},
): OverCopy[] {
  const out: OverCopy[] = [];
  for (const pile of ["main", "eggs"] as const) {
    const aliases = aliasesFromMetas(metas, knownAliases);
    const byNumber = countCopies(d[pile], aliases);
    for (const [number, count] of byNumber) {
      if (skipCaps.has(number)) continue;
      const limit = copyLimit(number, metas);
      const numbers = contributingNumbers(d[pile], number, aliases);
      if (count > limit) out.push({ number, pile, count, limit, ...(numbers.length > 1 ? { numbers } : {}) });
    }
  }
  return out.filter((finding) => !out.some((other) => other !== finding
    && other.pile === finding.pile && other.count === finding.count && other.limit === finding.limit
    && other.numbers?.includes(finding.number) && !finding.numbers));
}

/** A card in the pile its category does not build (§2-2-3…2-2-6). */
export interface Misplaced {
  number: string;
  pile: Pile;
}

/** Placement is judged only for cards whose category is known; an unknown card is skipped
 * rather than guessed at — the server does the same for a number its registry lacks. */
function misplacedIn(d: DeckData, typeOf: (n: string) => string | undefined): Misplaced[] {
  const out: Misplaced[] = [];
  for (const c of d.main) if (typeOf(c.number) === DIGI_EGG) out.push({ number: c.number, pile: "main" });
  for (const c of d.eggs) {
    const type = typeOf(c.number);
    if (type && type !== DIGI_EGG) out.push({ number: c.number, pile: "eggs" });
  }
  return out;
}

const MAIN_SIZE = 50;
const EGG_MAX = 5;

/** The first construction rule a deck breaks, in the order the server checks them. */
export type ConstructionViolation =
  | { kind: "mainSize"; count: number }
  | { kind: "eggSize"; count: number }
  | { kind: "misplaced"; number: string; pile: Pile }
  | ({ kind: "overCopies" } & OverCopy);

/** Construction legality of a CODEC deck: exactly-50 main, 0-5 eggs, each pile holding only the
 * category that builds it (§2-2-3…2-2-6), and per pile no more copies of a card number than
 * that card allows (§1-4-1-2 / §1-4-1-3, or its own §2-3-4-6 cap). The client-side mirror of
 * the server's `construction_violation` (live-match), so every deck-entry surface can block an
 * illegal deck AT PICK TIME instead of bouncing off the server at start — and say why. Takes
 * the loaded card metas because both the cap and the category live on the card: with none
 * loaded it applies the default cap and skips placement, which is the fail-closed reading. The
 * server remains the authority — this is UX, not the gate. `skipCaps` names cards whose cap is
 * not judged: the caller could not read their data and reports them apart, so every other rule
 * is still checked instead of hiding behind the first stand-in finding. */
export function constructionViolation(
  j: CodecDeck,
  metas: Record<string, CardMeta>,
  skipCaps: ReadonlySet<string> = NO_NUMBERS,
  knownAliases: CardNumberAliases = {},
): ConstructionViolation | null {
  const d = fromCodec(j);
  const mainCount = d.main.reduce((s, c) => s + c.count, 0);
  const eggCount = d.eggs.reduce((s, c) => s + c.count, 0);
  if (mainCount !== MAIN_SIZE) return { kind: "mainSize", count: mainCount };
  if (eggCount > EGG_MAX) return { kind: "eggSize", count: eggCount };
  const misplaced = misplacedIn(d, (n) => metas[n]?.cardType);
  const over = overCopiesIn(d, metas, skipCaps, knownAliases);
  for (const pile of ["main", "eggs"] as const) {
    const wrongPile = misplaced.find((m) => m.pile === pile);
    if (wrongPile) return { kind: "misplaced", ...wrongPile };
    const tooMany = over.find((o) => o.pile === pile);
    if (tooMany) return { kind: "overCopies", ...tooMany };
  }
  return null;
}

export function constructionIllegal(j: CodecDeck, metas: Record<string, CardMeta>): boolean {
  return constructionViolation(j, metas) !== null;
}

export interface Legality {
  mainCount: number;
  eggCount: number;
  mainOk: boolean; // exactly 50
  eggOk: boolean; // 0–5
  overCopies: OverCopy[]; // card numbers over their cap, per pile
  misplaced: string[]; // egg zone non-egg, or main zone egg
  legal: boolean;
}

export function validate(d: DeckData, metas: Record<string, CardMeta>, knownAliases: CardNumberAliases = {}): Legality {
  const mainCount = d.main.reduce((s, c) => s + c.count, 0);
  const eggCount = d.eggs.reduce((s, c) => s + c.count, 0);
  const overCopies = overCopiesIn(d, metas, NO_NUMBERS, knownAliases);
  const misplaced = misplacedIn(d, (n) => metas[n]?.cardType).map((m) => m.number);
  const mainOk = mainCount === MAIN_SIZE;
  const eggOk = eggCount <= EGG_MAX;
  return {
    mainCount,
    eggCount,
    mainOk,
    eggOk,
    overCopies,
    misplaced,
    legal: mainOk && eggOk && overCopies.length === 0 && misplaced.length === 0,
  };
}

/** Add a card to the pile its category builds, unless that pile already holds the card's cap
 * (`copyCapHit`). Refusal is silent here on purpose: the caller asks `copyCapHit` first when it
 * wants to tell the player. */
export function addCard(
  d: DeckData,
  number: string,
  cardType: string,
  metas: Record<string, CardMeta>,
  parallelId = 0,
  knownAliases: CardNumberAliases = {},
): DeckData {
  const zone = pileFor(cardType);
  if (copyCapHit(d, zone, number, metas, knownAliases)) return d;
  const list = d[zone];
  const existing = list.find((c) => c.number === number && (c.parallelId ?? 0) === parallelId);
  let next: DeckCard[];
  if (existing) {
    next = list.map((c) => (c === existing ? { ...c, count: c.count + 1 } : c));
  } else {
    next = [...list, { number, count: 1, parallelId }];
  }
  return { ...d, [zone]: next };
}

/** Change a card's count, identified by number + parallel (grouping-friendly). */
export function changeCountById(
  d: DeckData,
  zone: Pile,
  number: string,
  parallelId: number,
  delta: number,
  metas: Record<string, CardMeta>,
  knownAliases: CardNumberAliases = {},
): DeckData {
  const index = d[zone].findIndex((c) => c.number === number && (c.parallelId ?? 0) === parallelId);
  return index < 0 ? d : changeCount(d, zone, index, delta, metas, knownAliases);
}

function changeCount(
  d: DeckData,
  zone: Pile,
  index: number,
  delta: number,
  metas: Record<string, CardMeta>,
  knownAliases: CardNumberAliases = {},
): DeckData {
  const list = d[zone].slice();
  const c = list[index];
  if (!c) return d;
  const count = c.count + delta;
  if (count <= 0) {
    list.splice(index, 1);
  } else {
    if (delta > 0 && copyCapHit(d, zone, c.number, metas, knownAliases)) return d;
    list[index] = { ...c, count };
  }
  return { ...d, [zone]: list };
}

export function newId(): string {
  return crypto.randomUUID();
}
