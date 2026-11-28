// A face-down card placed under a host is reported with the word that host's pile actually uses.
// §4-3-2/§4-8: only the cards under a DIGIMON are digivolution cards; BT25-088 places cards
// 「このテイマーの下」 — under the Tamer, and they never become digivolution cards there. The feed
// had one sentence for both, so a Kyo Sawashiro player was told they had gained a digivolution
// card they cannot spend as one.
import { describe, expect, it } from "vitest";
import type { TFunction } from "i18next";
import type { ClientEvent } from "../../types";
import { describeEvent, type CardMap } from "./format";

const t = ((k: string) => k) as TFunction;

const cards = {
  "BT25-088": { number: "BT25-088", name: "Kyo Sawashiro", card_type: "Tamer" },
  "EX9-031": { number: "EX9-031", name: "Etemon", card_type: "Digimon" },
  "BT25-095": { number: "BT25-095", name: "An Option", card_type: "Option" },
  "ST1-03": { number: "ST1-03", name: "Placed", card_type: "Digimon" },
} as unknown as CardMap;

const placed = (host: string, card?: string): ClientEvent =>
  ({ DigivolutionAdded: { host: { iid: 7, card: host }, card: card ? { card } : {} } }) as unknown as ClientEvent;

const line = (ev: ClientEvent) => describeEvent(ev, { cards, iidTop: new Map(), viewer: 0, t, lang: "en" });

describe("a face-down card placed under a host", () => {
  it("under a Digimon, it is a digivolution card", () => {
    expect(line(placed("EX9-031")).text).toBe("play.event.digivolutionAddedHidden");
  });

  it("under a Tamer, it is a card under that card", () => {
    expect(line(placed("BT25-088")).text).toBe("play.event.underAddedHidden");
  });

  it("under an Option, likewise", () => {
    expect(line(placed("BT25-095")).text).toBe("play.event.underAddedHidden");
  });

  it("an unknown host keeps the digivolution wording — the only case the count is ever about", () => {
    expect(line(placed("NOT-INDEXED")).text).toBe("play.event.digivolutionAddedHidden");
  });

  it("a NAMED placement splits the same way — ＜Save＞ puts a card under a Tamer face up", () => {
    expect(line(placed("BT25-088", "ST1-03")).text).toBe("play.event.underAdded");
    expect(line(placed("EX9-031", "ST1-03")).text).toBe("play.event.digivolutionAdded");
  });
});

// The source Tamer is a different physical pile from the receiving Digimon.
describe("a placement from another pile", () => {
  it("names the source pile, placed card and receiving Digimon", () => {
    const event: ClientEvent = { DigivolutionAdded: {
      host: { iid: 7, card: "EX9-031" },
      card: { card: "ST1-03" },
      from: { iid: 9, card: "BT25-088" },
    } };
    const translate = ((key: string, values: Record<string, string>) =>
      `${key}: ${values.from} / ${values.card} / ${values.host}`) as TFunction;
    const actual = describeEvent(event, { cards, iidTop: new Map(), viewer: 0, t: translate, lang: "en" });
    expect(actual.text).toContain("play.event.digivolutionAddedFrom");
    expect(actual.text).toContain("Kyo Sawashiro");
    expect(actual.text).toContain("Placed");
    expect(actual.text).toContain("Etemon");
  });
});
