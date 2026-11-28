import { describe, expect, it } from "vitest";
import { initial, reduce, type Ev } from "./OnlineProvider";
import type { ClientEvent, MatchState, ServerMsg } from "../../types";
import { ENGINE_STEP_FAILED } from "../../lib/serverError";

function bound(matchId = "m1", yourSeat = 0, version = matchId === "m2" ? "2" : "1") {
  return reduce(initial, { t: "msg", msg: { type: "RoomState", room: {
    room_id: `room-${matchId}`, match_id: matchId, binding_version: version, revision: "3", name: "room", phase: "InGame", your_seat: yourSeat,
    you: { display_name: "me", ready: true }, opponent: { display_name: "opponent", deck_chosen: true, ready: true },
  } } });
}

it("room binding versions reject delayed and retired rooms without rounding large integers", () => {
  const old = bound("m1", 0, "9007199254740992");
  const room = bound("m2", 1, "9007199254740993").room!;
  let current = reduce(old, { t: "msg", msg: { type: "RoomState", room } });
  expect(current.room?.room_id).toBe("room-m2");
  expect(reduce(current, { t: "msg", msg: { type: "RoomState", room: old.room! } })).toBe(current);
  expect(reduce(current, { t: "msg", msg: { type: "RoomState", room: {
    ...room, revision: "2", phase: "Selecting", match_id: null,
  } } })).toBe(current);
  current = reduce(current, { t: "exited-match" });
  for (const retired of [room, old.room!, { ...room, revision: "4" }]) {
    expect(reduce(current, { t: "msg", msg: { type: "RoomState", room: retired } })).toBe(current);
  }
  const nextRoom = bound("m3", 0, "9007199254740994").room!;
  expect(reduce(current, { t: "msg", msg: { type: "RoomState", room: nextRoom } }).room).toBe(nextRoom);
  for (const invalid of [{ ...nextRoom, binding_version: "invalid" }, { ...nextRoom, revision: "-1" }]) {
    expect(reduce(current, { t: "msg", msg: { type: "RoomState", room: invalid } })).toBe(current);
  }
});

it("Hello authorizes the initial room, preserves a retired binding, and resets a lost backend", () => {
  const room = bound().room!;
  const hello = { type: "Hello", display_name: "me", room_binding_version: "1", room_id: room.room_id } as const;
  const authorized = reduce(initial, { t: "msg", msg: hello });
  expect(authorized.room).toBeNull();
  const restored = reduce(authorized, { t: "msg", msg: { type: "RoomState", room } });
  expect(restored.room).toBe(room);
  const retired = reduce(restored, { t: "exited-match" });
  for (const frame of [hello, { ...hello, room_id: null }]) {
    const reconnected = reduce(retired, { t: "msg", msg: frame });
    expect(reduce(reconnected, { t: "msg", msg: { type: "RoomState", room } })).toBe(reconnected);
  }
  const reset = reduce(bound("m2"), { t: "msg", msg: { ...hello, room_binding_version: "0", room_id: null } });
  expect(reset.room).toBeNull();
  expect(reset.match).toBeNull();
  expect(reduce(reset, { t: "msg", msg: { type: "RoomState", room } }).room).toBe(room);
  const tombstone = reduce(initial, { t: "msg", msg: { ...hello, room_id: null } });
  expect(reduce(tombstone, { t: "msg", msg: { type: "RoomState", room } })).toBe(tombstone);
});

