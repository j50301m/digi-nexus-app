// Shared API transport and connection-state reporting.
import { isAdmissionRefusal, requiresSiteAccess, SiteAccessRequired } from "../lib/serverError";
import { isGatewayDown, reportMaintenance, reportUnreachable, reportSiteAccessRequired } from "../lib/maintenance";

export { API_URL } from "../lib/apiOrigin";

/** Drop-in `fetch` replacement for API calls. */
export async function apiFetch(input: string, init?: RequestInit): Promise<Response> {
  let res: Response;
  try {
    res = await fetch(input, { ...init, credentials: "include", redirect: "manual" });
  } catch (e) {
    // No response at all → the server (or the user's own network) is unreachable.
    // Aborts and timeouts are caller policy (e.g. the 45s match-action cap), not
    // an outage — let them pass without raising the veil. The signal check also
    // covers custom abort reasons, which reject with the reason verbatim rather
    // than a DOMException.
    const callerAborted =
      init?.signal?.aborted === true ||
      (e instanceof DOMException && (e.name === "AbortError" || e.name === "TimeoutError"));
    if (!callerAborted) {
      reportUnreachable();
    }
    throw e;
  }
  if (requiresSiteAccess(res)) {
    reportSiteAccessRequired();
    throw new SiteAccessRequired();
  }
  if (isGatewayDown(res.status)) {
    let isolatedFailure = false;
    if (res.status === 503) {
      const body = await res.clone().json().catch(() => null);
      isolatedFailure = body?.error === "mail_unavailable" || body?.error === "verification_unavailable" || isAdmissionRefusal(body?.error);
    }
    if (!isolatedFailure) reportMaintenance();
  }
  return res;
}
