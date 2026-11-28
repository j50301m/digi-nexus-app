import { describe, expect, it } from "vitest";
import { boardHash } from "./boardDelta";
import { createBoardTrack, readBoardStream } from "./boardStream";
import type { BoardDelta, MatchState, PlayerView } from "../../types";

/** A board stand-in: `readBoardStream` never inspects the view, it only patches and hashes it.
 * Two fields, because a real patch only names what CHANGED — the untouched one is how a
 * corrupted `view` reaches every board rebuilt from it. */
const view = (memory: number, turn = 0): PlayerView =>
  ({ memory, turn }) as unknown as PlayerView;

/** Build the payload the server would send for a push that passed through `steps` boards on its
 * way to `final` — mirroring `seat_deltas`: independent patches on the final view, seqs running
 * base+1 upward, the final board taking the last seq. */
function push(base: number, steps: number[], final: number): MatchState {
  const target = view(final);
  const deltas: BoardDelta[] = steps.map((memory, i) => ({
    seq: base + 1 + i,
    base_seq: base + steps.length + 1,
    events_len: i + 1,
    kind: "Settled",
    patch: { obj: { memory: { set: memory } } },
    board_hash: boardHash(view(memory)),
  }));
  return {
    view: target,
    board_seq: base + steps.length + 1,
    board_base_seq: base,
    board_deltas: deltas,
  } as unknown as MatchState;
}

describe("readBoardStream", () => {
  it("rebuilds the boards a push passed through, in order", () => {
    const out = readBoardStream(4, push(4, [3, 2], 1));
    expect(out.kind).toBe("boards");
    if (out.kind !== "boards") return;
    expect(out.seq).toBe(7);
    expect(out.boards.map((b) => b.seq)).toEqual([5, 6]);
    expect(out.boards.map((b) => (b.view as unknown as { memory: number }).memory)).toEqual([3, 2]);
  });

  it("accepts a push whose only board is its final one", () => {
    const out = readBoardStream(4, push(4, [], 1));
    expect(out).toEqual({ kind: "boards", boards: [], seq: 5 });
  });

  it("treats a payload with no stream as nothing to step through", () => {
    const out = readBoardStream(9, { view: view(1) } as unknown as MatchState);
    expect(out).toEqual({ kind: "boards", boards: [], seq: 9 });
  });

  it("re-bases on a snapshot, whatever the client was holding", () => {
    const snapshot = { ...push(0, [], 1), board_base_seq: 0, board_seq: 42, board_deltas: [] };
    const out = readBoardStream(7, snapshot as MatchState);
    expect(out).toEqual({ kind: "boards", boards: [], seq: 42 });
  });

  // ── the three ways the stream can be wrong ──────────────────────────────

  it("a missed push: the base is not the board we hold", () => {
    // Scenario "dropped packet": push N never arrived, so push N+1 chains off a board this
    // client never saw.
    expect(readBoardStream(3, push(4, [3], 1))).toEqual({
      kind: "desync",
      reason: "missed-push",
    });
  });

  it("a dropped delta: the boards no longer cover base+1 … seq-1", () => {
    const p = push(4, [3, 2], 1);
    const short = { ...p, board_deltas: (p.board_deltas ?? []).slice(1) };
    expect(readBoardStream(4, short as MatchState)).toEqual({
      kind: "desync",
      reason: "broken-chain",
    });
  });

  it("a reordered delta is caught even though the count is right", () => {
    const p = push(4, [3, 2], 1);
    const swapped = { ...p, board_deltas: [...(p.board_deltas ?? [])].reverse() };
    expect(readBoardStream(4, swapped as MatchState)).toEqual({
      kind: "desync",
      reason: "broken-chain",
    });
  });

  it("a tampered patch: the rebuilt board is not the one the server hashed", () => {
    const p = push(4, [3, 2], 1);
    const tampered = {
      ...p,
      board_deltas: (p.board_deltas ?? []).map((d, i) =>
        i === 0 ? { ...d, patch: { obj: { memory: { set: 99 } } } } : d,
      ),
    };
    expect(readBoardStream(4, tampered as MatchState)).toEqual({
      kind: "desync",
      reason: "bad-board",
    });
  });

  it("a tampered FINAL view is caught too — the deltas patch it", () => {
    // Nothing about the deltas changed, but they are patches ON the view: corrupt a field no
    // patch names and every board rebuilt from it inherits the corruption.
    const p = push(4, [3, 2], 1);
    const tampered = { ...p, view: view(1, 9) };
    expect(readBoardStream(4, tampered as MatchState)).toEqual({
      kind: "desync",
      reason: "bad-board",
    });
  });

  it("a snapshot after a desync puts the client back in step", () => {
    // The recovery contract: whatever went wrong, the client re-fetches, adopts the snapshot's
    // seq, and the next push chains off it normally.
    const broken = readBoardStream(3, push(4, [3], 1));
    expect(broken.kind).toBe("desync");
    const snapshot = { view: view(1), board_seq: 11, board_base_seq: 0 } as unknown as MatchState;
    const rebased = readBoardStream(3, snapshot);
    expect(rebased).toEqual({ kind: "boards", boards: [], seq: 11 });
    const next = readBoardStream(11, push(11, [5], 4));
    expect(next.kind).toBe("boards");
  });
});

describe("createBoardTrack", () => {
  // The bug this suite exists for: the desync is noticed in one LAYOUT effect and the board
  // advances in another LAYOUT effect of the same commit, with no render in between. A `useState`
  // freeze flag is still false there, so the board jumped straight to the push whose stream had
  // just been refused — while a panel over it said the table was paused.
  it("a desync in the layout pass stops the advance pass of the SAME commit", () => {
    const track = createBoardTrack<string>();
    track.accept(4);
    track.push({ seq: 5, state: "the push we are about to refuse" });

    track.desync(); // layout pass

    // advance pass, same commit — no re-render has happened.
    expect(track.resyncing).toBe(true);
    expect(track.ready(Number.POSITIVE_INFINITY)).toBe(-1);
  });

  it("only a verified push lifts the freeze", () => {
    const track = createBoardTrack<string>();
    track.desync();
    expect(track.resyncing).toBe(true);
    // Emptying the queue is what truncation and the hold deadline do; neither means we are back
    // in step with the server.
    track.clear();
    expect(track.resyncing).toBe(true);

    track.accept(11);
    expect(track.resyncing).toBe(false);
    expect(track.heldSeq).toBe(11);
  });

  it("forgets its position on a desync so any snapshot is accepted", () => {
    const track = createBoardTrack<string>();
    track.accept(9);
    track.desync();
    expect(track.heldSeq).toBeNull();
  });

  it("consumes the boards it has shown and keeps the rest", () => {
    const track = createBoardTrack<string>();
    track.push({ seq: 1, state: "a" });
    track.push({ seq: 2, state: "b" });
    track.push({ seq: 3, state: "c" });
    expect(track.ready(2)).toBe(1);
    track.take(1);
    expect(track.depth).toBe(1);
    expect(track.at(0)?.state).toBe("c");
  });

  it("reports the seat of the newest queued board, else the fallback", () => {
    const track = createBoardTrack<{ seat: number }>();
    expect(track.tailViewer(0, (b) => b.seat)).toBe(0);
    track.push({ seq: 1, state: { seat: 1 } });
    expect(track.tailViewer(0, (b) => b.seat)).toBe(1);
  });
});
