// @vitest-environment jsdom
import { useRef } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { afterEach, expect, it, vi } from "vitest";
import type { PlayerView } from "../../types";
import { InspectorBody, ModifierChips, useInspector, type InspectSubject } from "./CardInspector";
import CardImg from "./CardImg";
import { BattleHoverProvider, useBattleHover } from "./HoverDetail";
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from "../../test/fixtures/battle";
import i18n from "../../i18n";

vi.mock("../../hooks/useSettings", () => ({ useSettings: () => ({ settings: { battleHoverDetail: true } }) }));
afterEach(() => { vi.useRealTimers(); vi.unstubAllGlobals(); });

function fixture() {
  const view = buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, "board").view;
  view.players[0].battle[0].modifiers = [{ AddTrait: ["Three Musketeers", "三銃士", "三槍手", "三枪手"] }];
  return view;
}

function InspectorProbe({ view, initial }: { view: PlayerView; initial: InspectSubject }) {
  const inspector = useInspector(view);
  return <>
    <button onClick={() => inspector.open(initial)}>open</button>
    <button onClick={() => inspector.push({ kind: "card", number: "EX7-010" })}>under</button>
    <button disabled={!inspector.canBack} onClick={inspector.back}>back</button>
    {inspector.subject?.kind === "instance" && <output data-zone={inspector.subject.inBreeding ? "breeding" : "battle"}>
      <ModifierChips modifiers={inspector.subject.inst.modifiers} t={i18n.t} />
    </output>}
  </>;
}

it("an open inspector and its history follow the presented frame, breeding and departure", async () => {
  await i18n.changeLanguage("en");
  const initial = fixture();
  const subject: InspectSubject = { kind: "instance", inst: initial.players[0].battle[0] };
  const host = document.createElement("div");
  const root = createRoot(host);
  const render = (view: PlayerView) => flushSync(() => root.render(<InspectorProbe view={view} initial={subject} />));
  const click = (text: string) => flushSync(() => Array.from(host.querySelectorAll("button")).find((b) => b.textContent === text)!.click());
  try {
    render(initial); click("open");
    expect(host.textContent).toContain("Three Musketeers");
    const next = structuredClone(initial);
    next.turn = 1;
    next.players[0].battle[0].modifiers = [];
    render(next);
    expect(host.textContent).not.toContain("Three Musketeers");
    click("under");
    const breeding = structuredClone(next);
    breeding.players[0].breeding = [breeding.players[0].battle.shift()!];
    render(breeding); click("back");
    expect(host.querySelector("output")?.getAttribute("data-zone")).toBe("breeding");
    const gone = structuredClone(breeding);
    gone.players[0].breeding = [];
    render(gone);
    expect(host.querySelector("output")).toBeNull();
    // A departed history entry must not resurrect on a later render of an older frame.
    render(initial);
    expect(host.querySelector("output")).toBeNull();
  } finally { flushSync(() => root.unmount()); }
});

function HoverProbe({ subject }: { subject: InspectSubject }) {
  const hover = useBattleHover();
  const ref = useRef<HTMLButtonElement>(null);
  return <button ref={ref} onClick={() => ref.current && hover.onEnter(subject, ref.current)}>hover</button>;
}

it("a stationary hover reads the presented frame and closes immediately when its instance leaves", async () => {
  await i18n.changeLanguage("en");
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  vi.useFakeTimers();
  const initial = fixture();
  const subject: InspectSubject = { kind: "instance", inst: initial.players[0].battle[0] };
  const host = document.createElement("div");
  const root = createRoot(host);
  const render = (view: PlayerView) => flushSync(() => root.render(
    <BattleHoverProvider cards={FALLBACK_CARDS} view={view}><HoverProbe subject={subject} /></BattleHoverProvider>,
  ));
  try {
    render(initial);
    flushSync(() => host.querySelector("button")!.click());
    flushSync(() => vi.advanceTimersByTime(400));
    expect(host.querySelector('[role="tooltip"]')?.textContent).toContain("Three Musketeers");
    const next = structuredClone(initial);
    next.players[0].battle[0].modifiers = [];
    render(next);
    expect(host.querySelector('[role="tooltip"]')).not.toBeNull();
    expect(host.querySelector('[role="tooltip"]')?.textContent).not.toContain("Three Musketeers");
    const gone = structuredClone(next);
    gone.players[0].battle.shift();
    render(gone);
    expect(host.querySelector('[role="tooltip"]')).toBeNull();
    render(initial);
    expect(host.querySelector('[role="tooltip"]')).toBeNull();
  } finally { flushSync(() => root.unmount()); }
});


