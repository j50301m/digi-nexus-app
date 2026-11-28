// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import type { Decision, InstanceView } from "../../types";
import DecisionModal from "./DecisionModal";
import OptionCard from "./OptionCard";
import { buildIidTop } from "./format";

let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
const instance = (iid: number, card: string, suspended: boolean): InstanceView => ({
  iid, suspended, played_this_turn: false, effective_dp: null, modifiers: [],
  stack: { Visible: { stack: [{ card, face_down: false }] } }, links: { Visible: [] },
});
const text = (value: string) => ({ en: value, ja: value, zh_hant: value, zh_hans: value });
const decision: Decision = {
  chooser: 0,
  kind: { ChooseMode: { labels: [text("decline"), text("player"), text("7")], decline: 0, target_iids: [null, null, 7] } },
  prompt: { source: "EX12-060", source_iid: 5, timing: null, intent: "Choose", label: text("Engage: choose an attack target, or decline") },
};
const state = () => {
  const s = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board");
  s.view.viewer = 0;
  s.view.players[0].battle = [instance(5, "EX12-060", false)];
  s.view.players[1].battle = [instance(7, "BT24-101", true)];
  s.cards = {
    "EX12-060": { name: "Chaosdramon", card_type: "Digimon", level: 7, dp: 15000, colors: ["black"] },
    "BT24-101": { name: "Jupitermon", card_type: "Digimon", level: 6, dp: 13000, colors: ["yellow"] },
  };
  return s;
};
function render(d = decision, s = state(), disabled = false, textReviewRequired = false) {
  act(() => root.render(<DecisionModal decision={d} cards={s.cards}
    iidTop={buildIidTop(s.view)} view={s.view} onAnswer={answer} disabled={disabled} resolving={false} textReviewRequired={textReviewRequired} />));
}
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener() {}, removeEventListener() {} }));
  await i18n.changeLanguage("en"); answer.mockReset();
  host = document.createElement("div"); document.body.appendChild(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });
it("identifies the target on the board instead of displaying its internal id as a requirement", () => {
  render();
  const target = [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")].find(b => b.textContent?.includes("Jupitermon"));
  expect(target).toBeDefined();
  expect(target!.querySelector(".opt-tag--location")?.textContent).not.toBe("7");
});

function button(key: string) {
  const b = [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === i18n.t(key) || b.querySelector(".opt-name")?.textContent === i18n.t(key));
  if (!b) throw new Error(`Missing ${key}`);
  return b;
}
const targets = () => [...host.querySelectorAll<HTMLButtonElement>("button.opt-pick")].filter(b => b.querySelector(".opt-name")?.textContent !== i18n.t("play.mode.player"));
const click = (el: HTMLElement) => act(() => el.click());

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s names the attack, target location, live DP and explicit refusal", async language => {
  await i18n.changeLanguage(language);
  const s = state(); s.view.players[1].battle[0].effective_dp = 9000;
  render(decision, s);
  expect(host.querySelector("#decision-title")?.textContent).toBe(i18n.t("play.decision.attackTargetTitle"));
  expect(button("play.mode.player").getAttribute("aria-pressed")).toBe("false");
  expect(targets()[0].textContent).toContain("Jupitermon");
  expect(targets()[0].textContent).toContain("Lv.6");
  expect(targets()[0].textContent).toContain("9,000 DP");
  expect(targets()[0].textContent).not.toContain("13,000");
  expect(targets()[0].textContent).toContain(i18n.t("play.decision.attackerLoc_opp", { zone: i18n.t("play.zone.battle"), pos: 1 }));
  expect(targets()[0].textContent).toContain(i18n.t("play.fieldEffects.suspended"));
  expect(button("play.decision.attackConfirm").disabled).toBe(true);
  expect(button("play.decision.attackDecline").disabled).toBe(false);
  expect(answer).not.toHaveBeenCalled();
});

it("confirms a Digimon using the original mode index, with inspect gestures retained", () => {
  render();
  expect(targets()[0].title).toBe(i18n.t("play.inspect.hint"));
  click(targets()[0]);
  expect(targets()[0].getAttribute("aria-pressed")).toBe("true");
  expect(answer).not.toHaveBeenCalled();
  click(button("play.decision.attackConfirm"));
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 2 });
});

it("keeps the player target and decline at their original indices", () => {
  render(); click(button("play.mode.player"));
  expect(answer).not.toHaveBeenCalled();
  click(button("play.decision.attackConfirm"));
  expect(answer).toHaveBeenLastCalledWith({ Number: 1 });
  click(button("play.decision.attackDecline"));
  expect(answer).toHaveBeenLastCalledWith({ Number: 0 });
});

