// @vitest-environment jsdom
// §15-7-2: "If the content of the optional processing conditions isn't executed, the processing
// after the conditions can't be executed." The engine says so with a second event pushed right
// under the activation of the SAME source card, and the player has to be able to read the pair as
// one story: "X resolves" / "X's cost never went through, so nothing after it happened".
//
// Two things are pinned here, because both are ways the player loses that story:
// (a) ORDER + TEXT in the log — the two lines adjacent, in that order, on the same card, with the
//     wording each language's official source gives;
// (b) the BOARD — the cost line gets its own spotlight, so the answer to "why did nothing happen?"
//     is not buried in a log panel that collapses long resolutions behind a click.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { TFunction } from "i18next";
import type { ClientEvent, PlayerView } from "../../types";
import { describeEvent, type CardMap } from "./format";
import { createPresentationPlanner, type PresentationCue } from "./presentationPlan";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import zhHant from "../../locales/zh-Hant.json";
import zhHans from "../../locales/zh-Hans.json";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) => translate(en, key, opts),
    i18n: { language: "en" },
  }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({ default: ({ text }: { text: string }) => text }));

import EventSpotlight from "./EventSpotlight";
import { PRESENTATION_IDLE_CAP_MS } from "./CutInLayer";

type Bundle = typeof en;

/** The real locale string with `{{...}}` filled in — the assertions are about the sentence the
 * player reads, so a key-echoing stub would test nothing about the wording. */
function translate(bundle: Bundle, key: string, opts?: Record<string, unknown>): string {
  const raw = key.split(".").reduce<unknown>((node, part) => (node as Record<string, unknown>)?.[part], bundle);
  const text = typeof raw === "string" ? raw : key;
  return text.replace(/{{(\w+)}}/g, (_m, name: string) => String(opts?.[name] ?? ""));
}

const tFor = (bundle: Bundle) =>
  ((key: string, opts?: Record<string, unknown>) => translate(bundle, key, opts)) as TFunction;

const cards = {
  "ST4-14": { number: "ST4-14", name: "Izzy Izumi", effect: "[Main] By suspending this Tamer, gain 1 memory." },
} as unknown as CardMap;

// The pair the engine emits when the "by suspending this Tamer" cost is barred: the activation,
// then the cost line, in that order (`payment_failure_processing_tests.rs` pins the same adjacency engine-side).
const PAIR: ClientEvent[] = [
  { EffectActivated: { source: { iid: 1, card: "ST4-14" }, owner: 0, timing: "Main" } } as unknown as ClientEvent,
  { ProcessingConditionUnmet: { source: { iid: 1, card: "ST4-14" }, owner: 0 } },
];

const lines = (bundle: Bundle) =>
  PAIR.map((ev) => describeEvent(ev, { cards, iidTop: new Map(), viewer: 0, t: tFor(bundle), lang: "en" }));

describe("the log reads the two lines as one story", () => {
  it("puts the cost line directly under its own activation, on the same card", () => {
    const [activation, unmet] = lines(en);
    expect(activation.text).toContain("Izzy Izumi");
    expect(unmet.text).toContain("Izzy Izumi");
    // Same thumbnail on both rows: the player's eye follows one card down the panel.
    expect(unmet.card).toBe(activation.card);
    expect(unmet.card).toBe("ST4-14");
    // Distinct sentences — a fallback that echoed the activation would read as "it resolved" twice.
    expect(unmet.text).not.toBe(activation.text);
  });

  it("says, in the rulebook's own words, that the cost went unpaid and the rest did not happen", () => {
    // §15-7-1 "text such as \"by X, Y\"" and §15-7-2's own sentence.
    const line = lines(en)[1].text;
    expect(line).toContain("optional processing condition");
    expect(line).toContain('"by X"');
    expect(line).toContain("can't be executed");
  });

  it("quotes the Japanese rulebook's §15-7-2 tail verbatim", () => {
    // 「任意処理条件の内容を実行しなければ、その条件より後の処理は全て実行できません。」
    expect(lines(ja)[1].text).toContain("任意処理条件");
    expect(lines(ja)[1].text).toContain("その条件より後の処理は全て実行できません");
  });

  it("uses the official Chinese verb for an effect that is not carried out", () => {
    // No official Chinese rulebook exists; both halves are built from printed card text. ja
    // 「発揮しない」 prints as zh-Hant 「無法發揮」 and zh-Hans 「无法发动」 (the ＜Delay＞ reminder,
    // among others), so that is the wording for "the processing after it can't be executed".
    expect(lines(zhHant)[1].text).toContain("無法發揮");
    expect(lines(zhHans)[1].text).toContain("无法发动");
    // 消耗值 / 费用 is the PRINTED play-or-digivolve cost field (docs/official-terms.md) — calling
    // a §15-7 processing condition by that name would name the wrong number.
    expect(lines(zhHant)[1].text).not.toContain("消耗值");
    expect(lines(zhHans)[1].text).not.toContain("费用");
  });

  it("names the card in every language", () => {
    for (const bundle of [en, ja, zhHant, zhHans]) {
      expect(lines(bundle)[1].text).toContain("Izzy Izumi");
    }
  });
});

