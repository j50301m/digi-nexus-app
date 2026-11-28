// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision } from "../../types";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import DecisionModal from "./DecisionModal";

vi.mock("./CardInspector", async importOriginal => {
  const real = await importOriginal<typeof import("./CardInspector")>();
  return { ...real, default: ({ subject, onClose }: { subject: import("./CardInspector").InspectSubject; onClose: () => void }) =>
    <div data-testid="inspector" data-kind={subject.kind} data-card={subject.kind === "card" ? subject.number : undefined}>
      <button onClick={onClose}>Close inspector</button>
    </div> };
});
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  host = document.createElement("div"); document.body.appendChild(host); root = createRoot(host); answer.mockReset();
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });
it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s inspects the revealed card, retains the draft and keeps attacker inspection", async language => {
  await i18n.changeLanguage(language);
  const s = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  const own = s.view.players[0].battle[0]; own.iid = 1; own.stack = { Visible: { stack: [{ card: "EX12-060", face_down: false }] } };
  const other = s.view.players[1].battle[0]; other.iid = 11; other.stack = { Visible: { stack: [{ card: "BT26-029", face_down: false }] } };
  const cards = { ...s.cards,
    "EX12-060": { name: "Chaosdramon", card_type: "Digimon", colors: ["black"], level: 7, dp: 15000 },
    "BT26-029": { name: "Revealed Aegiochusmon", card_type: "Digimon", colors: ["yellow"], level: 5, dp: 8000 },
    "ST1-02": { name: "Biyomon", card_type: "Digimon", colors: ["red"], level: 3, dp: 1000 },
    "ST1-03": { name: "Agumon", card_type: "Digimon", colors: ["red"], level: 3, dp: 2000 },
  };
  const d: Decision = { chooser: 0, kind: { ChooseCards: { options: ["ST1-02", "ST1-03"], min: 1, max: 1, allow_none: true } },
    prompt: { source: "EX12-060", source_iid: 1, timing: null, intent: "Choose",
      attack: { attacker: 1, target: "Player", attacker_card: "EX12-060", security_battle: "BT26-029", security_battle_dp: { attacker: 2000, security: 8000 } } } };
  act(() => root.render(<DecisionModal decision={d} view={s.view} cards={cards}
    iidTop={new Map([[1,"EX12-060"],[11,"BT26-029"]])} onAnswer={answer} disabled={false} resolving={false} />));
  const option = host.querySelector<HTMLButtonElement>("button.opt-pick")!;
  act(() => option.click());
  expect(option.getAttribute("aria-pressed")).toBe("true");
  const security = [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === "Revealed Aegiochusmon");
  expect(security).toBeDefined();
  act(() => security!.click());
  const inspector = host.querySelector('[data-testid="inspector"]')!;
  expect(inspector.getAttribute("data-kind")).toBe("card");
  expect(inspector.getAttribute("data-card")).toBe("BT26-029");
  expect(answer).not.toHaveBeenCalled();
  act(() => inspector.querySelector<HTMLButtonElement>("button")!.click());
  expect(host.querySelector("button.opt-pick")?.getAttribute("aria-pressed")).toBe("true");
  const attacker = [...host.querySelectorAll<HTMLButtonElement>(".dm-note--attack button")].find(b => b.textContent === "Chaosdramon")!;
  act(() => attacker.click());
  expect(host.querySelector('[data-testid="inspector"]')?.getAttribute("data-kind")).toBe("instance");
});