it("distinguishes same-name targets by board position and preserves a zero live DP", () => {
  const s = state();
  s.view.players[1].battle.push(instance(42, "BT24-101", false));
  s.view.players[1].battle[1].effective_dp = 0;
  const d = structuredClone(decision);
  if (typeof d.kind !== "object" || !("ChooseMode" in d.kind)) throw new Error("Wrong fixture");
  d.kind.ChooseMode.labels.push(text("42")); d.kind.ChooseMode.target_iids?.push(42);
  render(d, s);
  expect(targets()).toHaveLength(2);
  expect(targets()[1].textContent).toContain("0 DP");
  expect(targets()[1].textContent).toContain(i18n.t("play.decision.attackerLoc_opp", { zone: i18n.t("play.zone.battle"), pos: 2 }));
  expect(targets()[1].textContent).toContain(i18n.t("play.fieldEffects.unsuspended"));
  click(targets()[1]); click(button("play.decision.attackConfirm"));
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 3 });
});

it("keeps target positions relative to the viewer after a seat change", () => {
  const s = state(); s.view.players.reverse(); s.view.viewer = 1;
  const d = structuredClone(decision); d.chooser = 1;
  render(d, s);
  expect(targets()[0].textContent).toContain(i18n.t("play.decision.attackerLoc_opp", { zone: i18n.t("play.zone.battle"), pos: 1 }));
});

it("does not expose a raw instance id when target metadata is unavailable", () => {
  const s = state(); s.view.players[1].battle = [];
  render(decision, s);
  expect(targets()[0].querySelector(".opt-name")?.textContent).toBe(i18n.t("play.decision.attackUnknownTarget"));
  expect(targets()[0].textContent).not.toContain("7");
});

it("keeps disabled choices and confirmation inert", () => {
  render(decision, state(), true);
  expect(targets()[0].disabled).toBe(true);
  expect(button("play.mode.player").disabled).toBe(true);
  expect(button("play.decision.attackDecline").disabled).toBe(true);
  click(targets()[0]); click(button("play.decision.attackConfirm"));
  expect(answer).not.toHaveBeenCalled();
});

it("preserves optional-envelope refusal and target answers", () => {
  if (typeof decision.kind === "object" && "Optional" in decision.kind) throw new Error("Wrong fixture");
  const d: Decision = { ...decision, kind: { Optional: { selection: decision.kind } } };
  render(d); click(button("play.decision.attackDecline"));
  expect(answer).toHaveBeenLastCalledWith({ Optional: null });
  click(targets()[0]); click(button("play.decision.attackConfirm"));
  expect(answer).toHaveBeenLastCalledWith({ Optional: { Number: 2 } });
});

it("retains immediate selection for required attack modes", () => {
  const d: Decision = { ...decision, kind: { ChooseMode: { labels: [text("player"), text("7")], target_iids: [null, 7] } } };
  render(d); click(targets()[0]);
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
});

it("keeps authored target-mode requirements instead of treating them as attacks", () => {
  const d: Decision = { ...decision, kind: { ChooseMode: { labels: [text("Stop before suspending"), text("Suspend, then stop")], target_iids: [7, 7] } } };
  render(d);
  expect(host.querySelector("#decision-title")?.textContent).not.toBe(i18n.t("play.decision.attackTargetTitle"));
  const rows = host.querySelectorAll<HTMLButtonElement>("button.opt-pick");
  expect(rows[0].textContent).toContain("Stop before suspending");
  expect(rows[1].textContent).toContain("Suspend, then stop");
  click(rows[1]); expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
});

it("recognizes Digimon-only and player-only attack offers without inventing targets", () => {
  const d: Decision = { ...decision, kind: { ChooseMode: { labels: [text("decline"), text("7")], decline: 0, target_iids: [null, 7] } } };
  render(d);
  expect([...host.querySelectorAll(".opt-name")].some(n => n.textContent === i18n.t("play.mode.player"))).toBe(false);
  expect(targets()).toHaveLength(1);
  const p: Decision = { ...decision, kind: { ChooseMode: { labels: [text("decline"), text("player")], decline: 0, target_iids: [null, null] } } };
  render(p);
  expect(targets()).toHaveLength(0);
  expect(button("play.mode.player")).toBeTruthy();
});