it("presence arriving between Hello and RoomState survives hydration and another Hello", () => {
  const room = bound().room!;
  const hello = { type: "Hello", display_name: "me", room_binding_version: "1", room_id: room.room_id } as const;
  for (const online of [false, true]) {
    let current = reduce(initial, { t: "msg", msg: hello });
    const frame: ServerMsg = online
      ? { type: "OpponentBack", room_id: room.room_id, revision: "5" }
      : { type: "OpponentLeft", room_id: room.room_id, revision: "5", grace_secs: 45 };
    current = reduce(current, { t: "msg", msg: frame });
    current = reduce(current, { t: "msg", msg: hello });
    expect(current.roomBindingId).toBe(room.room_id);
    current = reduce(current, { t: "msg", msg: { type: "RoomState", room: {
      ...room, opponent: { ...room.opponent!, grace_secs: online ? 60 : null },
    } } });
    expect(current.room).not.toBeNull();
    expect(current.oppPresenceRevision).toBe("5");
    expect(current.oppOffline).toEqual(online ? null : { graceSecs: 45 });
    const delayed: ServerMsg = online
      ? { type: "OpponentLeft", room_id: room.room_id, revision: "4", grace_secs: 60 }
      : { type: "OpponentBack", room_id: room.room_id, revision: "4" };
    expect(reduce(current, { t: "msg", msg: delayed })).toBe(current);
  }
});

it("a fresh room snapshot restores offline presence and a newer snapshot clears it", () => {
  const room = bound().room!;
  let current = reduce(initial, { t: "msg", msg: { type: "RoomState", room: {
    ...room, opponent: { ...room.opponent!, grace_secs: 12 },
  } } });
  expect(current.oppOffline).toEqual({ graceSecs: 12 });
  current = reduce(current, { t: "msg", msg: { type: "RoomState", room: {
    ...room, revision: "4", opponent: { ...room.opponent!, grace_secs: null },
  } } });
  expect(current.oppOffline).toBeNull();
  expect(current.oppPresenceRevision).toBe("4");
});

it("closing an authorized room before hydration retires its binding", () => {
  const room = bound().room!;
  const hello = { type: "Hello", display_name: "me", room_binding_version: "1", room_id: room.room_id } as const;
  let current = reduce(initial, { t: "msg", msg: hello });
  expect(reduce(current, { t: "msg", msg: { type: "RoomClosed", room_id: "other" } })).toBe(current);
  current = reduce(current, { t: "msg", msg: { type: "RoomClosed", room_id: room.room_id } });
  expect(current.roomClosed).toBe(true);
  expect(current.roomBindingId).toBeNull();
  current = reduce(current, { t: "msg", msg: hello });
  expect(reduce(current, { t: "msg", msg: { type: "RoomState", room } })).toBe(current);
});

it("newer terminal state and logs survive the Hello to RoomState hydration window", () => {
  for (const result of [{ kind: "Win", player: 0 }, { kind: "Draw" }] as const) {
    const room = bound("m1", 1).room!;
    const state = { match_id: "m1", result, view: { result }, decision: null,
      pending_chooser: null, events: [], in_flight_events: [], legal_actions: [] } as unknown as MatchState;
    const ongoing = { ...state, result: null, view: { result: null } } as unknown as MatchState;
    const hello = { type: "Hello", display_name: "me", room_binding_version: "1", room_id: room.room_id } as const;
    let current = reduce(initial, { t: "msg", msg: hello });
    const terminal: ServerMsg = { type: "State", room_id: room.room_id, state, nonce: 9 };
    expect(reduce(current, { t: "msg", msg: { ...terminal, room_id: "other" } })).toBe(current);
    current = reduce(current, { t: "msg", msg: terminal });
    const entries = [0, 1].map((seq) => ({ seq, actor: 0, turn_count: 1, events: [] }));
    const log: ServerMsg = { type: "LogDelta", room_id: room.room_id, match_id: "m1", entries: [entries[1]], cards: {} };
    current = reduce(current, { t: "msg", msg: log });
    current = reduce(current, { t: "msg", msg: hello });
    current = reduce(current, { t: "msg", msg: { type: "MatchStarted", room_id: room.room_id,
      match_id: "m1", your_seat: 1, state: ongoing, nonce: 8 } });
    expect(current.match).toBeNull();
    current = reduce(current, { t: "msg", msg: { type: "RoomState", room: { ...room, phase: "Selecting", match_id: null } } });
    expect(current.match).toBeNull();
    current = reduce(current, { t: "msg", msg: { type: "RoomState", room: { ...room, revision: "4" } } });
    expect(current.match).toEqual({ matchId: "m1", yourSeat: 1, state, nonce: 9 });
    expect(current.log.entries).toEqual([entries[1]]);
    expect(current.deferredMatch).toBeNull();
    current = reduce(current, { t: "msg", msg: { type: "MatchStarted", room_id: room.room_id,
      match_id: "m1", your_seat: 1, state, nonce: 9 } });
    current = reduce(current, { t: "msg", msg: { ...log, entries } });
    expect(current.log.entries).toEqual(entries);
    expect(current.match?.state.result).toEqual(result);
    expect(current.inFlight).toEqual([]);
  }
});

