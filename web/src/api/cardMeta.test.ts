import { describe, expect, it } from "vitest";
import type { CardDetail, SearchDoc } from "../types";
import { cardMetaFromDetail, cardMetaFromSearchHit } from "./client";

// A card that prints no cap reaches the builder as `deckCopyLimit: null` — resolved, nothing
// printed — from the detail and the search hit alike. `undefined` there means "not known yet":
// the builder would fetch a detail the answer already covered, and blame missing data for a
// refusal the plain rule made.
const detail = (deck_copy_limit?: number): CardDetail => ({
  card_number: "ST1-03",
  colors: ["red"],
  card_type: "digimon",
  digivolve_requirements: [],
  localizations: [],
  ...(deck_copy_limit === undefined ? {} : { deck_copy_limit }),
});
const hit = (deck_copy_limit?: number): SearchDoc => ({
  id: "st1-03",
  card_number: "ST1-03",
  colors: ["red"],
  card_type: "digimon",
  langs: {},
  ...(deck_copy_limit === undefined ? {} : { deck_copy_limit }),
});

describe("the copy cap the API relays", () => {
  it("cardMetaFromDetail: an absent cap is null, not unknown", () => {
    expect(cardMetaFromDetail(detail()).deckCopyLimit).toBeNull();
  });
  it("cardMetaFromDetail: a printed cap is the number", () => {
    expect(cardMetaFromDetail(detail(50)).deckCopyLimit).toBe(50);
  });
  it("cardMetaFromSearchHit: an absent cap is null, not unknown", () => {
    expect(cardMetaFromSearchHit(hit()).deckCopyLimit).toBeNull();
  });
  it("cardMetaFromSearchHit: a printed cap is the number", () => {
    expect(cardMetaFromSearchHit(hit(50)).deckCopyLimit).toBe(50);
  });
});

it("relays aliases from both search and detail without replacing the print", () => {
  for (const meta of [cardMetaFromDetail({ ...detail(), card_number: "RB1-004", also_card_numbers: ["P-009"] }), cardMetaFromSearchHit({ ...hit(), card_number: "RB1-004", also_card_numbers: ["P-009"] })]) {
    expect(meta.number).toBe("RB1-004");
    expect(meta.alsoCardNumbers).toEqual(["P-009"]);
  }
});
