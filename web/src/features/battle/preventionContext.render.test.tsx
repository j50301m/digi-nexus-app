// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import type { Decision, DecisionPrompt } from "../../types";
import i18n from "../../i18n";
import { FALLBACK_CARDS, FALLBACK_NUMS, buildMockState } from "../../test/fixtures/battle";
import DecisionModal from "./DecisionModal";
import type { CardMap } from "./format";

vi.mock("./CardImg", () => ({ default: () => null }));

it("shows the actual Decoy payer and target as different visible copies while retaining its granting card", async () => {
  const cards: CardMap = {
    ...FALLBACK_CARDS,
    "BT5-084": { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Diaboromon", card_type: "Digimon", colors: ["white"] },
    "P-045": { ...FALLBACK_CARDS[FALLBACK_NUMS[0]], name: "Kurisarimon", card_type: "Digimon", colors: ["black"] },
  };
  const view = buildMockState(FALLBACK_NUMS, cards, "board").view;
  const original = view.players[0].battle[0];
  view.players[0].battle = [1, 2, 3].map(iid => ({ ...original, iid,
    stack: { Visible: { stack: [{ card: "BT5-084", face_down: false }] } },
  }));
  view.players[0].breeding = [];
  view.players[1].battle = [];
  const iidTop = new Map([[1, "BT5-084"], [2, "BT5-084"], [3, "BT5-084"]]);
  // The grant source and the actual sacrifice are separate visible references.
  const prompt: DecisionPrompt = {
    source: "P-045", timing: null, intent: "MayActivate", source_iid: 2,
    prevention: { payer: { iid: 2, card: "BT5-084" }, targets: [{ iid: 3, card: "BT5-084" }], choose_one: true },
  };
  const decision: Decision = { chooser: 0, kind: "YesNo", prompt };
  const host = document.createElement("div"); document.body.appendChild(host); const root = createRoot(host);
  try {
    for (const language of ["en", "ja", "zh-Hant", "zh-Hans"]) {
      await i18n.changeLanguage(language);
      flushSync(() => root.render(<DecisionModal decision={decision} cards={cards} iidTop={iidTop} view={view}
        onAnswer={() => {}} disabled={false} resolving={false} />));
      const payer = host.querySelector('[data-prevention-role="payer"]');
      const target = host.querySelector('[data-prevention-role="target"]');
      expect(payer).not.toBeNull();
      expect(target).not.toBeNull();
      expect(payer?.textContent).toContain("Diaboromon");
      expect(payer?.textContent).toContain(i18n.t("play.decision.attackerLoc_you", { zone: i18n.t("play.zone.battle"), pos: 2 }));
      expect(target?.textContent).toContain("Diaboromon");
      expect(target?.textContent).toContain(i18n.t("play.decision.attackerLoc_you", { zone: i18n.t("play.zone.battle"), pos: 3 }));
      expect(payer?.querySelector("button")).not.toBeNull();
      expect(target?.querySelector("button")).not.toBeNull();
      expect(host.querySelector(".src-name")?.textContent).toBe("Kurisarimon");
      expect(host.querySelector(".src .src-locator")).toBeNull();
      flushSync(() => host.querySelector<HTMLButtonElement>(".src-thumb")!.click());
      const inspector=host.querySelector(".inspector");
      expect(inspector?.textContent).toContain("Kurisarimon");
      expect(inspector?.textContent).not.toContain("Diaboromon");
      flushSync(() => [...host.querySelectorAll<HTMLButtonElement>(".inspector button")].find(button => button.textContent?.includes(i18n.t("play.inspect.close")))!.click());
      expect(host.querySelector(".inspector")).toBeNull();
    }
  } finally { flushSync(() => root.unmount()); host.remove(); }
});
