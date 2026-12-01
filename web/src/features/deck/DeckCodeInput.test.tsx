// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// With no resources loaded `t` returns the key; the interpolation values are appended so the
// assertions read which card a verdict named.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) =>
      opts ? `${key}(${Object.entries(opts).map(([k, v]) => `${k}=${String(v)}`).join(",")})` : key,
    i18n: { language: "en" },
  }),
}));
// Review P1: an ABANDONED draft's pending debounce / in-flight decode must never
// land a commit later (it would silently swap the deck — online it also un-readies).
vi.mock("../../api/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../api/client")>()),
  decodeDeck: vi.fn(),
  encodeDeck: vi.fn(),
  getRulesMeta: vi.fn(async () => ({
    rules_version: "1", rules_updated: "2026-10-05", card_number_aliases: {},
    restriction: { source: "", region: "", effective: "", fetched: "", banned: [], limited: {}, banned_pairs: [] },
  })),
  // The construction gate resolves each card's category and printed copy cap through the
  // detail endpoint: ST1-01 is the Digi-Egg, BT6-085 prints the 50-copy rule, all else is an
  // ordinary Digimon. Only ST1-03 carries a name (Agumon).
  getCardDetail: vi.fn(async (n: string) => ({
    card_number: n,
    colors: [],
    card_type: n === "ST1-01" ? "digi-egg" : "digimon",
    digivolve_requirements: [],
    localizations: n === "ST1-03" ? [{ language: "en", parallel_id: 0, name: "Agumon", digi_types: [] }] : [],
    ...(n === "BT6-085" ? { deck_copy_limit: 50 } : {}),
  })),
}));
import { decodeDeck, encodeDeck, getCardDetail, getRulesMeta } from "../../api/client";
import DeckCodeInput from "./DeckCodeInput";

const decodeMock = vi.mocked(decodeDeck);
const encodeMock = vi.mocked(encodeDeck);
const detailMock = vi.mocked(getCardDetail);

/** Settle the decode → card-facts → gate promise chain (all microtasks; no timers involved). */
const settle = async () => {
  for (let i = 0; i < 40; i++) await Promise.resolve();
};

/** A construction-legal codec deck (the ingest gate blocks anything else). */
const legalDeck = () => ({
  name: "X",
  deck: [
    ...Array.from({ length: 12 }, (_, i) => ({
      number: `ST1-${String(i + 2).padStart(2, "0")}`,
      count: 4,
    })),
    { number: "ST1-14", count: 2 },
  ],
  "digi-eggs": [{ number: "ST1-01", count: 4 }],
});

