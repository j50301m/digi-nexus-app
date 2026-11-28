// @vitest-environment jsdom
import { StrictMode } from "react";
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Decision, PlayerView, RevealedView } from "../../types";
import type { CardMap } from "./format";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";

vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({
    t: (key: string, args?: Record<string, unknown>) =>
      `${key}${args?.position ? ` ${args.position}` : ""}`,
    i18n: { language: "en" },
  }),
}));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));
import DecisionModal from "./DecisionModal";

const cards = {
  A: { image_path: "cards/A.png", number: "A", name: "Duplicate", colors: [], effect: "Full main text", inherited_effect: "Full inherited text", security_effect: "Full security text" },
  B: { number: "B", name: "Other", colors: [], effect: "Ineligible full main text", inherited_effect: "Ineligible inherited text", security_effect: "Ineligible security text" },
} as unknown as CardMap;
const view = {
  viewer: 0, players: [
    { hand: { Owned: [] }, battle: [], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
} as unknown as PlayerView;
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
function render(entries: RevealedView[], options: string[], override: Partial<Decision> = {}, disabled = false) {
  const decision: Decision = {
    chooser: 0,
    kind: { ChooseCards: { options, min: 0, max: options.length ? 1 : 0 } },
    prompt: { source: null, timing: null, intent: { Search: "Security" }, inspection: { zone: "Security", cards: entries } },
    ...override,
  };
  flushSync(() => root.render(<StrictMode><DecisionModal decision={decision} cards={cards} iidTop={new Map()} view={view} onAnswer={answer} disabled={disabled} resolving={false} /></StrictMode>));
}
function button(key: string): HTMLButtonElement {
  const found = [...host.querySelectorAll("button")].find(b => b.textContent === key || b.getAttribute("aria-label") === key);
  expect(found, key).toBeDefined();
  return found!;
}
function click(key: string) { flushSync(() => button(key).click()); }
const key = (s: string) => `play.decision.inspection${s[0].toUpperCase()}${s.slice(1)}`;

describe("private card inspection in the decision modal", () => {
  it("keeps zero candidates open until viewing is complete", () => {
    render([{ card: "A" }, { card: "B" }], [], {
      prompt: { source: null, timing: null, intent: { Search: "Security" },
        label: { en: "Choose the evolution target", ja: "", zh_hant: "", zh_hans: "" },
        inspection: { zone: "Security", cards: [{ card: "A" }, { card: "B" }] } },
    });
    expect(host.querySelector("#decision-title")?.textContent).toBe(key("title"));
    expect(host.textContent).not.toContain("Choose the evolution target");
    expect(answer).not.toHaveBeenCalled();
    expect(host.querySelectorAll('[aria-pressed]')).toHaveLength(0);
    button(key("inspect") + " 1"); button(key("inspect") + " 2");
    click(key("done"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
  it.each(["Security", "EggDeck"] as const)("keeps a pure %s inspection open until acknowledged", (zone) => {
    render([], [], {
      prompt: { source: null, timing: null, intent: { Search: zone },
        inspection: { zone, cards: [{ card: "A" }] } },
    });
    expect(host.querySelector("#decision-title")?.textContent).toBe(key("title"));
    expect(host.querySelectorAll('[aria-pressed]')).toHaveLength(0);
    expect(host.textContent).not.toContain(key("ineligible"));
    expect(host.textContent).not.toContain(key("noCandidates"));
    click(key("inspect") + " 1");
    expect(host.querySelector('.inspector')?.textContent).toContain("Full main text");
    click("play.inspect.close");
    expect(answer).not.toHaveBeenCalled();
    click(key("done"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
  it("shows a failed search only when the engine marked the inspected cards unavailable", () => {
    render([{ card: "A", unavailable: true }, { card: "B", unavailable: true }], []);
    expect(host.textContent).toContain(key("ineligible"));
    expect(host.textContent).toContain(key("noCandidates"));
    expect(answer).not.toHaveBeenCalled();
    click(key("done"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
  it("does not select or submit the sole candidate automatically", () => {
    render([{ card: "A", option_index: 0 }], ["A"]);
    expect(button("1. Duplicate").getAttribute("aria-pressed")).toBe("false");
    expect(button(key("confirm")).disabled).toBe(true);
    expect(answer).not.toHaveBeenCalled();
  });
  it("allows declining even with a sole candidate", () => {
    render([{ card: "A", option_index: 0 }], ["A"]);
    click(key("decline"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
  it("submits only after selection and explicit confirmation", () => {
    render([{ card: "A", option_index: 0 }], ["A"]);
    const tile = button("1. Duplicate");
    expect(tile.classList.contains("opt")).toBe(true);
    expect(tile.querySelector(".opt-art img")).not.toBeNull();
    expect(host.textContent).not.toContain(key("selectCard"));
    click("1. Duplicate");
    expect(tile.classList.contains("is-sel")).toBe(true);
    expect(tile.querySelector(".opt-check")?.textContent).toBe("✓");
    expect(answer).not.toHaveBeenCalled();
    expect(button(key("confirm")).disabled).toBe(false);
    click(key("confirm"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
  });
  it("uses option indices for duplicate copies even when display order differs", () => {
    render([{ card: "A", option_index: 1 }, { card: "A" }, { card: "A", option_index: 0 }], ["A", "A"]);
    expect(host.querySelectorAll('[aria-pressed]')).toHaveLength(2);
    click("3. Duplicate");
    click("1. Duplicate");
    expect(button("3. Duplicate").getAttribute("aria-pressed")).toBe("false");
    click(key("confirm"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1] });
  });
  it("opens the full existing inspector for ineligible and unselected cards", () => {
    render([{ card: "A", option_index: 0 }, { card: "B" }], ["A"]);
    click(key("inspect") + " 2");
    for (const text of ["Ineligible full main text", "Ineligible inherited text", "Ineligible security text"]) expect(host.textContent).toContain(text);
    click("play.inspect.close");
    click(key("inspect") + " 1");
    expect(host.textContent).toContain("Full main text");
    click("play.inspect.close");
    expect(button(key("confirm")).disabled).toBe(true);
    expect(answer).not.toHaveBeenCalled();
  });
  it("focuses and traps full details, blocks the decision, and restores each trigger", () => {
    render([{ card: "A" }, { card: "B" }], []);
    const decision = host.querySelector<HTMLElement>('.dm')!;
    for (const position of [1, 2]) {
      const trigger = button(key("inspect") + ` ${position}`);
      trigger.focus();
      click(key("inspect") + ` ${position}`);
      const close = button("play.inspect.close");
      const detail = close.closest('[role="dialog"]')!;
      expect(document.activeElement).toBe(close);
      expect(decision.closest('[inert]')).not.toBeNull();
      expect(button(key("done")).disabled).toBe(true);
      click(key("done"));
      expect(answer).not.toHaveBeenCalled();
      const last = position === 1 ? detail.querySelector<HTMLElement>('.zoom-box')! : close;
      last.focus();
      expect(press("Tab").defaultPrevented).toBe(true);
      expect(document.activeElement).toBe(close);
      expect(press("Tab", true).defaultPrevented).toBe(true);
      expect(document.activeElement).toBe(last);
      press("Escape");
      expect(host.querySelector('.inspector')).toBeNull();
      expect(document.activeElement).toBe(trigger);
      expect(decision.closest('[inert]')).toBeNull();
      click(key("inspect") + ` ${position}`);
      click("play.inspect.close");
      expect(document.activeElement).toBe(trigger);
    }
    const first = button("play.decision.viewArea");
    button(key("done")).focus();
    expect(press("Tab").defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(first);
    press("Tab", true);
    expect(document.activeElement).toBe(button(key("done")));
    click(key("done"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
  it.each(["body", "another control"])("restores the clicked inspection trigger when focus began on %s", (initialFocus) => {
    render([{ card: "A" }, { card: "B" }, { card: "B" }], []);
    if (initialFocus === "another control") button("play.decision.viewArea").focus();
    else expect(document.activeElement).toBe(document.body);
    const trigger = button(key("inspect") + " 3");
    // AX activation and some browsers' pointer clicks do not focus the clicked button.
    click(key("inspect") + " 3");
    expect(document.activeElement).toBe(button("play.inspect.close"));
    press("Escape");
    expect(document.activeElement).toBe(trigger);
    expect(answer).not.toHaveBeenCalled();
  });
  it("retains the invoker across StrictMode effects while the decision is inert", () => {
    const nativeFocus = HTMLElement.prototype.focus;
    // Match the browser's inert focus rule that jsdom does not implement.
    const focus = vi.spyOn(HTMLElement.prototype, "focus").mockImplementation(function (this: HTMLElement, options) {
      if (!this.closest("[inert]")) nativeFocus.call(this, options);
    });
    try {
      render([{ card: "B" }], []);
      const trigger = button(key("inspect") + " 1");
      trigger.focus();
      click(key("inspect") + " 1");
      expect(document.activeElement).toBe(button("play.inspect.close"));
      press("Escape");
      expect(document.activeElement).toBe(trigger);
      expect(answer).not.toHaveBeenCalled();
    } finally {
      focus.mockRestore();
    }
  });
  it("keeps nested image keyboard focus and closes only the top layer", () => {
    render([{ card: "A" }], []);
    const trigger = button(key("inspect") + " 1");
    trigger.focus();
    click(key("inspect") + " 1");
    const image = host.querySelector<HTMLElement>('.zoom-box')!;
    image.focus();
    press("Enter");
    const close = button("detail.close");
    expect(document.activeElement).toBe(close);
    for (const shift of [false, true]) {
      expect(press("Tab", shift).defaultPrevented).toBe(true);
      expect(document.activeElement).toBe(close);
    }
    press("Escape");
    expect(host.querySelector('.lightbox')).toBeNull();
    expect(host.querySelector('.inspector')).not.toBeNull();
    expect(document.activeElement).toBe(image);
    press(" ");
    click("detail.close");
    expect(document.activeElement).toBe(image);
    press("Escape");
    expect(document.activeElement).toBe(trigger);
    expect(answer).not.toHaveBeenCalled();
  });
  it("releases the decision trap while viewing the board", () => {
    render([{ card: "B" }], []);
    click("play.decision.viewArea");
    const back = button("← play.decision.backToDecision");
    back.focus();
    expect(press("Tab").defaultPrevented).toBe(false);
    expect(document.activeElement).toBe(back);
    click("← play.decision.backToDecision");
    button(key("done")).focus();
    expect(press("Tab").defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(button("play.decision.viewArea"));
  });
  it("does not render private inspection for another chooser", () => {
    render([{ card: "B" }], [], { chooser: 1 });
    expect(host.textContent).not.toContain(key("title"));
    expect(host.textContent).not.toContain("Other");
  });
  it("keeps selection and answers disabled during submission", () => {
    render([{ card: "A", option_index: 0 }], ["A"], {}, true);
    click("1. Duplicate"); click(key("decline")); click(key("confirm"));
    expect(answer).not.toHaveBeenCalled();
    expect(button("1. Duplicate").getAttribute("aria-pressed")).toBe("false");
  });
  it("does not infer inspection from public cards or rules text", () => {
    for (const inspection of [undefined, null]) {
      render([], ["A"], { prompt: { source: null, timing: null, intent: { Search: "Security" },
        label: { en: "Look privately at security", ja: "", zh_hant: "", zh_hans: "" },
        inspection, revealed: [{ card: "A", option_index: 0 }],
      } });
      expect(host.textContent).not.toContain(key("title"));
      expect(host.textContent).toContain("Duplicate");
    }
  });
  it("does not apply the optional-add contract to a mandatory ChooseCards", () => {
    render([{ card: "A", option_index: 0 }], ["A"], {
      kind: { ChooseCards: { options: ["A"], min: 1, max: 1 } },
    });
    expectReadOnlyGallery(1);
    expect(button("play.decision.confirm").disabled).toBe(true);
    selectOption(0);
    click("play.decision.confirm");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
  });
  it.each([true, false])("shows private inspection alongside YesNo and preserves Bool %s", (accepted) => {
    render([{ card: "A", option_index: 0 }, { card: "B" }], [], { kind: "YesNo" });
    expectReadOnlyGallery(2);
    inspectIneligible();
    click(accepted ? "play.decision.yes" : "play.decision.no");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Bool: accepted });
  });
  it("keeps the original min/max and selection order beside the full read-only gallery", () => {
    render([{ card: "A", option_index: 0 }, { card: "B" }, { card: "A", option_index: 1 }], [], {
      kind: { ChooseCards: { options: ["A", "A", "A"], min: 2, max: 2 } },
    });
    expectReadOnlyGallery(3);
    expect(button("play.decision.confirm").disabled).toBe(true);
    selectOption(1);
    expect(button("play.decision.confirm").disabled).toBe(true);
    inspectIneligible();
    expect(host.querySelectorAll('[aria-pressed="true"]')).toHaveLength(1);
    selectOption(0);
    expect(button("play.decision.confirm").disabled).toBe(false);
    selectOption(2);
    expect(host.querySelectorAll('[aria-pressed="true"]')).toHaveLength(2);
    click("play.decision.confirm");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [1, 0] });
  });
  it("keeps sum-cap controls and does not omit inspected cards outside its options", () => {
    render([{ card: "A", option_index: 0 }, { card: "B" }, { card: "A", option_index: 1 }], [], {
      kind: { ChooseCardsSumCapped: { options: ["A", "A"], values: [3, 4], cap: 6 } },
    });
    expectReadOnlyGallery(3);
    expect(host.textContent).toContain("play.decision.sumCapPlayCost");
    selectOption(0);
    const second = host.querySelectorAll<HTMLButtonElement>('.opt[aria-pressed]')[1];
    expect(second.disabled).toBe(true);
    selectOption(1);
    inspectIneligible();
    expect(host.querySelectorAll('[aria-pressed="true"]')).toHaveLength(1);
    click("play.decision.confirm");
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
  });
  it.each(["ArtsDigivolve", "Choose"] as const)("uses one optional-selection gallery for %s without inferring an action", (intent) => {
    render([], [], {
      kind: { ChooseCards: { options: ["A"], min: 0, max: 1 } },
      prompt: {
        source: null, timing: null, intent,
        label: { en: "Apply the authored action to one card?", ja: "", zh_hant: "", zh_hans: "" },
        inspection: { zone: "Security", cards: [{ card: "A", option_index: 0 }, { card: "B" }] },
      },
    });
    expect(host.querySelectorAll(`section[aria-label="${key("title")}"]`)).toHaveLength(1);
    expect(host.textContent).toContain("Apply the authored action to one card?");
    expect(host.querySelectorAll('[aria-pressed]')).toHaveLength(1);
    expect(button("1. Duplicate").getAttribute("aria-pressed")).toBe("false");
    expect(button(key("confirm")).disabled).toBe(true);
    click("1. Duplicate");
    expect(answer).not.toHaveBeenCalled();
    inspectIneligible();
    expect(button("1. Duplicate").getAttribute("aria-pressed")).toBe("true");
    click(key("confirm"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [0] });
  });
  it.each([
    [en, "Select", "Select none"],
    [ja, "選択", "選択しない"],
    [zhHant, "選取", "不選取"],
    [zhHans, "选择", "不选择"],
  ])("uses neutral selection wording in every locale", (locale, confirm, decline) => {
    expect(locale.play.decision.inspectionConfirm).toBe(confirm);
    expect(locale.play.decision.inspectionDecline).toBe(decline);
    expect(locale.play.decision).not.toHaveProperty("inspectionHint");
  });
  it("keeps malformed indices inspectable but never selectable", () => {
    render([{ card: "A", option_index: -1 }, { card: "B", option_index: 1 }, { card: "A", option_index: 0.5 }], ["A"]);
    expect(host.querySelectorAll('[aria-pressed]')).toHaveLength(0);
    expect(button(key("confirm")).disabled).toBe(true);
    click(key("inspect") + " 2");
    expect(host.textContent).toContain("Ineligible full main text");
    expect(answer).not.toHaveBeenCalled();
  });
  it("requires completion even when the delivered card list is empty", () => {
    render([], []);
    expect(answer).not.toHaveBeenCalled();
    click(key("done"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
  it("allows deselection and decline after selecting", () => {
    render([{ card: "A", option_index: 0 }], ["A"]);
    click("1. Duplicate"); click("1. Duplicate");
    expect(button(key("confirm")).disabled).toBe(true);
    click("1. Duplicate"); click(key("decline"));
    expect(answer).toHaveBeenCalledExactlyOnceWith({ Indices: [] });
  });
});

// jsdom does not perform native Tab navigation; exercise the trap's boundary events directly.
function press(key: string, shiftKey = false) {
  const event = new KeyboardEvent("keydown", { key, shiftKey, bubbles: true, cancelable: true });
  flushSync(() => document.activeElement!.dispatchEvent(event));
  return event;
}

function expectReadOnlyGallery(count: number) {
  const gallery = host.querySelector(`section[aria-label="${key("title")}"]`);
  expect(gallery).not.toBeNull();
  expect(gallery!.querySelectorAll("button")).toHaveLength(count);
  expect(gallery!.querySelectorAll("[aria-pressed]")).toHaveLength(0);
  for (const label of ["ineligible", "noCandidates", "confirm", "decline", "done"]) {
    expect(gallery!.textContent).not.toContain(key(label));
  }
  expect(answer).not.toHaveBeenCalled();
}
function selectOption(index: number) {
  flushSync(() => host.querySelectorAll<HTMLButtonElement>('.opt[aria-pressed]')[index].click());
}
function inspectIneligible() {
  const trigger = button(key("inspect") + " 2");
  trigger.focus();
  click(key("inspect") + " 2");
  for (const text of ["Ineligible full main text", "Ineligible inherited text", "Ineligible security text"]) {
    expect(host.querySelector('.inspector')!.textContent).toContain(text);
  }
  expect(document.activeElement).toBe(button("play.inspect.close"));
  for (const control of host.querySelectorAll<HTMLButtonElement>('.dm .dlg-actions button')) {
    expect(control.disabled).toBe(true);
    flushSync(() => control.click());
  }
  expect(answer).not.toHaveBeenCalled();
  press("Escape");
  expect(document.activeElement).toBe(trigger);
}
