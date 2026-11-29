import { matchResult } from "../../lib/matchResult";
// The online-play client: ONE WebSocket per tab, shared by the lobby, the room
// and the match screens via context. Mounted as a layout route around the online pages, so
// the connection survives navigation between them and closes when leaving the online area.
//
// All server pushes funnel into one reducer; consumers read slices of the store and send
// ClientMsg frames. The match slice mirrors the MatchController contract so the battle
// table renders online play exactly like hotseat.
import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useReducer,
  useRef,
} from "react";
import { Outlet } from "react-router-dom";
import { useTranslation } from "react-i18next";
import type {
  Action,
  Answer,
  CardDisplay,
  ClientEvent,
  ClientMsg,
  LiveErrorCode,
  RestrictionViolation,
  LogEntry,
  MatchState,
  RoomView,
  RoomClientMsg,
  ServerMsg,
} from "../../types";
import { useAuth } from "../auth/AuthProvider";
import MemberGate from "../auth/MemberGate";
import { clearDown, probeNow, getRecoveryVersion, subscribe } from "../../lib/maintenance";
import { API_URL } from "../../lib/apiOrigin";
import { ENGINE_STEP_FAILED } from "../../lib/serverError";

const WS_URL = `${API_URL.replace(/^http/, "ws")}/v1/ws`;

export type ConnStatus = "connecting" | "open" | "closed";

export interface OnlineMatchSlice {
  matchId: string;
  yourSeat: number;
  state: MatchState;
  nonce: number;
}

type MatchFrame = Extract<ServerMsg, { type: "State" | "MatchStarted" }>;
type LogFrame = Extract<ServerMsg, { type: "LogDelta" }>;
interface DeferredMatch {
  roomId: string;
  matchId: string;
  frame: MatchFrame | null;
  log: LogFrame | null;
}

function mergeEntries(old: LogEntry[], added: LogEntry[]): LogEntry[] {
  const entries = new Map(old.map((entry) => [entry.seq, entry]));
  for (const entry of added) if (!entries.has(entry.seq)) entries.set(entry.seq, entry);
  return [...entries.values()].sort((a, b) => a.seq - b.seq);
}

export interface OnlineState {
  conn: ConnStatus;
  sync: "ready" | "reconnecting" | "synchronizing" | "failed";
  syncToken: string | null;
  serviceEpoch: string | null;
  displayName: string | null;
  /** The room this client is currently in (server-projected, own view). */
  room: RoomView | null;
  roomBindingVersion: string | null;
  roomBindingId: string | null;
  /** Set when the server closed our room (the other member left) — UI returns to lobby. */
  roomClosed: boolean;
  match: OnlineMatchSlice | null;
  deferredMatch: DeferredMatch | null;
  log: { entries: LogEntry[]; cards: Record<string, CardDisplay> };
  /** Events the CURRENT uncommitted action has delivered so far — each push
   * carries only its delta, so plain accumulation is exact; cleared on commit (the log
   * entry then carries the full list). Feeds the log's "in progress" section. */
  inFlight: ClientEvent[];
  /** Last submit/server error (cleared on the next successful push). */
  error: { code: LiveErrorCode; message: string; violations?: RestrictionViolation[] } | null;
  /** True between sending an Act/Answer and the next State/Error push. */
  pending: boolean;
  textReviewRequired: boolean;
  /** The opponent dropped mid-game; they forfeit in `graceSecs` unless they return. */
  oppOffline: { graceSecs: number } | null;
  oppPresenceRevision: string | null;
}

export const initial: OnlineState = {
  conn: "connecting",
  sync: "synchronizing",
  syncToken: null,
  serviceEpoch: null,
  displayName: null,
  room: null,
  roomBindingVersion: null,
  roomBindingId: null,
  roomClosed: false,
  match: null,
  deferredMatch: null,
  log: { entries: [], cards: {} },
  inFlight: [],
  error: null,
  pending: false,
  textReviewRequired: false,
  oppOffline: null,
  oppPresenceRevision: null,
};

/** Error codes that belong to the DECK-pick flow (drive DeckCodeInput's rejected state). */
export const DECK_ERROR_CODES: LiveErrorCode[] = [
  "DeckRestricted",
  "DeckInvalid",
  "DeckIllegal",
  "DeckUnsupported",
];