it("bootstrap logs wait for their board and are discarded with a retired binding", () => {
  const room = bound().room!;
  const hello = { type: "Hello", display_name: "me", room_binding_version: "1", room_id: room.room_id } as const;
  let current = reduce(initial, { t: "msg", msg: hello });
  const log: ServerMsg = { type: "LogDelta", room_id: room.room_id, match_id: "m1",
    entries: [{ seq: 0, actor: 0, turn_count: 1, events: [] }], cards: {} };
  current = reduce(current, { t: "msg", msg: log });
  current = reduce(current, { t: "msg", msg: { type: "RoomState", room } });
  expect(current.deferredMatch?.log?.entries).toEqual(log.entries);
  const state = { match_id: "m1", view: {}, decision: null, pending_chooser: null } as unknown as MatchState;
  const hydrated = reduce(current, { t: "msg", msg: { type: "MatchStarted", room_id: room.room_id,
    match_id: "m1", your_seat: 0, state, nonce: 1 } });
  expect(hydrated.log.entries).toEqual(log.entries);
  expect(hydrated.deferredMatch).toBeNull();
  for (const event of [{ t: "left-room" }, { t: "exited-match" },
    { t: "msg", msg: { type: "RoomClosed", room_id: room.room_id } },
    { t: "msg", msg: { ...hello, room_binding_version: "2", room_id: "other" } }] as Ev[]) {
    const retired = reduce(current, event);
    expect(retired.deferredMatch).toBeNull();
    expect(reduce(retired, { t: "msg", msg: log })).toBe(retired);
  }
});

it("a terminal push initializes the bound match before a delayed opening snapshot", () => {
  for (const result of [{ kind: "Win", player: 0 }, { kind: "Draw" }] as const) {
    const state = { match_id: "m1", result, view: { result }, decision: null,
      pending_chooser: null, events: [], in_flight_events: [], legal_actions: [] } as unknown as MatchState;
    const terminal = reduce(bound("m1", 1), { t: "msg", msg: { type: "State", state, nonce: 9 } });
    expect(terminal.match).toEqual({ matchId: "m1", yourSeat: 1, state, nonce: 9 });
    const opening = { ...state, result: null, view: { ...state.view, result: null } } as unknown as MatchState;
    expect(reduce(terminal, { t: "msg", msg: {
      type: "MatchStarted", match_id: "m1", your_seat: 1, state: opening, nonce: 8,
    } })).toBe(terminal);
    const refreshed = reduce(terminal, { t: "msg", msg: {
      type: "MatchStarted", match_id: "m1", your_seat: 1, state, nonce: 9,
    } });
    expect(refreshed.match?.state.result).toEqual(result);
    expect(refreshed.inFlight).toEqual([]);
  }
});

