// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { emptyDeck, toCodec, type DeckEntry } from "../../lib/deck";
import type { SavedDeck } from "../../api/decks";

let token: string | null = "account-a";
let verified = true;
vi.mock("../auth/AuthProvider", () => ({ useAuth: () => ({ token, user: token ? { email_verified: verified } : null }) }));
vi.mock("../../api/decks", () => ({
  listSavedDecks: vi.fn(), createSavedDeck: vi.fn(), updateSavedDeck: vi.fn(), deleteSavedDeck: vi.fn(),
}));
vi.mock("../../api/client", () => ({
  encodeDeck: vi.fn(async data => JSON.stringify(data)),
  decodeDeck: vi.fn(async code => JSON.parse(code)),
}));
import { createSavedDeck, listSavedDecks, updateSavedDeck, deleteSavedDeck } from "../../api/decks";
import { DeckSyncProvider, useDeckSync } from "./useDeckSync";
import { useDeckChoices } from "./useDeckChoices";
import { AuthApiError } from "../../api/auth";

let host: HTMLDivElement;
let root: Root;
let cache: QueryClient;
let sync: ReturnType<typeof useDeckSync>;
let choices: ReturnType<typeof useDeckChoices>;
let rows: SavedDeck[];
const oldDeck: DeckEntry = {
  id: "local-a", updatedAt: 1,
  data: { ...emptyDeck("Old copy"), main: [{ number: "ST1-03", count: 4 }] },
};
const row = (id: string, name = "Database copy"): SavedDeck => ({
  id, name, updated_at: 2, code: JSON.stringify(toCodec({ ...oldDeck.data, name })),
});
function Harness() { sync = useDeckSync(); choices = useDeckChoices(); return null; }
async function render() {
  await act(async () => {
    root.render(<QueryClientProvider client={cache}><DeckSyncProvider><Harness /></DeckSyncProvider></QueryClientProvider>);
  });
}
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.resetAllMocks();
  localStorage.clear();
  token = "account-a";
  verified = true;
  rows = [];
  vi.mocked(listSavedDecks).mockImplementation(async () => [...rows]);
  vi.mocked(createSavedDeck).mockImplementation(async (_token, name, code) => {
    const created = { id: `created-${rows.length}`, name, code, updated_at: 2 };
    rows.push(created);
    return created;
  });
  vi.mocked(updateSavedDeck).mockImplementation(async (_token, id, body) => ({ ...row(id), ...body }));
  vi.mocked(deleteSavedDeck).mockResolvedValue({ deleted: true });
  host = document.createElement("div"); document.body.append(host);
  root = createRoot(host);
  cache = new QueryClient({ defaultOptions: { queries: { retry: false } } });
});
afterEach(() => { act(() => root.unmount()); cache.clear(); host.remove(); vi.unstubAllGlobals(); vi.restoreAllMocks(); vi.useRealTimers(); });

it("does not recreate a database-deleted deck from the browser copy", async () => {
  localStorage.setItem("digimon.decks.v1", JSON.stringify([oldDeck]));
  localStorage.setItem("digimon.decks.cloudmap.v1", JSON.stringify({ "local-a": "deleted-row" }));
  await render();
  let loaded: DeckEntry[] = [];
  await act(async () => { loaded = await sync.hydrate(); });
  expect(createSavedDeck).not.toHaveBeenCalled();
  expect(loaded).toEqual([]);
  expect(choices.decks).toEqual([]);
});

it("loads the database revision instead of a linked stale browser revision", async () => {
  rows = [row("saved-a")];
  localStorage.setItem("digimon.decks.v1", JSON.stringify([oldDeck]));
  localStorage.setItem("digimon.decks.cloudmap.v1", JSON.stringify({ "local-a": "saved-a" }));
  await render();
  let loaded: DeckEntry[] = [];
  await act(async () => { loaded = await sync.hydrate(); });
  expect(loaded.map(deck => [deck.id, deck.data.name])).toEqual([["saved-a", "Database copy"]]);
  expect(createSavedDeck).not.toHaveBeenCalled();
});

