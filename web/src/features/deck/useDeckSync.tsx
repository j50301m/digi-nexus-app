import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { encodeDeck } from "../../api/client";
import { createSavedDeck, deleteSavedDeck, updateSavedDeck } from "../../api/decks";
import { AuthApiError } from "../../api/auth";
import { isEmptyDeck, toCodec, type DeckEntry } from "../../lib/deck";
import { useAuth } from "../auth/AuthProvider";
import { savedDeckQuery } from "./savedDecks";

const SAVE_DELAY_MS = 1200;
const fingerprint = (deck: DeckEntry) => JSON.stringify(toCodec(deck.data));
type Accepted = { id: string; fingerprint: string };
function newSession(token: string | null) {
  return {
    token, hydrated: false, desired: null as DeckEntry[] | null, pending: null as DeckEntry[] | null,
    accepted: new Map<string, Accepted>(), imported: new Map<string, Accepted>(), failed: new Set<string>(), blocked: new Set<string>(),
    timer: null as number | null, running: null as Promise<void> | null,
  };
}

interface DeckSync {
  hydrate: () => Promise<DeckEntry[]>;
  persist: (decks: DeckEntry[]) => void;
  flush: () => Promise<void>;
  retry: () => void;
  saveDraft: (draft: DeckEntry) => Promise<DeckEntry | null>;
  unsynced: ReadonlySet<string>;
  syncing: boolean;
  needsReload: boolean;
  failed: boolean;
}
const Context = createContext<DeckSync | null>(null);

