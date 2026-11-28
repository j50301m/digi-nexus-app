// @vitest-environment jsdom
// The owner may look at their own face-down cards (§4-7-10).
//
// The contract under test is the inspector's, not the engine's. A field instance has ONE
// ordered pile (§4-3-2: every slot below the active top is a digivolution card, face-down ones
// included), drawn top-first and numbered from the BOTTOM — #1 is what a "trash the bottom …"
// cost spends. A face-down slot carries its identity only when the viewer may see it, and that
// presence IS the ownership signal: with it, on an INTERACTIVE surface, the row is a card back
// that flips on click and keeps saying the card is face down; without it (the opponent) the
// same position renders as an INERT card back built from the public position alone — no eye,
// no button, no handler — so both seats count the same n (§3-1-3-2). The owner's data on a
// NON-interactive surface (the hover popup, `interactive={false}`) renders those covered rows
// too: backs-by-default + click-to-flip holds on every inspector surface, and a surface that
// cannot click never flips. A Tamer's pile is the same list with one divergence — a bare
// position number for the label and its own section title, because a card under a Tamer is NOT
// a digivolution card (§4-3-2/§4-8: a digivolution card sits under a DIGIMON). A peek is
// transient: switching instances or the pile changing shape forgets it.
//
// The SECURITY stack shares that display contract without sharing the peeking: it draws the
// same rows, top-first, numbered from the bottom, but its face-down rows are the INERT ones —
// §3-1-2 says neither player may inspect a Private area's contents/order and §3-7 lists the
// security stack as Private, so not even its owner may look. Face-UP security cards are public
// to both seats (§3-7) and keep their drill-in.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { InstanceView, StackSlotView } from "../../types";
import CardInspector, { InspectorBody, NO_LABEL, type InspectSubject } from "./CardInspector";
import type { CardMap } from "./format";
import enLocale from "../../locales/en.json";
import jaLocale from "../../locales/ja.json";
import zhHantLocale from "../../locales/zh-Hant.json";
import zhHansLocale from "../../locales/zh-Hans.json";

// Interpolation-aware t stub: numbering assertions need the `n` a row was given, so a keyed
// string renders as `key#n` (a bare key otherwise).
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (k: string, opts?: Record<string, unknown>) =>
      opts && opts.n !== undefined ? `${k}#${String(opts.n)}` : k,
    i18n: { language: "en" },
  }),
}));
// The inspector pulls the battle hover context for the links block; a bare provider-less
// mount needs the hook stubbed (same approach as boardAdvance.test.tsx's mocks).
vi.mock("./HoverDetail", () => ({
  useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }),
}));

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});

afterEach(() => {
  root.unmount();
  host.remove();
});

/** A face-UP slot. */
const up = (card: string): StackSlotView => ({ card, face_down: false });
/** A face-DOWN slot — with its identity when the viewer may see it, without when they may not. */
const down = (card?: string): StackSlotView => (card ? { card, face_down: true } : { face_down: true });

/** Slots are written bottom → top; the last one is the active top card. */
function inst(stack: StackSlotView[], overrides: Partial<InstanceView> = {}): InstanceView {
  return {
    iid: 1,
    suspended: false,
    played_this_turn: false,
    stack: { Visible: { stack } },
    links: { Visible: [] },
    effective_dp: null,
    modifiers: [],
    ...overrides,
  };
}

const TAMER_CARDS = {
  "ST1-12": { name: "Tai Kamiya", card_type: "Tamer", colors: ["red"] },
} as unknown as CardMap;

function mount(
  subject: InspectSubject,
  onInspect: (s: InspectSubject) => void = () => {},
  interactive = true,
  cards: CardMap = {},
) {
  flushSync(() => {
    root.render(
      <InspectorBody
        subject={subject}
        cards={cards}
        actions={[]}
        describe={NO_LABEL}
        disabled
        interactive={interactive}
        onAct={() => {}}
        onInspect={onInspect}
      />,
    );
  });
}

function peekButtons(): HTMLButtonElement[] {
  return [...host.querySelectorAll<HTMLButtonElement>("button.fd-peek")];
}

/** The pile's `<ol>` — the instance body renders exactly one (links add a second only when
 * the instance has any, which these fixtures never do). */