async function hydrate() {
  let decks: DeckEntry[] = [];
  await act(async () => { decks = await sync.hydrate(); });
  return decks;
}
async function advance(ms = 1200) {
  await act(async () => { await vi.advanceTimersByTimeAsync(ms); });
}
function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>(done => { resolve = done; });
  return { promise, resolve };
}

it("never reads or writes browser deck storage, including after edits", async () => {
  const get = vi.spyOn(Storage.prototype, "getItem");
  const set = vi.spyOn(Storage.prototype, "setItem");
  const remove = vi.spyOn(Storage.prototype, "removeItem");
  await render(); await hydrate();
  act(() => sync.persist([oldDeck]));
  await act(async () => { await sync.flush(); });
  const keys = [get, set, remove].flatMap(spy => spy.mock.calls.map(call => call[0]));
  expect(keys.filter(key => key.startsWith("digimon.decks"))).toEqual([]);
});

it("shows only current database rows in match choices, including after refetch", async () => {
  vi.useFakeTimers();
  rows = [row("saved-a")];
  localStorage.setItem("digimon.decks.v1", JSON.stringify([oldDeck]));
  await render(); await advance(0);
  expect(choices.decks.map(deck => deck.id)).toEqual(["saved-a"]);
  rows = [];
  act(() => choices.retry()); await advance(0);
  expect(choices.decks).toEqual([]);
});

it("does not fall back to browser data or write when the initial load fails", async () => {
  vi.useFakeTimers();
  localStorage.setItem("digimon.decks.v1", JSON.stringify([oldDeck]));
  vi.mocked(listSavedDecks).mockRejectedValue(new Error("offline"));
  await render(); await advance(0);
  await act(async () => { await expect(sync.hydrate()).rejects.toThrow("offline"); });
  expect(choices.error).toBe(true);
  expect(choices.decks).toEqual([]);
  act(() => sync.persist([oldDeck]));
  await advance();
  expect(createSavedDeck).not.toHaveBeenCalled();
});

it("serializes a slow creation and later edits into one POST then one PUT", async () => {
  vi.useFakeTimers();
  const created = deferred<SavedDeck>();
  vi.mocked(createSavedDeck).mockReturnValueOnce(created.promise);
  await render(); await hydrate();
  act(() => sync.persist([oldDeck])); await advance();
  const edited = { ...oldDeck, data: { ...oldDeck.data, name: "Edited while saving" } };
  act(() => sync.persist([edited])); await advance();
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(updateSavedDeck).not.toHaveBeenCalled();
  await act(async () => { created.resolve(row("created-id")); });
  await advance();
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(updateSavedDeck).toHaveBeenCalledTimes(1);
  expect(updateSavedDeck).toHaveBeenCalledWith("account-a", "created-id", expect.objectContaining({ name: edited.data.name }));
  expect(sync.syncing).toBe(false);
  expect(sync.unsynced.size).toBe(0);
});

it("remembers a pending save across editor navigation and hydrates after it finishes", async () => {
  vi.useFakeTimers();
  await render(); await hydrate();
  act(() => sync.persist([oldDeck]));
  const loaded = await hydrate();
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(loaded.map(deck => deck.id)).toEqual(["created-0"]);
  expect(sync.unsynced.size).toBe(0);
});

it("deletes a draft removed while its creation was in flight", async () => {
  vi.useFakeTimers();
  const created = deferred<SavedDeck>();
  vi.mocked(createSavedDeck).mockReturnValueOnce(created.promise);
  await render(); await hydrate();
  act(() => sync.persist([oldDeck])); await advance();
  act(() => sync.persist([]));
  await act(async () => { created.resolve(row("created-id")); });
  await advance();
  expect(deleteSavedDeck).toHaveBeenCalledWith("account-a", "created-id");
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(sync.unsynced.size).toBe(0);
});