it("opponent presence belongs to its room and cannot outlive a newer return or verdict", () => {
  let current = bound();
  current = reduce(current, { t: "msg", msg: { type: "OpponentLeft", room_id: "room-m1", revision: "4", grace_secs: 60 } });
  expect(current.oppOffline).toEqual({ graceSecs: 60 });
  current = reduce(current, { t: "msg", msg: { type: "OpponentBack", room_id: "room-m1", revision: "5" } });
  expect(current.oppOffline).toBeNull();
  expect(reduce(current, { t: "msg", msg: { type: "OpponentLeft", room_id: "room-m1", revision: "4", grace_secs: 60 } })).toBe(current);
  expect(reduce(current, { t: "msg", msg: { type: "OpponentLeft", room_id: "old-room", revision: "50", grace_secs: 60 } })).toBe(current);
  const result = { kind: "Draw" } as const;
  const state = { match_id: "m1", result, view: { result }, decision: null,
    pending_chooser: null, in_flight_events: [] } as unknown as MatchState;
  current = reduce(current, { t: "msg", msg: { type: "MatchStarted", match_id: "m1", your_seat: 0, state, nonce: 9 } });
  expect(current.oppOffline).toBeNull();
  expect(reduce(current, { t: "msg", msg: { type: "OpponentLeft", room_id: "room-m1", revision: "6", grace_secs: 60 } })).toBe(current);
  const exited = reduce(current, { t: "exited-match" });
  expect(reduce(exited, { t: "msg", msg: { type: "OpponentBack", room_id: "room-m1", revision: "7" } })).toBe(exited);
});

it("a new room admits its match and rejects delayed snapshots from the previous match", () => {
  const state = (matchId: string) => ({ match_id: matchId, view: {}, decision: null,
    pending_chooser: null, events: [], in_flight_events: [] }) as unknown as MatchState;
  let current = reduce(bound(), { t: "msg", msg: {
    type: "MatchStarted", match_id: "m1", your_seat: 0, state: state("m1"), nonce: 100,
  } });
  current = { ...current, log: { entries: [{ seq: 0, actor: 0, turn_count: 1, events: [] }], cards: {} } };
  current = reduce(current, { t: "msg", msg: { type: "RoomState", room: bound("m2", 1).room! } });
  expect(current.match).toBeNull();
  expect(current.log.entries).toEqual([]);
  current = reduce(current, { t: "msg", msg: {
    type: "MatchStarted", match_id: "m2", your_seat: 1, state: state("m2"), nonce: 1,
  } });
  expect(reduce(current, { t: "msg", msg: {
    type: "MatchStarted", match_id: "m1", your_seat: 0, state: state("m1"), nonce: 1000,
  } })).toBe(current);
  current = reduce(current, { t: "msg", msg: { type: "State", state: state("m2"), nonce: 2 } });
  current = reduce(current, { t: "msg", msg: { type: "LogDelta", match_id: "m2",
    entries: [{ seq: 0, actor: 1, turn_count: 1, events: [] }], cards: {} } });
  expect(current.match?.matchId).toBe("m2");
  expect(current.match?.yourSeat).toBe(1);
  expect(current.match?.nonce).toBe(2);
  expect(current.log.entries).toHaveLength(1);
  const exited = reduce(current, { t: "exited-match" });
  expect(reduce(exited, { t: "msg", msg: { type: "MatchStarted", match_id: "m2",
    your_seat: 1, state: state("m2"), nonce: 3 } })).toBe(exited);
  expect(reduce(exited, { t: "msg", msg: { type: "State", state: state("m2"), nonce: 4 } })).toBe(exited);
});

it("a late action cannot replace a terminal verdict or another match", () => {
  for (const result of [{ kind: "Win", player: 0 }, { kind: "Draw" }] as const) {
    const state = { match_id: "m1", result, view: { result }, decision: null,
      pending_chooser: null, events: [], in_flight_events: [], legal_actions: [] } as unknown as MatchState;
    const terminal = reduce(bound(), { t: "msg", msg: {
      type: "MatchStarted", match_id: "m1", your_seat: 0, state, nonce: 8,
    } });
    const old = { ...state, result: null, view: { ...state.view, result: null },
      pending_chooser: 0, in_flight_events: [{ MemoryChanged: { player: 0, delta: 1, memory: 1 } }] } as unknown as MatchState;
    expect(reduce(terminal, { t: "msg", msg: { type: "State", state: old, nonce: 7 } })).toBe(terminal);
    expect(reduce(terminal, { t: "msg", msg: { type: "State", state: { ...old, match_id: "old-match" }, nonce: 10 } })).toBe(terminal);
    expect(reduce(terminal, { t: "msg", msg: { type: "MatchStarted", match_id: "m1", your_seat: 0, state: old, nonce: 7 } })).toBe(terminal);
    const refreshed = reduce(terminal, { t: "msg", msg: { type: "State", state: { ...state, events: [] }, nonce: 8 } });
    expect(refreshed.match?.nonce).toBe(8);
    expect(refreshed.match?.state.result).toEqual(result);
    expect(refreshed.inFlight).toEqual([]);
  }
});

