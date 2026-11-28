// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import type { MatchState } from "../../types";
import type { MatchController } from "./controller";

vi.mock("react-router-dom", () => ({ Link: () => null }));
vi.mock("./BattleTable", () => ({ default: () => <div>Board</div>, handCountOf: () => 0 }));
vi.mock("./GameLog", () => ({ default: () => <div>Log</div> }));
vi.mock("./EventSpotlight", () => ({ default: () => null }));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("./CardInspector", () => ({ default: () => null, NO_LABEL: {}, useInspector: () => ({ open: () => {}, close: () => {}, subject: null }) }));
vi.mock("./HoverDetail", () => ({ BattleHoverProvider: ({ children }: { children: unknown }) => children, useBattleHover: () => ({ onEnter: () => {}, onLeave: () => {} }) }));
vi.mock("../../hooks/usePrefersReducedMotion", () => ({ usePrefersReducedMotion: () => true }));

import fixtures from "./fixtures/pending-card-text.json";
import MatchView from "./MatchView";
import DecisionModal from "./DecisionModal";

const languages = ["en", "ja", "zh-Hans", "zh-Hant"];
const samples = new Map(Object.entries(fixtures) as unknown as [string, MatchState][]);
let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
  vi.stubGlobal("matchMedia", () => ({ matches: true, addEventListener: () => {}, removeEventListener: () => {} }));
});
afterEach(() => { flushSync(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });
function controller(state: MatchState): MatchController {
  return { state, nonce: 1, log: { entries: [], cards: {} }, pending: false, inputError: null, onAct: () => {}, onAnswer: () => {} };
}
it.each(languages)("%s real pending popup shows one correct source label and a usable decline", async language => {
  await i18n.changeLanguage(language);
  const state = samples.get(language)!;
  flushSync(() => root.render(<MatchView controller={controller(state)} state={state} standalone />));
  const dialog = host.querySelector('[role="dialog"]')!;
  expect(dialog).not.toBeNull();
  const origin = state.cards["ST6-04"].effect_texts?.["on-play"].origin;
  const links = [...dialog.querySelectorAll("a")];
  if (language === "zh-Hant") {
    expect(dialog.textContent?.split(i18n.t("cardRevision.unofficialTranslation"))).toHaveLength(2);
    expect(links).toHaveLength(1);
    expect(links[0].getAttribute("href")).toBe(origin?.reference.source_url);
    expect(links[0].getAttribute("target")).toBe("_blank");
    expect(links[0].getAttribute("rel")).toContain("noreferrer");
  } else {
    expect(dialog.textContent).not.toContain(i18n.t("cardRevision.unofficialTranslation"));
    expect(links).toHaveLength(0);
  }
  const declined = [...dialog.querySelectorAll("button")].find(button => button.textContent === i18n.t("play.decision.decline"));
  expect(declined).toBeDefined();
});
it.each(languages)("%s source notice placement when a pending popup is open", async language => {
  await i18n.changeLanguage(language);
  const state = { ...samples.get(language)!, cards: {}, text_review_required: true };
  flushSync(() => root.render(<MatchView controller={controller(state)} state={state} standalone />));
  const warning = i18n.t("play.cardTextReviewRequired");
  const dialog = host.querySelector('[role="dialog"]')!;
  expect(dialog).not.toBeNull();
  expect(host.textContent).toContain(warning);
  expect(dialog.querySelector('[role="alert"]')?.textContent).toContain(warning);
  expect(host.querySelector(".dm-scrim")).not.toBeNull();
});
it.each(languages)("%s synthetic borrowed quotation keeps the donor source and actor identity", async language => {
  await i18n.changeLanguage(language);
  const sample = samples.get(language)!;
  const decision = { ...sample.decision!, prompt: { ...sample.decision!.prompt, source: "ST6-15", source_iid: undefined, invoked_from: "ST6-04" } };
  flushSync(() => root.render(<DecisionModal decision={decision} cards={sample.cards} iidTop={new Map()} view={sample.view} onAnswer={() => {}} disabled={false} resolving={false} />));
  expect(host.querySelector(".src-name")?.textContent).toBe(sample.cards["ST6-15"].name);
  expect(host.textContent).toContain(i18n.t("play.decision.invokedFrom", { card: sample.cards["ST6-04"].name }));
  expect(host.querySelector(".src-eff")?.textContent).toContain(sample.cards["ST6-04"].effect_texts!["on-play"].text);
  if (language === "zh-Hant") {
    expect(host.textContent?.split(i18n.t("cardRevision.unofficialTranslation"))).toHaveLength(2);
    expect(host.querySelector(".src-eff a")?.getAttribute("href")).toBe(sample.cards["ST6-04"].effect_texts!["on-play"].origin!.reference.source_url);
  } else {
    expect(host.textContent).not.toContain(i18n.t("cardRevision.unofficialTranslation"));
  }
});
