// @vitest-environment jsdom
import { useRef } from "react";
import { useFocusTrap } from "../../hooks/useFocusTrap";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import type { DpExplanation, DpReduction, InstanceView } from "../../types";
import { InspectorBody } from "./CardInspector";
import GameLog from "./GameLog";
import DecisionModal from "./DecisionModal";
import { describeEvent } from "./format";
import { FALLBACK_CARDS, FALLBACK_NUMS, buildMockState } from "../../test/fixtures/battle";
import i18n from "../../i18n";

vi.mock("./CardImg", () => ({ default: () => null }));
const name = { en: "X Antibody", ja: "X抗体", zh_hant: "X抗體", zh_hans: "X抗体" };
const reduction: DpReduction = {
  source: FALLBACK_NUMS[0], source_owner: 1, delta: -4000, count: 2,
  granted: true, inherited: false, link: false, effect_ref: { card: FALLBACK_NUMS[0], id: "granted" },
};
const explanation: DpExplanation = { card: { card: FALLBACK_NUMS[1], iid: 10 }, before: 4000, after: 0, reductions: [reduction] };

it("keeps reduction details in the log and only the pending outcome in decisions in all languages", async () => {
  const host = document.createElement("div"); const root = createRoot(host);
  const number = FALLBACK_NUMS[0];
  const cards = { ...FALLBACK_CARDS, [number]: { ...FALLBACK_CARDS[number], effect_texts: { granted: { text: "EXACT GRANTED TEXT" } } } };
  try {
    for (const lang of ["en", "ja", "zh-Hant", "zh-Hans"]) {
      await i18n.changeLanguage(lang);
      flushSync(() => root.render(<GameLog entries={[]} inFlight={[{ Deleted: { card: explanation.card, cause: "DpZero", dp_explanation: explanation } }]}
        cards={cards} iidTop={new Map()} viewer={0} />));
      flushSync(() => host.querySelector(".log-header")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })));
      const toggle = host.querySelector<HTMLButtonElement>(".log-detail-btn")!;
      expect(toggle.textContent).toContain(i18n.t("play.dpCause.details"));
      expect(toggle.getAttribute("aria-expanded")).toBe("false");
      expect(host.textContent).not.toContain("4000 → 0 DP");
      flushSync(() => toggle.click());
      expect(toggle.getAttribute("aria-expanded")).toBe("true");
      expect(host.textContent).toContain("4000 → 0 DP");
      expect(host.textContent).toContain("-4000 DP");
      expect(host.textContent).not.toContain("play.dpCause");
      expect(host.textContent).toContain("2");
      expect(host.querySelector("details")?.open).toBe(false);
      expect(host.querySelector("details")?.textContent).toContain("EXACT GRANTED TEXT");
      flushSync(() => toggle.click());
      expect(toggle.getAttribute("aria-expanded")).toBe("false");
      expect(host.textContent).not.toContain("-4000 DP");
      const view = buildMockState(FALLBACK_NUMS, cards, "board").view;
      flushSync(() => root.render(<DecisionModal decision={{ chooser: view.viewer, kind: "YesNo",
        prompt: { source: null, timing: null, intent: "MayActivate", cause_deletion: "DpZero", dp_explanations: [explanation] } }}
        cards={cards} iidTop={new Map()} view={view} onAnswer={() => {}} disabled={false} resolving={false} />));
      expect(host.textContent).toContain(i18n.t("play.dpCause.pending", { card: cards[FALLBACK_NUMS[1]].name }));
      expect(host.textContent).not.toContain("4000 → 0 DP");
      expect(host.textContent).not.toContain("-4000 DP");
      expect(host.textContent).not.toContain("EXACT GRANTED TEXT");
    }
  } finally { flushSync(() => root.unmount()); }
});

it("marks exact protected positions and explains aliases without marking an unprotected card", async () => {
  await i18n.changeLanguage("zh-Hant");
  const host = document.createElement("div"); const root = createRoot(host);
  const original = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board").view.players[0].battle[0];
  const inst: InstanceView = { ...original, stack: { Visible: { stack: FALLBACK_NUMS.slice(0, 3).map(card => ({ card, face_down: false })) } },
    protected_sources: [{ position: 1, opponent_only: false, name, alias: true }], modifiers: [{ UnderCardGuard: name }] };
  try {
    flushSync(() => root.render(<InspectorBody subject={{ kind: "instance", inst }} cards={FALLBACK_CARDS} actions={[]}
      describe={() => ""} disabled={false} interactive onAct={() => {}} onInspect={() => {}} />));
    const notes = host.querySelectorAll(".source-protection");
    expect(notes).toHaveLength(1);
    expect(notes[0].querySelector("summary")?.textContent).toBe("不會被效果廢除");
    expect(notes[0].textContent).toContain("也可視為「X抗體」");
    expect(notes[0].parentElement?.textContent).toContain(FALLBACK_CARDS[FALLBACK_NUMS[0]].name);
    expect(host.textContent).toContain("保護「X抗體」進化元");
  } finally { flushSync(() => root.unmount()); }
});