function pileOls(): HTMLOListElement[] {
  return [...host.querySelectorAll<HTMLOListElement>("ol")];
}

/** Per-row position labels within one pile's `<ol>` — a Digimon's pile wears the "Source n"
 * wording, a Tamer's the BARE number (a stored card must not be called a source, §4-3-2/§4-8).
 * Scoped to each row's text column: the art placeholder (`CardImg` with no data) prints the
 * card number in a `.stat` span of its own. */
function rowLabels(ol: Element | undefined): string[] {
  return [...(ol?.querySelectorAll("li") ?? [])].map(
    (li) => li.querySelector(".min-w-0 span.stat")?.textContent ?? "?",
  );
}

/** The thumbnail box's size classes per row — the compression decision made visible.
 * Paired with [`rowAligns`] because the two move together: a compressed row is shorter than
 * its own text column's comfortable top, so it centres. */
function rowThumbs(ol: Element | undefined): string[] {
  return [...(ol?.querySelectorAll("li") ?? [])].map((li) =>
    [...(li.querySelector(".shrink-0")?.classList ?? [])]
      .filter((c) => c.startsWith("h-") || c.startsWith("w-"))
      .join(" "),
  );
}

function rowAligns(ol: Element | undefined): string[] {
  return [...(ol?.querySelectorAll("li") ?? [])].map((li) =>
    li.firstElementChild?.classList.contains("items-center") ? "center" : "start",
  );
}

