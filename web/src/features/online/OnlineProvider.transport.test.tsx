// @vitest-environment jsdom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { ClientMsg, MatchState, RoomView, ServerMsg } from "../../types";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key, i18n: { language: "en" } }),
}));
const auth = vi.hoisted(() => ({ token: "member-jwt" as string | null }));
vi.mock("../auth/AuthProvider", () => ({ useAuth: () => auth }));
vi.mock("../auth/MemberGate", () => ({ default: ({ children }: { children: ReactNode }) => children }));
vi.mock("../../lib/maintenance", async (importOriginal) => ({
  ...await importOriginal<typeof import("../../lib/maintenance")>(),
  clearDown: vi.fn(),
  probeNow: vi.fn(),
}));

const observed = vi.hoisted(() => ({ controller: null as import("../battle/controller").MatchController | null }));
vi.mock("../battle/MatchView", () => ({ default: ({ controller }: { controller: import("../battle/controller").MatchController }) => {
  observed.controller = controller; return null;
} }));
vi.mock("../deck/useDeckChoices", () => ({ useDeckChoices: () => ({ decks: [], drafts: [], hasAccount: !!auth.token, loading: false, error: false, retry() {} }) }));
vi.mock("../deck/DeckCodeInput", () => ({ default: () => null }));
import OnlinePlayPage from "../../pages/OnlinePlayPage";
import RoomPanel from "./RoomPanel";
import RoomPasswordDialog from "./RoomPasswordDialog";
import { OnlineSyncRetry } from "./OnlineProvider";

import { OnlineProvider, useOnline, type OnlineApi } from "./OnlineProvider";

class Socket {
  static CONNECTING = 0;
  static OPEN = 1;
  static instances: Socket[] = [];
  readyState = Socket.CONNECTING;
  onopen: (() => void) | null = null;
  onmessage: ((event: { data: string }) => void) | null = null;
  onclose: ((event: { code: number; reason: string }) => void) | null = null;
  onerror: (() => void) | null = null;
  sent: ClientMsg[] = [];
  syncTokens: (string | undefined)[] = [];
  constructor() { Socket.instances.push(this); }
  send(data: string) {
    const { sync_token, ...message } = JSON.parse(data) as ClientMsg & { sync_token?: string };
    this.syncTokens.push(sync_token);
    this.sent.push(message);
  }
  close(code = 1006, reason = "") { this.readyState = 3; this.onclose?.({ code, reason }); }
  addEventListener() {}
  open() { this.readyState = Socket.OPEN; this.onopen?.(); }
  receive(msg: ServerMsg) { this.onmessage?.({ data: JSON.stringify(msg) }); }
}

const room = (id: string, version: string): RoomView => ({
  room_id: id, binding_version: version, revision: "1", match_id: `match-${id}`,
  name: id, phase: "InGame", your_seat: 0, you: { display_name: "me", ready: true },
});
let api: OnlineApi;
let root: Root;
let host: HTMLDivElement;
function Harness() { api = useOnline(); return null; }
function renderProvider() {
  act(() => root.render(<MemoryRouter><Routes><Route element={<OnlineProvider />}>
    <Route path="/" element={<Harness />} />
  </Route></Routes></MemoryRouter>));
}