export type Ev =
  | { t: "conn"; conn: ConnStatus }
  | { t: "msg"; msg: ServerMsg }
  | { t: "sent-input" }
  | { t: "deck-pick-started" }
  | { t: "password-attempt" }
  | { t: "entered-room" }
  | { t: "left-room" }
  | { t: "exited-match" };

// Exported for unit tests (pure; the provider is the only runtime caller).
export function reduce(s: OnlineState, ev: Ev): OnlineState {
  switch (ev.t) {
    case "conn":
      return { ...s, conn: ev.conn, ...(ev.conn !== "open" ? { sync: "synchronizing", syncToken: null, pending: false } as const : {}) };
    case "sent-input":
      return { ...s, pending: true, error: null };
    // A fresh pick supersedes the previous verdict — without this, a rejected pick's error
    // would keep showing after the player fixes the deck.
    case "deck-pick-started":
      return { ...s, error: null };
    // A password attempt supersedes a previous PASSWORD verdict, but must not
    // eat an unrelated deck rejection that is still guiding the player (the two flows
    // share the single error slot).
    case "password-attempt":
      return s.error && DECK_ERROR_CODES.includes(s.error.code) ? s : { ...s, error: null };
    case "entered-room":
      return { ...s, roomClosed: false, match: null, deferredMatch: null, log: initial.log, inFlight: [], error: null, textReviewRequired: false };
    case "left-room":
      return { ...s, room: null, roomBindingId: null, deferredMatch: null, roomClosed: false, textReviewRequired: false };
    case "exited-match":
      // Walking away from a finished match: drop BOTH the match and the room slice, or the
      // lobby/room pages bounce the user straight back to the dead board (issue 6).
      return { ...s, match: null, deferredMatch: null, log: initial.log, inFlight: [], room: null, roomBindingId: null, roomClosed: false, oppOffline: null, textReviewRequired: false };
    case "msg":
      return onMsg(s, ev.msg);
  }
}

function hydrateMatch(s: OnlineState): OnlineState {
  const deferred = s.deferredMatch;
  if (!deferred || s.room?.room_id !== deferred.roomId || s.room.match_id !== deferred.matchId
    || (!s.match && !deferred.frame)) return s;
  let next: OnlineState = { ...s, deferredMatch: null };
  if (deferred.frame) next = onMsg(next, deferred.frame);
  if (deferred.log) next = onMsg(next, deferred.log);
  return next;
}

