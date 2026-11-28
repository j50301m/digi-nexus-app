// @vitest-environment jsdom
// The replay driver must not wait on the plan-ack. `MatchView` drains the ack's waiters from a
// LAYOUT effect keyed on `nonce`; the driver arms its waiter from a PASSIVE effect keyed on
// `cursor`. Every layout effect of a commit runs before any passive effect of that same commit,
// so a waiter armed by the driver is always armed AFTER the drain that could have released it —
// and the next drain needs a nonce change, which needs `cursor++`, which needs this very waiter.
// The cycle's only exit was the 11s idle cap, so every frame cost 11 seconds regardless of what
// it had to show. The hotseat transport is unaffected: it arms its waiter synchronously between
// `setQueryData` and the re-render, i.e. before the drain.
import { act, useEffect, useLayoutEffect } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (k: string) => k, i18n: { language: "en" } }),
}));
vi.mock("../../api/replays", () => ({ getReplay: vi.fn() }));

import { getReplay } from "../../api/replays";
import { useReplay, type ReplayUi } from "./useReplay";
import type { PresentationGate } from "../battle/controller";
import type { MatchState, PlayerView, ReplayDetail, ReplayFrame } from "../../types";
import { applyDelta, boardHash } from "../battle/boardDelta";
import { readBoardStream } from "../battle/boardStream";

const getReplayMock = vi.mocked(getReplay);

/** `useReplay` only reads `viewer` / `turn` / `players[].is_viewer` off a frame's board. */
const board = () =>
  ({
    viewer: 0,
    turn: 0,
    memory: 0,
    players: [{ is_viewer: true }, { is_viewer: false }],
  }) as unknown as PlayerView;

const frame = (seq: number): ReplayFrame => ({
  seq,
  turn_count: 1,
  actor: 0,
  action: null,
  board: board(),
  events: [],
});

const detail = (frames: number): ReplayDetail => ({
  id: "r1",
  player0_name: "a",
  player1_name: "b",
  winner: 0,
  created_at: 0,
  first: 0,
  frames: Array.from({ length: frames }, (_, i) => frame(i)),
  cards: {},
});

/** What one frame's cues "cost" here. Long enough that a driver which never asked the queue at
 * all is caught by the parked assertion below. */
const CUE_MS = 200;

/** `MatchView`'s real timing: `waitPlanned` hands out a resolver that ONLY the nonce-keyed flush
 * releases, and `waitIdle` takes as long as the frame's cues do.
 *
 * `waitIdle` deliberately does NOT resolve instantly. An always-instant queue cannot tell
 * "waits for the cues" apart from "never asks the queue", so a gate written that way leaves the
 * driver free to stop waiting for presentation entirely with every test still green. */
function matchViewGate() {
  let armed: (() => void)[] = [];
  const gate: PresentationGate = {
    waitPlanned: () => new Promise<void>((resolve) => armed.push(resolve)),
    waitIdle: () => new Promise<void>((resolve) => window.setTimeout(resolve, CUE_MS)),
  };
  return {
    gate,
    flush: () => {
      const waiters = armed;
      armed = [];
      waiters.forEach((resolve) => resolve());
    },
  };
}

let ui: ReplayUi | null = null;

/** Stands in for `MatchView`: a CHILD, so its effects run before the driver's, and its flush
 * fires on a nonce change only. */
function FakeMatchView({
  attach,
  gate,
  flush,
  nonce,
}: {
  attach?: (g: PresentationGate | null) => void;
  gate: PresentationGate;
  flush: () => void;
  nonce: number;
}) {
  useEffect(() => {
    attach?.(gate);
    return () => attach?.(null);
  }, [attach, gate]);
  useLayoutEffect(() => {
    flush();
  }, [nonce, flush]);
  return null;
}

function Harness({ gate, flush }: { gate: PresentationGate; flush: () => void }) {
  const replay = useReplay("r1");
  ui = replay;
  return (
    <FakeMatchView
      attach={replay.controller.attachPresentation}
      gate={gate}
      flush={flush}
      nonce={replay.controller.nonce}
    />
  );
}

