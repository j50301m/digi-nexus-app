import { useCallback, useEffect, useRef, useState } from "react";
import type { DeckCard, DeckData, DeckEntry } from "../../lib/deck";

const PREFIX = "diginexus.guest-deck.v1.";
const DRAFTS_CHANGED = "diginexus:guest-decks";

function withDraftLock<T>(id: string, action: () => T): Promise<T> {
  return navigator.locks ? navigator.locks.request(PREFIX + id, action) : Promise.resolve(action());
}

function isCard(value: unknown): value is DeckCard {
  if (!value || typeof value !== "object") return false;
  const card = value as Partial<DeckCard>;
  return typeof card.number === "string" && Number.isSafeInteger(card.count) && (card.count ?? 0) > 0 &&
    (card.parallelId === undefined || Number.isSafeInteger(card.parallelId) && card.parallelId >= 0);
}

function isDeck(value: unknown): value is DeckData {
  if (!value || typeof value !== "object") return false;
  const deck = value as Partial<DeckData>;
  return typeof deck.name === "string" && typeof deck.language === "string" &&
    (deck.icon === undefined || typeof deck.icon === "string") &&
    [deck.eggs, deck.main, deck.sideboard].every(pile => Array.isArray(pile) && pile.every(isCard));
}

function parse(raw: string | null, key: string): DeckEntry | undefined {
  if (!raw) return;
  try {
    const entry = JSON.parse(raw) as Partial<DeckEntry> | null;
    if (entry && typeof entry.id === "string" && key === PREFIX + entry.id &&
        typeof entry.updatedAt === "number" && Number.isFinite(entry.updatedAt) && isDeck(entry.data)) {
      return { id: entry.id, updatedAt: entry.updatedAt, data: entry.data };
    }
  } catch {
    // Ignore an unreadable entry without discarding the other drafts.
  }
}

function storedDrafts(): DeckEntry[] {
  const saved: DeckEntry[] = [];
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i);
    if (!key?.startsWith(PREFIX)) continue;
    const draft = parse(localStorage.getItem(key), key);
    if (draft) saved.push(draft);
  }
  return saved;
}

export function useGuestDecks() {
  const [drafts, setDrafts] = useState<DeckEntry[]>(() => {
    try { return storedDrafts(); } catch { return []; }
  });
  const current = useRef(drafts);
  const volatile = useRef(new Map<string, DeckEntry | null>());
  const pending = useRef(new Map<string, DeckEntry>());
  const [storageFailed, setStorageFailed] = useState(false);

  const readDrafts = useCallback(() => {
    const latest = new Map<string, DeckEntry | null>();
    let saved: DeckEntry[];
    try { saved = storedDrafts(); } catch { return current.current; }
    for (const entry of saved) latest.set(entry.id, entry);
    for (const [id, entry] of volatile.current) latest.set(id, entry);
    for (const [id, entry] of pending.current) latest.set(id, entry);
    return [...latest.values()].filter((entry): entry is DeckEntry => entry !== null);
  }, []);

  const readOne = useCallback((id: string) => {
    if (volatile.current.has(id)) return volatile.current.get(id) ?? undefined;
    try { return parse(localStorage.getItem(PREFIX + id), PREFIX + id); }
    catch { return current.current.find(draft => draft.id === id); }
  }, []);

  const refresh = useCallback(() => {
    current.current = readDrafts();
    setDrafts(current.current);
  }, [readDrafts]);

  useEffect(() => {
    const onStorage = (event: StorageEvent) => {
      if (event.key === null || event.key.startsWith(PREFIX)) refresh();
    };
    const beforeUnload = (event: BeforeUnloadEvent) => {
      if (!pending.current.size && !volatile.current.size) return;
      event.preventDefault();
      event.returnValue = "";
    };
    window.addEventListener("storage", onStorage);
    window.addEventListener(DRAFTS_CHANGED, refresh);
    window.addEventListener("beforeunload", beforeUnload);
    return () => {
      window.removeEventListener("storage", onStorage);
      window.removeEventListener(DRAFTS_CHANGED, refresh);
      window.removeEventListener("beforeunload", beforeUnload);
    };
  }, [refresh]);

  const write = useCallback((id: string, entry: DeckEntry | null, keepOnFailure = false) => {
    try {
      if (entry) localStorage.setItem(PREFIX + id, JSON.stringify(entry));
      else localStorage.removeItem(PREFIX + id);
      volatile.current.delete(id);
    } catch {
      setStorageFailed(true);
      if (keepOnFailure) return false;
      volatile.current.set(id, entry);
    }
    current.current = current.current.filter(existing => existing.id !== id);
    if (entry) current.current.push(entry);
    const saved = !volatile.current.has(id);
    if (saved) {
      setStorageFailed(volatile.current.size > 0);
      window.dispatchEvent(new Event(DRAFTS_CHANGED));
    } else {
      refresh();
    }
    return saved;
  }, [refresh]);

  const addDraft = useCallback((entry: DeckEntry) => write(entry.id, entry), [write]);
  const editDraft = useCallback((id: string, edit: (data: DeckData) => DeckData) => {
    const entry = current.current.find(draft => draft.id === id);
    if (!entry) return;
    const optimistic = { ...entry, data: edit(entry.data), updatedAt: Date.now() };
    pending.current.set(id, optimistic);
    current.current = current.current.map(item => item.id === id ? optimistic : item);
    setDrafts(current.current);
    void withDraftLock(id, () => {
      const latest = readOne(id) ?? entry;
      write(id, { ...latest, data: edit(latest.data), updatedAt: Date.now() });
    }).catch(() => {
      volatile.current.set(id, optimistic);
      setStorageFailed(true);
    }).finally(() => {
      if (pending.current.get(id) === optimistic) pending.current.delete(id);
      refresh();
    });
  }, [readOne, refresh, write]);

  const removeDraft = useCallback(async (id: string, saved?: DeckEntry) => {
    // Without cross-tab coordination, keep any local copy after an upload.
    if (saved && !navigator.locks) return false;
    try {
      return await withDraftLock(id, () => {
        if (saved && volatile.current.has(id)) return false;
        const entry = saved ? parse(localStorage.getItem(PREFIX + id), PREFIX + id) : readOne(id);
        if (!entry) return true;
        if (saved && JSON.stringify(entry.data) !== JSON.stringify(saved.data)) return false;
        return write(id, null, !!saved);
      });
    } catch {
      setStorageFailed(true);
      return false;
    }
  }, [readOne, write]);

  return { drafts, readDrafts, addDraft, editDraft, removeDraft, storageFailed };
}
