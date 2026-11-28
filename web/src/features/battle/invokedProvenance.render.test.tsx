// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Decision, MatchState, PlayerView } from "../../types";
import type { PresentationCue } from "./presentationPlan";
import { describeEvent, type CardMap } from "./format";
import { causeOf } from "./cause";

vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({
    t: (key: string, args?: Record<string, unknown>) => `${key}:${args?.card ?? ""}:${args?.host ?? ""}`,
    i18n: { language: "en" },
  }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: ({ text }: { text: string }) => text }));
vi.mock("./CardInspector", () => ({
  default: () => null,
  NO_LABEL: {},
  useInspector: () => ({ open: () => {}, close: () => {}, subject: null }),
}));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => null }));
vi.mock("../../hooks/usePrefersReducedMotion", () => ({ usePrefersReducedMotion: () => false }));

import DecisionModal from "./DecisionModal";
import EventSpotlight from "./EventSpotlight";

const cards = {
  "BT23-060": { number: "BT23-060", name: "Actor", effect: "[On Play] actor body" },
  "BT23-045": {
    number: "BT23-045", name: "Donor", effect_texts: { borrowed: { text: "borrowed body" } },
    effect: "[On Play] borrowed body\n[When Attacking] unrelated body",
    inherited_effect: "wrong inherited body",
  },
} as unknown as CardMap;
const view = {
  viewer: 0,
  players: [
    { hand: { Owned: [] }, battle: [], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
} as unknown as PlayerView;
const decision = {
  chooser: 0, kind: "YesNo",
  prompt: { source: "BT23-060", source_iid: 7, timing: "OnPlay", intent: "Choose", effect_ref: { card: "BT23-045", id: "borrowed" }, invoked_from: "BT23-045" },
} as unknown as Decision;
const activation = {
  source: { iid: 7, card: "BT23-060" }, owner: 0, timing: "OnPlay" as const,
  invoked_from: { card: "BT23-045" }, effect_ref: { card: "BT23-045", id: "borrowed" },
};
let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});
afterEach(() => {
  flushSync(() => root.unmount());
  host.remove();
});

it("keeps the actor while quoting the borrowed printed box in the decision and spotlight", () => {
  flushSync(() => root.render(<DecisionModal decision={decision} cards={cards} iidTop={new Map()} view={view}
    onAnswer={() => {}} disabled={false} resolving={false} />));
  expect(host.querySelector(".src-name")?.textContent).toBe("Actor");
  expect(host.querySelector(".src-eff")?.textContent).toContain("borrowed body");
  expect(host.textContent).toContain("play.decision.invokedFrom:Donor");
  expect(host.textContent).not.toContain("wrong inherited body");
  expect(host.textContent).not.toContain("play.inspect.inherited");
  const job = { id: 1, kind: "spotlight", channel: "spotlight", after: [], events: [{ EffectActivated: activation }] } as Extract<PresentationCue, { kind: "spotlight" }>;
  flushSync(() => root.render(<EventSpotlight job={job} cards={cards} view={view} onComplete={() => {}} />));
  expect(host.querySelector(".spot-cap")?.textContent).toContain("Actor");
  expect(host.querySelector(".spot-eff")?.textContent).toContain("borrowed body");
  expect(host.textContent).not.toContain("wrong inherited body");
});

it("uses the borrowed box for the event log and an events-blank opponent cause", () => {
  const t = ((key: string, args?: Record<string, unknown>) => `${key}:${args?.card ?? ""}:${args?.host ?? ""}`) as Parameters<typeof describeEvent>[1]["t"];
  const line = describeEvent({ EffectActivated: activation }, { cards, iidTop: new Map(), viewer: 0, t, lang: "en" });
  expect(line.card).toBe("BT23-060");
  expect(line.text).toContain("play.event.effectInvoked:Actor:Donor");
  expect(line.detail).toContain("borrowed body");
  const d = { ...decision, prompt: { ...decision.prompt, source: null, invoked_from: null,
    cause: "BT23-060", cause_owner: 1, cause_effect_ref: { card: "BT23-045", id: "borrowed" }, cause_timing: "OnPlay", cause_invoked_from: "BT23-045" } } as Decision;
  const cause = causeOf({ decision: d, events: [] } as unknown as MatchState);
  expect(cause?.card).toBe("BT23-060");
  flushSync(() => root.render(<DecisionModal decision={d} cards={cards} iidTop={new Map()} view={view}
    cause={cause} onAnswer={() => {}} disabled={false} resolving={false} />));
  expect(host.textContent).toContain("play.decision.causedByOpp:Actor");
  expect(host.textContent).toContain("play.decision.invokedFrom:Donor");
  expect(host.textContent).toContain("borrowed body");
  expect(host.textContent).not.toContain("wrong inherited body");
});

it("reads each current donor without retaining a previous same-card effect", () => {
  const derive = (donor?: string) => causeOf({ decision: { ...decision, prompt: {
    ...decision.prompt, cause: "BT23-060", cause_owner: 1, cause_effect_ref: { card: "BT23-045", id: "borrowed" }, cause_invoked_from: donor,
  } }, events: [] } as unknown as MatchState);
  let held = derive("BT23-045");
  expect(held?.invokedFrom).toBe("BT23-045");
  const causeDecision = { ...decision, prompt: { ...decision.prompt, source: null, invoked_from: null, cause_effect_ref: { card: "BT23-045", id: "borrowed" } } };
  flushSync(() => root.render(<DecisionModal decision={causeDecision} cards={cards} iidTop={new Map()} view={view}
    cause={held} onAnswer={() => {}} disabled={false} resolving={false} />));
  expect(host.textContent).toContain("play.decision.causedByOpp:Actor");
  expect(host.textContent).toContain("play.decision.invokedFrom:Donor");
  expect(host.textContent).toContain("borrowed body");
  held = derive();
  expect(held?.invokedFrom).toBeUndefined();
  held = derive("BT23-060");
  expect(held?.invokedFrom).toBe("BT23-060");
  expect(causeOf({ decision: null, events: [] } as unknown as MatchState)).toBeNull();
});
