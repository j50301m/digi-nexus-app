// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { decisionHint, warningHint } from "./decisionHints";
import ChoiceConsequences from "./ChoiceConsequences";
import OptionCard from "./OptionCard";

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s opens details from the centered warning text without selecting the card", async language => {
  await i18n.changeLanguage(language);
  const host = document.createElement("div"); document.body.append(host);
  const root = createRoot(host);
  const select = vi.fn();
  const blocked = warningHint({ kind: { NoEffect: "PaidForNothing" }, option: 0, card: "A",
    blocked: { action: "EffectPlay", source: { card: "B", turn: "Always", controller: 1 } } }, i18n.t, {}, 0, false);
  const counter = decisionHint(i18n.t, "play.noEffect.ResolvesToNothingCounter");
  try {
    flushSync(() => root.render(<OptionCard o={{ value: 0, label: "A", noEffect: blocked, consequences: [decisionHint(i18n.t, "play.decision.materialOrderBlocked")] }}
      active={false} disabled cards={{}} t={i18n.t} onSelect={select} />));
    const pick = host.querySelector<HTMLButtonElement>(".opt-pick")!;
    const info = host.querySelector<HTMLButtonElement>(".hint-trigger")!;
    expect(pick.disabled).toBe(true);
    expect(info.disabled).toBe(false);
    expect(pick.contains(info)).toBe(false);
    expect(host.querySelectorAll(".hint-trigger")).toHaveLength(1);
    expect(host.querySelector(".hint-lines")).toBe(info);
    expect(info.textContent).not.toContain("ⓘ");
    expect(info.getAttribute("aria-describedby")).toBe(host.querySelector(".hint-popover")?.id);
    expect(info.closest(".decision-warning")).toBeNull();
    expect(host.querySelector(".hint-lines")?.textContent).toContain(blocked.text);
    expect(blocked.text).toBe(i18n.t("play.hints.paid", { result: i18n.t("play.hints.short.EffectPlay") }));
    const detail = host.querySelector(".hint-popover")!;
    expect(detail.querySelector("h1,h2,h3,header")).toBeNull();
    expect(detail.hasAttribute("aria-label")).toBe(false);
    expect(detail.textContent).toContain(i18n.t("play.hints.byOpponent", { card: "B", timing: i18n.t("play.noEffect.blocked.turn.Always"), result: i18n.t("play.noEffect.blocked.EffectPlay") }));
    expect(detail.textContent).toContain(i18n.t("play.decision.materialOrderBlocked"));
    expect(counter.text).toBe(i18n.t("play.hints.short.ResolvesToNothingCounter"));
    const show = vi.fn();
    const hide = vi.fn();
    host.querySelector<HTMLDivElement>(".hint-popover")!.showPopover = show;
    host.querySelector<HTMLDivElement>(".hint-popover")!.hidePopover = hide;
    flushSync(() => info.dispatchEvent(new MouseEvent("mouseover", { bubbles: true })));
    expect(show).toHaveBeenCalledOnce();
    flushSync(() => info.dispatchEvent(new MouseEvent("mouseout", { bubbles: true, relatedTarget: document.body })));
    expect(hide).toHaveBeenCalledOnce();
    flushSync(() => info.click());
    expect(show).toHaveBeenCalledTimes(2);
    expect(select).not.toHaveBeenCalled();
    expect(pick.getAttribute("aria-pressed")).toBe("false");
    expect(host.textContent).not.toMatch(/play\.(hints|noEffect)|undefined|\{\{/);
    flushSync(() => root.render(<ChoiceConsequences items={[decisionHint(i18n.t, "play.decision.cannotTrash")]} />));
    expect(host.querySelector(".hint-trigger")).toBeNull();
  } finally { flushSync(() => root.unmount()); host.remove(); }
});

it.each([0, 1])("uses the witness controller for viewer %i, including controller zero", viewer => {
  const warning = { kind: { NoEffect: "ResolvesToNothing" as const }, option: 0,
    blocked: { action: "EffectPlay" as const, source: { card: "B", turn: "Always" as const, controller: 0 } } };
  const hint = warningHint(warning, i18n.t, {}, viewer, false);
  expect(hint.detail).toBe(i18n.t(viewer === 0 ? "play.hints.byYou" : "play.hints.byOpponent", {
    card: "B", timing: i18n.t("play.noEffect.blocked.turn.Always"), result: i18n.t("play.noEffect.blocked.EffectPlay"),
  }));
});

it.each(["en", "ja", "zh-Hant", "zh-Hans"])("%s omits information controls that only repeat a short label", async language => {
  await i18n.changeLanguage(language);
  for (const key of ["noEffect.ResolvesToNothingCounter", "noEffect.PaidForNothing", "decision.takenOtherRole", "decision.zoneLimitReached", "decision.orderAdjusted"]) {
    expect(decisionHint(i18n.t, `play.${key}`).detail).toBeUndefined();
  }
});
