// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { Decision, PendingEffectView } from "../../types";
import { buildMockState, FALLBACK_CARDS } from "../../test/fixtures/battle";
import DecisionModal from "./DecisionModal";
import { buildIidTop } from "./format";

vi.mock("./CardImg", () => ({ default: () => null }));

const pickers = ["pending", "reaction"] as const;
const languages = ["en", "ja", "zh-Hant", "zh-Hans"] as const;
let host: HTMLDivElement;
let root: Root;
const answer = vi.fn();
beforeEach(() => {
  answer.mockClear();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); });

function scene(viewer = 0) {
  const state = buildMockState([], { ...FALLBACK_CARDS, A: { name: "Twin", card_type: "digimon", colors: ["purple"] } }, "board");
  const instance = (iid: number, card: string, suspended = false) => ({
    ...state.view.players[0].breeding[0], iid, suspended,
    stack: { Visible: { stack: [{ card, face_down: false }] } },
  });
  state.view.viewer = viewer;
  state.view.players[0].battle = [
    instance(9, "MOCK-TAMER"), instance(17, "A"),
    instance(10, "MOCK-OPTION"), instance(23, "A", true),
  ];
  state.view.players[0].breeding = [instance(31, "A")];
  return state;
}

function mount(picker: typeof pickers[number], state: ReturnType<typeof scene>, options: PendingEffectView[]) {
  const decision: Decision = {
    chooser: 0,
    kind: picker === "pending" ? { ChoosePendingEffect: { options } }
      : { ChooseReaction: { options: options.map(o => ({ ...o, label: { Keyword: "Decoy" } })) } },
    prompt: { source: null, timing: null, intent: "Choose" },
  };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={state.cards}
    view={state.view} iidTop={buildIidTop(state.view)} onAnswer={answer}
    disabled={false} resolving={false} />));
  return [...host.querySelectorAll<HTMLButtonElement>("button.pending-opt")];
}

it.each(pickers.flatMap(picker => languages.flatMap(language => [0, 1].map(viewer => ({ picker, language, viewer })))))
  ("$picker identifies same-card hosts in $language for viewer $viewer without changing wire order", async ({ picker, language, viewer }) => {
    await i18n.changeLanguage(language);
    const state = scene(viewer);
    const rows = mount(picker, state, [{ card: "A", iid: 23 }, { card: "A", iid: 17 }]);
    const side = viewer === 0 ? "you" : "opp";
    for (const [index, position] of [2, 1].entries()) {
      expect(rows[index].textContent).toContain(i18n.t(`play.decision.attackerLoc_${side}`, { zone: i18n.t("play.zone.battle"), pos: position }));
      expect(rows[index].querySelector(".pending-opt__name")?.textContent).toBe("Twin");
    }
    expect(rows[0].textContent).toContain(i18n.t("play.fieldEffects.suspended"));
    expect(rows[1].textContent).toContain(i18n.t("play.fieldEffects.unsuspended"));
    expect(rows[0].textContent).not.toContain("#23");
    flushSync(() => rows[1].click());
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Number: 1 });
  });

it.each(pickers)("%s locates Tamer, Option and breeding sources in their displayed lanes", async picker => {
  await i18n.changeLanguage("en");
  const state = scene();
  const rows = mount(picker, state, [
    { card: "MOCK-TAMER", iid: 9 }, { card: "MOCK-OPTION", iid: 10 }, { card: "A", iid: 31 },
  ]);
  for (const [index, zone] of ["tamer", "option", "breeding"].entries()) {
    expect(rows[index].textContent).toContain(i18n.t("play.decision.attackerLoc_you", { zone: i18n.t(`play.zone.${zone}`), pos: 1 }));
  }
});

it.each(pickers)("%s omits absent source positions and preserves authoritative copy notes", async picker => {
  await i18n.changeLanguage("en");
  const note = { en: "Second link copy", ja: "リンク2枚目", zh_hant: "連線卡2", zh_hans: "链接卡2" };
  const rows = mount(picker, scene(), [{ card: "A" }, { card: "A", iid: 999, copy_position: note }]);
  expect(rows[0].textContent).not.toMatch(/Battle|#999/);
  expect(rows[1].textContent).toContain(note.en);
  expect(rows[1].textContent).not.toMatch(/Battle|#999/);
});

it.each(pickers)("%s drops a departed host locator instead of guessing its same-card neighbor", async picker => {
  await i18n.changeLanguage("en");
  const state = scene();
  const options = [{ card: "A", iid: 23 }];
  expect(mount(picker, state, options)[0].textContent).toContain("#2");
  state.view.players[0].battle = state.view.players[0].battle.filter(i => i.iid !== 23);
  expect(mount(picker, state, options)[0].textContent).not.toContain("#1");
  expect(mount(picker, state, options)[0].textContent).not.toContain("#2");
});