describe("DeckCodeInput draft abandonment", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    decodeMock.mockReset();
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  const render = (
    activeCode: string | null,
    onCommit: (c: string) => void,
    decks: Parameters<typeof DeckCodeInput>[0]["decks"] = [],
    onAttempt?: () => void,
    warnRestrictions = false,
    drafts: Parameters<typeof DeckCodeInput>[0]["drafts"] = [],
    hasAccount = true,
  ) => {
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    act(() => {
      root.render(
        <QueryClientProvider client={qc}>
          <DeckCodeInput
            label="deck"
            decks={decks}
            drafts={drafts}
            hasAccount={hasAccount}
            activeCode={activeCode}
            onCommit={onCommit}
            onAttempt={onAttempt}
            warnRestrictions={warnRestrictions}
          />
        </QueryClientProvider>,
      );
    });
  };

  const typeDraft = (value: string) => {
    const ta = host.querySelector("textarea");
    expect(ta).not.toBeNull();
    const setter = Object.getOwnPropertyDescriptor(
      window.HTMLTextAreaElement.prototype,
      "value",
    )?.set;
    act(() => {
      setter?.call(ta, value);
      ta?.dispatchEvent(new Event("input", { bubbles: true }));
    });
  };

  it("commits a draft after the debounce when it decodes", async () => {
    const onCommit = vi.fn();
    decodeMock.mockResolvedValue(legalDeck());
    render(null, onCommit);
    typeDraft("GOODCODE");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    expect(onCommit).toHaveBeenCalledWith("GOODCODE");
  });

  // §2-3-4-6 at the paste path: a deck with 5 Eosmon is what the server accepts, so the
  // pick-time gate must accept it too — it has to read the card's printed cap, not a fixed 4.
  // Revert the gate to `constructionIllegal(decoded, {})` and this fails (blocked as illegal).
  it("commits a deck with 5 copies of a card that prints a 50-copy cap", async () => {
    const onCommit = vi.fn();
    const deck = legalDeck();
    deck.deck = [...deck.deck.slice(0, 11), { number: "BT6-085", count: 6 }];
    decodeMock.mockResolvedValue(deck);
    render(null, onCommit);
    typeDraft("EOSCODE");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    expect(onCommit).toHaveBeenCalledWith("EOSCODE");
  });

  it("rejects the fifth combined RB/P copy at paste time", async () => {
    const original = detailMock.getMockImplementation()!;
    detailMock.mockImplementation(async (n) => ({ ...await original(n), ...(n === "RB1-004" ? { also_card_numbers: ["P-009"] } : {}) }));
    const deck = legalDeck();
    deck.deck = [...deck.deck.slice(0, 11), { number: "RB1-004", count: 2 }, { number: "P-009", count: 3 }, { number: "ST1-14", count: 1 }];
    decodeMock.mockResolvedValue(deck);
    const onCommit = vi.fn();
    render(null, onCommit);
    typeDraft("ALIASCODE");
    await act(async () => { vi.advanceTimersByTime(400); await settle(); });
    expect(onCommit).not.toHaveBeenCalled();
    expect(host.textContent).toContain("deckInput.illegal.overCopies");
    detailMock.mockImplementation(original);
  });

  // §2-2-6 at the paste path: a Digimon in the Digi-Egg pile used to show as legal here and
  // bounce off the server with a 400. Now the gate knows the card's category and says why.
  // Revert `misplacedIn` inside `constructionViolation` and this fails (onCommit fires).
  it("blocks a pasted deck with a Digimon in the Digi-Egg pile and names the rule", async () => {
    const onCommit = vi.fn();
    const deck = legalDeck();
    deck["digi-eggs"] = [{ number: "ST1-01", count: 3 }, { number: "ST1-02", count: 1 }];
    decodeMock.mockResolvedValue(deck);
    render(null, onCommit);
    typeDraft("BADPILE");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    expect(onCommit).not.toHaveBeenCalled();
    const reason = [...host.querySelectorAll("p")].find((el) =>
      el.textContent?.includes("deckInput.illegal.nonEggInEggs"),
    );
    expect(reason).not.toBeUndefined();
  });

  it("keep-current before the debounce fires abandons the draft", async () => {
    const onCommit = vi.fn();
    decodeMock.mockResolvedValue(legalDeck());
    render("OLDCODE", onCommit);
    // Enter edit mode, type a replacement, then bail out before the 400ms elapses.
    const change = [...host.querySelectorAll("button")].find((b) => b.textContent === "deckInput.change");
    act(() => change?.click());
    typeDraft("NEWCODE");
    const keep = [...host.querySelectorAll("button")].find(
      (b) => b.textContent === "deckInput.keepCurrent",
    );
    expect(keep).not.toBeUndefined();
    act(() => keep?.click());
    await act(async () => {
      vi.advanceTimersByTime(1000);
      await Promise.resolve();
    });
    expect(onCommit).not.toHaveBeenCalled();
  });

  it("keep-current while the decode is IN FLIGHT discards its result", async () => {
    const onCommit = vi.fn();
    let resolveDecode: (v: Awaited<ReturnType<typeof decodeDeck>>) => void = () => undefined;
    decodeMock.mockReturnValue(
      new Promise((res) => {
        resolveDecode = res;
      }),
    );
    render("OLDCODE", onCommit);
    const change = [...host.querySelectorAll("button")].find((b) => b.textContent === "deckInput.change");
    act(() => change?.click());
    typeDraft("NEWCODE");
    await act(async () => {
      vi.advanceTimersByTime(400); // decode round-trip now in flight
    });
    const keep = [...host.querySelectorAll("button")].find(
      (b) => b.textContent === "deckInput.keepCurrent",
    );
    act(() => keep?.click());
    await act(async () => {
      resolveDecode(legalDeck());
      await settle();
    });
    expect(onCommit).not.toHaveBeenCalled();
  });

  // The construction gate — an illegal (0-card) deck decodes fine but must be
  // BLOCKED at pick time with the DeckIllegal message, never committed. Revert the
  // constructionIllegal() gate in tryIngest and this fails (onCommit fires).
  it("blocks a construction-illegal deck at pick time", async () => {
    const onCommit = vi.fn();
    // Review P1: even a BLOCKED attempt must announce itself (onAttempt), so the
    // online room can clear a stale server rejection from the previous pick.
    const onAttempt = vi.fn();
    decodeMock.mockResolvedValue({ name: "New Deck", deck: [], "digi-eggs": [] });
    render(null, onCommit, [], onAttempt);
    typeDraft("EMPTYCODE");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    expect(onCommit).not.toHaveBeenCalled();
    expect(onAttempt).toHaveBeenCalled();
    const msg = [...host.querySelectorAll("p")].find((el) =>
      el.textContent?.includes("DeckIllegal"),
    );
    expect(msg).not.toBeUndefined();
  });

  // Review P2: the SAVED-DECK path shares the gate — a 0-card work-in-progress
  // deck picked from the dropdown must be blocked too. Revert the constructionIllegal()
  // gate in onPick and this fails (encodeDeck+onCommit fire).
  it("blocks a construction-illegal saved deck picked from the dropdown", async () => {
    const onCommit = vi.fn();
    render(null, onCommit, [
      { id: "wip", updatedAt: 0, data: { name: "Empty WIP", language: "en", eggs: [], main: [], sideboard: [] } },
    ]);
    const sel = host.querySelector("select");
    expect(sel).not.toBeNull();
    const setter = Object.getOwnPropertyDescriptor(
      window.HTMLSelectElement.prototype,
      "value",
    )?.set;
    await act(async () => {
      setter?.call(sel, "saved:wip");
      sel?.dispatchEvent(new Event("change", { bubbles: true }));
      await settle();
    });
    expect(onCommit).not.toHaveBeenCalled();
    const msg = [...host.querySelectorAll("p")].find((el) =>
      el.textContent?.includes("DeckIllegal"),
    );
    expect(msg).not.toBeUndefined();
  });

  // The saved-deck pick waits on one card lookup per distinct number before its gate. That wait
  // must look like one (the paste path already says "checking"), and the dropdown must hold the
  // pick meanwhile — left to the post-await state, the controlled select snaps back to the old
  // option on the next render. Revert `setSelected`/`setDecoding` before the await in onPick and
  // this fails.
  it("shows the pick and a checking line while the saved deck's card facts load", async () => {
    const onCommit = vi.fn();
    // Hold the one card lookup this deck needs until the test releases it.
    let releaseDetail: (d: Awaited<ReturnType<typeof getCardDetail>>) => void = () => undefined;
    detailMock.mockImplementationOnce(
      () =>
        new Promise((res) => {
          releaseDetail = res;
        }),
    );
    render(null, onCommit, [
      {
        id: "wip",
        updatedAt: 0,
        data: { name: "One card", language: "en", eggs: [], main: [{ number: "ST1-02", count: 1, parallelId: 0 }], sideboard: [] },
      },
    ]);
    const sel = host.querySelector("select");
    const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, "value")?.set;
    await act(async () => {
      setter?.call(sel, "saved:wip");
      sel?.dispatchEvent(new Event("change", { bubbles: true }));
      await settle();
    });
    const checking = () => [...host.querySelectorAll("p")].find((el) => el.textContent === "deckInput.decoding");
    expect(sel?.value).toBe("saved:wip");
    expect(checking()).not.toBeUndefined();
    expect(onCommit).not.toHaveBeenCalled();
    // The facts arrive; a 1-card main deck fails the gate, which ends the wait and names the rule.
    await act(async () => {
      releaseDetail({ card_number: "ST1-02", colors: [], card_type: "digimon", digivolve_requirements: [], localizations: [] });
      await settle();
    });
    expect(checking()).toBeUndefined();
    expect(sel?.value).toBe("saved:wip");
    const reason = [...host.querySelectorAll("p")].find((el) => el.textContent?.includes("deckInput.illegal.mainSize"));
    expect(reason).not.toBeUndefined();
    expect(onCommit).not.toHaveBeenCalled();
  });

  // A pick's verdict describes that deck. Picking another saved deck must end it at once, as a
  // typed draft does — otherwise the previous deck's violation sits beside the new pick and its
  // "checking" line for the whole card lookup, and reads as a statement about the new deck.
  // Revert the `setIllegal(null)` before the await in onPick and this fails.
  it("picking another saved deck ends the previous pick's violation before its lookup settles", async () => {
    const onCommit = vi.fn();
    encodeMock.mockResolvedValue("LEGALCODE");
    const card = (number: string, count: number) => ({ number, count, parallelId: 0 });
    const unfinished = {
      id: "wip",
      updatedAt: 0,
      data: { name: "Twelve cards", language: "en", eggs: [], main: [card("ST1-02", 4), card("ST1-03", 4), card("ST1-04", 4)], sideboard: [] },
    };
    const legal = {
      id: "ok",
      updatedAt: 0,
      data: {
        name: "Legal",
        language: "en",
        eggs: [card("ST1-01", 4)],
        main: [...Array.from({ length: 12 }, (_, i) => card(`ST1-${String(i + 2).padStart(2, "0")}`, 4)), card("ST1-14", 2)],
        sideboard: [],
      },
    };
    // The legal deck's last lookup is held until the test releases it: the gate waits on it.
    let releaseDetail: (d: Awaited<ReturnType<typeof getCardDetail>>) => void = () => undefined;
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) =>
      n === "ST1-14"
        ? new Promise((res) => {
            releaseDetail = res;
          })
        : resolveDetail!(n),
    );
    try {
      render(null, onCommit, [unfinished, legal]);
      const sel = host.querySelector("select");
      const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, "value")?.set;
      const pick = async (value: string) => {
        await act(async () => {
          setter?.call(sel, value);
          sel?.dispatchEvent(new Event("change", { bubbles: true }));
          await settle();
        });
      };
      const line = (text: string) => [...host.querySelectorAll("p")].find((el) => el.textContent?.includes(text));
      await pick("saved:wip");
      expect(line("deckInput.illegal.mainSize")).not.toBeUndefined();
      expect(host.querySelector("textarea")?.classList.contains("border-danger")).toBe(true);

      await pick("saved:ok");
      // The lookup is still pending: the new pick shows, with its wait and nothing from the old one.
      expect(sel?.value).toBe("saved:ok");
      expect(line("deckInput.decoding")).not.toBeUndefined();
      expect(line("deckInput.illegal.mainSize")).toBeUndefined();
      expect(line("DeckIllegal")).toBeUndefined();
      expect(host.querySelector("textarea")?.classList.contains("border-danger")).toBe(false);
      expect(onCommit).not.toHaveBeenCalled();

      await act(async () => {
        releaseDetail({ card_number: "ST1-14", colors: [], card_type: "digimon", digivolve_requirements: [], localizations: [] });
        await settle();
      });
      expect(onCommit).toHaveBeenCalledWith("LEGALCODE");
      expect(line("deckInput.illegal.mainSize")).toBeUndefined();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });

  const line = (text: string) => [...host.querySelectorAll("p")].find((el) => el.textContent?.includes(text));
  const pick = async (value: string) => {
    const sel = host.querySelector("select");
    const setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, "value")?.set;
    await act(async () => {
      setter?.call(sel, value);
      sel?.dispatchEvent(new Event("change", { bubbles: true }));
      await settle();
    });
  };
  const card = (number: string, count: number) => ({ number, count, parallelId: 0 });

  it("blocks the shared fifth copy even when the RB detail is unavailable", async () => {
    const onCommit = vi.fn();
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) => n === "RB1-004" ? Promise.reject(new Error("503")) : resolveDetail!(n));
    vi.mocked(getRulesMeta).mockResolvedValueOnce({
      rules_version: "1", rules_updated: "2026-10-05", card_number_aliases: { "RB1-004": ["P-009"] },
      restriction: { source: "", region: "", effective: "", fetched: "", banned: [], limited: {}, banned_pairs: [] },
    });
    try {
      decodeMock.mockResolvedValue({ name: "Mixed", deck: [card("RB1-004", 2), card("P-009", 3), card("BT6-085", 45)] });
      render(null, onCommit);
      typeDraft("MIXED");
      await act(async () => { vi.advanceTimersByTime(400); await settle(); });
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.illegal.overCopies")?.textContent).toContain("P-009／RB1-004");
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });
  /** A legal saved deck, with `main` swapped in when given. */
  const savedDeck = (id: string, main = [...Array.from({ length: 12 }, (_, i) => card(`ST1-${String(i + 2).padStart(2, "0")}`, 4)), card("ST1-14", 2)]) => ({
    id,
    updatedAt: 0,
    data: { name: id, language: "en", eggs: [card("ST1-01", 4)], main, sideboard: [] },
  });

  it("switches to a local deck without committing a pending account pick with the same ID", async () => {
    const onCommit = vi.fn();
    const account = savedDeck("same");
    const local = { ...account, data: { ...account.data, name: "Local deck" } };
    let finishAccountPick!: (code: string) => void;
    encodeMock.mockReset().mockImplementationOnce(() => new Promise(resolve => { finishAccountPick = resolve; }))
      .mockResolvedValueOnce("LOCAL-CODE");
    render(null, onCommit, [account], undefined, false, [local]);
    await pick("saved:same");
    expect(encodeMock).toHaveBeenCalledTimes(1);
    const localTab = [...host.querySelectorAll("button")].find(button => button.textContent === "deck.localDrafts")!;
    act(() => localTab.click());
    expect(localTab.getAttribute("aria-pressed")).toBe("true");
    expect([...host.querySelectorAll("option")].map(option => option.value)).toEqual(["", "draft:same"]);
    await pick("draft:same");
    await act(async () => { finishAccountPick("ACCOUNT-CODE"); await settle(); });
    expect(encodeMock.mock.calls[1][0].name).toBe("Local deck");
    expect(onCommit.mock.calls).toEqual([["LOCAL-CODE"]]);
    expect(host.querySelector("textarea")).not.toBeNull();
  });

  it("lets guests pick a local draft and rejects it if it does not pass construction rules", async () => {
    const onCommit = vi.fn();
    render(null, onCommit, [], undefined, false, [savedDeck("work-in-progress", [])], false);
    expect(host.querySelector('[aria-label="deck.deckSource"]')).toBeNull();
    await pick("draft:work-in-progress");
    expect(line("deckInput.illegal.mainSize")).not.toBeUndefined();
    expect(onCommit).not.toHaveBeenCalled();
  });

  it("clears pick errors on a source change and preserves errors for the pasted code", async () => {
    const onCommit = vi.fn();
    encodeMock.mockReset().mockRejectedValueOnce(new Error("connection lost"));
    render(null, onCommit, [savedDeck("account")], undefined, false, [savedDeck("local")]);
    await pick("saved:account");
    expect(line("deckInput.badCode")).not.toBeUndefined();
    const localTab = [...host.querySelectorAll("button")].find(button => button.textContent === "deck.localDrafts")!;
    act(() => localTab.click());
    expect(line("deckInput.badCode")).toBeUndefined();

    decodeMock.mockRejectedValueOnce(new Error("invalid code"));
    typeDraft("INVALID");
    await act(async () => { vi.advanceTimersByTime(400); await settle(); });
    const accountTab = [...host.querySelectorAll("button")].find(button => button.textContent === "deck.accountDecks")!;
    act(() => accountTab.click());
    expect(host.querySelector("textarea")?.value).toBe("INVALID");
    expect(line("deckInput.badCode")).not.toBeUndefined();
    expect(onCommit).not.toHaveBeenCalled();
  });

  // The gate has just fetched every card's detail, names included: a verdict names the card
  // the way the player will look for it — name and number — not a bare number.
  it("names the card in a violation by name and number when its detail carried a name", async () => {
    decodeMock.mockResolvedValue({ ...legalDeck(), "digi-eggs": [{ number: "ST1-01", count: 3 }, { number: "ST1-03", count: 1 }] });
    render(null, vi.fn());
    typeDraft("AGUEGG");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    expect(line("deckInput.illegal.nonEggInEggs")?.textContent).toBe(
      "deckInput.illegal.nonEggInEggs(card=deckInput.cardLabel(name=Agumon,number=ST1-03))",
    );
  });
  it("falls back to the bare number when the card's name is not known", async () => {
    decodeMock.mockResolvedValue({ ...legalDeck(), "digi-eggs": [{ number: "ST1-01", count: 3 }, { number: "ST1-02", count: 1 }] });
    render(null, vi.fn());
    typeDraft("BAREEGG");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    expect(line("deckInput.illegal.nonEggInEggs")?.textContent).toBe("deckInput.illegal.nonEggInEggs(card=ST1-02)");
  });

  // The specific reason is what the player acts on; the recital of every rule is context.
  it("puts the specific reason before the general recital, and larger", async () => {
    decodeMock.mockResolvedValue({ name: "New Deck", deck: [], "digi-eggs": [] });
    render(null, vi.fn());
    typeDraft("EMPTYCODE");
    await act(async () => {
      vi.advanceTimersByTime(400);
      await settle();
    });
    const ps = [...host.querySelectorAll("p")];
    const reason = ps.findIndex((el) => el.textContent?.includes("deckInput.illegal.mainSize"));
    const recital = ps.findIndex((el) => el.textContent?.includes("DeckIllegal"));
    expect(reason).toBeGreaterThanOrEqual(0);
    expect(reason).toBeLessThan(recital);
    expect(ps[reason].className).toContain("text-sm");
    expect(ps[recital].className).toContain("text-xs");
  });

  // A card whose detail could not be read has no known cap. The default stood in, and 6 copies
  // exceed it — but that is not a verdict on a deck that may hold a 50-copy card. The player is
  // told the data is missing and given a retry; the same option cannot be re-picked, so the
  // retry is its own control. Revert `judge` to return the violation and this fails.
  it("does not judge over-copies on a card whose data could not be read; the retry commits", async () => {
    const onCommit = vi.fn();
    encodeMock.mockResolvedValue("EOSCODE");
    const eos = savedDeck("eos", [...Array.from({ length: 11 }, (_, i) => card(`ST1-${String(i + 2).padStart(2, "0")}`, 4)), card("BT6-085", 6)]);
    const resolveDetail = detailMock.getMockImplementation();
    let failures = 1;
    detailMock.mockImplementation((n) =>
      n === "BT6-085" && failures-- > 0 ? Promise.reject(new Error("detail failed: 503")) : resolveDetail!(n),
    );
    try {
      render(null, onCommit, [eos]);
      await pick("saved:eos");
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.metaUnavailable")).not.toBeUndefined();
      expect(line("deckInput.illegal.overCopies")).toBeUndefined();
      expect(line("DeckIllegal")).toBeUndefined();
      expect(host.querySelector("textarea")?.classList.contains("border-danger")).toBe(false);
      const retry = [...host.querySelectorAll("button")].find((b) => b.textContent === "deckInput.retry");
      expect(retry).not.toBeUndefined();
      await act(async () => {
        retry?.click();
        await settle();
      });
      expect(line("deckInput.metaUnavailable")).toBeUndefined();
      expect(onCommit).toHaveBeenCalledWith("EOSCODE");
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });
  // The pasted-code path shares the gate and the retry.
  it("retries a pasted code whose card data could not be read", async () => {
    const onCommit = vi.fn();
    const deck = legalDeck();
    deck.deck = [...deck.deck.slice(0, 11), { number: "BT6-085", count: 6 }];
    decodeMock.mockResolvedValue(deck);
    const resolveDetail = detailMock.getMockImplementation();
    let failures = 1;
    detailMock.mockImplementation((n) =>
      n === "BT6-085" && failures-- > 0 ? Promise.reject(new Error("detail failed: 503")) : resolveDetail!(n),
    );
    try {
      render(null, onCommit);
      typeDraft("EOSCODE");
      await act(async () => {
        vi.advanceTimersByTime(400);
        await settle();
      });
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.metaUnavailable")).not.toBeUndefined();
      const retry = [...host.querySelectorAll("button")].find((b) => b.textContent === "deckInput.retry");
      await act(async () => {
        retry?.click();
        await settle();
      });
      expect(onCommit).toHaveBeenCalledWith("EOSCODE");
      // The retry answered the line: it must not stay up beside a deck now in force.
      expect(line("deckInput.metaUnavailable")).toBeUndefined();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });
  // A card whose cap could not be read is the FIRST thing the rule check trips on, but not the
  // only thing wrong: 5 copies of an ordinary card behind it break a rule no retry can change.
  // The player is told that rule, not "try again". Revert `judge` to report the first finding and
  // this fails.
  it("names an over-copies violation on an ordinary card even when an unavailable card trips the check first", async () => {
    const onCommit = vi.fn();
    const deck = {
      ...legalDeck(),
      deck: [
        { number: "BT6-085", count: 6 },
        { number: "ST1-02", count: 5 },
        ...Array.from({ length: 9 }, (_, i) => ({ number: `ST1-${String(i + 3).padStart(2, "0")}`, count: 4 })),
        { number: "ST1-12", count: 3 },
      ],
    };
    decodeMock.mockResolvedValue(deck);
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) => (n === "BT6-085" ? Promise.reject(new Error("detail failed: 503")) : resolveDetail!(n)));
    try {
      render(null, onCommit);
      typeDraft("TWOWRONG");
      await act(async () => {
        vi.advanceTimersByTime(400);
        await settle();
      });
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.illegal.overCopies")?.textContent).toBe("deckInput.illegal.overCopies(card=ST1-02,count=5,limit=4)");
      expect(line("deckInput.metaUnavailable")).toBeUndefined();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });
  it("names a misplaced card even when an unavailable card trips the check first", async () => {
    const onCommit = vi.fn();
    const wip = savedDeck("wip", [card("BT6-085", 6), ...Array.from({ length: 11 }, (_, i) => card(`ST1-${String(i + 2).padStart(2, "0")}`, 4))]);
    wip.data.eggs = [card("ST1-01", 3), card("ST1-02", 1)];
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) => (n === "BT6-085" ? Promise.reject(new Error("detail failed: 503")) : resolveDetail!(n)));
    try {
      render(null, onCommit, [wip]);
      await pick("saved:wip");
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.illegal.nonEggInEggs")?.textContent).toBe("deckInput.illegal.nonEggInEggs(card=ST1-02)");
      expect(line("deckInput.metaUnavailable")).toBeUndefined();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });
  // A rule the missing card cannot change still holds: an unavailable lookup elsewhere in the
  // deck does not hide a 12-card main deck behind "try again".
  it("still names a violation the missing card cannot change", async () => {
    const wip = savedDeck("wip", [card("ST1-02", 4), card("ST1-03", 4), card("ST1-04", 4)]);
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) => (n === "ST1-04" ? Promise.reject(new Error("detail failed: 503")) : resolveDetail!(n)));
    try {
      render(null, vi.fn(), [wip]);
      await pick("saved:wip");
      expect(line("deckInput.illegal.mainSize")).not.toBeUndefined();
      expect(line("deckInput.metaUnavailable")).toBeUndefined();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });
  // The summary card's restriction warning joined its parts with 「・」 for every language: an
  // English hot-seat player read "1 banned・1 over the limit". The parts are joined with the UI
  // language's own list separator, the key every other list on the deck surfaces joins with.
  it("joins the summary card's restriction warning with the UI language's list separator", async () => {
    vi.mocked(getRulesMeta).mockResolvedValueOnce({
      rules_version: "1",
      rules_updated: "2026-01-01",
      restriction: {
        source: "",
        region: "JP",
        effective: "2026-01-01",
        fetched: "2026-01-01",
        banned: ["ST1-03"],
        limited: { "ST1-02": 1 },
        banned_pairs: [],
      },
    });
    decodeMock.mockResolvedValue({
      name: "X",
      deck: [
        { number: "ST1-03", count: 1 },
        { number: "ST1-02", count: 2 },
      ],
      "digi-eggs": [],
    });
    render("CODE", vi.fn(), [], undefined, true);
    const warn = () => [...host.querySelectorAll("p")].find((p) => p.textContent?.includes("deckInput.restrictionWarn"));
    // The decode and the rules snapshot are queries: their notification ticks ride the timers.
    for (let i = 0; i < 10 && !warn(); i++) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(50);
      });
    }
    expect(warn()?.textContent).toBe(
      "⚠ deckInput.restrictionWarn(parts=deckInput.warnBanned(n=1)common.listSeparatordeckInput.warnOverLimit(n=1))",
    );
  });

  // A number the API has no card for is left out of the facts, as the server leaves it out of
  // its registry: the default cap is the reading, and six copies break it. That is a verdict —
  // no retry can change it — unlike a lookup that failed for another reason.
  it("judges over-copies on a number the API says is not a card, and offers no retry", async () => {
    const onCommit = vi.fn();
    const deck = legalDeck();
    deck.deck = [...deck.deck.slice(0, 11), { number: "XX-999", count: 6 }];
    decodeMock.mockResolvedValue(deck);
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) => (n === "XX-999" ? Promise.reject(new Error("not_found")) : resolveDetail!(n)));
    try {
      render(null, onCommit);
      typeDraft("NOCARD");
      await act(async () => {
        vi.advanceTimersByTime(400);
        await settle();
      });
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.illegal.overCopies")?.textContent).toBe("deckInput.illegal.overCopies(card=XX-999,count=6,limit=4)");
      expect(line("deckInput.metaUnavailable")).toBeUndefined();
      expect([...host.querySelectorAll("button")].find((b) => b.textContent === "deckInput.retry")).toBeUndefined();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });

  // A draft replaced while its card facts are still loading is a dead attempt. When those facts
  // land, the deck they were for must not go in force over the newer draft: a legal deck A would
  // be committed silently while the player has already moved on to B.
  it("a draft superseded while its card facts load never commits when they land", async () => {
    const onCommit = vi.fn();
    decodeMock.mockImplementation((code) => (code === "ACODE" ? Promise.resolve(legalDeck()) : new Promise(() => undefined)));
    let releaseDetail: (d: Awaited<ReturnType<typeof getCardDetail>>) => void = () => undefined;
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) =>
      n === "ST1-14"
        ? new Promise((res) => {
            releaseDetail = res;
          })
        : resolveDetail!(n),
    );
    try {
      render(null, onCommit);
      typeDraft("ACODE");
      await act(async () => {
        vi.advanceTimersByTime(400);
        await settle();
      });
      // A has decoded and its gate waits on one card; B replaces it and is still decoding.
      expect(decodeMock).toHaveBeenCalledWith("ACODE");
      typeDraft("BCODE");
      await act(async () => {
        vi.advanceTimersByTime(400);
        await settle();
      });
      expect(decodeMock).toHaveBeenCalledWith("BCODE");
      expect(line("deckInput.decoding")).not.toBeUndefined();
      await act(async () => {
        releaseDetail({ card_number: "ST1-14", colors: [], card_type: "digimon", digivolve_requirements: [], localizations: [] });
        await settle();
      });
      expect(onCommit).not.toHaveBeenCalled();
      expect(line("deckInput.illegal.")).toBeUndefined();
      expect(line("deckInput.decoding")).not.toBeUndefined();
      expect(host.querySelector("textarea")?.value).toBe("BCODE");
    } finally {
      detailMock.mockImplementation(resolveDetail!);
    }
  });

  // The saved-deck path: deck A's verdict, landing after the player picked B, describes a deck no
  // longer picked. It must neither end B's wait nor put A's broken rule under B's name.
  it("a pick superseded while its card facts load never shows its verdict when they land", async () => {
    const onCommit = vi.fn();
    // B's encode is held: B is checking for the whole test, and only A's late facts could end that.
    encodeMock.mockReturnValueOnce(new Promise(() => undefined));
    const unfinished = {
      id: "wip",
      updatedAt: 0,
      data: { name: "Twelve cards", language: "en", eggs: [], main: [card("ST1-02", 4), card("ST1-03", 4), card("XX-999", 4)], sideboard: [] },
    };
    let releaseDetail: (d: Awaited<ReturnType<typeof getCardDetail>>) => void = () => undefined;
    const resolveDetail = detailMock.getMockImplementation();
    detailMock.mockImplementation((n) =>
      n === "XX-999"
        ? new Promise((res) => {
            releaseDetail = res;
          })
        : resolveDetail!(n),
    );
    try {
      render(null, onCommit, [unfinished, savedDeck("ok")]);
      await pick("saved:wip");
      expect(line("deckInput.decoding")).not.toBeUndefined();
      await pick("saved:ok");
      expect(host.querySelector("select")?.value).toBe("saved:ok");
      expect(line("deckInput.decoding")).not.toBeUndefined();
      await act(async () => {
        releaseDetail({ card_number: "XX-999", colors: [], card_type: "digimon", digivolve_requirements: [], localizations: [] });
        await settle();
      });
      expect(line("deckInput.illegal.mainSize")).toBeUndefined();
      expect(line("DeckIllegal")).toBeUndefined();
      expect(line("deckInput.decoding")).not.toBeUndefined();
      expect(host.querySelector("textarea")?.classList.contains("border-danger")).toBe(false);
      expect(host.querySelector("select")?.value).toBe("saved:ok");
      expect(onCommit).not.toHaveBeenCalled();
    } finally {
      detailMock.mockImplementation(resolveDetail!);
      encodeMock.mockReset();
    }
  });
});
