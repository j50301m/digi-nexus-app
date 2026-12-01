// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CardMeta, DeckEntry } from "../../lib/deck";

// With no resources loaded `t` returns the key; the interpolation values are appended so the
// assertions read which card and cap the bar named.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) =>
      opts ? `${key}(${Object.entries(opts).map(([k, v]) => `${k}=${String(v)}`).join(",")})` : key,
    i18n: { language: "en" },
  }),
}));
// Cloud sync is out of scope: hydrate hands over the saved list, persist is a no-op. Module-level
// so their identity is stable — the builder re-hydrates whenever `hydrate` changes.
let saved: DeckEntry[] = [];
const hydrate = vi.fn(async () => saved);
const persist = vi.fn();
const unsynced = new Set<string>();
let needsReload = false;
let verified = true;
let token: string | null = "account-a";
const saveDraft = vi.fn<(draft: DeckEntry) => Promise<DeckEntry | null>>();
let saveFailed = false;
const retrySave = vi.fn();
const flush = vi.fn(async () => {});
vi.mock("../auth/AuthProvider", () => ({ useAuth: () => ({ token, user: token ? { email_verified: verified } : null, openLogin: vi.fn() }) }));
vi.mock("./useDeckSync", () => ({
  useDeckSync: () => ({ hydrate, persist, saveDraft, unsynced, syncing: false, flush, retry: retrySave, needsReload, failed: saveFailed }),
}));
vi.mock("../../api/client", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../api/client")>()),
  // Every card is an ordinary Digimon with no printed cap; ST1-03 is Agumon by name.
  fetchCardMeta: vi.fn(
    async (n: string): Promise<CardMeta> => ({
      number: n,
      cardType: "digimon",
      level: 3,
      colors: ["red"],
      langs: { en: { name: n === "ST1-03" ? "Agumon" : n } },
      deckCopyLimit: null,
      alsoCardNumbers: [],
    }),
  ),
  decodeDeck: vi.fn(),
  encodeDeck: vi.fn(),
  getSearch: vi.fn(),
  getRulesMeta: vi.fn(async () => ({
    rules_version: "1", rules_updated: "2026-10-05", card_number_aliases: {},
    restriction: { source: "", region: "", effective: "", fetched: "", banned: [], limited: {}, banned_pairs: [] },
  })),
}));
import { decodeDeck, fetchCardMeta, getRulesMeta, getSearch } from "../../api/client";
import DeckBuilder from "./DeckBuilder";

const decodeMock = vi.mocked(decodeDeck);
const metaMock = vi.mocked(fetchCardMeta);
const metaDefault = metaMock.getMockImplementation();
const searchMock = vi.mocked(getSearch);

/** Settle hydrate → meta fetch → state (all microtasks; no timers involved). */
const settle = async () => {
  for (let i = 0; i < 40; i++) await Promise.resolve();
};

/** A deck already holding a full playset of Agumon: the next copy is the one the cap refuses. */
const fullPlayset = (): DeckEntry => ({
  id: "d1",
  updatedAt: 0,
  data: { name: "Red", language: "en", eggs: [], main: [{ number: "ST1-03", count: 4, parallelId: 0 }], sideboard: [] },
});

