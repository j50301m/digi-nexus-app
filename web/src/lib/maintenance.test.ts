import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// The store is a module-level singleton — every test gets a fresh module instance.
async function freshStore() {
  vi.resetModules();
  return import("./maintenance");
}

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("isGatewayDown", () => {
  it("matches gateway codes only (500 is an app bug, not maintenance)", async () => {
    const m = await freshStore();
    for (const s of [502, 503, 504, 520, 523, 526]) expect(m.isGatewayDown(s)).toBe(true);
    for (const s of [200, 404, 429, 500, 501, 519, 527]) expect(m.isGatewayDown(s)).toBe(false);
  });
});

describe("maintenance store", () => {
  it("raises the veil, polls healthz, and lowers it on recovery", async () => {
    const m = await freshStore();
    const fetchMock = vi.fn().mockResolvedValue(Response.json({ status: "ok" }));
    vi.stubGlobal("fetch", fetchMock);

    m.reportMaintenance();
    expect(m.getDown()).toBe("maintenance");

    await vi.advanceTimersByTimeAsync(10_000);
    expect(fetchMock).toHaveBeenCalledOnce();
    expect(m.getDown()).toBeNull();

    // Recovery stopped the poll.
    fetchMock.mockClear();
    await vi.advanceTimersByTimeAsync(30_000);
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it("keeps polling while healthz still answers a gateway status", async () => {
    const m = await freshStore();
    const fetchMock = vi.fn().mockResolvedValue(new Response(null, { status: 503 }));
    vi.stubGlobal("fetch", fetchMock);

    m.reportUnreachable();
    await vi.advanceTimersByTimeAsync(10_000);
    // The gateway answer reclassifies the wording but the veil stays up.
    expect(m.getDown()).toBe("maintenance");
    await vi.advanceTimersByTimeAsync(10_000);
    expect(fetchMock).toHaveBeenCalledTimes(2);
  });

  it("drops a stale probe failure that loses the race against a fresher all-clear", async () => {
    const m = await freshStore();
    let rejectProbe!: (e: Error) => void;
    vi.stubGlobal(
      "fetch",
      vi.fn(() => new Promise<Response>((_, rej) => (rejectProbe = rej))),
    );

    // WS drop launches a probe against a hung healthz…
    void m.probeNow();
    // …then the WS reconnects: the server is provably back.
    m.clearDown();
    // The old probe finally fails — it must NOT re-raise the veil over a live app.
    rejectProbe(new TypeError("Failed to fetch"));
    await vi.advanceTimersByTimeAsync(0);
    expect(m.getDown()).toBeNull();
  });

  it("drops a stale probe success that loses the race against a fresher outage report", async () => {
    const m = await freshStore();
    let resolveProbe!: (r: Response) => void;
    vi.stubGlobal(
      "fetch",
      vi.fn(() => new Promise<Response>((res) => (resolveProbe = res))),
    );

    // A probe starts while everything looks healthy (e.g. a WS blip)…
    void m.probeNow();
    // …then a real gateway failure lands.
    m.reportMaintenance();
    // The stale success must NOT clear the veil over a real outage.
    resolveProbe(Response.json({ status: "ok" }));
    await vi.advanceTimersByTimeAsync(0);
    expect(m.getDown()).toBe("maintenance");
  });
});

it.each(["resource_busy", "protection_unavailable"])("does not raise a whole-site outage from health admission refusal: %s", async error => {
  const m = await freshStore();
  vi.stubGlobal("fetch", vi.fn().mockImplementation(async () => Response.json({ error }, { status: 503 })));
  await m.probeNow();
  expect(m.getDown()).toBeNull();
  m.reportMaintenance();
  await m.probeNow();
  expect(m.getDown()).toBe("maintenance");
});


it("does not accept a successful login page as API recovery", async () => {
  const m = await freshStore();
  m.reportSiteAccessRequired();
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response("<h1>Sign in</h1>", { headers: { "content-type": "text/html" } })));
  expect(await m.probeNow()).toBe(false);
  expect(m.getDown()).not.toBeNull();
  expect(m.getRecoveryVersion()).toBe(0);
});

it("shares a credentialed read-only probe and announces recovery once", async () => {
  const m = await freshStore();
  m.reportSiteAccessRequired();
  let finish!: (r: Response) => void;
  const request = vi.fn<(input: RequestInfo | URL, init?: RequestInit) => Promise<Response>>(() => new Promise<Response>(resolve => { finish = resolve; }));
  vi.stubGlobal("fetch", request);
  const first = m.probeNow();
  const second = m.probeNow();
  expect(first).toBe(second);
  expect(request).toHaveBeenCalledOnce();
  expect(request.mock.calls[0][1]).toMatchObject({ credentials: "include", redirect: "manual" });
  finish(Response.json({ status: "ok" }));
  expect(await first).toBe(true);
  expect(m.getRecoveryVersion()).toBe(1);
  m.clearDown();
  expect(m.getRecoveryVersion()).toBe(1);
});

it("distinguishes an opaque authentication redirect from a network failure", async () => {
  const m = await freshStore();
  const response = new Response();
  Object.defineProperty(response, "type", { value: "opaqueredirect" });
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(response));
  expect(await m.probeNow()).toBe(false);
  expect(m.getDown()).toBe("verification");
});