it("attack permission keeps its numeric limit and declaration-only restriction in all locales", async () => {
  const host = document.createElement("div");
  const root = createRoot(host);
  try {
    for (const [lang, permission, restriction] of [
      ["en", "Can attack unsuspended level 4 or lower Digimon", "Can only declare attacks against suspended Digimon"],
      ["ja", "Lv.4以下のアクティブ状態のデジモンにもアタックできる", "レスト状態のデジモンにのみアタック宣言できる"],
      ["zh-Hant", "可攻擊 Lv.4 以下活動狀態的數碼寶貝", "只能對休息中的數碼寶貝宣告攻擊"],
      ["zh-Hans", "可攻击等级不高于Lv.4的活跃状态数码宝贝", "只能对休息中的数码宝贝宣告攻击"],
    ]) {
      await i18n.changeLanguage(lang);
      flushSync(() => root.render(<ModifierChips modifiers={[{ AttackUnsuspendedLevelAtMost: 4 }, { Restrict: "OnlyAttackSuspended" }]} t={i18n.t} />));
      expect(host.textContent).toContain(permission);
      expect(host.textContent).toContain(restriction);
      expect(host.textContent).not.toContain("{{");
    }
  } finally {
    flushSync(() => root.unmount());
    await i18n.changeLanguage("en");
  }
});


it("gained effects are collapsed, show only referenced upper boxes, and follow the live source in all locales", async () => {
  const host = document.createElement("div");
  const root = createRoot(host);
  const donorNumber = FALLBACK_NUMS[1];
  const topNumber = FALLBACK_NUMS[0];
  const cards = {
    ...FALLBACK_CARDS,
    [donorNumber]: { ...FALLBACK_CARDS[donorNumber], name: "Donor", effect_texts: {
      upper: { heading: "[All Turns]", text: "[All Turns] ACQUIRED UPPER" },
      lower: { text: "EXCLUDED LOWER" },
    } },
  };
  const inst = fixture().players[0].battle[0];
  inst.stack = { Visible: { stack: [donorNumber, topNumber].map(card => ({ card, face_down: false })) } };
  inst.acquired_effects = [{ source: donorNumber, position: 1, copies: 2, effects: [{ card: donorNumber, id: "upper" }] }];
  try {
    for (const [lang, heading, position] of [
      ["en", "Gained effects", "Digivolution card 1"],
      ["ja", "得ている効果", "進化元 1"],
      ["zh-Hant", "取得的效果", "進化元 1"],
      ["zh-Hans", "获得的效果", "进化源 1"],
    ]) {
      await i18n.changeLanguage(lang);
      const render = () => flushSync(() => root.render(<InspectorBody subject={{ kind: "instance", inst }} cards={cards} actions={[]} describe={() => ""} disabled={false} interactive={true} onAct={() => {}} onInspect={() => {}} />));
      render();
      const details = host.querySelector<HTMLDetailsElement>("details.source-protection")!;
      expect(details.open).toBe(false);
      expect(host.textContent).toContain(heading);
      expect(details.querySelector("summary")?.textContent).toContain(`Donor · ${position}`);
      expect(details.querySelector("summary")?.textContent).toContain("×2");
      flushSync(() => details.querySelector("summary")!.click());
      expect(details.open).toBe(true);
      expect(details.querySelectorAll(".effect-box")).toHaveLength(1);
      expect(details.textContent).toContain("ACQUIRED UPPER");
      expect(details.textContent).not.toContain("EXCLUDED LOWER");
      expect(details.querySelectorAll(".effect-box__label")).toHaveLength(0);
      inst.acquired_effects = [];
      render();
      expect(host.querySelector("details.source-protection")).toBeNull();
      inst.acquired_effects = [{ source: donorNumber, position: 1, copies: 2, effects: [{ card: donorNumber, id: "upper" }] }];
    }
  } finally {
    flushSync(() => root.unmount());
    await i18n.changeLanguage("en");
  }
});

it("shows official Token art on the board and in the inspector without a catalog row", async () => {
  await i18n.changeLanguage("en");
  const number = "BT22-Familiar-Token";
  const inst = fixture().players[0].battle[0];
  inst.stack = { Visible: { stack: [{ card: number, face_down: false }] } };
  const host = document.createElement("div");
  const root = createRoot(host);
  try {
    flushSync(() => root.render(<>
      <CardImg number={number} cards={{}} />
      <InspectorBody subject={{ kind: "instance", inst }} cards={{}} actions={[]}
        describe={() => ""} disabled={false} interactive={true} onAct={() => {}} onInspect={() => {}} />
    </>));
    const images = [...host.querySelectorAll<HTMLImageElement>('img[alt="Familiar"]')];
    expect(images).toHaveLength(2);
    expect(images.every(image => image.src.endsWith("/images/cards/en/token_08.webp"))).toBe(true);
  } finally { flushSync(() => root.unmount()); }
});