it("pairs the player card with the opponent's public security count", () => {
  const s = state(); s.view.players[1].security_count = 2;
  render(decision, s);
  expect(button("play.mode.player").textContent).toContain(i18n.t("play.decision.attackPlayerSecurity", { count: 2 }));
  expect(host.querySelector(".src-name")?.textContent).toBe("Chaosdramon");
  expect(host.querySelector(".dlg-hint")?.textContent).toBe(i18n.t("play.decision.pickOrSkip", { count: 1 }));
});

it("keeps the complete source effect visible in the standard source panel", () => {
  const s = state();
  s.cards["EX12-060"].effect_texts = { forcedAttack: { text: "Attack with this Digimon.", heading: "End of your turn" } };
  const d = structuredClone(decision); d.prompt.effect_ref = { card: "EX12-060", id: "forcedAttack" };
  render(d, s);
  const sourceText = host.querySelector(".src-eff")!;
  expect(sourceText.textContent).toContain("Attack with this Digimon.");
  expect(sourceText.closest("details:not([open])")).toBeNull();
  expect(host.querySelector(".dm-note")?.textContent).toContain("Engage");
});

it("keeps a face-down card masked even when an alternate visual is supplied", () => {
  act(() => root.render(<OptionCard o={{ value: 0, label: "Hidden card", number: "BT24-101", faceDown: true }}
    art={<span>Private illustration</span>} active={false} disabled={false} cards={state().cards}
    t={i18n.t} onSelect={() => {}} />));
  expect(host.querySelector(".opt-art__back")).not.toBeNull();
  expect(host.textContent).not.toContain("Private illustration");
});


const engagePrompt = {
  en: "＜Engage＞ end-of-turn attack: choose an opponent's Digimon or the player to attack, or decline",
  ja: "≪急襲≫ターン終了時のアタック：アタックする相手のデジモン1体または相手プレイヤーを選ぶ／しない",
  zh_hant: "《突襲》回合結束攻擊：選擇要攻擊的對方數碼寶貝或玩家，或不攻擊",
  zh_hans: "《急袭》回合结束攻击：选择要攻击的对方数码宝贝或玩家，或不攻击",
};
it.each([
  ["en", "＜Engage＞", "At the end of your turn, this Digimon may attack."],
  ["ja", "≪急襲≫", "自分のターン終了時、このデジモンでアタックできる"],
  ["zh-Hant", "《突襲》", "我方回合結束時，可使用此數碼寶貝進行攻擊"],
  ["zh-Hans", "《急袭》", "当我方的回合结束时，可以用此数码宝贝进行攻击"],
])("%s explains the attack prompt's explicit keyword in the source panel", async (language, tag, reminder) => {
  await i18n.changeLanguage(language);
  const s = state(); s.cards["EX12-060"].effect = "Unrelated printed card effect";
  s.cards["EX12-060"].effect_texts = { other: { text: "Unrelated effect box" } };
  render({ ...decision, prompt: { ...decision.prompt, label: engagePrompt } }, s);
  expect(host.querySelector(".src-timing")?.textContent).toBe(tag);
  expect(host.querySelector(".src-eff")?.textContent).toContain(reminder);
  expect(host.querySelector(".src")?.textContent).not.toContain("Unrelated");
  expect(answer).not.toHaveBeenCalled();
});

it("keeps an exact effect reference ahead of a prompt keyword explanation", () => {
  const s = state();
  s.cards["EX12-060"].effect_texts = { exact: { heading: "Exact heading", text: "Only this effect." } };
  render({ ...decision, prompt: { ...decision.prompt, label: engagePrompt,
    effect_ref: { card: "EX12-060", id: "exact" } } }, s);
  expect(host.querySelector(".src-timing")?.textContent).toBe("Exact heading");
  expect(host.querySelector(".src-eff")?.textContent).toBe("Only this effect.");
});

it.each(["unresolved", "processing", "review", "non-attack", "non-leading", "unknown", "timing"])(
  "does not invent a keyword source for %s context", kind => {
    const d = structuredClone(decision); d.prompt.label = engagePrompt;
    if (kind === "unresolved") d.prompt.effect_ref = { card: "EX12-060", id: "missing" };
    if (kind === "processing") d.prompt.processing_label = text("Another explicit processing step");
    if (kind === "non-attack") d.kind = "YesNo";
    if (kind === "non-leading") d.prompt.label = text("Choose a Digimon with ＜Engage＞");
    if (kind === "unknown") d.prompt.label = text("＜Unregistered ability＞ choose a target");
    if (kind === "timing") d.prompt.label = text("[End of Your Turn] choose a target");
    render(d, state(), false, kind === "review");
    expect(host.querySelector(".src-eff")).toBeNull();
    expect(answer).not.toHaveBeenCalled();
  },
);
