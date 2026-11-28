// @vitest-environment jsdom
// The "Deleted: …" line under the spotlight used to pick its separator by an inline language
// test (", " for en, 「、」 for the rest) — a second copy of a rule the locale files already
// state. Mounted for real: the join sits in the render, and the defect is what reaches the screen.
import { flushSync } from "react-dom";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ClientEvent, PlayerView } from "../../types";
import type { PresentationCue } from "./presentationPlan";
import type { CardMap } from "./format";

// With no resources loaded `t` returns the key; the interpolation values are appended so the
// assertion reads which names the line joined, and with what.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) =>
      opts ? `${key}(${Object.entries(opts).map(([k, v]) => `${k}=${String(v)}`).join(",")})` : key,
    i18n: { language: "en" },
  }),
}));
vi.mock("./CardImg", () => ({ default: () => null }));
vi.mock("../../components/EffectText", () => ({
  default: ({ text }: { text: string }) => text,
}));

import EventSpotlight from "./EventSpotlight";

const cards = {
  "BT24-071": { number: "BT24-071", name: "Host", effect: "[On Deletion] host box" },
  "ST1-03": { number: "ST1-03", name: "Agumon", effect: "" },
  "ST1-04": { number: "ST1-04", name: "Gabumon", effect: "" },
} as unknown as CardMap;

const view = { viewer: 0 } as unknown as PlayerView;

const job = (events: unknown[]): Extract<PresentationCue, { kind: "spotlight" }> =>
  ({
    id: 1,
    kind: "spotlight",
    channel: "spotlight",
    after: [],
    events: events as ClientEvent[],
  }) as unknown as Extract<PresentationCue, { kind: "spotlight" }>;

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  // jsdom ships no matchMedia; `false` keeps the popup on its normal (non-reduced) path, which
  // is the one that renders anything at all.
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
  vi.useRealTimers();
});

describe("the spotlight's deleted-cards line", () => {
  it("joins the names with the UI language's list separator", () => {
    const events = [
      { EffectActivated: { source: { iid: 7, card: "BT24-071" }, owner: 0, timing: "OnDeletion" } },
      { Deleted: { card: { iid: 1, card: "ST1-03" }, cause: "Effect" } },
      { Deleted: { card: { iid: 2, card: "ST1-04" }, cause: "Effect" } },
    ];
    flushSync(() => root.render(<EventSpotlight job={job(events)} onComplete={() => {}} cards={cards} view={view} />));
    const line = [...host.querySelectorAll(".spot-kill")].find((el) => el.textContent?.startsWith("play.spotlight.deleted"));
    expect(line?.textContent).toBe("play.spotlight.deleted(names=Agumoncommon.listSeparatorGabumon)");
  });
});

describe("effect provenance", () => {
  it.each([
    ["granted", "pendingGrantedBy"],
    ["link", "linkedFrom"],
    ["inherited", "inheritedFrom"],
    ["invoked", "invokedFrom"],
  ])("identifies the donor of a %s effect while keeping its host", (kind, label) => {
    const boundCards: CardMap = {
      ...cards,
      "ST1-03": { ...cards["ST1-03"], effect_texts: { granted: { text: "Delete this Digimon." } } },
    };
    const event: ClientEvent = {
      EffectActivated: {
        source: { iid: 7, card: "BT24-071" },
        owner: 0,
        timing: "EndOfYourTurn",
        effect_ref: { card: "ST1-03", id: "granted" },
        inherited_from: kind === "invoked" ? null : { card: "ST1-03" },
        invoked_from: kind === "invoked" ? { card: "ST1-03" } : null,
        granted: kind === "granted",
        link: kind === "link",
      },
    };
    flushSync(() => root.render(<EventSpotlight job={job([event])} onComplete={() => {}} cards={boundCards} view={view} />));
    expect(host.textContent).toContain("play.spotlight.effect(card=Host)");
    expect(host.textContent).toContain(`play.decision.${label}(card=Agumon)`);
    expect(host.textContent).toContain("Delete this Digimon.");
  });
});