beforeEach(() => {
  (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  vi.useFakeTimers();
  auth.token = "member-jwt";
  Socket.instances = [];
  vi.stubGlobal("WebSocket", Socket);
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  renderProvider();
  act(() => Socket.instances[0].open());
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

it("room inputs name the newer room shown after another tab starts a match", () => {
  const socket = Socket.instances[0];
  act(() => socket.receive({ type: "RoomState", room: room("old", "1") }));
  act(() => socket.receive({ type: "RoomState", room: room("new", "2") }));
  const state = { match_id: "match-new", result: null, view: { result: null } } as unknown as MatchState;
  act(() => socket.receive({
    type: "MatchStarted", room_id: "new", match_id: "match-new", your_seat: 0, state, nonce: 17,
  }));
  act(() => socket.receive({ type: "Synchronized", room_binding_version: "2", room_id: "new", sync_token: "ready-new" }));
  socket.sent = [];
  act(() => {
    api.act("Pass"); api.answer({ Bool: false }); api.pickDeck("deck"); api.clearDeck();
    api.setReady(true); api.setReady(false); api.setRoomPassword("password"); api.leaveMatch();
  });
  expect(socket.sent.map(msg => msg.type)).toEqual([
    "Act", "Answer", "PickDeck", "ClearDeck", "Ready", "Unready", "SetRoomPassword", "LeaveMatch",
  ]);
  expect(socket.sent.every(msg => "room_id" in msg && msg.room_id === "new")).toBe(true);
  expect(socket.sent.find(msg => msg.type === "Answer")).toMatchObject({ match_nonce: 17 });
  act(() => api.exitMatch());
  expect(socket.sent.at(-1)).toEqual({ type: "LeaveRoom", room_id: "new" });
  act(() => api.joinRoom("selected", "key"));
  expect(socket.sent.at(-1)).toEqual({ type: "JoinRoom", room_id: "selected", password: "key" });
  act(() => socket.receive({ type: "RoomState", room: room("selected", "3") }));
  act(() => api.leaveRoom());
  expect(socket.sent.at(-1)).toEqual({ type: "LeaveRoom", room_id: "selected" });
});

it("an obsolete socket cannot reset the binding authorized by the replacement Hello", () => {
  const old = Socket.instances[0];
  act(() => old.receive({ type: "RoomState", room: room("old", "50") }));
  act(() => old.close());
  act(() => vi.advanceTimersByTime(1000));
  const current = Socket.instances[1];
  act(() => {
    current.open();
    current.receive({ type: "Hello", display_name: "me", room_binding_version: "0", room_id: null });
  });
  act(() => old.receive({ type: "Hello", display_name: "old", room_binding_version: "50", room_id: "old" }));
  act(() => current.receive({ type: "RoomState", room: room("fresh", "1") }));
  expect(api.state.room?.room_id).toBe("fresh");
  expect(api.state.displayName).toBe("me");
  act(() => old.open());
  expect(old.sent.filter(msg => msg.type === "Hello")).toHaveLength(1);
});

it("reconnecting before the first room snapshot keeps Hello's authorization", () => {
  const old = Socket.instances[0];
  const hello = { type: "Hello", display_name: "me", room_binding_version: "7", room_id: "active" } as const;
  act(() => old.receive(hello));
  act(() => old.close());
  act(() => vi.advanceTimersByTime(1000));
  const current = Socket.instances[1];
  act(() => { current.open(); current.receive(hello); });
  act(() => current.receive({ type: "RoomState", room: room("active", "7") }));
  expect(api.state.room?.room_id).toBe("active");
  act(() => current.receive({ type: "Synchronized", room_binding_version: "7", room_id: "active", sync_token: "ready-active" }));
  act(() => api.act("Pass"));
  expect(current.sent.at(-1)).toEqual({ type: "Act", action: "Pass", room_id: "active" });
});

it("a verdict delivered before the reconnect snapshot remains terminal", () => {
  const socket = Socket.instances[0];
  const result = { kind: "Draw" } as const;
  const state = { match_id: "match-active", result, view: { result }, decision: null,
    pending_chooser: null, legal_actions: [], in_flight_events: [] } as unknown as MatchState;
  act(() => {
    socket.receive({ type: "Hello", display_name: "me", room_binding_version: "7", room_id: "active" });
    socket.receive({ type: "State", room_id: "active", state, nonce: 9 });
    socket.receive({ type: "LogDelta", room_id: "active", match_id: "match-active", cards: {},
      entries: [{ seq: 1, actor: 0, turn_count: 1, events: [] }] });
    socket.receive({ type: "RoomState", room: room("active", "7") });
    socket.receive({ type: "MatchStarted", room_id: "active", match_id: "match-active", your_seat: 0,
      state: { ...state, result: null, view: { result: null } } as unknown as MatchState, nonce: 8 });
  });
  expect(api.state.match?.state.result).toEqual(result);
  expect(api.state.match?.nonce).toBe(9);
  expect(api.state.log.entries.map(entry => entry.seq)).toEqual([1]);
});

it.each([false, true])("a credential change clears the previous member's private room (logout=%s)", logout => {
  const old = Socket.instances[0];
  act(() => {
    old.receive({ type: "Hello", display_name: "A", room_binding_version: "0", room_id: "legacy" });
    old.receive({ type: "RoomState", room: {
      ...room("legacy", "0"), you: { display_name: "A", deck_code: "private-deck", ready: true },
    } });
  });
  expect(api.state.room?.you.deck_code).toBe("private-deck");
  if (logout) {
    auth.token = null; renderProvider();
    expect(api.state.room).toBeNull();
    expect(api.state.displayName).toBeNull();
  }
  auth.token = "member-B"; renderProvider();
  expect(api.state.room).toBeNull();
  expect(api.state.match).toBeNull();
  expect(api.state.log.entries).toEqual([]);
  const current = Socket.instances.at(-1)!;
  act(() => {
    current.open();
    current.receive({ type: "Hello", display_name: "B", room_binding_version: "0", room_id: null });
  });
  expect(api.state.room).toBeNull();
  expect(api.state.displayName).toBe("B");
});


it("blocks input until the initial snapshot is synchronized", () => {
  const socket = Socket.instances[0];
  socket.sent = [];
  act(() => { api.createRoom("room"); api.joinRoom("other"); api.act("Pass"); });
  expect(socket.sent).toEqual([]);
  expect(api.state.pending).toBe(false);
});

it("requests a fresh snapshot after a notification gap without resending input", () => {
  const socket = Socket.instances[0];
  act(() => {
    socket.receive({ type: "RoomState", room: room("active", "7") });
    socket.receive({ type: "Synchronized", room_binding_version: "7", room_id: "active", sync_token: "before" });
  });
  act(() => api.act("Pass"));
  expect(socket.sent.some(msg => msg.type === "Act")).toBe(true);
  socket.sent = [];
  act(() => socket.receive({ type: "SyncStatus", state: "reconnecting" }));
  expect(api.state.pending).toBe(false);
  act(() => { api.act("Pass"); api.answer({ Bool: false }); api.setReady(true); });
  expect(socket.sent).toEqual([]);
  expect(host.textContent).toContain("online.sync.reconnecting");
  act(() => socket.receive({ type: "SyncStatus", state: "synchronizing" }));
  expect(socket.sent).toEqual([{ type: "Resync" }]);
  act(() => socket.receive({ type: "Synchronized", room_binding_version: "7", room_id: "active", sync_token: "after" }));
  expect(api.state.sync).toBe("ready");
  act(() => api.act("Pass"));
  expect(socket.sent).toEqual([{ type: "Resync" }, { type: "Act", action: "Pass", room_id: "active" }]);
  expect(socket.syncTokens.at(-1)).toBe("after");
  expect(host.textContent).not.toContain("online.sync.reconnecting");
});

it("retries failed synchronization with backoff and cancels retries after success", () => {
  const socket = Socket.instances[0];
  socket.sent = [];
  act(() => socket.receive({ type: "SyncStatus", state: "failed" }));
  expect(host.textContent).toContain("online.sync.failed");
  act(() => vi.advanceTimersByTime(1000));
  expect(socket.sent).toEqual([{ type: "Resync" }]);
  act(() => socket.receive({ type: "SyncStatus", state: "failed" }));
  act(() => vi.advanceTimersByTime(1000));
  expect(socket.sent).toHaveLength(1);
  act(() => vi.advanceTimersByTime(1000));
  expect(socket.sent).toHaveLength(2);
  act(() => socket.receive({ type: "Synchronized", room_binding_version: "0", room_id: null, sync_token: "ready" }));
  act(() => vi.advanceTimersByTime(60000));
  expect(socket.sent).toHaveLength(2);
  expect(api.state.sync).toBe("ready");
});

function mountPage(path: "match" | "room" | "dialog") {
  act(() => root.render(<MemoryRouter key={path} initialEntries={[path === "match" ? "/online/match-active" : path === "room" ? "/room" : "/dialog"]}>
    <Routes><Route element={<OnlineProvider />}>
      <Route path="/online/:matchId" element={<><Harness /><OnlinePlayPage /></>} />
      <Route path="/room" element={<><Harness /><RoomPanel /></>} />
      <Route path="/dialog" element={<><Harness /><RoomPasswordDialog initial="draft123" disabled onSave={() => {}} onClose={() => {}} syncRecovery={<OnlineSyncRetry />} /></>} />
      <Route path="/lobby" element={<><Harness /><span>lobby destination</span></>} />
    </Route></Routes>
  </MemoryRouter>));
  const socket = Socket.instances.at(-1)!;
  act(() => socket.open());
  return socket;
}
function mulligan(socket: Socket, own: boolean, nonce: number) {
  const state = { match_id: "match-active", result: null, view: { result: null },
    decision: own ? { chooser: 0, kind: "YesNo", prompt: { source: null, timing: null, intent: "Mulligan" } } : null,
    pending_intent: "Mulligan", pending_chooser: own ? 0 : 1, legal_actions: [], in_flight_events: [] } as unknown as MatchState;
  act(() => socket.receive({ type: "MatchStarted", room_id: "active", match_id: "match-active", your_seat: 0, nonce, state }));
}
function ready(socket: Socket) {
  act(() => socket.receive({ type: "Synchronized", room_binding_version: "7", room_id: "active", sync_token: "ready" }));
}

it("acknowledges the restored board and keeps an interrupted room from reopening", () => {
  const socket = mountPage("match");
  const recovering = { ...room("active", "7"), phase: "Recovering", revision: "2" } as const;
  act(() => socket.receive({ type: "RoomState", room: recovering }));
  const state = { match_id: "match-active", view: { result: null }, legal_actions: [], result: null } as unknown as MatchState;
  const start = { type: "MatchStarted", room_id: "active", match_id: "match-active", your_seat: 0, nonce: 3, state } as const;
  act(() => socket.receive(start));
  expect(socket.sent.some(msg => msg.type === "RecoveryReady")).toBe(false);
  ready(socket);
  expect(socket.sent).toContainEqual({ type: "RecoveryReady", room_id: "active" });
  expect(host.textContent).toContain("online.recoveryWaiting");
  expect(observed.controller?.inputBlocked).toBe(true);

  act(() => socket.receive({ type: "RoomState", room: { ...recovering, phase: "InGame", revision: "3" } }));
  expect(observed.controller?.inputBlocked).toBe(false);
  expect(host.textContent).not.toContain("online.recoveryWaiting");
  act(() => socket.receive({ type: "RoomState", room: { ...recovering, phase: "Interrupted", revision: "4" } }));
  act(() => socket.receive({ ...start, nonce: 4 }));
  expect(api.state.match).toBeNull();
  expect(host.textContent).toContain("online.recoveryInterrupted");
  const back = [...host.querySelectorAll("button")].find(button => button.textContent?.includes("online.backToLobby"));
  act(() => back?.click());
  expect(socket.sent).toContainEqual({ type: "LeaveRoom", room_id: "active" });
  expect(host.textContent).toContain("lobby destination");
});
it.each([false, true])("restores an unaccepted mulligan without replaying the attempted answer (buffered=%s)", buffered => {
  const socket = mountPage("match");
  act(() => socket.receive({ type: "RoomState", room: room("active", "7") }));
  mulligan(socket, !buffered, 1); ready(socket);
  act(() => observed.controller!.onAnswer({ Bool: false }));
  if (buffered) mulligan(socket, true, 2);
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(1);
  act(() => socket.receive({ type: "SyncStatus", state: "reconnecting" }));
  mulligan(socket, true, buffered ? 2 : 1); ready(socket);
  expect(observed.controller!.state!.decision?.prompt.intent).toBe("Mulligan");
  expect(observed.controller!.inputBlocked).toBe(false);
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(1);
});
it("keeps an unsent buffered mulligan and sends it once after synchronization", () => {
  const socket = mountPage("match");
  act(() => socket.receive({ type: "RoomState", room: room("active", "7") }));
  mulligan(socket, false, 1); ready(socket);
  act(() => observed.controller!.onAnswer({ Bool: false }));
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(0);
  act(() => socket.receive({ type: "SyncStatus", state: "reconnecting" }));
  mulligan(socket, true, 2);
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(0);
  ready(socket); ready(socket);
  expect(socket.sent.filter(msg => msg.type === "Answer")).toEqual([
    { type: "Answer", room_id: "active", answer: { Bool: false }, match_nonce: 2 },
  ]);
});
it("discards a mulligan buffered before a service restart even if another tab resumed the room", () => {
  const socket = mountPage("match");
  act(() => socket.receive({ type: "RoomState", room: room("active", "7") }));
  mulligan(socket, false, 1);
  ready(socket);
  act(() => observed.controller!.onAnswer({ Bool: false }));
  act(() => socket.receive({ type: "SyncStatus", state: "reconnecting" }));
  mulligan(socket, true, 2);
  act(() => socket.receive({ type: "Synchronized", room_binding_version: "7", room_id: "active", sync_token: "new", service_epoch: "restarted" }));
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(0);
  expect(observed.controller!.state!.decision?.prompt.intent).toBe("Mulligan");
});
it("leaves the room route only after synchronization confirms no room", () => {
  const socket = mountPage("room");
  expect(host.textContent).toContain("online.room.loading");
  act(() => socket.receive({ type: "Synchronized", room_binding_version: "8", room_id: null, sync_token: "empty" }));
  expect(host.textContent).toContain("lobby destination");
});
it("keeps a dialog draft while keyboard focus reaches the synchronization retry", () => {
  const socket = mountPage("dialog");
  act(() => socket.receive({ type: "SyncStatus", state: "failed" }));
  const dialog = host.querySelector('[role="dialog"]')!;
  const retry = [...dialog.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === "online.sync.retry")!;
  expect(retry).toBeDefined();
  const cancel = [...dialog.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === "online.lobby.dialogCancel")!;
  act(() => { cancel.focus(); cancel.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true })); });
  expect(document.activeElement).toBe(retry);
  act(() => retry.click());
  expect((dialog.querySelector("input") as HTMLInputElement).value).toBe("draft123");
  expect(socket.sent.at(-1)).toEqual({ type: "Resync" });
});

