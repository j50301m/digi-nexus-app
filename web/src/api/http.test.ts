import { afterEach, describe, expect, it, vi } from "vitest";

// apiFetch and the store share module state — reset both per test.
async function fresh() {
  vi.resetModules();
  const http = await import("./http");
  const store = await import("../lib/maintenance");
  return { http, store };
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("apiFetch", () => {
  it("reports a gateway status and passes the response through untouched", async () => {
    const { http, store } = await fresh();
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response("body", { status: 503 })));
    const res = await http.apiFetch("http://x/");
    expect(res.status).toBe(503);
    expect(await res.text()).toBe("body");
    expect(store.getDown()).toBe("maintenance");
  });

  it("treats a plain 500 as the caller's problem, not maintenance", async () => {
    const { http, store } = await fresh();
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response(null, { status: 500 })));
    const res = await http.apiFetch("http://x/");
    expect(res.status).toBe(500);
    expect(store.getDown()).toBeNull();
  });

  it("reports unreachable on a network failure and rethrows the original error", async () => {
    const { http, store } = await fresh();
    const boom = new TypeError("Failed to fetch");
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(boom));
    await expect(http.apiFetch("http://x/")).rejects.toBe(boom);
    expect(store.getDown()).toBe("unreachable");
  });

  it("ignores caller timeouts (the 45s match-action cap must not raise the veil)", async () => {
    const { http, store } = await fresh();
    vi.stubGlobal(
      "fetch",
      vi.fn().mockRejectedValue(new DOMException("timed out", "TimeoutError")),
    );
    await expect(http.apiFetch("http://x/")).rejects.toThrow();
    expect(store.getDown()).toBeNull();
  });

  it("ignores caller aborts even with a custom, non-DOMException reason", async () => {
    const { http, store } = await fresh();
    const reason = new Error("component unmounted");
    const ctrl = new AbortController();
    ctrl.abort(reason);
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(reason));
    await expect(http.apiFetch("http://x/", { signal: ctrl.signal })).rejects.toBe(reason);
    expect(store.getDown()).toBeNull();
  });
});

it.each(["mail_unavailable", "verification_unavailable"])("keeps an isolated auth dependency failure out of the global outage veil: %s", async error => {
  const { http, store } = await fresh();
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(Response.json({ error }, { status: 503 })));
  const response = await http.apiFetch("http://x/v1/auth/register");
  expect(await response.json()).toEqual({ error });
  expect(store.getDown()).toBeNull();
});

it("still reports unrelated auth service failures", async () => {
  const { http, store } = await fresh();
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(Response.json({ error: "database unavailable" }, { status: 503 })));
  await http.apiFetch("http://x/v1/auth/login");
  expect(store.getDown()).toBe("maintenance");
});

it.each(["resource_busy", "protection_unavailable"])("keeps bounded admission failure local without retrying the operation: %s", async error => {
  const { http, store } = await fresh();
  const fetch = vi.fn().mockResolvedValue(Response.json({ error }, { status: 503 }));
  vi.stubGlobal("fetch", fetch);
  const response = await http.apiFetch("http://x/v1/matches/m1/action", { method: "POST", body: "{}" });
  expect(await response.json()).toEqual({ error });
  expect(store.getDown()).toBeNull();
  expect(fetch).toHaveBeenCalledTimes(1);
});


it.each(["opaque", "gateway"])("keeps %s access failures out of member authentication and never resubmits", async mode => {
  const { http, store } = await fresh();
  const response = new Response(null, { status: 401, headers: { "x-diginexus-gateway-auth": "required" } });
  if (mode === "opaque") Object.defineProperty(response, "type", { value: "opaqueredirect" });
  const request = vi.fn().mockResolvedValue(response);
  vi.stubGlobal("fetch", request);
  const { SiteAccessRequired } = await import("../lib/serverError");
  const { getMe, AuthApiError } = await import("./auth");
  await expect(getMe("member-session")).rejects.toBeInstanceOf(SiteAccessRequired);
  expect(store.getDown()).toBe("verification");
  expect(request).toHaveBeenCalledOnce();
  expect(request.mock.calls[0][1]).toMatchObject({ credentials: "include", redirect: "manual", headers: { Authorization: "Bearer member-session" } });
  request.mockClear();
  await expect(http.apiFetch("http://localhost:8080/v1/matches/m1/action", { method: "POST", body: "original action" })).rejects.not.toBeInstanceOf(AuthApiError);
  expect(request).toHaveBeenCalledOnce();
  expect(request.mock.calls[0][1]).toMatchObject({ method: "POST", body: "original action" });
});
