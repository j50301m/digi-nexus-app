// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, PlayerSideView, PlayerView, PromptText } from "../../types";
import DecisionModal from "./DecisionModal";

const side = (): PlayerSideView => ({
  is_viewer: true, trash: [], battle: [], breeding: [], hand: { Owned: [] },
  deck_count: 0, egg_deck_count: 0, security_count: 0, security_faceup: [], hidden_count: 0,
});
const view: PlayerView = {
  viewer: 0, turn: 0, phase: "Main", memory: 10, turn_count: 1, winner: null,
  players: [side(), side()],
};
const label = (text: string): PromptText => ({ en: text, ja: text, zh_hant: text, zh_hans: text });
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear(); host = document.createElement("div"); document.body.append(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });
function render(decision: Decision, disabled = false) {
  flushSync(() => root.render(<DecisionModal decision={decision} cards={{}} iidTop={new Map()}
    view={view} onAnswer={answer} disabled={disabled} resolving={false} />));
}
const click = (button: HTMLButtonElement) => flushSync(() => button.click());
const buttons = (role: number) => [...host.querySelectorAll<HTMLElement>("section.role-block")][role]
  .querySelectorAll<HTMLButtonElement>("button[aria-pressed]");
const confirm = () => host.querySelector<HTMLButtonElement>(".dlg-actions .btn-accent")!;
const remainder = () => host.querySelector<HTMLElement>('section[aria-live="polite"]')!;
function roles(optional = false): Decision {
  return { chooser: 0, kind: { ChooseRevealedRoles: {
    options: ["TAMER", "TAMER", "PURPLE"], optional,
    roles: [
      { label: label("Hand"), groups: [{ label: { Key: "tamer" }, eligible: [0, 1], min: 1, max: 1 }] },
      { label: label("Trash"), groups: [{ label: { Key: "purple" }, eligible: [0, 2], min: 1, max: 1 }] },
    ],
  } }, prompt: { source: "BT8-072", timing: "OnPlay", intent: "Choose", reveal_rest: "DeckBottom",
    revealed: ["TAMER", "TAMER", "PURPLE"].map((card, i) => ({ card, option_index: i, ordinal: i + 1 })),
  } };
}
it.each([
  ["en", "Remaining 3 → deck bottom", "Remaining 1 → deck bottom"],
  ["ja", "残り3枚 → デッキの下", "残り1枚 → デッキの下"],
  ["zh-Hant", "剩餘 3 張 → 卡組下面", "剩餘 1 張 → 卡組下面"],
  ["zh-Hans", "剩余 3 张 → 卡组最下方", "剩余 1 张 → 卡组最下方"],
])("%s shows exclusive physical copies, live counts, and the remaining destination", async (language, initialRemainder, finalRemainder) => {
  await i18n.changeLanguage(language); render(roles());
  expect(confirm().disabled).toBe(true);
  expect(buttons(0)[0].getAttribute("aria-label")).not.toBe(buttons(0)[1].getAttribute("aria-label"));
  expect(remainder().textContent).toContain(initialRemainder);
  click(buttons(0)[0]); expect(buttons(1)[0].disabled).toBe(true);
  click(buttons(0)[1]); expect(buttons(1)[0].disabled).toBe(false);
  expect(buttons(0)[0].getAttribute("aria-pressed")).toBe("false");
  click(buttons(1)[1]); expect(confirm().disabled).toBe(false);
  expect(remainder().textContent).toContain(finalRemainder);
  expect(remainder().querySelectorAll(".opt-ordinal")).toHaveLength(1);
  expect(remainder().querySelector(".opt-ordinal")?.textContent).toBe("1");
  expect([...host.querySelectorAll(".opt-group-need")].map(el => el.textContent)).toEqual(["1 / 1", "1 / 1"]);
  click(confirm()); expect(answer).toHaveBeenCalledExactlyOnceWith({ RoleIndices: [[1], [2]] });
});
it("allows declining the whole optional processing but rejects an incomplete partial selection", () => {
  render(roles(true)); expect(confirm().disabled).toBe(true);
  click(buttons(0)[0]); expect(confirm().disabled).toBe(true);
  click(host.querySelector<HTMLButtonElement>(".dlg-actions .btn-ghost")!);
  expect(answer).toHaveBeenCalledExactlyOnceWith({ RoleIndices: [[], []] });
});
it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s keeps a unique optional card and an explicit decline, preserving its original ordinal", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = { chooser: 0, kind: { ChooseCards: { options: ["OPTION"], min: 0, max: 1 } },
    prompt: { source: "BT6-065", timing: "OnDigivolve", intent: "Choose", label: label("Use"), reveal_rest: "Trash",
      revealed: [{ card: "OPTION", option_index: 0, ordinal: 2 }, { card: "OTHER", ordinal: 3 }],
    } };
  render(decision); expect(answer).not.toHaveBeenCalled();
  expect(confirm().disabled).toBe(true);
  expect(buttons(0)[0].querySelector(".opt-ordinal")?.textContent).toBe("2");
  click(buttons(0)[0]); expect(remainder().textContent).toContain(i18n.t("play.decision.remainderTrash", { count: 1 }));
  render(decision, true); expect(confirm().disabled).toBe(true);
  expect(host.querySelector<HTMLButtonElement>(".dlg-actions .btn-ghost")!.disabled).toBe(true);
  render(decision); click(host.querySelector<HTMLButtonElement>(".dlg-actions .btn-ghost")!);
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
});