it("keeps opponent-only protection distinct on a hidden position without exposing its identity", async () => {
  await i18n.changeLanguage("en");
  const host = document.createElement("div"); const root = createRoot(host);
  const original = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board").view.players[0].battle[0];
  const inst: InstanceView = { ...original, stack: { Visible: { stack: [{ face_down: true }, { card: FALLBACK_NUMS[0], face_down: false }] } },
    protected_sources: [{ position: 1, opponent_only: true, alias: false }], modifiers: [] };
  try {
    flushSync(() => root.render(<InspectorBody subject={{ kind: "instance", inst }} cards={FALLBACK_CARDS} actions={[]}
      describe={() => ""} disabled={false} interactive onAct={() => {}} onInspect={() => {}} />));
    expect(host.querySelector(".source-protection")?.textContent).toBe("Can't be trashed by opponent's effects");
    expect(host.querySelector(".source-protection")?.textContent).not.toContain("X Antibody");
  } finally { flushSync(() => root.unmount()); }
});

it("logs the concrete non-deletion reason and retains legacy lines", async () => {
  for (const lang of ["en", "ja", "zh-Hant", "zh-Hans"]) {
    await i18n.changeLanguage(lang);
    const ctx = { cards: FALLBACK_CARDS, iidTop: new Map<number, string>(), viewer: 0, t: i18n.t, lang };
    const card = { card: FALLBACK_NUMS[0] };
    const line = describeEvent({ LeftField: { card, to: "Trash", reason: "OptionOnTop" } }, ctx);
    expect(line.text).toContain(i18n.t("play.leaveReason.OptionOnTop"));
    expect(line.detail).toBe("§17-1-3-2-2");
    const old = describeEvent({ LeftField: { card, to: "Trash" } }, ctx);
    expect(old.text).not.toContain(i18n.t("play.leaveReason.OptionOnTop"));
    expect(old.text).not.toContain("undefined");
  }
});


it("keeps protection disclosures out of a noninteractive hover", async () => {
  const host = document.createElement("div"); const root = createRoot(host);
  const original = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board").view.players[0].battle[0];
  const inst: InstanceView = { ...original, stack: { Visible: { stack: FALLBACK_NUMS.slice(0, 2).map(card => ({ card, face_down: false })) } },
    protected_sources: [{ position: 1, opponent_only: false, name, alias: false }] };
  try {
    flushSync(() => root.render(<InspectorBody subject={{ kind: "instance", inst }} cards={FALLBACK_CARDS} actions={[]}
      describe={() => ""} disabled interactive={false} onAct={() => {}} onInspect={() => {}} />));
    expect(host.querySelector(".source-protection")).not.toBeNull();
    expect(host.querySelector(".source-protection summary")).toBeNull();
  } finally { flushSync(() => root.unmount()); }
});

it("lets keyboard users reach a final native disclosure before wrapping focus", () => {
  function Panel() {
    const ref = useRef<HTMLDivElement>(null);
    useFocusTrap(ref, true);
    return <div ref={ref}><button>Close</button><button>Card</button><details><summary>Protection</summary><button>Hidden glossary</button></details></div>;
  }
  const host = document.createElement("div"); document.body.append(host); const root = createRoot(host);
  try {
    flushSync(() => root.render(<Panel />));
    const buttons = host.querySelectorAll("button"); const summary = host.querySelector("summary")!;
    buttons[1].focus();
    const forward = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    buttons[1].dispatchEvent(forward);
    expect(forward.defaultPrevented).toBe(false);
    summary.focus();
    summary.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true }));
    expect(document.activeElement).toBe(buttons[0]);
    buttons[0].dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true, cancelable: true }));
    expect(document.activeElement).toBe(summary);
  } finally { flushSync(() => root.unmount()); host.remove(); }
});