describe("the board shows it too", () => {
  it("plans a spotlight of its own, after the activation's", () => {
    const cues = createPresentationPlanner().plan({
      events: PAIR,
      gated: false,
      viewer: 0,
      viewerOwnsIid: (iid) => iid === 1,
    });
    const spots = cues.filter((c): c is Extract<PresentationCue, { kind: "spotlight" }> => c.kind === "spotlight");
    expect(spots).toHaveLength(2);
    expect(spots[0].events.some((e) => "EffectActivated" in e)).toBe(true);
    expect(spots[1].events.some((e) => "ProcessingConditionUnmet" in e)).toBe(true);
    // The second waits on the first, so the two never overlap on screen.
    expect(spots[1].after).toContain(spots[0].id);
  });
});

describe("the spotlight itself", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    flushSync(() => root.unmount());
    host.remove();
  });

  const job = (events: ClientEvent[]): Extract<PresentationCue, { kind: "spotlight" }> =>
    ({ id: 1, kind: "spotlight", channel: "spotlight", after: [], events }) as unknown as Extract<
      PresentationCue,
      { kind: "spotlight" }
    >;

  it("lights the source card up with the sentence, tinted as the viewer's own effect", () => {
    const view = { viewer: 0 } as unknown as PlayerView;
    flushSync(() =>
      root.render(
        <EventSpotlight job={job([PAIR[1]])} onComplete={() => {}} cards={cards} view={view} />,
      ),
    );
    const caption = host.querySelector(".spot-cap")?.textContent ?? "";
    expect(caption).toContain("Izzy Izumi");
    expect(caption).toContain("optional processing condition");
    expect(host.querySelector(".spot--you")).not.toBeNull();
    // Name only: the card's own box was just read on the activation spotlight a beat earlier.
    expect(host.querySelector(".spot-card--rich")).toBeNull();
  });

  // frontend.md: a change to the presentation is accepted on a MEASURED sequence, and any wait it
  // introduces must be shorter than the renderer's own fuse (`PRESENTATION_IDLE_CAP_MS`, 9000ms).
  // This cue adds no wait of its own — it is a name-only spotlight, so it takes the short hold —
  // and the sample below is the sequence: panel up at once, panel down at the hold, board handed
  // back one beat later. (The full-app measurement needs the Rust backend to deal a real match.)
  it("holds for the short beat and hands the board back far inside the presentation cap", () => {
    vi.useFakeTimers();
    try {
      const view = { viewer: 0 } as unknown as PlayerView;
      const completed: number[] = [];
      let clock = 0;
      flushSync(() =>
        root.render(
          <EventSpotlight
            job={job([PAIR[1]])}
            onComplete={() => completed.push(clock)}
            cards={cards}
            view={view}
          />,
        ),
      );
      // 10ms ticks, the clock stamped at the END of each tick, so a transition is reported at the
      // millisecond its timer fired rather than at the next sample.
      const visible: { at: number; up: boolean }[] = [{ at: 0, up: !!host.querySelector(".spot") }];
      for (let i = 0; i < 200; i++) {
        clock += 10;
        flushSync(() => vi.advanceTimersByTime(10));
        const up = !!host.querySelector(".spot");
        if (up !== visible[visible.length - 1].up) visible.push({ at: clock, up });
      }
      expect(visible[0]).toEqual({ at: 0, up: true });
      // Down at the plain hold (1200ms), not the rich one (2000ms).
      expect(visible[1]).toEqual({ at: 1200, up: false });
      expect(visible).toHaveLength(2);
      // The board is released 260ms after the panel goes, so the card is seen at rest in between.
      expect(completed).toEqual([1460]);
      expect(completed[0]).toBeLessThan(PRESENTATION_IDLE_CAP_MS);
    } finally {
      vi.useRealTimers();
    }
  });

  it("tints the opponent's failed cost as theirs", () => {
    const view = { viewer: 1 } as unknown as PlayerView;
    flushSync(() =>
      root.render(
        <EventSpotlight job={job([PAIR[1]])} onComplete={() => {}} cards={cards} view={view} />,
      ),
    );
    expect(host.querySelector(".spot--opp")).not.toBeNull();
  });
});