it.each(["match", "seat"] as const)("does not submit a buffered mulligan after the %s changes in one delivery batch", change => {
  const socket = mountPage("match");
  act(() => socket.receive({ type: "RoomState", room: room("active", "7") }));
  mulligan(socket, false, 1); ready(socket);
  act(() => observed.controller!.onAnswer({ Bool: true }));
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(0);
  const matchId = change === "match" ? "new-match" : "match-active";
  const seat = change === "seat" ? 1 : 0;
  const next = { ...api.state.match!.state, match_id: matchId, pending_chooser: seat,
    decision: { chooser: seat, kind: "YesNo", prompt: { source: null, timing: null, intent: "Mulligan" } } } as MatchState;
  act(() => socket.receive({ type: "SyncStatus", state: "synchronizing" }));
  act(() => {
    socket.receive({ type: "RoomState", room: { ...room("new-room", "8"), match_id: matchId, your_seat: seat } });
    socket.receive({ type: "MatchStarted", room_id: "new-room", match_id: matchId, your_seat: seat, nonce: 1, state: next });
    socket.receive({ type: "Synchronized", room_binding_version: "8", room_id: "new-room", sync_token: "new-room-token" });
  });
  expect(api.state.match?.matchId).toBe(matchId);
  expect(api.state.match?.yourSeat).toBe(seat);
  expect(socket.sent.filter(msg => msg.type === "Answer")).toHaveLength(0);
  if (change === "seat") expect(observed.controller!.state!.decision?.chooser).toBe(seat);
  else expect(host.textContent).toContain("online.noMatch");
});