it("never turns a missing database row into a new POST", async () => {
  vi.useFakeTimers(); rows = [row("saved-a")];
  await render(); const decks = await hydrate();
  vi.mocked(updateSavedDeck).mockRejectedValue(new AuthApiError(404, "gone"));
  const edited = [{ ...decks[0], data: { ...decks[0].data, name: "Changed" } }];
  act(() => sync.persist(edited)); await advance();
  act(() => sync.persist([...edited])); await advance();
  act(() => sync.retry()); await advance();
  expect(updateSavedDeck).toHaveBeenCalledTimes(1);
  expect(createSavedDeck).not.toHaveBeenCalled();
  expect(sync.needsReload).toBe(true);
  expect(sync.unsynced.size).toBe(1);
});

it("does not retry an ambiguous creation and risk a second database row", async () => {
  vi.useFakeTimers();
  await render(); await hydrate();
  vi.mocked(createSavedDeck).mockRejectedValue(new Error("response lost"));
  act(() => sync.persist([oldDeck])); await advance();
  act(() => sync.retry()); await advance();
  act(() => sync.persist([{ ...oldDeck, data: { ...oldDeck.data, name: "Another edit" } }])); await advance();
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(sync.needsReload).toBe(true);
  expect(sync.unsynced.size).toBe(1);
});

it("retries failed updates and deletions using their existing database IDs", async () => {
  vi.useFakeTimers(); rows = [row("saved-a"), row("saved-b")];
  await render(); const decks = await hydrate();
  vi.mocked(updateSavedDeck).mockRejectedValueOnce(new Error("offline"));
  vi.mocked(deleteSavedDeck).mockRejectedValueOnce(new Error("offline"));
  act(() => sync.persist([{ ...decks[0], data: { ...decks[0].data, name: "Changed" } }])); await advance();
  expect(sync.unsynced.size).toBe(2);
  act(() => sync.retry()); await advance();
  expect(createSavedDeck).not.toHaveBeenCalled();
  expect(updateSavedDeck).toHaveBeenCalledTimes(2);
  expect(deleteSavedDeck).toHaveBeenCalledTimes(2);
  expect(sync.unsynced.size).toBe(0);
});

it("does not upload empty placeholders but saves an existing deck cleared to empty", async () => {
  vi.useFakeTimers(); rows = [row("saved-a")];
  await render(); const decks = await hydrate();
  act(() => sync.persist([{ ...decks[0], data: emptyDeck("Cleared") }, { ...oldDeck, data: emptyDeck() }]));
  await advance();
  expect(createSavedDeck).not.toHaveBeenCalled();
  expect(updateSavedDeck).toHaveBeenCalledTimes(1);
});

it("cancels queued writes on account change and never exposes the old account list", async () => {
  vi.useFakeTimers(); rows = [row("saved-a")];
  await render(); const decks = await hydrate(); await advance(0);
  act(() => sync.persist([{ ...decks[0], data: { ...decks[0].data, name: "Changed" } }]));
  token = "account-b";
  rows = [row("saved-b", "B")];
  await render(); await advance();
  expect(choices.decks.map(deck => deck.id)).toEqual(["saved-b"]);
  expect(updateSavedDeck).not.toHaveBeenCalled();
  expect(createSavedDeck).not.toHaveBeenCalled();
});

it("ignores a late account response and stops subsequent writes after logout", async () => {
  vi.useFakeTimers();
  const created = deferred<SavedDeck>();
  vi.mocked(createSavedDeck).mockReturnValueOnce(created.promise);
  await render(); await hydrate();
  act(() => sync.persist([oldDeck, { ...oldDeck, id: "second" }])); await advance();
  token = null;
  await render();
  await act(async () => { created.resolve(row("created-id")); });
  await advance();
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(choices.decks).toEqual([]);
  expect(sync.unsynced.size).toBe(0);
});

