import type { MatchState } from "../types";
import { AiOperationUncertain, EngineStepFailed, ENGINE_STEP_FAILED, MatchReplyIncomplete, AiOperationRecovered, SiteAccessRequired } from "../lib/serverError";
import { API_URL, apiFetch } from "./http";

export interface AiOperation {
  operation_id: string;
  match_id: string;
  phase: "running" | "completed" | "uncertain" | "rejected" | "expired";
  status: number | null;
  error: string | null;
  creation: boolean;
  active?: boolean;
}

type Parse = (response: Response) => Promise<MatchState>;
type SyncBudget = { deadline: number; id: string };
const authorization = (token?: string) => token ? { Authorization: `Bearer ${token}` } : undefined;
function remaining(budget: SyncBudget): number {
  const left = budget.deadline - Date.now();
  if (left <= 0) throw new AiOperationUncertain(budget.id);
  return Math.min(10_000, left);
}
async function pause(budget: SyncBudget): Promise<void> {
  await new Promise(resolve => setTimeout(resolve, Math.min(1000, remaining(budget))));
}

export async function getAiOperation(id: string, token?: string, budget?: SyncBudget): Promise<AiOperation | null> {
  try {
    const response = await apiFetch(`${API_URL}/v1/ai/operations/${encodeURIComponent(id)}`, {
      headers: authorization(token), signal: AbortSignal.timeout(budget ? remaining(budget) : 10_000),
    });
    if (!response.ok) throw new AiOperationUncertain(id);
    return await response.json();
  } catch { throw new AiOperationUncertain(id); }
}

async function synchronize(operation: AiOperation, lang: string, token: string | undefined, parse: Parse, knownMatch?: string): Promise<MatchState> {
  const budget = { deadline: Date.now() + 45_000, id: operation.operation_id };
  let current = operation;
  for (;;) {
    while (current.phase === "running" || current.active) {
      await pause(budget);
      const next = await getAiOperation(current.operation_id, token, budget);
      if (!next) throw new AiOperationUncertain(current.operation_id);
      current = next;
    }
    if (current.phase === "rejected") throw new Error("ai_operation_not_accepted");
    if (current.phase === "expired" && !knownMatch || current.phase === "uncertain" && !current.match_id) throw new AiOperationUncertain(current.operation_id);
    if (current.phase === "completed" && (current.status ?? 500) >= 400 && current.error !== ENGINE_STEP_FAILED) {
      const message = current.error || ((current.status ?? 500) < 500 ? "ai_operation_not_accepted" : "ai_operation_uncertain");
      if (message === "ai_operation_uncertain") throw new AiOperationUncertain(current.operation_id);
      throw new Error(message);
    }
    const matchId = current.match_id || knownMatch;
    if (!matchId) throw new AiOperationUncertain(current.operation_id);
    let response: Response;
    try {
      response = await apiFetch(`${API_URL}/v1/matches/${encodeURIComponent(matchId)}?lang=${encodeURIComponent(lang)}`, {
        headers: authorization(token), signal: AbortSignal.timeout(remaining(budget)),
      });
      if (response.status === 404 && current.creation && current.phase === "uncertain" && !current.active) throw new Error("ai_operation_not_accepted");
      if (response.status === 202) {
        // Re-entry shares the original deadline and cannot spin on an incomplete cleanup.
        await pause(budget);
        current = await response.json();
        continue;
      }
      const state = await parse(response);
      if (current.error === ENGINE_STEP_FAILED) throw new EngineStepFailed(state);
      if (current.phase === "uncertain" && !current.creation) throw new AiOperationRecovered(state);
      return state;
    } catch (error) {
      if (error instanceof EngineStepFailed || error instanceof AiOperationRecovered) throw error;
      if (error instanceof Error && ["unauthorized", "match not found", "match record is damaged", "ai_operation_not_accepted", "service_interrupted"].includes(error.message)) throw error;
      throw new AiOperationUncertain(current.operation_id);
    }
  }
}

export async function resolveAiResponse(response: Response, lang: string, token: string | undefined, parse: Parse): Promise<MatchState> {
  if (response.status !== 202) return parse(response);
  return synchronize(await response.json() as AiOperation, lang, token, parse);
}

/** Resolve a lost reply without replaying the original mutation. */
export async function recoverAiOperation(id: string, lang: string, token: string | undefined, parse: Parse, matchId?: string): Promise<MatchState> {
  const operation = await getAiOperation(id, token);
  if (!operation) throw new AiOperationUncertain(id);
  return synchronize(operation, lang, token, parse, matchId);
}

export async function submitMatch(url: string, init: RequestInit, lang: string, token: string | undefined, parse: Parse): Promise<MatchState> {
  const id = `${Date.now()}-${crypto.randomUUID()}`;
  const headers = new Headers(init.headers);
  headers.set("Idempotency-Key", id);
  let response: Response | undefined;
  try {
    response = await apiFetch(url, { ...init, headers });
    return await resolveAiResponse(response, lang, token, parse);
  } catch (error) {
    if (!response && error instanceof SiteAccessRequired) throw error;
    if (error instanceof AiOperationUncertain || error instanceof EngineStepFailed || error instanceof AiOperationRecovered) throw error;
    if (error instanceof Error && error.message === "service_interrupted") throw error;
    const definiteRefusal = error instanceof Error && ["resource_busy", "protection_unavailable", "match not found", "unauthorized", "match record is damaged", "card_text_review_required"].includes(error.message);
    if (error instanceof MatchReplyIncomplete || response?.status && response.status >= 500 && !definiteRefusal) return recoverAiOperation(id, lang, token, parse);
    if (error instanceof Error && error.message === "ai_operation_uncertain") throw new AiOperationUncertain(id);
    if (response && !response.ok) throw error;
    return recoverAiOperation(id, lang, token, parse);
  }
}