it("late log deliveries fill missing sequences once without reviving a terminal action", () => {
  const result = { kind: "Draw" } as const;
  const state = { match_id: "m1", result, view: { result }, decision: null,
    pending_chooser: null, in_flight_events: [] } as unknown as MatchState;
  let current = reduce(bound(), { t: "msg", msg: {
    type: "MatchStarted", match_id: "m1", your_seat: 0, state, nonce: 8,
  } });
  const entries = [0, 1, 2].map((seq) => ({ seq, actor: 0, turn_count: 1, events: [] }));
  for (const batch of [[entries[2]], [entries[0], entries[1], entries[1]], entries]) {
    current = reduce(current, { t: "msg", msg: { type: "LogDelta", match_id: "m1", entries: batch, cards: {} } });
  }
  expect(current.log.entries.map((entry) => entry.seq)).toEqual([0, 1, 2]);
  expect(current.match?.state.result).toEqual(result);
  expect(current.match?.nonce).toBe(8);
  expect(current.inFlight).toEqual([]);
  expect(reduce(current, { t: "msg", msg: { type: "LogDelta", match_id: "old-match", entries, cards: {} } })).toBe(current);
});

// The room error's lifecycle. A rejected deck pick must not haunt the NEXT
// pick (reject → fix → accept must not keep showing the stale rejection), nor leak into
// another room.
describe("online reducer error lifecycle", () => {
  const err: ServerMsg = {
    type: "Error",
    code: "DeckRestricted",
    message: "deck violates the restriction list",
  };
  const rejected = reduce(initial, { t: "msg", msg: err });

  it("keeps the error after a rejected pick", () => {
    expect(rejected.error?.code).toBe("DeckRestricted");
  });

  it("a fresh pick attempt clears the previous verdict", () => {
    const next = reduce(rejected, { t: "deck-pick-started" });
    expect(next.error).toBeNull();
  });

  // (lens-2 regression): the password flow shares the single error slot with
  // deck picks — a password attempt must supersede a stale PASSWORD verdict without
  // eating a deck rejection that is still guiding the player.
  it("a password attempt does NOT clear an unrelated deck rejection", () => {
    const next = reduce(rejected, { t: "password-attempt" });
    expect(next.error?.code).toBe("DeckRestricted");
  });

  it("a password attempt clears a previous password verdict", () => {
    const pwErr: ServerMsg = {
      type: "Error",
      code: "RoomPasswordInvalid",
      message: "room password must be 4-12 letters or digits",
    };
    const pwRejected = reduce(initial, { t: "msg", msg: pwErr });
    const next = reduce(pwRejected, { t: "password-attempt" });
    expect(next.error).toBeNull();
  });

  it("entering a room does not inherit another room's error", () => {
    const next = reduce(rejected, { t: "entered-room" });
    expect(next.error).toBeNull();
  });

  it("an unrelated RoomState broadcast does not clear the error", () => {
    // The note must survive opponent join/ready while my rejected pick still stands.
    const room: ServerMsg = {
      type: "RoomState",
      room: {
        room_id: "r1",
        name: "room",
        phase: "Selecting",
        your_seat: 0,
        you: { display_name: "me", deck_code: null, ready: false },
        opponent: null,
      },
    };
    const next = reduce(rejected, { t: "msg", msg: room } satisfies Ev);
    expect(next.error?.code).toBe("DeckRestricted");
  });
});