it("waits for synchronization before leaving a room and leaves once ready", () => {
  const socket = mountPage("room");
  act(() => socket.receive({ type: "RoomState", room: { ...room("active", "7"), phase: "Waiting" } }));
  const leave = () => [...host.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === "online.room.leave")!;
  expect(leave().disabled).toBe(true);
  act(() => { leave().click(); socket.receive({ type: "SyncStatus", state: "failed" }); });
  expect(leave().disabled).toBe(true);
  act(() => leave().click());
  expect(socket.sent.filter(msg => msg.type === "LeaveRoom")).toHaveLength(0);
  expect(api.state.room?.room_id).toBe("active");
  ready(socket);
  expect(leave().disabled).toBe(false);
  act(() => leave().click());
  expect(socket.sent.filter(msg => msg.type === "LeaveRoom")).toEqual([{ type: "LeaveRoom", room_id: "active" }]);
  expect(api.state.room).toBeNull();
  expect(host.textContent).toContain("lobby destination");
});

it("waits a minute after overload and never resends a game input", async () => {
  const socket = Socket.instances[0];
  act(() => socket.close(1013, "rate_limited"));
  await act(async () => { await vi.advanceTimersByTimeAsync(59999); });
  expect(Socket.instances).toHaveLength(1);
  await act(async () => { await vi.advanceTimersByTimeAsync(1); });
  expect(Socket.instances).toHaveLength(2);
  act(() => Socket.instances[1].open());
  expect(Socket.instances[1].sent.map(msg => msg.type)).toEqual(["Hello"]);
});