it.each([false, true])("keeps fixed sum-capped actions with revealed=%s", async withReveal => {
  await i18n.changeLanguage("en");
  const decision: Decision = { chooser: 0, kind: { ChooseCardsSumCapped: {
    options: ["A", "B"], values: [3, 4], cap: 5,
  } }, prompt: { source: "EX9-053", timing: "OnPlay", intent: "Choose", reveal_rest: "DeckBottom",
    revealed: withReveal ? [{ card: "A", ordinal: 2, option_index: 0 }, { card: "B", ordinal: 4, option_index: 1 }] : [],
  } };
  render(decision);
  expect(confirm().disabled).toBe(true);
  expect(confirm().textContent).toBe(i18n.t("play.decision.confirm"));
  const picks = [...host.querySelectorAll<HTMLButtonElement>(".opts button.opt[aria-pressed]")]
    .filter(button => !remainder()?.contains(button));
  expect(picks).toHaveLength(2);
  click(picks[0]);
  expect(picks[1].disabled).toBe(true);
  expect(confirm().disabled).toBe(false);
  if (withReveal) {
    expect(remainder().querySelector(".opt-ordinal")?.textContent).toBe("4");
    expect(remainder().textContent).toContain(i18n.t("play.decision.remainderDeckBottom", { count: 1 }));
  }
  click(host.querySelector<HTMLButtonElement>(".dlg-actions .btn-ghost")!);
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s preserves original reveal ordinals when ordering remaining copies", async language => {
  await i18n.changeLanguage(language);
  const decision: Decision = { chooser: 0, kind: { OrderCards: {
    options: ["TAMER", "TAMER"], zones: ["Deck", "Deck"], locations: [null, null], selected: [0, 1],
    constraints: { eligible: [[0], [0]], capacities: [2], wildcards: [], conflicts: [], limits: [] },
  } }, prompt: { source: "BT8-072", timing: "OnPlay", intent: "Choose", reveal_rest: "DeckBottom",
    revealed: [{ card: "TAMER", ordinal: 3, option_index: 0 }, { card: "TAMER", ordinal: 4, option_index: 1 }],
  } };
  render(decision);
  const picks = host.querySelectorAll<HTMLButtonElement>("button[aria-pressed]");
  expect([...picks].map(p => p.querySelector(".opt-ordinal")?.textContent)).toEqual(["3", "4"]);
  click(picks[1]); click(picks[0]); click(confirm());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1, 0] });
});

it("keeps context-only reveal labels consistent with their original visible ordinals", () => {
  render({ chooser: 0, kind: "YesNo", prompt: { source: "TAMER", timing: "OnPlay", intent: "Choose",
    revealed: [{ card: "TAMER", ordinal: 3 }, { card: "TAMER", ordinal: 4 }],
  } });
  const tiles = host.querySelectorAll<HTMLButtonElement>("button.opt-art");
  expect([...tiles].map(tile => tile.getAttribute("aria-label"))).toEqual(["3. TAMER", "4. TAMER"]);
  expect([...tiles].map(tile => tile.querySelector(".opt-ordinal")?.textContent)).toEqual(["3", "4"]);
});

it.each([
  { min: 1, eligible: [0, 1], canDecline: false, overlap: false },
  { min: 1, eligible: [0, 1], canDecline: false, overlap: true },
  { min: 0, eligible: [0, 1], canDecline: true, overlap: false },
  { min: 0, eligible: [0, 1], canDecline: true, overlap: true },
  { min: 1, eligible: [], canDecline: true, overlap: false },
])("offers grouped decline only when the empty selection is legal: %j", ({ min, eligible, canDecline, overlap }) => {
  const decision: Decision = { chooser: 0, kind: { ChooseGrouped: {
    options: ["A", "B", "TAMER"], min_total: 0,
    groups: [
      { label: { Key: "digimon" }, eligible, min, max: 1 },
      { label: { Key: "tamer" }, eligible: overlap ? eligible : [], min, max: 1 },
    ],
  } }, prompt: { source: "ST17-11", timing: "Main", intent: "Choose", reveal_rest: "DeckBottom",
    revealed: ["A", "B", "TAMER"].map((card, i) => ({ card, option_index: i, ordinal: i + 1 })),
  } };
  render(decision);
  const decline = host.querySelector<HTMLButtonElement>(".dlg-actions .btn-ghost");
  expect(decline != null).toBe(canDecline);
  if (decline) { click(decline); expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] }); }
  else expect(confirm().disabled).toBe(true);
});

it.each([
  ["en", "Remaining 3 → deck top"], ["ja", "残り3枚 → デッキの上"],
  ["zh-Hant", "剩餘 3 張 → 卡組上面"], ["zh-Hans", "剩余 3 张 → 卡组最上方"],
])("%s names the top destination using the official area wording", async (language, expected) => {
  await i18n.changeLanguage(language);
  const decision = roles(); decision.prompt.reveal_rest = "DeckTop"; render(decision);
  expect(remainder().textContent).toContain(expected);
});

it("retains mandatory viewing completion when every role has no eligible cards", () => {
  const decision = roles();
  if (typeof decision.kind === "object" && "ChooseRevealedRoles" in decision.kind) {
    decision.kind.ChooseRevealedRoles.roles.forEach(role => role.groups.forEach(group => { group.eligible = []; }));
  }
  render(decision);
  expect(confirm().disabled).toBe(false);
  click(confirm());
  expect(answer).toHaveBeenCalledExactlyOnceWith({ RoleIndices: [[], []] });
});