describe("DeckBuilder copy-cap refusal", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    // jsdom ships no matchMedia; the hover preview reads it to tell a hovering pointer.
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    decodeMock.mockReset();
    // Drop any queued one-shot answers from the previous test along with the call count.
    metaMock.mockReset();
    metaMock.mockImplementation(metaDefault!);
    saved = [fullPlayset()];
    needsReload = false;
    Object.defineProperty(navigator, "locks", {
      configurable: true, value: { request: async (_name: string, action: () => unknown) => action() },
    });
    token = "account-a";
    verified = true;
    localStorage.clear();
    saveDraft.mockReset();
    saveFailed = false;
    unsynced.clear();
    retrySave.mockClear();
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    Reflect.deleteProperty(navigator, "locks");
    vi.useRealTimers();
  });

  const render = async () => {
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <DeckBuilder key={token ?? "guest"} />
        </QueryClientProvider>,
      );
      await settle();
    });
  };
  const useStarter = async (set: string) => {
    const picker = host.querySelector<HTMLSelectElement>("#starter-deck")!;
    await act(async () => {
      picker.value = set;
      picker.dispatchEvent(new Event("change", { bubbles: true }));
      await settle();
    });
  };
  const pickerTrigger = () => host.querySelector<HTMLButtonElement>("button[aria-controls][aria-expanded]")!;
  const pickerPanel = () => document.getElementById(pickerTrigger().getAttribute("aria-controls")!)!;
  const deckButtons = () => [...pickerPanel().querySelectorAll<HTMLButtonElement>("ul button")];
  const deckNames = () => deckButtons().map(button => button.firstElementChild?.textContent);
  const activeSource = () => pickerPanel().querySelector('[aria-pressed="true"]')?.textContent;
  const showDecks = (source: "accountDecks" | "localDrafts") => {
    const control = [...pickerPanel().querySelectorAll<HTMLButtonElement>("[aria-pressed]")]
      .find(button => button.textContent === `deck.${source}`)!;
    act(() => control.click());
  };
  const chooseDeck = (name: string) => {
    const button = deckButtons().find(entry => entry.firstElementChild?.textContent === name)!;
    act(() => button.click());
  };

  it("adds starter decks beside the original and preserves guest drafts through reload and sign-in", async () => {
    token = null;
    await render();
    await useStarter("ST1");
    await useStarter("ST2");
    expect(pickerPanel().hidden).toBe(true);
    act(() => pickerTrigger().click());
    expect(pickerPanel().hidden).toBe(false);
    expect(activeSource()).toBeUndefined();
    expect(deckNames()).toEqual(["New Deck", "ST-1 Gaia Red", "ST-2 Cocytus Blue"]);
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("ST-2 Cocytus Blue");

    act(() => root.unmount());
    root = createRoot(host);
    await render();
    act(() => pickerTrigger().click());
    expect(deckNames()).toEqual(["New Deck", "ST-1 Gaia Red", "ST-2 Cocytus Blue"]);
    token = "account-a";
    await render();
    act(() => pickerTrigger().click());
    expect(activeSource()).toBe("deck.localDrafts");
    expect(deckNames()).toEqual(["New Deck", "ST-1 Gaia Red", "ST-2 Cocytus Blue"]);
    showDecks("accountDecks");
    expect(deckNames()).toEqual(["Red"]);
    chooseDeck("Red");
    expect(pickerPanel().hidden).toBe(true);
    expect(document.activeElement).toBe(pickerTrigger());
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("Red");
    act(() => pickerTrigger().click());
    expect(activeSource()).toBe("deck.accountDecks");
    expect(deckButtons()[0].getAttribute("aria-current")).toBe("true");
    showDecks("localDrafts");
    chooseDeck("ST-1 Gaia Red");
    expect(pickerPanel().hidden).toBe(true);
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("ST-1 Gaia Red");
    act(() => pickerTrigger().click());
    expect(activeSource()).toBe("deck.localDrafts");
    expect(deckButtons()[1].getAttribute("aria-current")).toBe("true");
    act(() => {
      deckButtons()[0].focus();
      host.querySelector<HTMLInputElement>(".deck-name")!.focus();
    });
    expect(pickerPanel().hidden).toBe(true);
    act(() => pickerTrigger().click());
    act(() => document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
    expect(pickerPanel().hidden).toBe(true);
    expect(saveDraft).not.toHaveBeenCalled();
  });

  it("keeps a failed draft and consumes only the selected draft after an acknowledged save", async () => {
    token = null;
    await render();
    await useStarter("ST1");
    await useStarter("ST2");
    token = "account-a";
    verified = false;
    await render();
    act(() => pickerTrigger().click());
    chooseDeck("ST-2 Cocytus Blue");
    const transfer = () => buttonByText("deck.saveDraft")!;
    expect(transfer().disabled).toBe(true);

    verified = true;
    await render();
    saveDraft.mockRejectedValueOnce(new Error("connection lost")).mockImplementationOnce(async draft =>
      ({ ...draft, id: "saved-starter" }));
    await act(async () => { transfer().click(); await settle(); });
    expect(host.textContent).toContain("deck.draftSaveError");
    act(() => pickerTrigger().click());
    expect(deckNames()).toContain("ST-2 Cocytus Blue");
    act(() => pickerTrigger().click());

    await act(async () => { transfer().click(); await settle(); });
    act(() => pickerTrigger().click());
    expect(activeSource()).toBe("deck.accountDecks");
    expect(deckNames()).toEqual(["Red", "ST-2 Cocytus Blue"]);
    expect(deckButtons()[1].getAttribute("aria-current")).toBe("true");
    showDecks("localDrafts");
    expect(deckNames()).toEqual(["New Deck", "ST-1 Gaia Red"]);
    const draft = saveDraft.mock.calls[0][0].data;
    expect(draft.main.reduce((total, card) => total + card.count, 0)).toBe(50);
    expect(draft.eggs).toEqual([{ number: "ST2-01", count: 4 }]);
    expect(draft.main.filter(card => ["ST2-06", "ST2-13", "ST2-16"].includes(card.number))).toEqual([
      { number: "ST2-06", count: 4 }, { number: "ST2-13", count: 1 }, { number: "ST2-16", count: 3 },
    ]);
  });
  it("can start a local draft and add a preset before verifying an account", async () => {
    verified = false;
    await render();
    expect(buttonByText("+ deck.new")?.disabled).toBe(true);
    expect(host.querySelector<HTMLSelectElement>("#starter-deck")?.disabled).toBe(true);
    expect(buttonByText("deck.saveDraft")).toBeUndefined();
    act(() => pickerTrigger().click());
    showDecks("localDrafts");
    act(() => buttonByText("deck.createLocalDraft")!.click());
    expect(pickerPanel().hidden).toBe(true);
    expect(buttonByText("deck.saveDraft")?.disabled).toBe(true);
    await useStarter("ST1");
    act(() => pickerTrigger().click());
    expect(deckNames()).toEqual(["New Deck", "ST-1 Gaia Red"]);
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("ST-1 Gaia Red");
    expect(saveDraft).not.toHaveBeenCalled();
    act(() => root.unmount());
    root = createRoot(host);
    await render();
    act(() => pickerTrigger().click());
    expect(deckNames()).toEqual(["New Deck", "ST-1 Gaia Red"]);
  });

  it("can start a local draft when the account decks fail to load", async () => {
    hydrate.mockRejectedValueOnce(new Error("unavailable"));
    await render();
    expect(host.textContent).toContain("deck.loadError");
    act(() => buttonByText("deck.createLocalDraft")!.click());
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("New Deck");
    expect(localStorage.length).toBe(1);
    expect(buttonByText("+ deck.new")?.disabled).toBe(false);
  });

  it("creates blank and preset decks in the edited source even after browsing the other source", async () => {
    await render();
    act(() => pickerTrigger().click());
    showDecks("localDrafts");
    act(() => pickerTrigger().click());
    act(() => buttonByText("+ deck.new")!.click());
    await useStarter("ST2");
    expect(localStorage.length).toBe(0);
    act(() => pickerTrigger().click());
    expect(activeSource()).toBe("deck.accountDecks");
    expect(deckNames()).toEqual(["Red", "New Deck", "ST-2 Cocytus Blue"]);

    showDecks("localDrafts");
    act(() => buttonByText("deck.createLocalDraft")!.click());
    act(() => pickerTrigger().click());
    showDecks("accountDecks");
    act(() => pickerTrigger().click());
    act(() => buttonByText("+ deck.new")!.click());
    await useStarter("ST1");
    expect(localStorage.length).toBe(3);
    act(() => pickerTrigger().click());
    expect(activeSource()).toBe("deck.localDrafts");
    expect(deckNames()).toEqual(["New Deck", "New Deck", "ST-1 Gaia Red"]);
    showDecks("accountDecks");
    expect(deckNames()).toEqual(["Red", "New Deck", "ST-2 Cocytus Blue"]);
  });

  it("closes a delete confirmation if another tab removes its draft", async () => {
    token = null;
    await render();
    await useStarter("ST1");
    token = "account-a";
    await render();
    const remove = [...host.querySelectorAll<HTMLButtonElement>("button")].find(button =>
      button.textContent === "deck.delete")!;
    act(() => remove.click());
    const dialog = host.querySelector('[role="dialog"][aria-labelledby="deck-confirm-title"]');
    expect(dialog?.textContent).toContain("ST-1 Gaia Red");
    const staleConfirm = [...dialog!.querySelectorAll<HTMLButtonElement>("button")].find(button =>
      button.textContent === "deck.confirmDelete")!;
    expect(document.activeElement).toBe(staleConfirm);
    act(() => staleConfirm.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true })));
    expect(document.activeElement).toBe(buttonByText("deck.cancel"));
    const key = Object.keys(localStorage).find(key =>
      localStorage.getItem(key)?.includes("ST-1 Gaia Red"))!;
    await act(async () => {
      localStorage.removeItem(key);
      window.dispatchEvent(new StorageEvent("storage", { key }));
      await settle();
    });
    expect(host.querySelector('[aria-labelledby="deck-confirm-title"]')).toBeNull();
    act(() => staleConfirm.click());
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("Red");
  });
  it("keeps newer local edits when the server acknowledges an older draft", async () => {
    token = null;
    await render();
    await useStarter("ST1");
    token = "account-a";
    await render();
    let confirm: (() => void) | undefined;
    saveDraft.mockImplementationOnce(draft => new Promise(resolve => {
      confirm = () => resolve({ ...draft, id: "saved-starter" });
    }));
    const transfer = buttonByText("deck.saveDraft")!;
    act(() => pickerTrigger().click());
    act(() => transfer.click());
    expect(pickerTrigger().disabled).toBe(true);
    expect([...pickerPanel().querySelectorAll<HTMLButtonElement>("button")].every(button => button.disabled)).toBe(true);
    act(() => document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
    const key = Object.keys(localStorage).find(key =>
      localStorage.getItem(key)?.includes("ST-1 Gaia Red"))!;
    const edited = JSON.parse(localStorage.getItem(key)!) as DeckEntry;
    edited.data.name = "Edited in another tab";
    await act(async () => {
      localStorage.setItem(key, JSON.stringify(edited));
      window.dispatchEvent(new StorageEvent("storage", { key }));
      confirm?.();
      await settle();
    });
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("ST-1 Gaia Red");
    act(() => pickerTrigger().click());
    showDecks("localDrafts");
    expect(deckNames()).toEqual(["New Deck", "Edited in another tab"]);
    expect(host.textContent).toContain("deck.draftSavedKept");
  });
  it("does not remove a stored draft when the acknowledged save came from a failed local write", async () => {
    token = null;
    await render();
    await useStarter("ST1");
    token = "account-a";
    await render();
    const key = Object.keys(localStorage).find(key =>
      localStorage.getItem(key)?.includes("ST-1 Gaia Red"))!;
    const elsewhere = JSON.parse(localStorage.getItem(key)!) as DeckEntry;
    const name = host.querySelector<HTMLInputElement>(".deck-name")!;
    const storedSetItem = Storage.prototype.setItem;
    const stub = vi.spyOn(Storage.prototype, "setItem").mockImplementationOnce(() => {
      throw new DOMException("storage full", "QuotaExceededError");
    });
    await act(async () => {
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(name, "Memory-only edit");
      name.dispatchEvent(new Event("input", { bubbles: true }));
      await settle();
    });
    stub.mockRestore();
    expect(host.textContent).toContain("deck.draftStorageError");
    elsewhere.data.name = "Different edit from a second tab";
    await act(async () => {
      storedSetItem.call(localStorage, key, JSON.stringify(elsewhere));
      window.dispatchEvent(new StorageEvent("storage", { key }));
      await settle();
    });
    saveDraft.mockImplementationOnce(async draft => ({ ...draft, id: "saved-starter" }));
    const transfer = buttonByText("deck.saveDraft")!;
    await act(async () => { transfer.click(); await settle(); });
    expect(saveDraft.mock.calls[0][0].data.name).toBe("Memory-only edit");
    expect(localStorage.getItem(key)).toContain("Different edit from a second tab");
    expect(host.textContent).toContain("deck.draftSavedKept");
  });
  const tileButton = (label: string) => host.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
  /** Type `name` into the add panel's search (fake timers on) and return its result tile. */
  const searchTile = async (name: string) => {
    const search = host.querySelector<HTMLInputElement>('input[aria-label="deck.addPlaceholder"]');
    expect(search).not.toBeNull();
    const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, "value")?.set;
    act(() => {
      setter?.call(search, name);
      search?.dispatchEvent(new Event("input", { bubbles: true }));
    });
    // The debounce, then the query's own notification tick.
    for (let i = 0; i < 10 && !tileButton(name); i++) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(100);
      });
    }
    return tileButton(name);
  };
  const buttonByText = (text: string) => [...host.querySelectorAll("button")].find((b) => b.textContent === text);

  it("keeps deletion retry available for unverified members", async () => {
    verified = false;
    saveFailed = true;
    unsynced.add("deleted-deck");
    await render();
    expect(host.textContent).toContain("deck.unsyncedHint");
    act(() => buttonByText("deck.retry")!.click());
    expect(retrySave).toHaveBeenCalledOnce();
  });

  it("does not offer deletion while an earlier write's result is unknown", async () => {
    await render();
    act(() => buttonByText("deck.delete")!.click());
    expect(buttonByText("deck.confirmDelete")!.disabled).toBe(false);
    needsReload = true;
    await render();
    expect(buttonByText("deck.delete")!.disabled).toBe(true);
    expect(buttonByText("deck.confirmDelete")!.disabled).toBe(true);
    act(() => buttonByText("deck.confirmDelete")!.click());
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("Red");
  });

  it("refuses the shared fifth copy while the RB card detail is unavailable", async () => {
    saved[0].data.main = [{ number: "RB1-004", count: 2 }, { number: "P-009", count: 2 }];
    metaMock.mockImplementation((n) => n === "RB1-004" ? Promise.reject(new Error("503")) : metaDefault!(n));
    vi.mocked(getRulesMeta).mockResolvedValueOnce({
      rules_version: "1", rules_updated: "2026-10-05", card_number_aliases: { "RB1-004": ["P-009"] },
      restriction: { source: "", region: "", effective: "", fetched: "", banned: [], limited: {}, banned_pairs: [] },
    });
    await render();
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 0)); });
    for (const number of ["P-009", "RB1-004"]) {
      act(() => tileButton(number + " +1")?.click());
      await act(async () => { await settle(); });
      expect(persist.mock.calls.at(-1)?.[0][0].data.main).toEqual([{ number: "RB1-004", count: 2 }, { number: "P-009", count: 2 }]);
      expect(host.textContent).toContain("deck.capReachedCombined(numbers=P-009／RB1-004,limit=4)");
    }
  });

  it("retries unavailable rule numbers before allowing the shared fourth copy", async () => {
    saved[0].data.main = [{ number: "RB1-004", count: 2 }, { number: "P-009", count: 1 }];
    metaMock.mockImplementation((n) => n === "RB1-004" ? Promise.reject(new Error("503")) : metaDefault!(n));
    const rules = vi.mocked(getRulesMeta);
    const original = rules.getMockImplementation();
    rules.mockReset().mockRejectedValue(new Error("503"));
    const recovered = {
      rules_version: "1", rules_updated: "2026-10-05", card_number_aliases: { "RB1-004": ["P-009"] },
      restriction: { source: "", region: "", effective: "", fetched: "", banned: [], limited: {}, banned_pairs: [] },
    };
    try {
      await render();
      await act(async () => { await new Promise((resolve) => setTimeout(resolve, 0)); await settle(); });
      const attempts = rules.mock.calls.length;
      rules.mockResolvedValue(recovered);
      act(() => tileButton("P-009 +1")?.click());
      await act(async () => { await settle(); await new Promise((resolve) => setTimeout(resolve, 0)); });
      expect(rules.mock.calls.length).toBeGreaterThan(attempts);
      act(() => tileButton("P-009 +1")?.click());
      expect(persist.mock.calls.at(-1)?.[0][0].data.main).toEqual([{ number: "RB1-004", count: 2 }, { number: "P-009", count: 2 }]);
    } finally {
      rules.mockReset().mockImplementation(original!);
    }
  });
  // The one announced copy of the refusal — the add panel's, nearest the click.
  const refusal = () => host.querySelector('[role="status"]')?.textContent ?? null;
  const AGUMON_AT_CAP = "deck.capReached(card=deckInput.cardLabel(name=Agumon,number=ST1-03),limit=4)";

  /** Mount, then ask for a 5th Agumon: the refusal names the card as name (number). */
  const refuseFifthCopy = async () => {
    await render();
    const plus = tileButton("Agumon +1");
    expect(plus).not.toBeNull();
    await act(async () => {
      plus?.click();
      await settle();
    });
    expect(refusal()).toBe(AGUMON_AT_CAP);
  };

  // The refusal describes THIS deck at the cap; the moment an edit takes it below, the line is
  // false and must go — a bar still saying "at the limit" over 3 copies reads as a stuck builder.
  it("a decrement after the refusal clears the cap-reached line", async () => {
    await refuseFifthCopy();
    await act(async () => {
      tileButton("Agumon −1")?.click();
      await settle();
    });
    expect(refusal()).toBeNull();
    expect(host.textContent).toContain("×3");
  });

  // An import replaces the whole list: whatever was refused belongs to the deck that is gone.
  it("an import after the refusal clears the cap-reached line", async () => {
    decodeMock.mockResolvedValue({ name: "Blue", deck: [{ number: "ST2-03", count: 4 }], "digi-eggs": [] });
    await refuseFifthCopy();
    act(() => buttonByText("↧ deck.import")?.click());
    const ta = host.querySelector("textarea");
    expect(ta).not.toBeNull();
    const setter = Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype, "value")?.set;
    act(() => {
      setter?.call(ta, "BLUECODE");
      ta?.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await act(async () => {
      buttonByText("deck.import")?.click();
      await settle();
    });
    expect(decodeMock).toHaveBeenCalledWith("BLUECODE");
    expect(refusal()).toBeNull();
  });

  // A refusal names one deck at its cap; a switch leaves that deck. Coming back must not revive
  // the line — nothing on the deck says "at the limit" any more, only a stale message would.
  it("a deck switch and back after the refusal leaves the cap-reached line gone", async () => {
    await refuseFifthCopy();
    await act(async () => {
      buttonByText("+ deck.new")?.click();
      await settle();
    });
    expect(refusal()).toBeNull();
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("New Deck");
    act(() => pickerTrigger().click());
    chooseDeck("Red");
    expect(host.querySelector<HTMLInputElement>(".deck-name")?.value).toBe("Red");
    expect(tileButton("Agumon +1")).not.toBeNull();
    expect(refusal()).toBeNull();
  });

  // The search tile carries the card's printed cap and shows it as a chip. A click on it must be
  // judged with that cap, even while the card's detail meta is still on its way: the fallback of
  // 4 would refuse the 5th copy right next to a chip saying 50, and only the second click would
  // get through. Revert `withHit` in addFromResult (pass `metas`) and this fails.
  it("adds a 5th copy from a search hit that prints a 50-copy cap before the card's meta loads", async () => {
    vi.useFakeTimers();
    saved = [
      {
        id: "d1",
        updatedAt: 0,
        data: { name: "Eos", language: "en", eggs: [], main: [{ number: "BT6-085", count: 4, parallelId: 0 }], sideboard: [] },
      },
    ];
    // The detail fetch for the deck's one card never lands during the test.
    metaMock.mockImplementationOnce(() => new Promise(() => undefined));
    searchMock.mockResolvedValue({
      hits: [
        {
          id: "bt6-085",
          card_number: "BT6-085",
          colors: ["yellow"],
          card_type: "digimon",
          level: 3,
          langs: { en: { name: "Eosmon", digi_types: [], arts: [] } },
          deck_copy_limit: 50,
        },
      ],
      total: 1,
      page: 1,
      limit: 30,
    });
    await render();
    expect(host.textContent).toContain("×4");
    const tile = await searchTile("Eosmon");
    expect(tile).not.toBeNull();
    expect(tile?.textContent).toContain("deck.copyLimitBadge(limit=50)");
    // The search tile's "+" hint owns the top-right corner: the chip keeps out of it.
    expect(chipIn(tile)?.className).toContain("bottom-1 right-1");
    await act(async () => {
      tile?.click();
      await settle();
    });
    expect(refusal()).toBeNull();
    expect(host.textContent).toContain("×5");
    // The stack tile's +/- scrim spans the bottom edge: its chip stays top-right.
    expect(chipIn(host.querySelector(".deck-tile__front"))?.className).toContain("right-1 top-1");
  });

  // A hit without a printed cap states what the detail would: the card prints none. Judged
  // before the detail has loaded, a 5th copy from that tile meets the plain 4-copy rule — not a
  // line blaming missing data, and not a detail fetch the hit has already answered. Store the
  // hit's absent cap as "not known yet" and both follow.
  it("refuses a 5th copy from a search hit that prints no cap on the plain rule, and asks for no detail", async () => {
    vi.useFakeTimers();
    // The card's one detail fetch fails; should the click ask again, that answer never lands.
    metaMock.mockRejectedValueOnce(new Error("detail failed: 503"));
    metaMock.mockImplementationOnce(() => new Promise(() => undefined));
    searchMock.mockResolvedValue({
      hits: [
        {
          id: "st1-03",
          card_number: "ST1-03",
          colors: ["red"],
          card_type: "digimon",
          level: 3,
          langs: { en: { name: "Agumon", digi_types: [], arts: [] } },
        },
      ],
      total: 1,
      page: 1,
      limit: 30,
    });
    await render();
    expect(metaMock).toHaveBeenCalledTimes(1);
    expect(host.textContent).toContain("×4");
    const tile = await searchTile("Agumon");
    expect(tile).not.toBeNull();
    expect(chipIn(tile)).toBeUndefined();
    await act(async () => {
      tile?.click();
      await settle();
    });
    expect(refusal()).toBe(AGUMON_AT_CAP);
    expect(host.textContent).toContain("×4");
    expect(metaMock).toHaveBeenCalledTimes(1);
  });

  // The add panel is sticky and its results scroll inside it: with the legality bar scrolled
  // away, a refused tile click has to be answered where the player is looking.
  it("repeats the refusal inside the add panel, and ends it with the bar's", async () => {
    await refuseFifthCopy();
    const copies = () => [...host.querySelectorAll("p")].filter((p) => p.textContent === AGUMON_AT_CAP);
    expect(copies()).toHaveLength(2);
    // Both copies stay in view; one sentence is announced once, from the panel the click was in.
    const announced = host.querySelectorAll('[role="status"]');
    expect(announced).toHaveLength(1);
    expect(announced[0].closest("aside")).not.toBeNull();
    await act(async () => {
      tileButton("Agumon −1")?.click();
      await settle();
    });
    expect(copies()).toHaveLength(0);
    expect(host.querySelector('aside [role="status"]')).toBeNull();
  });

  // One dropped request used to pin a card to the default cap for the whole session, and the
  // refusal then stated the 4-copy rule about a 50-copy card. The refusal now says the data is
  // missing, and is itself the retry: the meta lands, the line ends (4 of 50 is not the cap),
  // the chip shows, the next copy goes in.
  it("retries a card's meta after a transient failure; the refusal meanwhile blames the missing data", async () => {
    saved = [eosDeck()];
    metaMock.mockRejectedValueOnce(new Error("detail failed: 503"));
    let release: (m: CardMeta) => void = () => undefined;
    metaMock.mockImplementationOnce(
      () =>
        new Promise((res) => {
          release = res;
        }),
    );
    await render();
    expect(metaMock).toHaveBeenCalledTimes(1);
    expect(host.textContent).not.toContain("deck.copyLimitBadge");
    await act(async () => {
      tileButton("BT6-085 +1")?.click();
      await settle();
    });
    expect(refusal()).toBe("deck.capReachedUnresolved(card=BT6-085,limit=4)");
    expect(metaMock).toHaveBeenCalledTimes(2);
    await act(async () => {
      release(eosmon);
      await settle();
    });
    expect(refusal()).toBeNull();
    expect(host.textContent).toContain("deck.copyLimitBadge(limit=50)");
    await act(async () => {
      tileButton("Eosmon +1")?.click();
      await settle();
    });
    expect(refusal()).toBeNull();
    expect(host.textContent).toContain("×5");
  });

  // The other way the retried data can land: the card prints no cap, so 4 is the cap after all.
  // The line then stops blaming missing data and states the rule — by the name that just arrived.
  it("restates a refusal on the real cap when the retried meta lands and the cap still holds", async () => {
    metaMock.mockRejectedValueOnce(new Error("detail failed: 503"));
    let release: (m: CardMeta) => void = () => undefined;
    metaMock.mockImplementationOnce(
      () =>
        new Promise((res) => {
          release = res;
        }),
    );
    await render();
    await act(async () => {
      tileButton("ST1-03 +1")?.click();
      await settle();
    });
    expect(refusal()).toBe("deck.capReachedUnresolved(card=ST1-03,limit=4)");
    await act(async () => {
      release(await metaDefault!("ST1-03"));
      await settle();
    });
    expect(refusal()).toBe(AGUMON_AT_CAP);
    expect(host.textContent).toContain("×4");
  });

  // "Not a card" is final; asking again cannot change it, and the refusal must not say the data
  // is "not available yet" — that promises something that never comes.
  it("does not retry a number the API says is not a card, and says its data could not be found", async () => {
    metaMock.mockRejectedValueOnce(new Error("not_found"));
    await render();
    expect(metaMock).toHaveBeenCalledTimes(1);
    for (let i = 0; i < 2; i++) {
      await act(async () => {
        tileButton("ST1-03 +1")?.click();
        await settle();
      });
    }
    expect(refusal()).toBe("deck.capReachedNotFound(card=ST1-03,limit=4)");
    expect(metaMock).toHaveBeenCalledTimes(1);
  });

  // A refusal on the default cap for want of the card's data asks for that data again. When the
  // answer to that very retry is a 404, the line went on promising data on its way: the catch
  // recorded the number as not a card, but nothing the effects read had changed, so nothing
  // re-rendered until the player's next click. The refusal is rewritten where the 404 lands.
  it("switches the refusal to 'not found' when the retry it asked for is answered with a 404", async () => {
    metaMock.mockRejectedValueOnce(new Error("detail failed: 503"));
    let reject: (e: Error) => void = () => undefined;
    metaMock.mockImplementationOnce(
      () =>
        new Promise((_res, rej) => {
          reject = rej;
        }),
    );
    await render();
    await act(async () => {
      tileButton("ST1-03 +1")?.click();
      await settle();
    });
    expect(refusal()).toBe("deck.capReachedUnresolved(card=ST1-03,limit=4)");
    expect(metaMock).toHaveBeenCalledTimes(2);
    await act(async () => {
      reject(new Error("not_found"));
      await settle();
    });
    expect(refusal()).toBe("deck.capReachedNotFound(card=ST1-03,limit=4)");
    expect(metaMock).toHaveBeenCalledTimes(2);
  });

  // The bar's over-copies entry is read with the metas the builder holds: name (number), as the
  // refusal line and the deck-code verdict already say it.
  it("labels an over-copies card in the bar by name once its meta is known", async () => {
    saved = [fullPlayset()];
    saved[0].data.main[0].count = 5;
    await render();
    expect(host.textContent).toContain("deck.over: deckInput.cardLabel(name=Agumon,number=ST1-03) 5/4");
  });

  // A deck whose one failing card sits beside a card that resolves: the load makes two automatic
  // runs for the failing one (the first, then the re-run when the other's meta lands). Those runs
  // used to spend the same budget as the player's clicks, leaving one click's worth of retry and
  // then a line saying "not yet" for good. A click is always answered with a request.
  it("keeps answering the player's retries after the automatic attempts are spent", async () => {
    saved = [mixedDeck()];
    metaMock.mockImplementation((n) => (n === "ST1-02" ? Promise.reject(new Error("detail failed: 503")) : metaDefault!(n)));
    try {
      await render();
      expect(askedFor("ST1-02")).toBe(2);
      for (let i = 1; i <= 3; i++) {
        await act(async () => {
          tileButton("ST1-02 +1")?.click();
          await settle();
        });
        expect(refusal()).toBe("deck.capReachedUnresolved(card=ST1-02,limit=4)");
        expect(askedFor("ST1-02")).toBe(2 + i);
      }
    } finally {
      metaMock.mockImplementation(metaDefault!);
    }
  });
  // On its own the builder asks a bounded number of times — every edit re-runs the effect, and
  // an endless retry of a dead card would ride along with each one. The player's click is not
  // held to that bound.
  it("stops asking on its own after three automatic failures, but still asks on a click", async () => {
    saved = [mixedDeck()];
    metaMock.mockImplementation((n) => (n === "ST1-02" ? Promise.reject(new Error("detail failed: 503")) : metaDefault!(n)));
    try {
      await render();
      expect(askedFor("ST1-02")).toBe(2);
      // An edit elsewhere in the deck is an automatic run: the third and last.
      await act(async () => {
        tileButton("Agumon +1")?.click();
        await settle();
      });
      expect(askedFor("ST1-02")).toBe(3);
      await act(async () => {
        tileButton("Agumon +1")?.click();
        await settle();
      });
      expect(askedFor("ST1-02")).toBe(3);
      await act(async () => {
        tileButton("ST1-02 +1")?.click();
        await settle();
      });
      expect(askedFor("ST1-02")).toBe(4);
    } finally {
      metaMock.mockImplementation(metaDefault!);
    }
  });
  // The bound is on the builder's own runs alone. Were the player's clicks counted too, three of
  // them would spend it, and the next edit's automatic run — the one that would read a recovered
  // card at last — would ask nothing.
  it("still asks on the next automatic run after the player's clicks, which do not count against the bound", async () => {
    saved = [mixedDeck()];
    metaMock.mockImplementation((n) => (n === "ST1-02" ? Promise.reject(new Error("detail failed: 503")) : metaDefault!(n)));
    try {
      await render();
      expect(askedFor("ST1-02")).toBe(2);
      for (let i = 0; i < 3; i++) {
        await act(async () => {
          tileButton("ST1-02 +1")?.click();
          await settle();
        });
      }
      expect(askedFor("ST1-02")).toBe(5);
      // An edit elsewhere in the deck: the third automatic run, still owed after the clicks.
      await act(async () => {
        tileButton("Agumon +1")?.click();
        await settle();
      });
      expect(askedFor("ST1-02")).toBe(6);
      // The bound still counts the automatic runs: the fourth asks nothing.
      await act(async () => {
        tileButton("Agumon +1")?.click();
        await settle();
      });
      expect(askedFor("ST1-02")).toBe(6);
    } finally {
      metaMock.mockImplementation(metaDefault!);
    }
  });
});