// The failure that arrives WITH a board. The server sends the push and the Error frame on the
// same socket with nothing ordering them, and the push used to clear the error slot
// unconditionally — so the notice was erased about as often as it was seen, and the table showed
// a moved board with no sign the action had been abandoned.
describe("a State push that carries an abandoned step's failure", () => {
  const state = (turn: number) =>
    ({ match_id: "m1", view: { turn }, decision: null, pending_chooser: null }) as unknown as
      MatchState;
  /** A client already in a match, mid-input — the state the failure lands on. */
  const inMatch = reduce(
    reduce(bound(), {
      t: "msg",
      msg: { type: "MatchStarted", match_id: "m1", your_seat: 0, state: state(0), nonce: 1 },
    }),
    { t: "sent-input" },
  );

  it("adopts the board AND keeps the failure", () => {
    const push: ServerMsg = {
      type: "State",
      state: state(1),
      nonce: 2,
      fault: { code: "Internal", message: ENGINE_STEP_FAILED },
    };
    const next = reduce(inMatch, { t: "msg", msg: push });
    expect(next.error?.message).toBe(ENGINE_STEP_FAILED);
    expect(next.match?.state.view.turn).toBe(1);
    expect(next.match?.nonce).toBe(2);
    expect(next.pending).toBe(false);
  });

  it("still clears a stale error on a push that carries none", () => {
    const faulted = reduce(inMatch, {
      t: "msg",
      msg: {
        type: "State",
        state: state(1),
        nonce: 2,
        fault: { code: "Internal", message: ENGINE_STEP_FAILED },
      },
    });
    const next = reduce(faulted, { t: "msg", msg: { type: "State", state: state(1), nonce: 3 } });
    expect(next.error).toBeNull();
  });

  it("an Error frame arriving first is not undone by the push that follows", () => {
    const errored = reduce(inMatch, {
      t: "msg",
      msg: { type: "Error", code: "Internal", message: ENGINE_STEP_FAILED },
    });
    expect(errored.error?.message).toBe(ENGINE_STEP_FAILED);
    const next = reduce(errored, {
      t: "msg",
      msg: {
        type: "State",
        state: state(1),
        nonce: 2,
        fault: { code: "Internal", message: ENGINE_STEP_FAILED },
      },
    });
    expect(next.error?.message).toBe(ENGINE_STEP_FAILED);
  });
});

// Full pending facts rebuild the log while `events` remains animation-only.
it("reconnect restores private inspection history without duplicating or clearing it on log delivery", () => {
  for (const own of [true, false]) {
    const inspected: ClientEvent = { CardsInspected: { viewer: 0, player: 0, zone: "Security", cards: [own ? "ST2-03" : null] } };
    const state = { match_id: "m1", view: { viewer: own ? 0 : 1 }, decision: null,
      pending_chooser: 0, events: [], in_flight_events: [inspected] } as unknown as MatchState;
    let current = reduce(bound("m1", own ? 0 : 1), { t: "msg", msg: { type: "MatchStarted", match_id: "m1", your_seat: own ? 0 : 1, state, nonce: 3 } });
    expect(current.inFlight).toEqual([inspected]);
    current = reduce(current, { t: "msg", msg: { type: "LogDelta", match_id: "m1", entries: [{ seq: 0, actor: 0, turn_count: 0, events: [] }], cards: {} } });
    expect(current.inFlight).toEqual([inspected]);
    current = reduce(current, { t: "msg", msg: { type: "State", state, nonce: 4 } });
    expect(current.inFlight).toEqual([inspected]);
    expect(JSON.stringify(current.inFlight).includes("ST2-03")).toBe(own);
    current = reduce(current, { t: "msg", msg: { type: "State", state: { ...state, pending_chooser: null, in_flight_events: [] }, nonce: 5 } });
    expect(current.inFlight).toEqual([]);
  }
});