describe("replay autoplay pacing", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    vi.useFakeTimers();
    // jsdom ships no matchMedia; the driver reads it to pick the reduced-motion pace.
    window.matchMedia = ((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })) as unknown as typeof window.matchMedia;
    getReplayMock.mockReset();
    ui = null;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
    vi.useRealTimers();
  });

  const render = async () => {
    const { gate, flush } = matchViewGate();
    const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await act(async () => {
      root.render(
        <QueryClientProvider client={qc}>
          <Harness gate={gate} flush={flush} />
        </QueryClientProvider>,
      );
    });
    // Let the mocked query settle so the driver has frames to walk.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    return { gate, flush };
  };

  it("shows a draw only on the final replay frame", async () => {
    getReplayMock.mockResolvedValue({ ...detail(2), winner: null, result: { kind: "draw" } });
    await render();
    expect(ui?.result).toEqual({ kind: "draw" });
    expect(ui?.state?.result).toBeNull();
    await act(async () => { ui?.goTo(1); });
    expect(ui?.state?.result).toEqual({ kind: "draw" });
    expect(ui?.state?.winner).toBeNull();
  });

  it("advances frames as each frame's cues finish", async () => {
    getReplayMock.mockResolvedValue(detail(4));
    await render();
    expect(ui?.frameCount).toBe(4);

    await act(async () => {
      ui?.togglePlay();
    });
    // Still on the opening frame: the driver is waiting out ITS cues, not racing ahead of the
    // presentation. Without this the test would also pass on a driver that never waits at all.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(CUE_MS / 2);
    });
    expect(ui?.cursor).toBe(0);

    // Each frame ends, re-renders, and arms the next wait, so the clock is walked forward one
    // frame at a time.
    for (let i = 0; i < 5; i++) {
      await act(async () => {
        await vi.advanceTimersByTimeAsync(CUE_MS);
      });
    }
    expect(ui?.cursor).toBe(3);
  });

  it("does not start playing before the frames land", async () => {
    getReplayMock.mockResolvedValue(detail(3));
    await render();
    expect(ui?.playing).toBe(false);
    expect(ui?.cursor).toBe(0);
  });

  // The frozen board stream must reach the table in the shape a LIVE push arrives in —
  // `readBoardStream` is the table's own reader, so asking it is the contract, not a paraphrase.
  describe("the frozen board stream", () => {
    /** A replay whose every frame settled once on the way to its own board. */
    const streamed = (frames: number): ReplayDetail => {
      const d = detail(frames);
      d.frames = d.frames.map((f) => {
        const patch = { obj: { memory: { set: 7 } } } as const;
        return {
          ...f,
          boards: [
            {
              events_len: 1,
              kind: "Settled" as const,
              patch,
              board_hash: boardHash(applyDelta(f.board, patch)),
            },
          ],
        };
      });
      return d;
    };

    it("arrives as a stream the table accepts, and steps through the intermediate board", async () => {
      getReplayMock.mockResolvedValue(streamed(3));
      await render();
      const first = readBoardStream(null, ui?.state as MatchState);
      expect(first.kind).toBe("boards");
      if (first.kind !== "boards") return;
      expect(first.boards).toHaveLength(1);
      // The board the table will show BEFORE the frame's own: the one that was frozen.
      expect((first.boards[0]?.view as unknown as { memory: number }).memory).toBe(7);
      expect(first.boards[0]?.seq).toBeLessThan(first.seq);
    });

    it("numbers boards monotonically across frames, and claims no predecessor", async () => {
      getReplayMock.mockResolvedValue(streamed(3));
      await render();
      const seqs: number[] = [];
      for (let i = 0; i < 3; i++) {
        await act(async () => ui?.goTo(i));
        const s = ui?.state as MatchState;
        expect(s.board_base_seq).toBe(0); // a seek may land anywhere — never a chained claim
        for (const d of s.board_deltas ?? []) {
          expect(d.base_seq).toBe(s.board_seq);
          seqs.push(d.seq);
        }
        seqs.push(s.board_seq as number);
      }
      expect(seqs).toEqual([...seqs].sort((a, b) => a - b));
      expect(new Set(seqs).size).toBe(seqs.length);
    });

    it("keeps verified canonical boards unchanged when display orientation changes", async () => {
      // Orientation belongs to rendering and cannot invalidate the recorded timeline.
      getReplayMock.mockResolvedValue(streamed(2));
      await render();
      await act(async () => ui?.toggleFlip());
      const out = readBoardStream(null, ui?.state as MatchState);
      expect(out.kind).toBe("boards");
      if (out.kind !== "boards") return;
      expect(out.boards).toHaveLength(1);
      expect((out.boards[0]?.view as unknown as { viewer: number }).viewer).toBe(0);
      expect(ui?.flipped).toBe(true);
    });

    it("drops a frozen board it cannot verify instead of showing one nobody froze", async () => {
      const d = streamed(2);
      const first = d.frames[0];
      if (first?.boards?.[0]) first.boards[0].board_hash = "0000000000000000";
      getReplayMock.mockResolvedValue(d);
      await render();
      // BOTH orientations. The table's answer to a board it cannot verify is the LIVE one —
      // freeze presentation and ask the server for a full snapshot — and a replay has no server
      // to ask (`refetch` is a no-op), so it would sit under a "re-syncing…" panel until the hold
      // deadline. The frame must degrade to its single board here instead of reaching that path.
      for (const flip of [false, true]) {
        if (flip) await act(async () => ui?.toggleFlip());
        const out = readBoardStream(null, ui?.state as MatchState);
        expect(out.kind).toBe("boards"); // never a desync
        if (out.kind !== "boards") return;
        expect(out.boards).toHaveLength(0);
      }
    });

    it("degrades only the corrupt frame, not the ones around it", async () => {
      // Teeth for the check above: dropping the whole stream on one bad board would be an easy
      // way to make the test above pass while quietly flattening the entire replay.
      const d = streamed(3);
      const second = d.frames[1];
      if (second?.boards?.[0]) second.boards[0].board_hash = "0000000000000000";
      getReplayMock.mockResolvedValue(d);
      await render();
      const lens = async (i: number) => {
        await act(async () => ui?.goTo(i));
        const out = readBoardStream(null, ui?.state as MatchState);
        return out.kind === "boards" ? out.boards.length : -1;
      };
      expect(await lens(0)).toBe(1);
      expect(await lens(1)).toBe(0);
      expect(await lens(2)).toBe(1);
    });
  });

  // Without this, the test above could pass on a fake gate that never traps anything — and the
  // deadlock it exists to catch would sail through.
  it("control: the gate really does strand an ack armed after the flush", async () => {
    const { gate, flush } = matchViewGate();
    let released = false;
    void gate.waitPlanned().then(() => {
      released = true;
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(60_000);
    });
    expect(released).toBe(false);
    flush();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0);
    });
    expect(released).toBe(true);
  });
});
