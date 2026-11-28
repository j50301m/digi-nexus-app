// @vitest-environment jsdom
// §4-3-5 (Comprehensive Rules): "A Digimon gains the link effects on its link card"; §4-3-3
// is the other relation — "the inherited effects of the digivolution cards placed under
// it". The engine carries both through one `inherited_from` channel plus a `link` flag, and
// `DecisionModal` reads that flag in THREE places: the source block above the question and the
// two option pickers. None of them was pinned — deleting every `link` branch in the file left
// all 195 battle tests green, while the player got a link box worded as a digivolution source
// with a BLANK detail (the link box is never in `inherited_effect`).
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Answer, Decision, PlayerView } from "../../types";
import type { CauseInfo } from "./cause";
import type { CardMap } from "./format";

vi.mock("react-i18next", () => ({
  Trans: () => null,
  useTranslation: () => ({
    // Echo key + card so a link line worded as an inherited one reads as the WRONG key.
    t: (k: string, o?: Record<string, unknown>) => (o?.card ? `${k}:${String(o.card)}` : k),
    i18n: { language: "en" },
  }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: ({ text }: { text: string }) => text }));
const inspect = vi.hoisted(() => vi.fn());
vi.mock("./CardInspector", () => ({
  default: () => null,
  NO_LABEL: {},
  useInspector: () => ({ open: inspect, close: () => {}, subject: null }),
}));
vi.mock("./useInspectGesture", () => ({ useInspectGesture: () => ({}) }));
vi.mock("./HoverDetail", () => ({ useBattleHover: () => null }));

import DecisionModal from "./DecisionModal";

const cards = {
  "BT24-071": { number: "BT24-071", name: "Host", effect: "[On Deletion] host box" },
  // A real link card: the `[Link Effect]` box is inside the PRINTED effect, never the inherited one.
  "BT24-036": {
    number: "BT24-036",
    name: "Link",
    effect_texts: { link: { text: "link box" }, granted: { text: "printed box" } },
    effect: "[On Deletion] printed box\n[Link Effect] [On Deletion] link box",
    inherited_effect: null,
  },
  // The BT22-075 shape: the `[Link Effect]` box holds a KEYWORD and repeats no timing tag, so
  // cropping the printed text by the causing box's timing drops the link box outright and hands
  // the player the card's OTHER box as the reason. 25 corpus rows print a link box this way.
  "BT22-075": {
    number: "BT22-075",
    name: "Keyword",
    effect_texts: { link: { text: "link keyword" }, main: { text: "printed box" } },
    effect: "[On Deletion] printed box\n[Link Effect] ＜Scapegoat＞ link keyword",
    inherited_effect: null,
  },
  "BT1-010": { number: "BT1-010", name: "Under", effect_texts: { inherited: { text: "inherited box" }, granted: { text: "printed" } }, effect: "printed", inherited_effect: "inherited box" },
} as unknown as CardMap;

const view = {
  viewer: 0,
  players: [
    { hand: { Owned: [] }, battle: [], breeding: [] },
    { hand: { Count: 0 }, battle: [], breeding: [] },
  ],
} as unknown as PlayerView;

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

function mount(decision: Decision, cause?: CauseInfo, onAnswer: (a: Answer) => void = () => {}) {
  flushSync(() =>
    root.render(
      <DecisionModal
        decision={decision}
        cards={cards}
        iidTop={new Map()}
        view={view}
        cause={cause}
        onAnswer={onAnswer}
        disabled={false}
        resolving={false}
      />,
    ),
  );
}

const decision = (kind: unknown, prompt: Record<string, unknown> = {}): Decision =>
  ({
    chooser: 0,
    kind,
    prompt: { source: "BT24-071", timing: "OnDeletion", intent: "Target", ...prompt },
  }) as unknown as Decision;

const linkOpt = { effect_ref: { card: "BT24-036", id: "link" }, card: "BT24-071", inherited_from: "BT24-036", link: true, timing: "OnDeletion" };
const underOpt = { effect_ref: { card: "BT1-010", id: "inherited" }, card: "BT24-071", inherited_from: "BT1-010", timing: "OnDeletion" };

it("keeps the chosen prevention box separate from the scheduling box that caused it", () => {
  const boundCards: CardMap = {
    ...cards,
    "BT24-071": { ...cards["BT24-071"], effect_texts: {
      protect: { heading: "[All Turns]", text: "Exact prevention cost" },
    } },
    "BT24-036": { ...cards["BT24-036"], effect_texts: {
      scheduled: { heading: "[On Play] [When Digivolving]", text: "Exact scheduling instruction" },
    } },
  };
  const d = decision("YesNo", {
    effect_ref: { card: "BT24-071", id: "protect" },
    cause: "BT24-036", cause_owner: 1,
    cause_effect_ref: { card: "BT24-036", id: "scheduled" },
  });
  flushSync(() => root.render(<DecisionModal decision={d} cards={boundCards} iidTop={new Map()} view={view}
    cause={{ card: "BT24-036", owner: 1 }} onAnswer={() => {}} disabled={false} resolving={false} />));
  expect(host.querySelector(".src-eff")?.textContent).toBe("Exact prevention cost");
  expect(host.querySelector(".src-timing")?.textContent).toBe("[All Turns]");
  expect(host.textContent).toContain("Exact scheduling instruction");
  expect(host.textContent).not.toContain("host box");
  expect(host.textContent).not.toContain("link box");
});

describe("DecisionModal names a [Link Effect]'s home and quotes its printed box", () => {
  it("words the SOURCE BLOCK as a link card and quotes the link card's printed effect", () => {
    mount(decision("YesNo", { inherited_from: "BT24-036", link: true, effect_ref: { card: "BT24-036", id: "link" } }));
    const body = host.textContent ?? "";
    expect(body).toContain("play.decision.linkedFrom:Link");
    expect(body).not.toContain("play.decision.inheritedFrom");
    expect(host.querySelector(".src-eff")?.textContent).toContain("link box");
  });

  it("words a §15-4-3 PICKER row as a link card and quotes the printed box", () => {
    mount(decision({ ChoosePendingEffect: { options: [linkOpt] } }));
    const sub = host.querySelector(".pending-opt__sub");
    expect(sub?.textContent).toBe("play.decision.linkedFrom:Link");
    expect(host.querySelector(".pending-opt__eff")?.textContent).toContain("link box");
  });

  it("words a REACTION-MENU row as a link card and quotes the printed box", () => {
    mount(decision({ ChooseReaction: { options: [{ ...linkOpt, label: { Effect: "OnDeletion" } }] } }));
    const sub = host.querySelector(".pending-opt__sub");
    expect(sub?.textContent).toBe("play.decision.linkedFrom:Link");
    expect(host.querySelector(".pending-opt__eff")?.textContent).toContain("link box");
  });

  // The FOURTH place: the cause note, which describes the OTHER side's box. Its relation flags
  // are the prompt's `cause_link` / `cause_inherited`, and neither the note's card name nor its
  // timing tag can tell BT24-036's two [On Deletion] boxes apart — only the quoted text can.
  it("quotes the LINK card's printed effect for a [Link Effect] cause, and says so", () => {
    mount(decision("YesNo", { cause_effect_ref: { card: "BT22-075", id: "link" } }), { card: "BT22-075", owner: 1, timing: "OnDeletion", link: true });
    const body = host.textContent ?? "";
    expect(body).toContain("link keyword");
    expect(body).toContain("play.decision.linkedFrom:Keyword");
  });

  it("keeps the printed cause distinct from its same-timing link effect", () => {
    mount(decision("YesNo", { cause_effect_ref: { card: "BT22-075", id: "main" } }), { card: "BT22-075", owner: 1, timing: "OnDeletion" });
    const body = host.textContent ?? "";
    expect(body).toContain("printed box");
    expect(body).not.toContain("link keyword");
    expect(body).not.toContain("play.decision.linkedFrom");
  });

  it("keeps an inherited cause on the digivolution card's inherited box", () => {
    mount(decision("YesNo", { cause_effect_ref: { card: "BT1-010", id: "inherited" } }), {
      card: "BT1-010",
      owner: 1,
      timing: "OnDeletion",
      inheritedFrom: "BT1-010",
    });
    const body = host.textContent ?? "";
    expect(body).toContain("inherited box");
    expect(body).not.toContain("play.decision.linkedFrom");
  });

  it("still words a digivolution source as inherited, in every one of the three places", () => {
    mount(decision("YesNo", { inherited_from: "BT1-010", effect_ref: { card: "BT1-010", id: "inherited" } }));
    expect(host.textContent).toContain("play.decision.inheritedFrom:Under");
    expect(host.querySelector(".src-eff")?.textContent).toBe("inherited box");

    mount(decision({ ChoosePendingEffect: { options: [underOpt] } }));
    expect(host.querySelector(".pending-opt__sub")?.textContent).toBe("play.decision.inheritedFrom:Under");
    expect(host.querySelector(".pending-opt__eff")?.textContent).toBe("inherited box");

    mount(decision({ ChooseReaction: { options: [{ ...underOpt, label: { Effect: "OnDeletion" } }] } }));
    expect(host.querySelector(".pending-opt__sub")?.textContent).toBe("play.decision.inheritedFrom:Under");
    expect(host.querySelector(".pending-opt__eff")?.textContent).toBe("inherited box");
  });
});


it.each(["ChoosePendingEffect", "ChooseReaction"])("%s distinguishes equal printed copies by their actual positions", (kind) => {
  const onAnswer = vi.fn();
  const options = [1, 3].map(n => ({
    ...underOpt,
    label: { Effect: "OnDeletion" },
    copy_position: { en: `Digivolution card ${n}`, ja: `進化元 ${n}`, zh_hant: `進化元 ${n}`, zh_hans: `进化源 ${n}` },
  }));
  mount(decision({ [kind]: { options } }), undefined, onAnswer);
  const rows = host.querySelectorAll<HTMLButtonElement>(".pending-opt");
  expect(rows[0].textContent).toContain("Digivolution card 1");
  expect(rows[1].textContent).toContain("Digivolution card 3");
  rows[1].click();
  expect(onAnswer).toHaveBeenCalledWith({ Number: 1 });
});


it.each(["ChoosePendingEffect", "ChooseReaction"])("%s shows the donor's printed box for absorbed effects", (kind) => {
  const option = { ...underOpt, effect_ref: { card: "BT1-010", id: "granted" }, granted: true, label: { Effect: "OnDeletion" } };
  mount(decision({ [kind]: { options: [option] } }));
  expect(host.querySelector(".pending-opt__sub")?.textContent).toBe("play.decision.pendingGrantedBy:Under");
  expect(host.querySelector(".pending-opt__eff")?.textContent).toBe("printed");
  expect(host.querySelector(".pending-opt__eff")?.textContent).not.toContain("inherited box");
});


it.each(["YesNo", "ChoosePendingEffect", "ChooseReaction"])("%s retains the inspected breeding location", (kind) => {
  const instance = {
    iid: 42, suspended: false, played_this_turn: true, effective_dp: 0,
    stack: { Visible: { stack: [{ card: "BT18-086", face_down: false }] } },
    links: { Visible: [] }, modifiers: [],
  };
  const localView = { ...view, players: [{ ...view.players[0], breeding: [instance] }, view.players[1]] } as PlayerView;
  const option = { card: "BT18-086", iid: 42, timing: "WouldLeave", label: { Effect: "WouldLeave" } };
  const prompt = decision(kind === "YesNo" ? "YesNo" : { [kind]: { options: [option] } }, { source: "BT18-086", source_iid: 42 });
  flushSync(() => root.render(<DecisionModal decision={prompt} cards={cards} iidTop={new Map([[42, "BT18-086"]])} view={localView} onAnswer={() => {}} disabled={false} resolving={false} />));
  inspect.mockClear();
  host.querySelector<HTMLElement>(kind === "YesNo" ? ".src-thumb" : ".pending-opt__info")?.click();
  expect(inspect).toHaveBeenCalledWith(expect.objectContaining({ kind: "instance", inBreeding: true }));
});

it.each([null, 0, 1])("shows a granted pick's donor and only one copy of its effect (owner %s)", (owner) => {
  const ref = { card: "BT24-036", id: "granted" };
  const boundCards: CardMap = {
    ...cards,
    "BT24-036": { ...cards["BT24-036"], effect_texts: {
      granted: { heading: "[End of Your Turn]", text: "Delete 1 of your Digimon." },
    } },
  };
  const d = decision("YesNo", { effect_ref: ref, cause_effect_ref: ref });
  flushSync(() => root.render(<DecisionModal decision={d} cards={boundCards} iidTop={new Map()} view={view}
    cause={{ card: ref.card, owner, granted: true, timing: "EndOfYourTurn" }}
    onAnswer={() => {}} disabled={false} resolving={false} />));
  expect(host.textContent?.match(/Delete 1 of your Digimon\./g)).toHaveLength(1);
  const provenance = `play.decision.pendingGrantedBy${owner == null ? "" : owner === 0 ? "You" : "Opp"}:Link`;
  expect(host.querySelector(".src-body")?.textContent).toContain(provenance);
  expect(host.textContent?.split(provenance)).toHaveLength(2);
  const donorButton = [...host.querySelectorAll<HTMLButtonElement>(".src-body button")]
    .find((button) => button.textContent === provenance);
  inspect.mockClear();
  donorButton?.click();
  expect(inspect).toHaveBeenCalledWith(expect.objectContaining({ kind: "card", number: ref.card }));
  expect(host.textContent).not.toContain("play.event.timingTag");
});