function onMsg(s: OnlineState, m: ServerMsg): OnlineState {
  if (m.type === "State" || m.type === "MatchStarted" || m.type === "LogDelta") {
    const matchId = m.type === "State" ? m.state.match_id : m.match_id;
    const roomId = m.room_id ?? s.room?.room_id;
    if (!roomId || roomId !== (s.room?.room_id ?? s.roomBindingId)) return s;
    if (m.type === "MatchStarted" && m.state.match_id !== matchId) return s;
    if (!s.room?.match_id || (m.type === "LogDelta" && !s.match)) {
      if (s.deferredMatch && s.deferredMatch.matchId !== matchId) return s;
      const deferred = s.deferredMatch ?? { roomId, matchId, frame: null, log: null };
      if (m.type === "LogDelta") {
        const required = !!deferred.log?.text_review_required || !!m.text_review_required;
        return { ...s, deferredMatch: { ...deferred, log: { ...m,
          entries: mergeEntries(deferred.log?.entries ?? [], m.entries),
          cards: required ? {} : { ...deferred.log?.cards, ...m.cards }, text_review_required: required,
        } } };
      }
      if (deferred.frame && m.nonce < deferred.frame.nonce) return s;
      return { ...s, deferredMatch: { ...deferred, frame: m } };
    }
  }
  switch (m.type) {
    case "SyncStatus":
      return { ...s, sync: m.state, syncToken: null, pending: false };
    case "Synchronized": {
      if (!/^\d+$/.test(m.room_binding_version) || !m.sync_token) return s;
      const serviceEpoch = m.service_epoch ?? null;
      if (s.roomBindingVersion != null && BigInt(m.room_binding_version) < BigInt(s.roomBindingVersion)) {
        return { ...s, serviceEpoch, sync: "ready", syncToken: m.sync_token, pending: false };
      }
      if (m.room_id == null) {
        const terminal = s.match != null && matchResult(s.match.state) != null;
        return { ...s, serviceEpoch, sync: "ready", syncToken: m.sync_token, pending: false, room: null, roomBindingId: null,
          roomBindingVersion: m.room_binding_version, deferredMatch: null,
          match: terminal ? s.match : null, log: terminal ? s.log : initial.log,
          inFlight: terminal ? s.inFlight : [], oppOffline: null, oppPresenceRevision: null };
      }
      return { ...s, serviceEpoch, sync: s.room?.room_id === m.room_id ? "ready" : "failed", syncToken: m.sync_token, pending: false };
    }
    case "Hello": {
      const version = m.room_binding_version;
      if (version == null) return { ...s, displayName: m.display_name };
      if (!/^\d+$/.test(version)) return s;
      const sameVersion = s.roomBindingVersion != null && BigInt(version) === BigInt(s.roomBindingVersion);
      const preserve = sameVersion && (!m.room_id || (s.room?.room_id ?? s.roomBindingId) === m.room_id);
      return { ...(preserve ? s : { ...s, room: null, match: null, deferredMatch: null, log: initial.log,
        inFlight: [], pending: false, oppOffline: null, oppPresenceRevision: null, textReviewRequired: false }),
        displayName: m.display_name, roomBindingVersion: version,
        roomBindingId: sameVersion && s.roomBindingId == null ? null : m.room_id ?? null,
      };
    }
    case "RoomState": {
      const version = m.room.binding_version ?? "0";
      const revision = m.room.revision ?? "0";
      if (!/^\d+$/.test(version) || !/^\d+$/.test(revision)) return s;
      if (s.roomBindingVersion != null) {
        const current = BigInt(s.roomBindingVersion);
        if (BigInt(version) < current) return s;
        if (BigInt(version) === current && s.roomBindingId !== m.room.room_id) return s;
        if (BigInt(version) === current && BigInt(revision) < BigInt(s.room?.revision ?? "0")) return s;
      }
      const interrupted = m.room.phase === "Interrupted";
      const match = !interrupted && s.match?.matchId === m.room.match_id ? s.match : null;
      const sameRoom = (s.room?.room_id ?? s.roomBindingId) === m.room.room_id
        && s.roomBindingVersion != null && BigInt(s.roomBindingVersion) === BigInt(version);
      const presence = sameRoom ? { oppOffline: s.oppOffline, oppPresenceRevision: s.oppPresenceRevision }
        : { oppOffline: null, oppPresenceRevision: null };
      if (m.room.opponent?.grace_secs !== undefined
        && (presence.oppPresenceRevision == null || BigInt(revision) >= BigInt(presence.oppPresenceRevision))) {
        presence.oppOffline = m.room.opponent.grace_secs == null ? null : { graceSecs: m.room.opponent.grace_secs };
        presence.oppPresenceRevision = revision;
      }
      return hydrateMatch({ ...s, room: m.room, roomBindingVersion: version, roomBindingId: m.room.room_id, roomClosed: false, match,
        deferredMatch: sameRoom && !interrupted ? s.deferredMatch : null,
        log: match === s.match ? s.log : initial.log,
        inFlight: match === s.match ? s.inFlight : [],
        textReviewRequired: match === s.match ? s.textReviewRequired : false,
        pending: match === s.match ? s.pending : false,
        ...presence,
        oppOffline: match && matchResult(match.state) != null ? null : presence.oppOffline,
      });
    }
    case "RoomClosed":
      return (s.room?.room_id ?? s.roomBindingId) === m.room_id
        ? { ...s, room: null, roomBindingId: null, deferredMatch: null, roomClosed: true, oppOffline: null }
        : s;
    case "MatchStarted": {
      if (!s.room || s.room.phase === "Interrupted" || s.room.match_id !== m.match_id) return s;
      // Room binding admits the match; its version orders snapshots and live pushes.
      if (s.match && s.match.matchId === m.match_id && s.match.nonce > m.nonce) return s;
      return hydrateMatch({
        ...s,
        match: { matchId: m.match_id, yourSeat: m.your_seat, state: m.state, nonce: m.nonce },
        log: s.match?.matchId === m.match_id ? { ...s.log, cards: m.text_review_required ? {} : s.log.cards } : initial.log,
        textReviewRequired: !!m.text_review_required,
        inFlight: m.state.in_flight_events ?? [],
        pending: false,
        error: null,
        oppOffline: matchResult(m.state) != null ? null : s.oppOffline,
      });
    }
    case "State": {
      if (!s.room || s.room.phase === "Interrupted" || m.state.match_id !== s.room.match_id) return s;
      const nonce = s.match?.nonce ?? -1;
      if (m.nonce < nonce) return s;
      // In-flight accumulation (/282): entries this push appended cover their own
      // events (`steps_committed` — clear even on a zero-event commit); only the tail past
      // `in_flight_from` belongs to the still-uncommitted action. A gate-free push means
      // nothing is pending at all. Only a NEWER push appends: a reconnect snapshot
      // re-delivering the same nonce must not duplicate.
      const paused = m.state.decision != null || m.state.pending_chooser != null;
      const committed = (m.state.steps_committed ?? 0) > 0;
      const tail = paused ? (m.state.events ?? []).slice(m.state.in_flight_from ?? 0) : [];
      const inFlight = m.state.in_flight_events != null && m.nonce >= nonce
        ? m.state.in_flight_events
        : !paused
        ? []
        : m.nonce > nonce
          ? [...(committed ? [] : s.inFlight), ...tail]
          : s.inFlight;
      return hydrateMatch({
        ...s,
        match: { matchId: m.state.match_id, yourSeat: s.room.your_seat, state: m.state, nonce: m.nonce },
        log: s.textReviewRequired || m.text_review_required ? { ...s.log, cards: {} } : s.log,
        // Only a full snapshot also revalidates history; live pushes are deltas.
        textReviewRequired: s.textReviewRequired || !!m.text_review_required,
        inFlight,
        // A push that carries a fault is the board an ABANDONED step left behind: adopt the
        // board AND keep the failure. Clearing the error here unconditionally is what let a
        // step push arriving after the Error frame erase it, leaving the player with a moved
        // board and no sign the action never resolved.
        error: m.fault ? { code: m.fault.code, message: m.fault.message } : null,
        pending: false,
        // A terminal push (forfeit/concede) ends the waiting banner.
        oppOffline: matchResult(m.state) != null ? null : s.oppOffline,
      });
    }
    case "LogDelta": {
      if (!s.match || m.match_id !== s.match.matchId) return s;
      // Deliveries may arrive out of order; retain missing entries and deduplicate by sequence.
      const seen = new Set(s.log.entries.map((entry) => entry.seq));
      const fresh = m.entries.filter((entry) => {
        if (seen.has(entry.seq)) return false;
        seen.add(entry.seq);
        return true;
      });
      return {
        ...s,
        log: {
          entries: mergeEntries(s.log.entries, fresh),
          cards: s.textReviewRequired || m.text_review_required ? {} : { ...s.log.cards, ...m.cards },
        },
        textReviewRequired: s.textReviewRequired || !!m.text_review_required,
        // A committed entry means the in-flight action resolved — normally the preceding
        // State push already cleared the buffer, but a reordered/dropped push must not
        // leave stale "in progress" lines next to their real log entry.
        inFlight: s.match?.state.in_flight_events ?? (fresh.length > 0 ? [] : s.inFlight),
      };
    }
    case "OpponentLeft":
    case "OpponentBack": {
      if ((s.room?.room_id ?? s.roomBindingId) !== m.room_id || (s.match && matchResult(s.match.state) != null)) return s;
      const revision = m.revision ?? "0";
      if (!/^\d+$/.test(revision) || (s.oppPresenceRevision != null && BigInt(revision) < BigInt(s.oppPresenceRevision))) return s;
      return { ...s, oppPresenceRevision: revision,
        oppOffline: m.type === "OpponentLeft" ? { graceSecs: m.grace_secs } : null,
      };
    }
    case "Error":
      return { ...s, error: { code: m.code, message: m.message, violations: m.violations }, pending: false };
    case "Pong":
      return s;
  }
}