describe("exact effect references", () => {
  it("revalidates a visible quote without restarting the cue or its original hold", () => {
    vi.useFakeTimers();
    const event: ClientEvent = { EffectActivated: { owner: 0, source: { card: "ST1-03", iid: 1 }, timing: "Main", effect_ref: { card: "ST1-03", id: "quote" } } };
    const cue = job([event]);
    const complete = vi.fn();
    const old: CardMap = { ...cards, "ST1-03": { ...cards["ST1-03"], effect_texts: { quote: { text: "Stale translated quote" } } } };
    flushSync(() => root.render(<EventSpotlight job={cue} onComplete={complete} cards={old} view={view} />));
    expect(host.textContent).toContain("Stale translated quote");
    flushSync(() => vi.advanceTimersByTime(500));
    flushSync(() => root.render(<EventSpotlight job={cue} onComplete={complete} cards={{}} view={view} />));
    expect(host.textContent).not.toContain("Stale translated quote");
    const reviewed = { ...old, "ST1-03": { ...old["ST1-03"], effect_texts: { quote: { text: "Revalidated quote" } } } };
    flushSync(() => root.render(<EventSpotlight job={cue} onComplete={complete} cards={reviewed} view={view} />));
    expect(host.textContent).toContain("Revalidated quote");
    flushSync(() => vi.advanceTimersByTime(1500));
    expect(host.querySelector(".spot-eff")).toBeNull();
    flushSync(() => vi.advanceTimersByTime(260));
    expect(complete).toHaveBeenCalledExactlyOnceWith(cue.id);
  });

  it.each([false, true])("shows the referenced box for reserved processing=%s", (reserved) => {
    const boundCards: CardMap = {
      ...cards,
      "ST1-03": {
        ...cards["ST1-03"],
        effect_texts: {
          first: { text: "Wrong first box" },
          return: { heading: "[On Play] [When Digivolving]", text: "Return this Digimon at turn end" },
        },
      },
    };
    const event: ClientEvent = {
      EffectActivated: {
        source: { iid: 7, card: "BT24-071" },
        owner: 0,
        timing: "EndOfYourTurn",
        effect_ref: { card: "ST1-03", id: "return" },
        processing_label: reserved ? {
          en: "Return this Digimon", ja: "このデジモンを戻す",
          zh_hant: "返回此數碼寶貝", zh_hans: "放回此数码宝贝",
        } : null,
      },
    };
    flushSync(() => root.render(<EventSpotlight job={job([event])} onComplete={() => {}} cards={boundCards} view={view} />));
    expect(host.textContent).toContain("Return this Digimon at turn end");
    expect(host.textContent).not.toContain("Wrong first box");
    expect(host.textContent).not.toContain("host box");
    if (reserved) {
      expect(host.textContent).toContain("Host · Return this Digimon");
      expect(host.querySelector(".dlg-tag")?.textContent).toBe("play.timing.EndOfYourTurn");
    } else {
      expect(host.querySelector(".dlg-tag")?.textContent).toBe("[On Play] [When Digivolving]");
    }
  });
});

it.each([false, true])("cancellation clears a spotlight and its pending reveal (revealing=%s)", (revealing) => {
  vi.useFakeTimers();
  const done = vi.fn();
  const cue = job([{ EffectActivated: { source: { iid: 7, card: "BT24-071" }, owner: 0, timing: "OnDeletion" } }]);
  flushSync(() => root.render(<EventSpotlight job={cue} onComplete={done} cards={cards} view={view} />));
  expect(host.textContent).toContain("Host");
  if (revealing) flushSync(() => host.querySelector("button")?.click());
  flushSync(() => root.render(<EventSpotlight job={null} onComplete={done} cards={cards} view={view} />));
  expect(host.textContent).toBe("");
  flushSync(() => vi.runAllTimers());
  expect(done).not.toHaveBeenCalled();
});


describe("temporary security reveal ownership", () => {
  it.each([0, 1])("names the controller and security owner from seat %s", (viewer) => {
    const fact = {
      player: 1,
      card: { card: "ST1-03" },
      source: { card: "P-078", iid: 7 },
      controller: 0,
      effect_ref: { card: "P-078", id: "on-play-1" },
    };
    const events: ClientEvent[] = [
      { SecurityCardPubliclyRevealed: fact },
      { RevealedSecurityReturnedFaceDown: fact },
    ];
    flushSync(() => root.render(<EventSpotlight job={job(events)} onComplete={() => {}} cards={cards} view={{ ...view, viewer }} />));
    const captions = [...host.querySelectorAll(".spot-cap")].map(el => el.textContent);
    const actor = viewer === 0 ? "play.event.you" : "play.event.opp";
    const owner = viewer === 1 ? "play.event.you" : "play.event.opp";
    expect(captions).toEqual([
      `play.event.securityCardPubliclyRevealed(who=${actor},owner=${owner},card=Agumon)`,
      `play.event.revealedSecurityReturnedFaceDown(who=${owner},owner=${owner},card=Agumon)`,
    ]);
    expect(host.querySelector(".spot")?.classList.contains(viewer === 1 ? "spot--you" : "spot--opp")).toBe(true);
  });
});