describe("face-down slots of a field instance's one pile", () => {
  it("owner: a face-down row flips in place, then drills in like any face-up row", () => {
    const seen: InspectSubject[] = [];
    // Bottom → top: two face-down digivolution cards, a face-up source, then the top card.
    const owner = inst([down("EX9-002"), down("EX9-001"), up("ST1-03"), up("ST1-07")]);
    mount({ kind: "instance", inst: owner }, (s) => seen.push(s));

    // Top-first: the face-up source, then the two face-down positions below it.
    const rows = [...host.querySelectorAll("ol li")];
    expect(rows).toHaveLength(3);
    expect(rows[0]?.querySelector(".fd-flip")).toBeNull();
    expect(rows[1]?.querySelector(".fd-flip")).not.toBeNull();
    expect(rows[2]?.querySelector(".fd-flip")).not.toBeNull();
    // The eye affordance is the SVG component, not an emoji glyph.
    expect(host.querySelector(".fd-flip__eye svg")).not.toBeNull();

    // Face-down at rest; the first click flips (no drill-in yet)…
    const fd = peekButtons();
    expect(fd).toHaveLength(2);
    expect(fd[0]?.querySelector(".fd-flip--shown")).toBeNull();
    flushSync(() => fd[0]?.click());
    expect(fd[0]?.querySelector(".fd-flip--shown")).not.toBeNull();
    expect(seen).toHaveLength(0);
    // …the flipped row still SAYS the card is face down (looking at it does not turn it over)
    // and names the next click's real action.
    expect(fd[0]?.textContent).toContain("play.inspect.facedown");
    expect(fd[0]?.title).toContain("play.inspect.facedown");
    expect(fd[0]?.title).toContain("play.inspect.detailHint");
    // …its sibling stays covered…
    expect(fd[1]?.querySelector(".fd-flip--shown")).toBeNull();
    // …and the second click behaves like any face-up row: drill into the card.
    flushSync(() => fd[0]?.click());
    expect(seen).toEqual([{ kind: "card", number: "EX9-001" }]);
  });

  it("one bottom-up sequence over the MIXED pile, in the pile's real order (Q4785)", () => {
    // Bottom → top: EX9-002, EX9-001 (both face down), ST1-03, ST1-05, then the top ST1-07.
    const owner = inst([down("EX9-002"), down("EX9-001"), up("ST1-03"), up("ST1-05"), up("ST1-07")]);
    mount({ kind: "instance", inst: owner });
    expect(rowLabels(pileOls()[0])).toEqual([
      "play.inspect.source#4", // ST1-05, directly under the top
      "play.inspect.source#3", // ST1-03
      "play.inspect.source#2", // EX9-001
      "play.inspect.source#1", // EX9-002, the bottom a "trash the bottom" cost spends
    ]);
    expect(host.textContent).toContain("play.inspect.stack#4");
  });

  it("a face-down card ABOVE a face-up one keeps its real position (Q4785's board)", () => {
    // The pile is one list, so a face-down card can sit anywhere in it — here #2 is face down
    // while #1 below it is face up. Drawing every face-down row below every face-up row would
    // swap these two.
    const owner = inst([up("ST1-03"), down("EX9-001"), up("ST1-07")]);
    mount({ kind: "instance", inst: owner });
    const rows = [...host.querySelectorAll("ol li")];
    expect(rows).toHaveLength(2);
    expect(rowLabels(pileOls()[0])).toEqual(["play.inspect.source#2", "play.inspect.source#1"]);
    // Row #2 (drawn first) is the face-down one; row #1 is the face-up source.
    expect(rows[0]?.querySelector(".fd-flip")).not.toBeNull();
    expect(rows[1]?.querySelector(".fd-flip")).toBeNull();
    expect(rows[1]?.textContent).toContain("ST1-03");
  });

  it("a mixed pile the viewer only partly sees: four slots, top first, a back for the unknown one", () => {
    // Bottom → top: a face-down card with no identity, a face-up card, a face-down card the
    // viewer MAY see, then the top. Four slots: the top is the header, the other three are rows.
    const mixed = inst([down(), up("ST1-03"), down("EX9-001"), up("ST1-07")]);
    mount({ kind: "instance", inst: mixed });
    const ol = pileOls()[0];
    const rows = [...(ol?.querySelectorAll("li") ?? [])];
    expect(rows).toHaveLength(3);
    expect(rowLabels(ol)).toEqual(["play.inspect.source#3", "play.inspect.source#2", "play.inspect.source#1"]);
    // #3 — face down, identity known: a flippable back.
    expect(rows[0]?.querySelector("button.fd-peek")).not.toBeNull();
    // #2 — face up: the card itself, no back.
    expect(rows[1]?.querySelector(".card-back")).toBeNull();
    expect(rows[1]?.textContent).toContain("ST1-03");
    // #1 — face down, identity unknown: an inert card back, nothing focusable.
    expect(rows[2]?.querySelector(".card-back")).not.toBeNull();
    expect(rows[2]?.textContent).toContain("play.inspect.facedown");
    expect(rows[2]?.querySelectorAll("button, [tabindex]")).toHaveLength(0);
    // The header still shows the top card, and the section totals every slot below it.
    expect(host.textContent).toContain("play.inspect.stack#3");
    expect(host.textContent).toContain("ST1-07");
  });

  it("a Tamer's pile is the same list, with its own title and its own position wording", () => {
    // A card under a Tamer is not a digivolution card (§4-3-2/§4-8), so the "Source n" wording
    // may not name it — it counts "under card n" instead (#1 = bottom, same policy), the wording
    // a pick window over the same cards uses, and the section title carries the identity.
    const tamer = inst([down("ST23-02"), down("ST23-01"), up("ST1-12")]);
    mount({ kind: "instance", inst: tamer }, () => {}, true, TAMER_CARDS);
    const ol = pileOls()[0];
    expect(host.textContent).toContain("play.inspect.under#2");
    expect(host.textContent).not.toContain("play.inspect.stack#");
    expect(rowLabels(ol)).toEqual(["play.inspect.underCard#2", "play.inspect.underCard#1"]);
    expect(ol?.textContent).not.toContain("play.inspect.source");
    // Same flip interaction as a Digimon's pile.
    const tiles = peekButtons();
    expect(tiles).toHaveLength(2);
    expect(tiles[1]?.title).toBe("play.inspect.peek");
    flushSync(() => tiles[1]?.click());
    // The last row is position #1 — the pile's bottom.
    expect(tiles[1]?.textContent).toContain("ST23-02");
  });

  it("a face-down TOP card renders a back instead of a name, and never crashes", () => {
    // §17-1-2-2: effect processing can peel down to a face-down top card; the next rule check
    // trashes the instance (§17-1-3-2-4), but until then the board has to draw it.
    const peeled = inst([up("ST1-03"), down()]);
    mount({ kind: "instance", inst: peeled });
    // The header is a card back plus the face-down word — no card name, no empty frame.
    expect(host.querySelector(".card-back")).not.toBeNull();
    expect(host.textContent).toContain("play.inspect.facedown");
    // The one slot below it is still listed as a position.
    expect(rowLabels(pileOls()[0])).toEqual(["play.inspect.source#1"]);
  });

  it("opponent: same positions and the same total, but inert — no button, no eye, no identity", () => {
    // The opponent's view carries the positions and NO identities; that absence is the whole
    // gate. Positions are public (§3-1-3-2), so the list shows the same card-back rows and the
    // same section total the owner sees — as plain divs.
    const opp = inst([down(), down(), up("ST1-03"), up("ST1-07")]);
    mount({ kind: "instance", inst: opp });

    expect(peekButtons()).toHaveLength(0);
    expect(host.querySelector(".fd-flip")).toBeNull();
    expect(host.querySelector(".fd-flip__eye")).toBeNull();
    expect(host.querySelectorAll(".card-back")).toHaveLength(2);
    const ol = pileOls()[0];
    const rows = [...(ol?.querySelectorAll("li") ?? [])];
    expect(rows).toHaveLength(3);
    expect(rows[1]?.querySelector("button")).toBeNull();
    expect(rows[1]?.querySelector(".card-back")).not.toBeNull();
    expect(rows[1]?.textContent).toContain("play.inspect.facedown");
    expect(rows[1]?.querySelectorAll("button, [tabindex]")).toHaveLength(0);
    expect(rowLabels(ol)).toEqual(["play.inspect.source#3", "play.inspect.source#2", "play.inspect.source#1"]);
    expect(host.textContent).toContain("play.inspect.stack#3");
  });

  it("non-interactive surface (the hover popup): COVERED rows — backs, exact numbers, zero focusables", () => {
    // The confirmed model — backs by default, click to flip, close restores — holds on EVERY
    // surface. A popup that cannot click never flips, so it draws the same covered rows the
    // opponent sees; pointer-events blocks clicks but NOT keyboard Enter, so no peek button
    // may exist here at all.
    const owner = inst([down("EX9-002"), down("EX9-001"), up("ST1-03"), up("ST1-07")]);
    mount({ kind: "instance", inst: owner }, () => {}, false);
    expect(peekButtons()).toHaveLength(0);
    expect(host.querySelector(".fd-flip")).toBeNull();
    // BACKS, not faces: the identities sit unused in the props — the rendering must never
    // name them.
    expect(host.textContent).not.toContain("EX9-001");
    expect(host.querySelectorAll(".card-back")).toHaveLength(2);
    const ol = pileOls()[0];
    expect(rowLabels(ol)).toEqual(["play.inspect.source#3", "play.inspect.source#2", "play.inspect.source#1"]);
    expect(ol?.textContent).toContain("play.inspect.facedown");
    const coveredRows = [...host.querySelectorAll("ol li")].filter((li) => li.querySelector(".card-back"));
    expect(coveredRows).toHaveLength(2);
    for (const li of coveredRows) {
      expect(li.querySelectorAll("button, [tabindex]")).toHaveLength(0);
    }
  });

  it("the click modal is an interactive surface: flippable rows render there", () => {
    // Pins the modal's own `interactive` wiring end — the modal passing false would leave
    // every InspectorBody-level test green.
    const owner = inst([down("ST23-02"), down("ST23-01"), up("ST1-12")]);
    flushSync(() => {
      root.render(
        <CardInspector
          subject={{ kind: "instance", inst: owner }}
          cards={{}}
          actions={[]}
          describe={NO_LABEL}
          onAct={() => {}}
          onInspect={() => {}}
          onClose={() => {}}
          disabled
        />,
      );
    });
    expect(peekButtons()).toHaveLength(2);
  });

  it("locales: the dead explanation keys stay dead; the live ones exist in all four languages", () => {
    // The explanation block (direction legend, why-care quotes, click invite) was removed, and
    // the Tamer-only "stored" section title died with the two-pile model. Re-adding any of
    // these is the regression this pins; the keys the rows still use must exist.
    const locales = [enLocale, jaLocale, zhHantLocale, zhHansLocale] as unknown as Array<{
      play: { inspect: Record<string, string | undefined>; badge: Record<string, string | undefined>; decision: Record<string, string | undefined> };
    }>;
    for (const loc of locales) {
      const inspect = loc.play.inspect;
      for (const dead of [
        "pileOrder",
        "storedOrder",
        "storedCoveredOrder",
        "dvOrder",
        "storedOrderCost",
        "dvOrderCost",
        "clickToPeek",
        "peekingShort",
        // "#1 = top (checked first)" — false under the current numbering (#1 is the BOTTOM of
        // every pile, security included), so the legend was deleted, not rewritten.
        "secOrder",
        // The Tamer's pile is now a section of the one stack list, titled `under`.
        "stored",
      ]) {
        expect(inspect[dead]).toBeUndefined();
      }
      expect(loc.play.badge.stored).toBeUndefined();
      // The board badge names the same two piles the inspector titles, so it needs both words.
      for (const alive of ["digivolution", "under"]) {
        expect(typeof loc.play.badge[alive]).toBe("string");
      }
      for (const alive of ["stack", "under", "facedown", "peek", "peeking", "detailHint", "source", "underCard"]) {
        expect(typeof inspect[alive]).toBe("string");
      }
      for (const alive of ["facedownDigivolution", "facedownUnderCard"]) {
        expect(typeof loc.play.decision[alive]).toBe("string");
      }
    }
  });

  it("a peek is transient: switching to another instance starts face-down again", () => {
    const a = inst([down("EX9-001"), up("ST1-07")], { iid: 1 });
    const b = inst([down("EX9-001"), up("ST1-07")], { iid: 2 });
    mount({ kind: "instance", inst: a });
    flushSync(() => peekButtons()[0]?.click());
    expect(host.querySelector(".fd-flip--shown")).not.toBeNull();
    // Same subject kind, same pile CONTENT — only the caller's key forces the remount.
    mount({ kind: "instance", inst: b });
    expect(host.querySelector(".fd-flip--shown")).toBeNull();
  });

  it("a peek is forgotten when the pile changes shape (a cost resolves while the panel is open)", () => {
    // Same iid, so the caller's key does NOT remount — the reveal state itself must notice the
    // pile changed and reset, or the peek would light up whatever card slid into that slot.
    const before = inst([down("EX9-002"), down("EX9-001"), up("ST1-07")], { iid: 1 });
    mount({ kind: "instance", inst: before });
    flushSync(() => peekButtons()[0]?.click());
    expect(host.querySelector(".fd-flip--shown")).not.toBeNull();

    const after = inst([down("EX9-002"), up("ST1-07")], { iid: 1 });
    mount({ kind: "instance", inst: after });
    expect(peekButtons()).toHaveLength(1);
    expect(host.querySelector(".fd-flip--shown")).toBeNull();
  });

  it("a peek is forgotten when the pile keeps its length but swaps a card", () => {
    // A same-length change — one card replaced in place — must ALSO reset every peek. A
    // length-only signature would keep the slot revealed and light up a card the owner never
    // chose to look at in this arrangement.
    const before = inst([down("EX9-002"), down("EX9-001"), up("ST1-07")], { iid: 1 });
    mount({ kind: "instance", inst: before });
    flushSync(() => peekButtons()[1]?.click());
    expect(host.querySelector(".fd-flip--shown")).not.toBeNull();

    const after = inst([down("EX9-003"), down("EX9-001"), up("ST1-07")], { iid: 1 });
    mount({ kind: "instance", inst: after });
    expect(peekButtons()).toHaveLength(2);
    expect(host.querySelector(".fd-flip--shown")).toBeNull();
  });

  it("security: rows run top-first, numbered from the BOTTOM — backs only, nothing focusable", () => {
    // The security stack is laid out like a digivolution pile and shares its numbering — #1 =
    // the physical bottom card, numbers increasing upward, the list drawn TOP first. So the
    // HIGHEST number is the top card: the one a §13 check reveals first (§13-1-8-1). The engine
    // stores this pile tail = TOP (a check is a `pop`) and the field piles tail = TOP as well,
    // but `from_top` is mapped rather than reused as a display number so the player sees one
    // convention.
    mount({ kind: "security", count: 5, faceup: [] });
    const [ol] = pileOls();
    expect(rowLabels(ol)).toEqual(["5", "4", "3", "2", "1"]);
    // Backs only, and no peek machinery ANYWHERE: §3-1-2 "neither may inspect contents/order" +
    // §3-7 (the security stack is Private) — unlike the §4-7-10 pile, the owner may NOT look at
    // their own face-down security cards.
    expect(host.querySelectorAll(".card-back")).toHaveLength(5);
    expect(peekButtons()).toHaveLength(0);
    expect(host.querySelector(".fd-flip")).toBeNull();
    expect(host.querySelector(".fd-flip__eye")).toBeNull();
    expect(ol?.querySelectorAll("button, [tabindex]")).toHaveLength(0);
    expect(host.textContent).not.toContain("play.inspect.secOrder");
  });

  it("security: a face-up card lands on ITS OWN row and drills in; every other row stays inert", () => {
    // `from_top` 1 = one card below the top = the SECOND row drawn. With 5 cards that row wears
    // number 4 — the mapped number, not the raw `from_top`.
    const seen: InspectSubject[] = [];
    mount({ kind: "security", count: 5, faceup: [{ from_top: 1, card: "ST1-07" }] }, (s) => seen.push(s));
    const [ol] = pileOls();
    const rows = [...(ol?.querySelectorAll("li") ?? [])];
    expect(rows).toHaveLength(5);
    expect(rowLabels(ol)).toEqual(["5", "4", "3", "2", "1"]);
    // The face-up row: no back, a name, and a drill-in button (public info, §3-7).
    expect(rows[1]?.querySelector(".card-back")).toBeNull();
    expect(rows[1]?.textContent).toContain("ST1-07");
    const upRow = rows[1]?.querySelector<HTMLButtonElement>("button");
    expect(upRow).not.toBeNull();
    // Every other row is an inert back — one fewer back than the count.
    expect(host.querySelectorAll(".card-back")).toHaveLength(4);
    for (const [i, li] of rows.entries()) {
      if (i === 1) continue;
      expect(li.querySelector(".card-back")).not.toBeNull();
      expect(li.textContent).toContain("play.inspect.facedown");
      expect(li.querySelectorAll("button, [tabindex]")).toHaveLength(0);
    }
    flushSync(() => upRow?.click());
    expect(seen).toEqual([{ kind: "card", number: "ST1-07" }]);
  });

  it("row height: only the rows that can never grow a second line compress", () => {
    // The rule is about CONTENT, not about which pile or which seat: a row that can only ever
    // show one line wears the 32×24 thumbnail; a row that can show more keeps 56×40. Covered
    // rows print "number + face-down" and a face-up SECURITY row "number + card name" — one
    // line, always. The tall rows are the ones that can grow: a flippable row gains a second
    // line the moment it is flipped (compressing it would make the row JUMP under the cursor)
    // and a face-up digivolution source carries its whole inherited effect.
    const owner = inst([down("EX9-002"), down("EX9-001"), up("ST1-03"), up("ST1-05"), up("ST1-07")]);

    // Interactive (the click modal): nothing compresses — every row here can grow.
    mount({ kind: "instance", inst: owner });
    const [ol] = pileOls();
    expect(rowThumbs(ol)).toEqual(["h-14 w-10", "h-14 w-10", "h-14 w-10", "h-14 w-10"]);
    expect(rowAligns(ol)).toEqual(["start", "start", "start", "start"]);

    // Non-interactive (the hover popup): the SAME owner data, but the face-down rows are now
    // covered one-liners — they compress, while the face-up sources above them do not. The
    // difference in height IS the difference in content.
    mount({ kind: "instance", inst: owner }, () => {}, false);
    const [ol2] = pileOls();
    expect(rowThumbs(ol2)).toEqual(["h-14 w-10", "h-14 w-10", "h-8 w-6", "h-8 w-6"]);
    expect(rowAligns(ol2)).toEqual(["start", "start", "center", "center"]);

    // The security stack: BOTH covered-row branches compress — a face-up security row shows
    // "number + name" and nothing else, so it is a one-liner exactly like the backs beside it.
    mount({ kind: "security", count: 3, faceup: [{ from_top: 1, card: "ST1-07" }] });
    const [secOl] = pileOls();
    expect(rowThumbs(secOl)).toEqual(["h-8 w-6", "h-8 w-6", "h-8 w-6"]);
    expect(rowAligns(secOl)).toEqual(["center", "center", "center"]);
    const secRows = [...(secOl?.querySelectorAll("li") ?? [])];
    expect(secRows[1]?.querySelector("button")).not.toBeNull();
    expect(secRows[1]?.querySelector(".card-back")).toBeNull();
  });
});
