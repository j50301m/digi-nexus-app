import { afterEach, expect, it, vi } from "vitest";
import { postAction, createMatch } from "./client";
import { clearDown } from "../lib/maintenance";
import { AiOperationUncertain, SiteAccessRequired } from "../lib/serverError";

const reply = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
const job = { operation_id: "1-test", match_id: "m1", phase: "completed", status: 200, error: null, creation: false };
afterEach(() => { clearDown(); vi.unstubAllGlobals(); vi.useRealTimers(); });

it("does not replay a command whose reply was lost; queries the receipt and current board", async () => {
  const fetch = vi.fn().mockRejectedValueOnce(new DOMException("lost reply", "TimeoutError"))
    .mockResolvedValueOnce(reply(job)).mockResolvedValueOnce(reply({ match_id: "m1", revision: 12 }));
  vi.stubGlobal("fetch", fetch);
  const state = await postAction("m1", "Pass", "en", "owner-token", 0, 11);
  expect(state.revision).toBe(12);
  expect(fetch).toHaveBeenCalledTimes(3);
  const headers = fetch.mock.calls[0][1].headers as Headers;
  expect(headers.get("X-Match-Revision")).toBe("11");
  expect(headers.get("Idempotency-Key")).toMatch(/^\d+-[a-f0-9-]+$/);
  expect(fetch.mock.calls[1][0]).toContain(`/v1/ai/operations/${headers.get("Idempotency-Key")}`);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
  expect(fetch.mock.calls[2][0]).toContain("/v1/matches/m1?");
});

it("a definite busy refusal neither queries a receipt nor retries creation", async () => {
  const fetch = vi.fn().mockResolvedValue(reply({ error: "resource_busy" }, 503));
  vi.stubGlobal("fetch", fetch);
  await expect(createMatch({ deck_a: "a", deck_b: "b" }, "en")).rejects.toThrow("resource_busy");
  expect(fetch).toHaveBeenCalledTimes(1);
});

it("keeps a definitive interruption received after operation acceptance", async () => {
  const fetch = vi.fn().mockResolvedValueOnce(reply(job, 202))
    .mockResolvedValueOnce(reply({ error: "service_interrupted" }, 410));
  vi.stubGlobal("fetch", fetch);
  await expect(postAction("m1", "Pass", "en")).rejects.toThrow("service_interrupted");
  expect(fetch).toHaveBeenCalledTimes(2);
});

it("an unaccepted receipt is reported without repeating the original command", async () => {
  const fetch = vi.fn().mockRejectedValueOnce(new DOMException("lost", "TimeoutError"))
    .mockResolvedValueOnce(reply({ ...job, phase: "rejected", status: 409, error: "ai_operation_not_accepted" }));
  vi.stubGlobal("fetch", fetch);
  await expect(postAction("m1", "Pass", "en")).rejects.toThrow("ai_operation_not_accepted");
  expect(fetch).toHaveBeenCalledTimes(2);
});

it("an uncertain receipt cannot masquerade as a failed, safe-to-repeat command", async () => {
  const fetch = vi.fn().mockRejectedValueOnce(new DOMException("lost", "TimeoutError"))
    .mockResolvedValueOnce(reply({ ...job, phase: "uncertain", active: true }));
  vi.stubGlobal("fetch", fetch);
  await expect(postAction("m1", "Pass", "en")).rejects.toBeInstanceOf(AiOperationUncertain);
  expect(fetch).toHaveBeenCalledTimes(3);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
});

it("a repeated accepted operation waits through reads and then synchronizes once", async () => {
  vi.useFakeTimers();
  const fetch = vi.fn().mockResolvedValueOnce(reply({ ...job, phase: "running" }, 202))
    .mockResolvedValueOnce(reply(job)).mockResolvedValueOnce(reply({ match_id: "m1", revision: 4 }));
  vi.stubGlobal("fetch", fetch);
  const work = postAction("m1", "Pass", "en");
  await vi.advanceTimersByTimeAsync(1000);
  expect((await work).revision).toBe(4);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
  expect(fetch).toHaveBeenCalledTimes(3);
});

it("recovers a committed creation when the 201 body fails after its headers arrived", async () => {
  const stream = new ReadableStream({ start(controller) { controller.error(new TypeError("body interrupted")); } });
  const fetch = vi.fn().mockResolvedValueOnce(new Response(stream, { status: 201 }))
    .mockResolvedValueOnce(reply({ ...job, creation: true })).mockResolvedValueOnce(reply({ match_id: "m1", revision: 1 }));
  vi.stubGlobal("fetch", fetch);
  expect((await createMatch({ deck_a: "a", deck_b: "b" }, "en")).match_id).toBe("m1");
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
  expect(fetch).toHaveBeenCalledTimes(3);
});

