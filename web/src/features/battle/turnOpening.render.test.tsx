// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import type { ClientEvent } from "../../types";
import i18n from "../../i18n";
import GameLog from "./GameLog";

vi.mock("./CardImg", () => ({ default: () => null }));
const events: ClientEvent[] = [
  { EffectActivated: { source: { card: "EX1-073" }, owner: 1, timing: "OnPlay" } },
  ...Array.from({ length: 10 }, (_, to) => ({ MemoryChanged: { to } })),
  { TurnEndBeforeUnsuspend: { player: 0 } },
  { EffectActivated: { source: { card: "BT9-111" }, owner: 0, timing: "EndOfYourTurn" } },
  { MemoryChanged: { to: 1 } },
  { EffectActivated: { source: { card: "EX1-073" }, owner: 1, timing: "EndOfOpponentTurn" } },
  { LeftField: { card: { card: "EX1-073" }, to: "Hand" } },
  { TurnEndPostponed: { player: 0 } },
  { SuspendChanged: { card: { card: "BT9-111" }, suspended: false } },
  { Drew: { player: 0, n: 1 } },
];

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps turn transitions visible outside collapsed effect groups", async lang => {
  await i18n.changeLanguage(lang);
  for (const committed of [false, true]) {
    const host = document.createElement("div"); const root = createRoot(host);
    try {
      flushSync(() => root.render(<GameLog
        entries={committed ? [{ seq: 1, actor: 0, turn_count: 2, action: "OpenTurn", events }] : []}
        inFlight={committed ? [] : events} cards={{}} iidTop={new Map()} viewer={0} />));
      flushSync(() => host.querySelector(".log-header")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })));
      expect(host.querySelectorAll('.log-group__toggle[aria-expanded="false"]').length).toBeGreaterThan(0);
      for (const key of ["play.event.turnEndBeforeUnsuspend", "play.event.turnEndPostponed"]) {
        const line = [...host.querySelectorAll("span")].find(el => el.textContent === i18n.t(key));
        expect(line, "transition stays visible without expanding a card's effect").toBeDefined();
        expect(line?.closest(".log-group")).toBeNull();
      }
      expect(host.textContent).toContain(i18n.t("play.event.unsuspended", { card: "BT9-111" }));
    } finally { flushSync(() => root.unmount()); }
  }
});
