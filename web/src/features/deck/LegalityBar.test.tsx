// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CardMeta, Legality } from "../../lib/deck";
import type { RestrictionViolation } from "../../types";
import { LegalityBar } from "./LegalityBar";
import type { RefusedAdd } from "./CapReachedLine";

// The chip/pill text passes through i18next; with no resources loaded `t` returns the key and
// keeps the interpolation values out of the DOM, so the assertions read the KEY chosen.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) =>
      opts ? `${key}(${Object.entries(opts).map(([k, v]) => `${k}=${String(v)}`).join(",")})` : key,
    i18n: { language: "en" },
  }),
}));

const legal = (over: Legality["overCopies"] = [], misplaced: string[] = []): Legality => ({
  mainCount: 50,
  eggCount: 0,
  mainOk: true,
  eggOk: true,
  overCopies: over,
  misplaced,
  legal: over.length === 0 && misplaced.length === 0,
});

/** Eosmon's meta, as the card detail returns it: the name the bar labels BT6-085 with. */
const eosmon: CardMeta = {
  number: "BT6-085",
  cardType: "digimon",
  colors: ["yellow"],
  langs: { en: { name: "Eosmon" } },
  deckCopyLimit: 50,
};
/** Agumon's: an ordinary card, no printed cap. */
const agumon: CardMeta = {
  number: "ST1-03",
  cardType: "digimon",
  colors: ["red"],
  langs: { en: { name: "Agumon" } },
  deckCopyLimit: null,
};

describe("LegalityBar", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  const render = (
    legality: Legality,
    refused: RefusedAdd | null = null,
    metas: Record<string, CardMeta> = {},
    restriction: RestrictionViolation[] = [],
  ) =>
    act(() =>
      root.render(
        <LegalityBar legality={legality} deckColors={[]} metas={metas} restriction={restriction} refused={refused} />,
      ),
    );

  /** The refusal line as the bar shows it, found by its text: the bar's copy is not announced. */
  const capLine = () => [...host.querySelectorAll("p")].find((p) => p.textContent?.startsWith("deck.capReached"));

  // A refused add must be visible: the old builder swallowed the 5th copy with no feedback. The
  // card is named as the player looks for it — name (number), from the metas the bar holds.
  it("tells the player which card hit the default cap", () => {
    render(legal(), { number: "ST1-03", pile: "main", limit: 4, printed: false, meta: "known" }, { "ST1-03": agumon });
    expect(capLine()?.textContent).toBe("deck.capReached(card=deckInput.cardLabel(name=Agumon,number=ST1-03),limit=4)");
  });
  // …and when the cap is the card's own rule, says so — with the default for contrast.
  it("attributes a printed cap to the card's own rule", () => {
    render(legal(), { number: "BT6-085", pile: "main", limit: 50, printed: true, meta: "known" }, { "BT6-085": eosmon });
    expect(capLine()?.textContent).toBe(
      "deck.capReachedPrinted(card=deckInput.cardLabel(name=Eosmon,number=BT6-085),limit=50,defaultLimit=4)",
    );
  });
  // While the card's data has not arrived, the default cap applied for want of a fact. The
  // line must say that, not state the 4-copy rule as one — it may be a 50-copy card. With no
  // meta there is no name either: the bare number is all there is to say.
  it("says the card's data is missing, not the rule, while its meta is unknown", () => {
    render(legal(), { number: "BT6-085", pile: "main", limit: 4, printed: false, meta: "unavailable" });
    expect(capLine()?.textContent).toBe("deck.capReachedUnresolved(card=BT6-085,limit=4)");
  });
  it("keeps both prints in a shared cap refusal while the cap data is unavailable", () => {
    render(legal(), { number: "RB1-004", numbers: ["P-009", "RB1-004"], pile: "main", limit: 4, printed: false, meta: "unavailable" });
    expect(capLine()?.textContent).toBe("deck.capReachedUnresolved(card=P-009／RB1-004,limit=4)");
  });
  // A number the API has no card for will never get data: "not available yet" would promise
  // something that never comes, so the line says the data could not be found.
  it("says the card's data could not be found, not that it is on its way, for a number that is not a card", () => {
    render(legal(), { number: "ST1-03", pile: "main", limit: 4, printed: false, meta: "notFound" });
    expect(capLine()?.textContent).toBe("deck.capReachedNotFound(card=ST1-03,limit=4)");
  });
  // The same sentence is rendered again inside the add panel, and that copy is the one a screen
  // reader hears: the bar keeps its copy in view without announcing it a second time.
  it("keeps the refusal in view without announcing it", () => {
    render(legal(), { number: "ST1-03", pile: "main", limit: 4, printed: false, meta: "known" }, { "ST1-03": agumon });
    expect(capLine()).not.toBeUndefined();
    expect(host.querySelector('[role="status"]')).toBeNull();
  });
  it("shows nothing when no add was refused", () => {
    render(legal());
    expect(capLine()).toBeUndefined();
  });
  // Over-copies carry the cap that applied, not a fixed "4". With no meta the bare number is all
  // there is to say.
  it("lists over-copies with count and the cap that applied, by bare number while the meta is unknown", () => {
    render(legal([{ number: "BT6-085", pile: "main", count: 51, limit: 50 }]));
    expect(host.textContent).toContain("deck.over: BT6-085 51/50");
  });
  // The player looks for a card by its name; the bar has the meta, so it says name (number) —
  // the same label the refusal line and the deck-code verdict already use.
  it("names an over-copies card by name and number once its meta is known", () => {
    render(legal([{ number: "BT6-085", pile: "main", count: 51, limit: 50 }]), null, { "BT6-085": eosmon });
    expect(host.textContent).toContain("deck.over: deckInput.cardLabel(name=Eosmon,number=BT6-085) 51/50");
  });
  // Two entries are joined with the UI language's list separator — the same key every list of
  // cards on the deck surfaces joins with — not one language's comma.
  it("joins two over-copies entries with the UI language's list separator", () => {
    render(
      legal([
        { number: "ST1-03", pile: "main", count: 5, limit: 4 },
        { number: "BT6-085", pile: "main", count: 51, limit: 50 },
      ]),
    );
    expect(host.textContent).toContain("deck.over: ST1-03 5/4common.listSeparatorBT6-085 51/50");
  });
  it("names a misplaced card and a restricted card the same way", () => {
    render(legal([], ["BT6-085"]), null, { "BT6-085": eosmon }, [
      { kind: "banned", number: "BT6-085", count: 1 },
      { kind: "banned_pair", a: ["BT6-085"], b: ["ST1-03"] },
    ]);
    expect(host.textContent).toContain("deck.misplaced: deckInput.cardLabel(name=Eosmon,number=BT6-085)");
    expect(host.textContent).toContain(
      "restriction.deckSummary: deckInput.cardLabel(name=Eosmon,number=BT6-085) (restriction.bannedBadge)" +
        "common.listSeparator" +
        "restriction.pairShort(a=deckInput.cardLabel(name=Eosmon,number=BT6-085),b=ST1-03)",
    );
  });
  it("joins two misplaced cards with the UI language's list separator", () => {
    render(legal([], ["ST1-03", "BT6-085"]));
    expect(host.textContent).toContain("deck.misplaced: ST1-03common.listSeparatorBT6-085");
  });
});