it("keeps an unreadable receipt as uncertain rather than enabling another command", async () => {
  const fetch = vi.fn().mockRejectedValueOnce(new DOMException("lost reply", "TimeoutError"))
    .mockResolvedValueOnce(new Response("{", { status: 200 }));
  vi.stubGlobal("fetch", fetch);
  const failure = await postAction("m1", "Pass", "en").catch(error => error);
  expect(failure).toBeInstanceOf(AiOperationUncertain);
  expect(failure.operationId).toBe(new Headers(fetch.mock.calls[0][1].headers).get("Idempotency-Key"));
  expect(fetch).toHaveBeenCalledTimes(2);
});

it("bounds repeated completed-but-still-202 snapshots with one total deadline", async () => {
  vi.useFakeTimers();
  const fetch = vi.fn().mockResolvedValue(reply(job, 202));
  vi.stubGlobal("fetch", fetch);
  const outcome = postAction("m1", "Pass", "en").catch(error => error);
  await vi.advanceTimersByTimeAsync(46_000);
  expect(await outcome).toBeInstanceOf(AiOperationUncertain);
  expect(fetch.mock.calls.length).toBeLessThanOrEqual(48);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
});

it("recovers a saved engine-fault board when the 500 outcome body is interrupted", async () => {
  const stream = new ReadableStream({ start(controller) { controller.error(new TypeError("error body interrupted")); } });
  const fetch = vi.fn().mockResolvedValueOnce(new Response(stream, { status: 500 }))
    .mockResolvedValueOnce(reply({ ...job, status: 500, error: "engine step failed" }))
    .mockResolvedValueOnce(reply({ match_id: "m1", revision: 8 }));
  vi.stubGlobal("fetch", fetch);
  const error = await postAction("m1", "Pass", "en").catch(error => error);
  expect(error).toBeInstanceOf(Error);
  expect(error.message).toBe("engine step failed");
  expect(error.state.revision).toBe(8);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
});

it("synchronizes an uncertain server commit after a complete generic 500 instead of creating twice", async () => {
  const fetch = vi.fn().mockResolvedValueOnce(reply({ error: "internal server error" }, 500))
    .mockResolvedValueOnce(reply({ ...job, phase: "uncertain", active: false, creation: true, status: 500, error: "internal server error" }))
    .mockResolvedValueOnce(reply({ match_id: "m1", revision: 1 }));
  vi.stubGlobal("fetch", fetch);
  expect((await createMatch({ deck_a: "a", deck_b: "b" }, "en")).match_id).toBe("m1");
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
});

it("returns an uncertain existing move as a synchronized outcome, not an invented success", async () => {
  const fetch = vi.fn().mockResolvedValueOnce(reply({ error: "internal server error" }, 500))
    .mockResolvedValueOnce(reply({ ...job, phase: "uncertain", active: false, status: 500 }))
    .mockResolvedValueOnce(reply({ match_id: "m1", revision: 12 }));
  vi.stubGlobal("fetch", fetch);
  const error = await postAction("m1", "Pass", "en").catch(error => error);
  expect(error.message).toBe("ai_operation_synchronized");
  expect(error.state.revision).toBe(12);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
});


it("a definite gateway refusal does not invent an uncertain creation receipt", async () => {
  const fetch = vi.fn().mockResolvedValue(new Response('{"error":"gateway_access_required"}', {
    status: 401, headers: { "x-diginexus-gateway-auth": "required", "content-type": "application/json" },
  }));
  vi.stubGlobal("fetch", fetch);
  await expect(createMatch({ deck_a: "a", deck_b: "b" }, "en")).rejects.toBeInstanceOf(SiteAccessRequired);
  expect(fetch).toHaveBeenCalledTimes(1);
});

it("Access lost after acceptance preserves the original operation instead of permitting resubmission", async () => {
  const fetch = vi.fn().mockResolvedValueOnce(reply({ ...job, creation: true }, 202))
    .mockResolvedValue(new Response(null, { status: 403, headers: { "x-diginexus-gateway-auth": "required" } }));
  vi.stubGlobal("fetch", fetch);
  const error = await createMatch({ deck_a: "a", deck_b: "b" }, "en").catch(error => error);
  expect(error).toBeInstanceOf(AiOperationUncertain);
  expect(error.operationId).toBe(job.operation_id);
  expect(fetch.mock.calls.filter(([, init]) => init?.method === "POST")).toHaveLength(1);
});
