import { isAdmissionRefusal, requiresSiteAccess } from "./serverError";
import { API_URL } from "./apiOrigin";

export type DownKind = "maintenance" | "unreachable" | "verification";

const HEALTHZ_URL = `${API_URL}/healthz`;
const PROBE_INTERVAL_MS = 10_000;
const PROBE_TIMEOUT_MS = 5_000;

/** Gateway-layer "origin is down" statuses: plain 502/503/504 plus the
 * Cloudflare origin-error range (520–526). A bare 500 is an app bug, not
 * maintenance, and must NOT match. */
export function isGatewayDown(status: number): boolean {
  return status === 502 || status === 503 || status === 504 || (status >= 520 && status <= 526);
}

let down: DownKind | null = null;
let timer: ReturnType<typeof setInterval> | undefined;
let inFlight: Promise<boolean> | undefined;
let recoveryVersion = 0;
// Bumped on every authoritative signal (report/clear). An in-flight probe captures it
// at launch and drops its result if a fresher signal landed meanwhile — otherwise a
// slow probe started before a WS reconnect could re-raise the veil over a live app
// (or a stale success could clear a real outage).
let epoch = 0;
const listeners = new Set<() => void>();

function set(next: DownKind | null) {
  if (down === next) return;
  if (down !== null && next === null) recoveryVersion += 1;
  down = next;
  // The recovery poll runs only while the veil is up.
  if (down !== null && timer === undefined) {
    timer = setInterval(() => void probeNow(), PROBE_INTERVAL_MS);
  } else if (down === null && timer !== undefined) {
    clearInterval(timer);
    timer = undefined;
  }
  for (const l of listeners) l();
}

export function reportMaintenance(): void {
  epoch += 1;
  set("maintenance");
}

export function reportUnreachable(): void {
  epoch += 1;
  set("unreachable");
}

/** Lower the veil (healthz answered, or the WS reconnected). */
export function clearDown(): void {
  epoch += 1;
  set(null);
}

export function reportSiteAccessRequired(): void {
  epoch += 1;
  set("verification");
}

async function probe(started: number): Promise<boolean> {
  try {
    const res = await fetch(HEALTHZ_URL, {
      signal: AbortSignal.timeout(PROBE_TIMEOUT_MS), credentials: "include", redirect: "manual",
    });
    if (epoch !== started) return false;
    if (requiresSiteAccess(res)) {
      set("verification");
      return false;
    }
    if (res.ok) {
      const json = res.headers.get("content-type")?.split(";")[0].trim() === "application/json"
        ? await res.json().catch(() => null) : null;
      if (epoch !== started) return false;
      const ready = json?.status === "ok";
      set(ready ? null : "unreachable");
      return ready;
    }
    if (isGatewayDown(res.status)) {
      const body = res.status === 503 ? await res.json().catch(() => null) : null;
      if (epoch !== started) return false;
      if (!isAdmissionRefusal(body?.error)) set("maintenance");
    }
    return false;
  } catch {
    if (epoch === started) set("unreachable");
    return false;
  }
}

export function probeNow(): Promise<boolean> {
  if (inFlight) return inFlight;
  const pending = probe(epoch);
  inFlight = pending;
  const clear = () => { if (inFlight === pending) inFlight = undefined; };
  void pending.then(clear, clear);
  return pending;
}

export function getRecoveryVersion(): number { return recoveryVersion; }

export function subscribe(cb: () => void): () => void {
  listeners.add(cb);
  return () => {
    listeners.delete(cb);
  };
}

export function getDown(): DownKind | null {
  return down;
}