/** Four of a card whose meta fetch fails beside one Agumon, whose meta resolves. */
const mixedDeck = (): DeckEntry => ({
  id: "d1",
  updatedAt: 0,
  data: {
    name: "Mixed",
    language: "en",
    eggs: [],
    main: [
      { number: "ST1-02", count: 4, parallelId: 0 },
      { number: "ST1-03", count: 1, parallelId: 0 },
    ],
    sideboard: [],
  },
});
/** How many times the builder asked the API for `number`'s meta. */
const askedFor = (number: string) => metaMock.mock.calls.filter(([n]) => n === number).length;

/** A deck already holding 4 Eosmon, whose printed cap is 50: the 5th copy is legal. */
const eosDeck = (): DeckEntry => ({
  id: "d1",
  updatedAt: 0,
  data: { name: "Eos", language: "en", eggs: [], main: [{ number: "BT6-085", count: 4, parallelId: 0 }], sideboard: [] },
});
const eosmon: CardMeta = {
  number: "BT6-085",
  cardType: "digimon",
  level: 5,
  colors: ["white"],
  langs: { en: { name: "Eosmon" } },
  deckCopyLimit: 50,
};
/** The copy-cap chip inside a tile, if shown. */
const chipIn = (tile: Element | null) =>
  [...(tile?.querySelectorAll("span") ?? [])].find((s) => s.textContent?.includes("deck.copyLimitBadge"));