it("does not reset reconnect backoff on an upgrade that never synchronizes", async () => {
  act(() => Socket.instances[0].close());
  await act(async () => { await vi.advanceTimersByTimeAsync(1000); });
  act(() => { Socket.instances[1].open(); Socket.instances[1].close(); });
  await act(async () => { await vi.advanceTimersByTimeAsync(1000); });
  expect(Socket.instances).toHaveLength(2);
  await act(async () => { await vi.advanceTimersByTimeAsync(1000); });
  expect(Socket.instances).toHaveLength(3);
});

it("keeps a throttled deep link waiting with its reason until synchronization", async () => {
  act(() => root.render(<MemoryRouter key="deep" initialEntries={["/online/match-active"]}><Routes><Route element={<OnlineProvider />}><Route path="/online/:matchId" element={<OnlinePlayPage />} /></Route></Routes></MemoryRouter>));
  const socket = Socket.instances.at(-1)!;
  act(() => {
    socket.open();
    socket.receive({ type: "Error", code: "RateLimited", message: "too many requests" });
    socket.close(1013, "rate_limited");
  });
  await act(async () => { await vi.advanceTimersByTimeAsync(5001); });
  expect(host.textContent).not.toContain("online.noMatch");
  expect(host.textContent).toContain("online.error.RateLimited");
});

