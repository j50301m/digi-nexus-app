// The wire shape of an abandoned engine step, read from the client's side. The server pins the
// same two keys (`api`'s `an_abandoned_step_answers_with_the_half_it_committed`); this is the half
// that would otherwise notice a rename only when a player's table went stale.
import { afterEach, describe, expect, it, vi } from "vitest";

import { postAction } from "./client";
import { EngineStepFailed } from "../lib/serverError";
import type { Action } from "../types";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The server's failure body, verbatim on the wire. */
function respond(body: unknown) {
  vi.stubGlobal(
    "fetch",
    vi.fn().mockResolvedValue(
      new Response(JSON.stringify(body), {
        status: 500,
        headers: { "content-type": "application/json" },
      }),
    ),
  );
}

describe("an abandoned engine step on the wire", () => {
  it("hands the caller the board the failure carries", async () => {
    respond({ error: "engine step failed", state: { match_id: "m1", view: { turn: 1 } } });
    const err = await postAction("m1", {} as Action, "en").catch((e: unknown) => e);
    expect(err).toBeInstanceOf(EngineStepFailed);
    // The message stays the marker the table localizes — the state is an addition, not a swap.
    expect((err as EngineStepFailed).message).toBe("engine step failed");
    expect((err as EngineStepFailed).state?.view.turn).toBe(1);
  });

  it("still reports the failure when the body carries no board", async () => {
    respond({ error: "engine step failed" });
    const err = await postAction("m1", {} as Action, "en").catch((e: unknown) => e);
    expect(err).toBeInstanceOf(EngineStepFailed);
    expect((err as EngineStepFailed).state).toBeUndefined();
  });

  it("leaves every other failure body as the plain message it was", async () => {
    respond({ error: "match not found" });
    const err = await postAction("m1", {} as Action, "en").catch((e: unknown) => e);
    expect(err).not.toBeInstanceOf(EngineStepFailed);
    expect((err as Error).message).toBe("match not found");
  });
});