export interface OnlineApi {
  state: OnlineState;
  /** Localized message for the current error (code-mapped, falls back to server text). */
  errorText: string | null;
  createRoom: (name?: string, password?: string) => void;
  joinRoom: (roomId: string, password?: string) => void;
  leaveRoom: () => void;
  pickDeck: (deckCode: string) => void;
  clearDeck: () => void;
  /** Clear the current error verdict: a NEW attempt (deck pick, password retry…) always
   * supersedes the previous rejection, even when the attempt is blocked client-side
   * or retried in a dialog. */
  clearError: () => void;
  /** Host only: set/change (string) or remove (undefined) the room password. */
  setRoomPassword: (password?: string) => void;
  setReady: (ready: boolean) => void;
  act: (a: Action) => void;
  answer: (a: Answer) => void;
  /** Concede the running match (the opponent wins). */
  leaveMatch: () => void;
  /** Leave a FINISHED match for the lobby: clears the match+room slices (and the server-side
   * presence binding) so nothing navigates back to the dead board. */
  exitMatch: () => void;
  /** Ask the server for a fresh full snapshot of the current room/match. */
  resync: () => void;
}

const OnlineContext = createContext<OnlineApi | null>(null);

/** The online store + socket. Must wrap every online route (lobby / room / match). */
export function OnlineProvider() {
  const { token } = useAuth();
  return <OnlineSession key={token ?? "signed-out"} jwt={token} />;
}