it("shows a durable interruption at the old link even without the room", async () => {
  const id = "0".repeat(32);
  const fetch = vi.fn().mockResolvedValue(new Response(JSON.stringify({ error: "service_interrupted" }), { status: 410 }));
  vi.stubGlobal("fetch", fetch);
  act(() => root.render(<MemoryRouter key="interrupted-link" initialEntries={[`/online/${id}`]}><Routes><Route element={<OnlineProvider />}><Route path="/online/:matchId" element={<OnlinePlayPage />} /></Route></Routes></MemoryRouter>));
  const socket = Socket.instances.at(-1)!;
  act(() => socket.open());
  await act(async () => {
    socket.receive({ type: "Synchronized", room_binding_version: "8", room_id: null, sync_token: "empty" });
  });
  expect(fetch).toHaveBeenCalledTimes(1);
  expect(fetch.mock.calls[0][0]).toContain(`/v1/matches/${id}?`);
  expect(host.textContent).toContain("online.recoveryInterrupted");
});


it("recovers an exhausted connection with the same member session without replaying inputs", async () => {
  const maintenance = await vi.importActual<typeof import("../../lib/maintenance")>("../../lib/maintenance");
  const first = Socket.instances[0];
  act(() => {
    first.receive({ type:"RoomState", room:room("active", "7") });
    first.receive({ type:"Synchronized", room_binding_version:"7", room_id:"active", sync_token:"before" });
  });
  act(() => { api.act("Pass"); maintenance.reportSiteAccessRequired(); });
  expect(first.sent.filter(message => message.type === "Act")).toHaveLength(1);
  for (let attempt = 0; attempt <= 8; attempt += 1) {
    act(() => Socket.instances.at(-1)!.close(1006));
    act(() => vi.advanceTimersByTime(15_000));
  }
  expect(api.state.conn).toBe("closed");
  const before = Socket.instances.length;
  act(() => maintenance.clearDown());
  expect(Socket.instances).toHaveLength(before + 1);
  const recovered = Socket.instances.at(-1)!;
  act(() => recovered.open());
  expect(recovered.sent).toEqual([{ type:"Hello", token:"member-jwt", lang:"en" }]);
  expect(api.state.room?.room_id).toBe("active");
  act(() => maintenance.clearDown());
  expect(Socket.instances).toHaveLength(before + 1);
  expect(Socket.instances.flatMap(s => s.sent).filter(m => m.type === "Act")).toHaveLength(1);
});

it("does not restart a member-authentication rejection on site recovery", async () => {
  const maintenance = await vi.importActual<typeof import("../../lib/maintenance")>("../../lib/maintenance");
  act(() => { maintenance.reportSiteAccessRequired(); Socket.instances[0].close(1008); });
  act(() => maintenance.clearDown());
  expect(api.state.conn).toBe("closed");
  expect(Socket.instances).toHaveLength(1);
});