it("source review notices discard stale board and log text without discarding the committed board or engine fault", () => {
  const state = { match_id: "m1", view: { turn: 1 }, cards: {}, decision: null, pending_chooser: null } as unknown as MatchState;
  let current = reduce(bound(), { t: "msg", msg: { type: "MatchStarted", match_id: "m1", your_seat: 0, state, nonce: 1 } });
  const stale = { card_number: "P-009", name: "old text", card_type: "digimon", colors: [] };
  current = { ...current, log: { entries: [], cards: { "P-009": stale } }, match: { ...current.match!, state: { ...state, cards: { "P-009": stale } } } };
  const next = reduce(current, { t: "msg", msg: { type: "State", state, nonce: 2, text_review_required: true,
    fault: { code: "Internal", message: ENGINE_STEP_FAILED } } });
  expect(next.match?.state.view.turn).toBe(1);
  expect(next.log.cards).toEqual({});
  expect(next.textReviewRequired).toBe(true);
  expect(next.error?.message).toBe(ENGINE_STEP_FAILED);
  const logged = reduce(current, { t: "msg", msg: { type: "LogDelta", match_id: "m1", entries: [{ seq: 2, actor: 0, turn_count: 1, events: [] }], cards: {}, text_review_required: true } });
  expect(logged.log.cards).toEqual({});
  expect(logged.match?.state).toBe(current.match?.state);
  expect(logged.match?.nonce).toBe(current.match?.nonce);
  expect(logged.log.entries).toHaveLength(1);
  expect(logged.textReviewRequired).toBe(true);
  const advanced = reduce(logged, { t: "msg", msg: { type: "State", state, nonce: 3 } });
  expect(advanced.textReviewRequired).toBe(true);
  expect(advanced.log.cards).toEqual({});
  const validDelta = reduce(advanced, { t: "msg", msg: { type: "LogDelta", match_id: "m1", entries: [], cards: { "P-009": stale } } });
  expect(validDelta.textReviewRequired).toBe(true);
  expect(validDelta.log.cards).toEqual({});
  const refreshed = reduce(validDelta, { t: "msg", msg: { type: "MatchStarted", match_id: "m1", your_seat: 0, state, nonce: 4 } });
  expect(refreshed.textReviewRequired).toBe(false);
  expect(refreshed.log.entries).toEqual(validDelta.log.entries);
  const reconnect = reduce(bound(), { t: "msg", msg: { type: "MatchStarted", match_id: "m1", your_seat: 0, state, nonce: 3, text_review_required: true } });
  expect(reconnect.textReviewRequired).toBe(true);
});


it("the text review warning belongs to the current match, not a later room", () => {
  const warned = { ...initial, textReviewRequired: true };
  for (const t of ["entered-room", "left-room", "exited-match"] as const) {
    expect(reduce(warned, { t }).textReviewRequired).toBe(false);
  }
});


it("clears a retired active room on synchronization while retaining a missed terminal verdict", () => {
  for (const terminal of [false, true]) {
    let state = bound();
    const result = terminal ? { kind: "Win", player: 1 } as const : null;
    const snapshot = { match_id: "m1", result, view: { result }, decision: null,
      pending_chooser: null, in_flight_events: [] } as unknown as MatchState;
    state = reduce(state, { t: "msg", msg: { type: "MatchStarted", room_id: "room-m1", match_id: "m1", your_seat: 0, state: snapshot, nonce: 9 } });
    state = reduce(state, { t: "msg", msg: { type: "SyncStatus", state: "synchronizing" } });
    state = reduce(state, { t: "msg", msg: { type: "Synchronized", room_binding_version: "2", room_id: null, sync_token: "current" } });
    expect(state.room).toBeNull();
    expect(state.roomBindingId).toBeNull();
    expect(state.match?.state.result ?? null).toEqual(result);
    expect(state.match != null).toBe(terminal);
    expect(state.sync).toBe("ready");
    expect(state.syncToken).toBe("current");
    expect(reduce(state, { t: "msg", msg: { type: "RoomState", room: bound().room! } })).toBe(state);
  }
});

it("an old synchronization completion cannot clear a newer room binding", () => {
  const state = reduce(bound("m2"), { t: "msg", msg: { type: "SyncStatus", state: "synchronizing" } });
  const next = reduce(state, { t: "msg", msg: { type: "Synchronized", room_binding_version: "1", room_id: null, sync_token: "current" } });
  expect(next.room).toBe(state.room);
  expect(next.sync).toBe("ready");
});