/** Own pending saves across route changes; account changes discard this lifetime. */
export function DeckSyncProvider({ children }: { children: ReactNode }) {
  const { token, user } = useAuth();
  const canSave = user?.email_verified === true;
  const saveAllowed = useRef(canSave);
  saveAllowed.current = canSave;
  const cache = useQueryClient();
  const session = useMemo(() => newSession(token), [token]);
  const current = useRef<ReturnType<typeof newSession> | null>(session);
  current.current = session;
  const [status, setStatus] = useState({ session, syncing: false, unsynced: new Set<string>(), needsReload: false, failed: false });

  const report = useCallback(() => {
    if (current.current !== session) return;
    const dirty = new Set(session.failed);
    for (const deck of session.desired ?? []) {
      const saved = session.accepted.get(deck.id);
      if ((!isEmptyDeck(deck) || saved) && saved?.fingerprint !== fingerprint(deck)) dirty.add(deck.id);
    }
    for (const id of session.accepted.keys()) {
      if (session.desired && !session.desired.some(deck => deck.id === id)) dirty.add(id);
    }
    setStatus({ session, syncing: !!session.running || session.timer !== null, unsynced: dirty, needsReload: !!session.blocked.size, failed: session.failed.size > 0 });
  }, [session]);

  const flush = useCallback((): Promise<void> => {
    if (session.timer !== null) { window.clearTimeout(session.timer); session.timer = null; }
    if (session.running) return session.running;
    if (!session.token || !session.hydrated || !session.pending || current.current !== session) {
      report();
      return Promise.resolve();
    }
    const tok = session.token;
    // Begin in a microtask so running is set before the first status update.
    session.running = Promise.resolve().then(async () => {
      while (session.pending && current.current === session) {
        const decks = session.pending;
        session.pending = null;
        const liveIds = new Set(decks.map(deck => deck.id));
        for (const [localId, saved] of [...session.accepted]) {
          if (liveIds.has(localId)) continue;
          if (current.current !== session) return;
          try {
            await deleteSavedDeck(tok, saved.id);
            session.accepted.delete(localId);
            session.failed.delete(localId);
            session.blocked.delete(localId);
          } catch (error) {
            if (error instanceof AuthApiError && error.status === 404) {
              session.accepted.delete(localId);
              session.failed.delete(localId);
              session.blocked.delete(localId);
            } else session.failed.add(localId);
          }
        }
        for (const deck of decks) {
          if (current.current !== session) return;
          if (!saveAllowed.current) continue;
          const saved = session.accepted.get(deck.id);
          if (session.blocked.has(deck.id)) continue;
          if (!saved && isEmptyDeck(deck)) { session.failed.delete(deck.id); continue; }
          const next = fingerprint(deck);
          if (saved?.fingerprint === next && !session.failed.has(deck.id)) continue;
          let code: string;
          try { code = await encodeDeck(toCodec(deck.data)); }
          catch { session.failed.add(deck.id); continue; }
          if (current.current !== session) return;
          if (!saveAllowed.current) continue;
          try {
            const row = saved
              ? await updateSavedDeck(tok, saved.id, { name: deck.data.name, code })
              : await createSavedDeck(tok, deck.data.name, code);
            session.accepted.set(deck.id, { id: row.id, fingerprint: next });
            session.failed.delete(deck.id);
          } catch (error) {
            session.failed.add(deck.id);
            // A missing row stays deleted; an uncertain POST must not be repeated.
            const refused = error instanceof AuthApiError && error.status === 503 &&
              (error.message === "resource_busy" || error.message === "protection_unavailable");
            if ((saved && error instanceof AuthApiError && error.status === 404) ||
                (!saved && !refused && (!(error instanceof AuthApiError) || error.status >= 500))) {
              session.blocked.add(deck.id);
            }
          }
        }
        if (current.current === session) {
          await cache.invalidateQueries({ queryKey: savedDeckQuery(tok).queryKey });
        }
      }
    }).finally(() => { session.running = null; report(); });
    report();
    return session.running;
  }, [session, cache, report]);

  const hydrate = useCallback(async () => {
    await flush();
    if (current.current !== session) return [];
    if (session.desired && (session.failed.size || session.desired.some(deck =>
      (!isEmptyDeck(deck) || session.accepted.has(deck.id)) && session.accepted.get(deck.id)?.fingerprint !== fingerprint(deck)))) return session.desired;
    const decks = await cache.fetchQuery(savedDeckQuery(session.token));
    if (current.current !== session) return [];
    session.accepted = new Map(decks.map(deck => [deck.id, { id: deck.id, fingerprint: fingerprint(deck) }]));
    session.desired = decks;
    session.hydrated = true;
    report();
    return decks;
  }, [session, cache, flush, report]);

  const persist = useCallback((decks: DeckEntry[]) => {
    if (!session.token || !session.hydrated || current.current !== session) return;
    if (session.desired === decks) return;
    for (const deck of decks) {
      const imported = session.imported.get(deck.id);
      if (imported) {
        session.accepted.set(deck.id, imported);
        session.imported.delete(deck.id);
      }
    }
    for (const id of session.failed) {
      if (!session.accepted.has(id) && !session.blocked.has(id) && !decks.some(deck => deck.id === id)) {
        session.failed.delete(id);
        session.blocked.delete(id);
      }
    }
    session.desired = decks;
    session.pending = decks;
    if (session.timer !== null) window.clearTimeout(session.timer);
    session.timer = window.setTimeout(() => { void flush(); }, SAVE_DELAY_MS);
    report();
  }, [session, flush, report]);

  const saveDraft = useCallback(async (draft: DeckEntry): Promise<DeckEntry | null> => {
    if (!session.token || !session.hydrated || !saveAllowed.current || current.current !== session) return null;
    const data = { ...draft.data, name: draft.data.name.trim() };
    const code = await encodeDeck(toCodec(data));
    if (!saveAllowed.current || current.current !== session) return null;
    const row = await createSavedDeck(session.token, data.name, code, draft.id);
    if (current.current !== session) return null;
    const accepted = { id: row.id, data, updatedAt: row.updated_at };
    // Adopt the confirmed row only when the editor includes it in its next save snapshot.
    session.imported.set(row.id, { id: row.id, fingerprint: fingerprint(accepted) });
    void cache.invalidateQueries({ queryKey: savedDeckQuery(session.token).queryKey });
    return accepted;
  }, [cache, session]);

  const retry = useCallback(() => {
    session.pending = session.desired;
    void flush();
  }, [session, flush]);

  useEffect(() => {
    if (canSave && session.hydrated && session.desired) {
      session.pending = session.desired;
      void flush();
    }
  }, [canSave, session, flush]);

  useEffect(() => {
    current.current = session;
    const beforeUnload = (event: BeforeUnloadEvent) => {
      const dirty = session.desired?.some(deck => (!isEmptyDeck(deck) || session.accepted.has(deck.id)) && session.accepted.get(deck.id)?.fingerprint !== fingerprint(deck));
      if (session.pending || session.running || session.failed.size || dirty) {
        event.preventDefault(); event.returnValue = "";
      }
    };
    window.addEventListener("beforeunload", beforeUnload);
    return () => {
      if (current.current === session) current.current = null;
      if (session.timer !== null) window.clearTimeout(session.timer);
      window.removeEventListener("beforeunload", beforeUnload);
    };
  }, [session]);

  const value = useMemo(() => ({
    hydrate, persist, flush, retry, saveDraft,
    unsynced: status.session === session ? status.unsynced : new Set<string>(),
    syncing: status.session === session && status.syncing,
    needsReload: status.session === session && status.needsReload,
    failed: status.session === session && status.failed,
  }), [hydrate, persist, flush, retry, saveDraft, status, session]);
  return <Context.Provider value={value}>{children}</Context.Provider>;
}

export function useDeckSync(): DeckSync {
  const context = useContext(Context);
  if (!context) throw new Error("useDeckSync requires DeckSyncProvider");
  return context;
}
