import type { MatchState } from "../types";

/** Stable markers the server sends in place of a sentence, for failures whose text has to be
 * written for the player rather than translated from an engine message. Both transports send the
 * same one (`crates/live-match`'s `ENGINE_STEP_FAILED`, forwarded by the hot-seat api), so the
 * marker lives here rather than in either screen. */
export const CARD_TEXT_REVIEW_REQUIRED = "card_text_review_required";

export const ENGINE_STEP_FAILED = "engine step failed";

/** The same failure, reported by the CREATION instead of by a step the player sent. The server
 * has one marker for both, and the sentence a player needs is not the same one: their own action
 * is retried from the board in front of them, while a bot opening that did not resolve happened
 * before they sat down. `createFault` re-tags it here so which request it came back on survives
 * the trip through router state. */
export const ENGINE_OPENING_FAILED = "engine opening failed";

/** An engine step the server ABANDONED. It is a failure — the action did not resolve — but not
 * always an empty one: a step that committed part of itself before giving up leaves the stored
 * match ahead of whatever board the client is holding. The server therefore answers the marker
 * WITH the recovered board, and the two travel together so the table can adopt one without
 * dropping the other. `state` is absent when the server could not assemble one (an older server,
 * or a failed card lookup) — the client re-fetches instead. */
export class EngineStepFailed extends Error {
  readonly state?: MatchState;
  constructor(state?: MatchState) {
    super(ENGINE_STEP_FAILED);
    this.name = "EngineStepFailed";
    this.state = state;
  }
}

/** The failure a CREATE response reports without failing: the server drove the bot's opening and
 * the engine abandoned a step of it. The match was made either way, so the answer is 201 and the
 * marker rides in the body — returned here for the table to show as its error line. */
export function createFault(ms: MatchState): string | null {
  const error = ms.fault?.error ?? null;
  return error === ENGINE_STEP_FAILED ? ENGINE_OPENING_FAILED : error;
}

/** Retry from the current screen; never resend a state-changing operation automatically. */
export function retryErrorKey(message: string | null): string | null {
  if (message === "site_access_required") return "maintenance.accessTitle";
  if (message === "service_interrupted") return "online.recoveryInterrupted";
  if (message === "ai_operation_synchronized") return "play.aiSynchronized";
  if (message === "ai_operation_running") return "play.aiRunning";
  if (message === "ai_operation_uncertain") return "play.aiUncertain";
  if (message === "ai_operation_not_accepted") return "play.aiNotAccepted";
  if (["ai_operation_stale", "ai_operation_conflict", "ai_operation_expired", "ai_operation_id_required"].includes(message ?? "")) return "play.aiResync";
  if (message === "too many requests") return "common.rateLimited";
  if (isAdmissionRefusal(message)) return "common.temporarilyBusy";
  return null;
}

export function isAdmissionRefusal(message: unknown): boolean {
  return message === "resource_busy" || message === "protection_unavailable";
}

/** A receipt whose outcome must be synchronized before another player command. */
export class AiOperationUncertain extends Error {
  constructor(readonly operationId: string) { super("ai_operation_uncertain"); }
}

/** The HTTP status arrived, but its outcome body could not be read. */
export class MatchReplyIncomplete extends Error {
  constructor() { super("ai_operation_uncertain"); }
}

/** Processing ended, but only the synchronized board is known with certainty. */
export class AiOperationRecovered extends Error {
  constructor(readonly state: MatchState) { super("ai_operation_synchronized"); }
}


export class SiteAccessRequired extends Error {
  constructor() {
    super("site_access_required");
    this.name = "SiteAccessRequired";
  }
}

export function requiresSiteAccess(response: Response): boolean {
  return response.type === "opaqueredirect" ||
    [301, 302, 303, 307, 308].includes(response.status) ||
    ([401, 403].includes(response.status) &&
      response.headers.get("x-diginexus-gateway-auth") === "required");
}