it("saves a reverted edit after an uncertain update instead of trusting the old snapshot", async () => {
  vi.useFakeTimers(); rows = [row("saved-a")];
  await render(); const decks = await hydrate();
  vi.mocked(updateSavedDeck).mockImplementationOnce(async (_token, id, body) => {
    rows = [{ ...row(id), ...body }];
    throw new Error("committed, response lost");
  });
  act(() => sync.persist([{ ...decks[0], data: { ...decks[0].data, name: "Changed" } }])); await advance();
  expect(rows[0].name).toBe("Changed");
  act(() => sync.persist(decks)); await advance();
  expect(updateSavedDeck).toHaveBeenCalledTimes(2);
  expect(updateSavedDeck).toHaveBeenLastCalledWith("account-a", "saved-a", expect.objectContaining({ name: decks[0].data.name }));
  expect(sync.unsynced.size).toBe(0);
});

it("clears a rejected new draft's save error when its cards are removed", async () => {
  vi.useFakeTimers(); await render(); await hydrate();
  vi.mocked(createSavedDeck).mockRejectedValueOnce(new AuthApiError(422, "deck limit"));
  act(() => sync.persist([oldDeck])); await advance();
  expect(sync.unsynced.size).toBe(1);
  act(() => sync.persist([{ ...oldDeck, data: emptyDeck() }])); await advance();
  expect(sync.unsynced.size).toBe(0);
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
});

it("retains an uncertain POST warning if the editor removes that draft", async () => {
  vi.useFakeTimers(); await render(); await hydrate();
  vi.mocked(createSavedDeck).mockImplementationOnce(async (_token, name, code) => {
    rows.push({ id: "response-lost", name, code, updated_at: 3 });
    throw new Error("committed, response lost");
  });
  act(() => sync.persist([oldDeck])); await advance();
  act(() => sync.persist([])); await advance();
  expect(rows).toHaveLength(1);
  expect(sync.unsynced.size).toBe(1);
  expect(sync.needsReload).toBe(true);
  expect(deleteSavedDeck).not.toHaveBeenCalled();
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
});

it("keeps unverified edits as drafts and saves after email verification", async () => {
  vi.useFakeTimers(); verified = false; rows = [row("saved-a")];
  await render(); const decks = await hydrate();
  const edited = [{ ...decks[0], data: { ...decks[0].data, name: "Unverified draft" } }, oldDeck];
  act(() => sync.persist(edited)); await advance();
  expect(updateSavedDeck).not.toHaveBeenCalled();
  expect(createSavedDeck).not.toHaveBeenCalled();
  expect(await hydrate()).toEqual(edited);
  verified = true; await render(); await advance();
  expect(updateSavedDeck).toHaveBeenCalledTimes(1);
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(sync.unsynced.size).toBe(0);
});

it.each(["resource_busy", "protection_unavailable"])("can manually retry a new deck refused before writing: %s", async marker => {
  vi.useFakeTimers(); await render(); await hydrate();
  vi.mocked(createSavedDeck).mockRejectedValueOnce(new AuthApiError(503, marker));
  act(() => sync.persist([oldDeck])); await advance();
  expect(sync.unsynced.has(oldDeck.id)).toBe(true);
  expect(sync.needsReload).toBe(false);
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  act(() => sync.retry()); await advance();
  expect(createSavedDeck).toHaveBeenCalledTimes(2);
  expect(sync.unsynced.size).toBe(0);
});

it("adopts an acknowledged browser draft without creating it again in normal sync", async () => {
  await render();
  const initial = await hydrate();
  let imported: DeckEntry | null = null;
  await act(async () => { imported = await sync.saveDraft(oldDeck); });
  expect(createSavedDeck).toHaveBeenCalledExactlyOnceWith(
    "account-a", oldDeck.data.name, JSON.stringify(toCodec(oldDeck.data)), oldDeck.id,
  );
  expect(imported).toMatchObject({ id: "created-0", data: oldDeck.data });
  if (!imported) throw new Error("expected a confirmed draft");
  const confirmed = imported;
  await act(async () => { sync.persist([...initial, confirmed]); await sync.flush(); });
  expect(createSavedDeck).toHaveBeenCalledTimes(1);
  expect(updateSavedDeck).not.toHaveBeenCalled();
  expect(deleteSavedDeck).not.toHaveBeenCalled();
});