function OnlineSession({ jwt }: { jwt: string | null }) {
  const { t, i18n } = useTranslation();
  const [state, dispatch] = useReducer(reduce, initial);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    // Auto-reconnect with capped exponential backoff. The server rehydrates a returning
    // token on Hello (room view / full match snapshot), so a drop mid-game self-heals.
    // After MAX_ATTEMPTS straight failures we give up into "closed" (the hard-failure UI
    // with its reload button) instead of spinning forever against a down server.
    const MAX_ATTEMPTS = 8;
    let attempts = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let disposed = false;
    let exhausted = false;
    let recovery = getRecoveryVersion();

    if (!jwt) return; // PvP needs a member session; the guard below explains
    const connect = () => {
      if (disposed) return;
      timer = undefined;
      exhausted = false;
      dispatch({ t: "conn", conn: "connecting" });
      const ws = new WebSocket(WS_URL);
      wsRef.current = ws;
      ws.onopen = () => {
        if (disposed || wsRef.current !== ws) return;
        // A live socket is proof the server is back — lower the maintenance veil.
        clearDown();
        // Auth-first: the server rejects everything until Hello (which verifies the member
        // session JWT, checks email verification, and rehydrates).
        ws.send(JSON.stringify({ type: "Hello", token: jwt, lang: i18n.language }));
        dispatch({ t: "conn", conn: "open" });
      };
      ws.onmessage = (e) => {
        if (disposed || wsRef.current !== ws) return;
        try {
          const msg = JSON.parse(e.data as string) as ServerMsg;
          if (msg.type === "Synchronized") attempts = 0;
          dispatch({ t: "msg", msg });
          if (msg.type === "SyncStatus" && msg.state === "synchronizing") {
            ws.send(JSON.stringify({ type: "Resync" }));
          }
        } catch {
          /* ignore undecodable frames */
        }
      };
      ws.onclose = (event) => {
        if (disposed || wsRef.current !== ws) return;
        wsRef.current = null;
        // Parallel probe: is this drop a server outage? The reconnect
        // schedule below is untouched — the probe only raises the veil if healthz
        // is down; a healthy server keeps the existing "connecting" UI.
        if (event.code !== 1013) void probeNow();
        if (event.code === 1008 || attempts >= MAX_ATTEMPTS) {
          exhausted = event.code !== 1008;
          dispatch({ t: "conn", conn: "closed" });
          return;
        }
        dispatch({ t: "conn", conn: "connecting" });
        const minimum = event.code === 1013 ? (event.reason === "slow_consumer" ? 5000 : 60000) : 0;
        const delay = Math.max(minimum, Math.min(1000 * 2 ** attempts, 15000));
        attempts += 1;
        timer = setTimeout(connect, delay);
      };
      ws.onerror = () => ws.close();
    };

    const unsubscribe = subscribe(() => {
      const next = getRecoveryVersion();
      if (next === recovery) return;
      recovery = next;
      if (exhausted && !disposed && !wsRef.current) {
        attempts = 0;
        connect();
      }
    });
    connect();
    return () => {
      disposed = true;
      unsubscribe();
      if (timer) clearTimeout(timer);
      const ws = wsRef.current;
      wsRef.current = null;
      if (!ws) return;
      // This socket is abandoned: detach first so a late open/close can't touch state or send
      // Hello on a doomed connection (it could, now that the close below can be deferred).
      ws.onopen = ws.onmessage = ws.onclose = ws.onerror = null;
      // Closing mid-handshake makes the browser log a bogus "WebSocket is closed before the
      // connection is established" error — StrictMode's dev double-invoke hits this on every
      // mount. Let the handshake finish, then close.
      if (ws.readyState === WebSocket.CONNECTING) ws.addEventListener("open", () => ws.close());
      else ws.close();
    };
    // One connection manager per member session: login/logout tears the socket down and
    // reconnects with the new identity. Language changes go via SetLang below.
  }, [jwt]); // eslint-disable-line react-hooks/exhaustive-deps

  const syncAttempts = useRef(0);
  const recoveryRoom = state.room?.phase === "Recovering" && state.match?.matchId === state.room.match_id
    ? state.room.room_id : null;
  useEffect(() => {
    const ws = wsRef.current;
    if (recoveryRoom && state.sync === "ready" && state.syncToken && ws?.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify({ type: "RecoveryReady", room_id: recoveryRoom, sync_token: state.syncToken }));
    }
  }, [recoveryRoom, state.sync, state.syncToken]);

  useEffect(() => {
    if (state.sync === "ready") syncAttempts.current = 0;
    if (state.conn !== "open" || state.sync !== "failed") return;
    const delay = Math.min(1000 * 2 ** Math.min(syncAttempts.current++, 5), 30000);
    const timer = window.setTimeout(() => {
      const ws = wsRef.current;
      if (ws?.readyState !== WebSocket.OPEN) return;
      dispatch({ t: "msg", msg: { type: "SyncStatus", state: "synchronizing" } });
      ws.send(JSON.stringify({ type: "Resync" }));
    }, delay);
    return () => window.clearTimeout(timer);
  }, [state.conn, state.sync]);

  // Returning to the tab: ask for a fresh snapshot, healing any pushes dropped while the
  // page was backgrounded (or by a lagged deliverer).
  useEffect(() => {
    const onFocus = () => {
      const ws = wsRef.current;
      if (ws && ws.readyState === WebSocket.OPEN) {
        dispatch({ t: "msg", msg: { type: "SyncStatus", state: "synchronizing" } });
        ws.send(JSON.stringify({ type: "Resync" }));
      }
    };
    window.addEventListener("focus", onFocus);
    return () => window.removeEventListener("focus", onFocus);
  }, []);

  // Keep the server's card-display language in sync with the global locale.
  useEffect(() => {
    const ws = wsRef.current;
    if (ws && ws.readyState === WebSocket.OPEN) {
      dispatch({ t: "msg", msg: { type: "SyncStatus", state: "synchronizing" } });
      ws.send(JSON.stringify({ type: "SetLang", lang: i18n.language }));
    }
  }, [i18n.language]);

  const api = useMemo<OnlineApi>(() => {
    const send = (msg: ClientMsg) => {
      const ws = wsRef.current;
      if (!ws || ws.readyState !== WebSocket.OPEN || (msg.type !== "Resync" && (state.sync !== "ready" || !state.syncToken))) return false;
      ws.send(JSON.stringify({ ...msg, sync_token: state.syncToken }));
      return true;
    };
    const sendRoom = (msg: RoomClientMsg) => {
      return state.room != null && send({ ...msg, room_id: state.room.room_id });
    };
    return {
      state,
      errorText: null, // filled below (needs t + state together)
      createRoom: (name, password) => {
        if (send({ type: "CreateRoom", name: name ?? null, password: password ?? null })) dispatch({ t: "entered-room" });
      },
      joinRoom: (roomId, password) => {
        if (send({ type: "JoinRoom", room_id: roomId, password: password ?? null })) dispatch({ t: "entered-room" });
      },
      leaveRoom: () => {
        if (sendRoom({ type: "LeaveRoom" })) dispatch({ t: "left-room" });
      },
      pickDeck: (deckCode) => {
        if (sendRoom({ type: "PickDeck", deck_code: deckCode })) dispatch({ t: "deck-pick-started" });
      },
      clearError: () => {
        dispatch({ t: "deck-pick-started" });
      },
      setRoomPassword: (password) => {
        if (sendRoom({ type: "SetRoomPassword", password: password ?? null })) dispatch({ t: "password-attempt" });
      },
      clearDeck: () => {
        if (sendRoom({ type: "ClearDeck" })) dispatch({ t: "deck-pick-started" });
      },
      setReady: (ready) => sendRoom(ready ? { type: "Ready" } : { type: "Unready" }),
      act: (a) => {
        if (sendRoom({ type: "Act", action: a })) dispatch({ t: "sent-input" });
      },
      answer: (a) => {
        if (state.match && sendRoom({ type: "Answer", answer: a, match_nonce: state.match.nonce })) {
          dispatch({ t: "sent-input" });
        }
      },
      leaveMatch: () => sendRoom({ type: "LeaveMatch" }),
      exitMatch: () => {
        // The server treats LeaveRoom on a finished room as "unbind my presence" only.
        if (state.sync === "ready" && (!state.room || sendRoom({ type: "LeaveRoom" }))) dispatch({ t: "exited-match" });
      },
      resync: () => {
        if (send({ type: "Resync" })) dispatch({ t: "msg", msg: { type: "SyncStatus", state: "synchronizing" } });
      },
    };
  }, [state]);

  // Localize the current error by machine code; fall back to the server's English text.
  // A step the engine could not resolve has no code of its own (it arrives as `Internal` with a
  // stable marker body), so the marker is read FIRST — otherwise a half-resolved action reads as
  // a generic "server error, please retry".
  const localizedError = state.error
    ? state.error.message === ENGINE_STEP_FAILED
      ? t("play.engineStepFailed")
      : t(`online.error.${state.error.code}`, { defaultValue: state.error.message })
    : null;
  // A construction rejection keeps the server text as well: only the server knows WHICH card
  // number broke the rule, and the localized sentence can only restate the rules.
  const errorText =
    state.error?.code === "DeckIllegal" && state.error.message && state.error.message !== localizedError
      ? `${localizedError} (${state.error.message})`
      : localizedError;


  // Route guard (UX layer; the WS Hello enforces the same gates server-side):
  // the online routes need a logged-in member with a VERIFIED email.
  return (
    <MemberGate
      loginTitleKey="online.guard.loginTitle"
      loginBodyKey="online.guard.loginBody"
      verifyTitleKey="online.guard.verifyTitle"
      verifyBodyKey="online.guard.verifyBody"
    >
      <OnlineContext.Provider value={{ ...api, errorText }}>
        {state.conn === "open" && state.sync !== "ready" && (
          <div className="panel fixed inset-x-4 top-32 z-[65] mx-auto flex max-w-xl items-center justify-between gap-3 border-warning p-3 text-sm text-warning-text" role="status" aria-live="polite">
            <span>{t(`online.sync.${state.sync}`)}</span>
            {state.sync === "failed" && <button type="button" className="btn btn-ghost" onClick={api.resync}>{t("online.sync.retry")}</button>}
          </div>
        )}
        <Outlet />
      </OnlineContext.Provider>
    </MemberGate>
  );
}

/** The online store; throws outside the provider (an online page rendered off-route). */
export function useOnline(): OnlineApi {
  const ctx = useContext(OnlineContext);
  if (!ctx) throw new Error("useOnline must be used under OnlineProvider");
  return ctx;
}

export function OnlineSyncRetry() {
  const { state, resync } = useOnline();
  const { t } = useTranslation();
  return state.conn === "open" && state.sync === "failed"
    ? <button type="button" className="btn btn-ghost" onClick={resync}>{t("online.sync.retry")}</button>
    : null;
}
