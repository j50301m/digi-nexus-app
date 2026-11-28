import { submitMatch, resolveAiResponse, recoverAiOperation } from "./aiOperations";
import { apiFetch, API_URL } from "./http";
import type { Action, Answer, CardDetail, MatchLog, MatchState, RulesMeta, SearchDoc, SearchPage, SearchParams } from "../types";
import type { CardMeta, CodecDeck } from "../lib/deck";
import { ENGINE_STEP_FAILED, EngineStepFailed, MatchReplyIncomplete, AiOperationRecovered } from "../lib/serverError";

export { API_URL } from "./http";

/** Absolute URL for a stored card image (`image_path` like `cards/en/BT1-001.png`). */
export const imageUrl = (path: string) => `${API_URL}/images/${path}`;

/** Language-agnostic card search. Facets are comma-separated. */
export async function getSearch(p: SearchParams): Promise<SearchPage> {
  const qs = new URLSearchParams();
  if (p.q) qs.set("q", p.q);
  if (p.colors.length) qs.set("color", p.colors.join(","));
  if (p.cardTypes.length) qs.set("type", p.cardTypes.join(","));
  if (p.attributes.length) qs.set("attribute", p.attributes.join(","));
  if (p.rarities.length) qs.set("rarity", p.rarities.join(","));
  if (p.levels.length) qs.set("level", p.levels.join(","));
  if (p.costs.length) qs.set("cost", p.costs.join(","));
  qs.set("page", String(p.page));
  qs.set("limit", String(p.limit));

  const res = await apiFetch(`${API_URL}/v1/cards/search?${qs.toString()}`);
  if (!res.ok) throw new Error(`search failed: ${res.status}`);
  return res.json() as Promise<SearchPage>;
}

const NOT_FOUND = "not_found";

/** Single card (by number) with all localizations. Throws `not_found` on 404. */
export async function getCardDetail(cardNumber: string): Promise<CardDetail> {
  const res = await apiFetch(`${API_URL}/v1/cards/${encodeURIComponent(cardNumber)}`);
  if (res.status === 404) throw new Error(NOT_FOUND);
  if (!res.ok) throw new Error(`detail failed: ${res.status}`);
  return res.json() as Promise<CardDetail>;
}

/** True for the failure `getCardDetail` throws when the number is not a card — final, unlike a
 * network or server failure, which a later attempt may resolve. */
export function isNotFound(e: unknown): boolean {
  return e instanceof Error && e.message === NOT_FOUND;
}

/** Simulator rules metadata: implemented rules version + the official restriction snapshot. */
export async function getRulesMeta(): Promise<RulesMeta> {
  const res = await apiFetch(`${API_URL}/v1/meta/rules`);
  if (!res.ok) throw new Error(`rules meta failed: ${res.status}`);
  return res.json() as Promise<RulesMeta>;
}

/** The copy cap the API relays for a card, as a builder fact. A search hit and the card detail
 * fill it from the same registry lookup and omit it when the card prints none, so an absent
 * value means "prints no cap" from either — never "not known yet". */
function relayedCopyLimit(v: number | null | undefined): number | null {
  return v ?? null;
}

/** Builder display/validation metadata from a search hit: the facts the detail would settle,
 * in hand before the detail is fetched. */
export function cardMetaFromSearchHit(c: SearchDoc): CardMeta {
  return {
    number: c.card_number,
    cardType: c.card_type,
    level: c.level,
    colors: c.colors,
    langs: c.langs,
    deckCopyLimit: relayedCopyLimit(c.deck_copy_limit),
    alsoCardNumbers: c.also_card_numbers ?? [],
  };
}

/** Builder display/validation metadata from a card detail. */
export function cardMetaFromDetail(d: CardDetail): CardMeta {
  const langs: CardMeta["langs"] = {};
  for (const l of d.localizations) {
    // base print (lowest parallel_id) per language for display
    const cur = langs[l.language];
    if (!cur || l.parallel_id === 0) {
      langs[l.language] = { name: l.name, image_path: l.image_path };
    }
  }
  return {
    number: d.card_number,
    cardType: d.card_type,
    level: d.level,
    colors: d.colors,
    langs,
    deckCopyLimit: relayedCopyLimit(d.deck_copy_limit),
    alsoCardNumbers: d.also_card_numbers ?? [],
  };
}

/** Resolve a card number to builder display/validation metadata. */
export async function fetchCardMeta(cardNumber: string): Promise<CardMeta> {
  return cardMetaFromDetail(await getCardDetail(cardNumber));
}

/** Decode a DCG deck code into a deck (heroi.cc-compatible). */
export async function decodeDeck(code: string): Promise<CodecDeck> {
  const res = await apiFetch(`${API_URL}/v1/decks/decode`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ code }),
  });
  if (!res.ok) throw new Error("decode failed");
  return res.json() as Promise<CodecDeck>;
}

/** Encode a deck into a DCG deck code. */
export async function encodeDeck(deck: CodecDeck): Promise<string> {
  const res = await apiFetch(`${API_URL}/v1/decks/encode`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(deck),
  });
  if (!res.ok) throw new Error("encode failed");
  return ((await res.json()) as { code: string }).code;
}

// ---- hotseat match ----

/** A lost/hung request must not wedge the table behind its "resolving…" veil forever —
 * abort and surface a retryable error instead. Generous: an expert-bot drive can
 * legitimately take a while. */
export const MATCH_POST_TIMEOUT_MS = 45_000;

/** Surface the server's `{ error }` body on a failed match request.
 *
 * One failure sends more than a message: an abandoned engine step answers `{ error, state }`,
 * because the step may have committed part of itself before giving up. That state rides on the
 * thrown error so the caller can adopt the board WITHOUT the failure going quiet. */
async function matchJson<T = MatchState>(res: Response): Promise<T> {
  if (!res.ok) {
    let msg = `match request failed: ${res.status}`;
    try {
      const body = (await res.json()) as { error?: string; state?: MatchState };
      if (body?.error === ENGINE_STEP_FAILED) throw new EngineStepFailed(body.state);
      if (body?.error) msg = body.error;
    } catch (err) {
      if (err instanceof EngineStepFailed) throw err;
      throw new MatchReplyIncomplete();
    }
    throw new Error(msg);
  }
  return res.json() as Promise<T>;
}

export interface CreateMatchBody {
  deck_a: string;
  deck_b: string;
  first?: number;
  seed?: number;
  /** When set, the named seat is played by a server-driven bot. */
  bot?: { seat: number; difficulty: string };
}

/** Authorization header for the member-gated match endpoints — absent when logged out
 * (legacy/playground matches stay reachable without a session). */
function authHeader(token?: string): Record<string, string> {
  return token ? { Authorization: `Bearer ${token}` } : {};
}

/** Start a hotseat match from two deck codes; returns the initial state. */
export async function createMatch(
  body: CreateMatchBody,
  lang: string,
  token?: string,
): Promise<MatchState> {
  return submitMatch(`${API_URL}/v1/matches?lang=${encodeURIComponent(lang)}`, {
    method: "POST",
    headers: { "content-type": "application/json", ...authHeader(token) },
    body: JSON.stringify(body),
  }, lang, token, matchJson);
}

/** Current state for the seat that must act. */
export async function getMatchState(id: string, lang: string, token?: string): Promise<MatchState> {
  const res = await apiFetch(
    `${API_URL}/v1/matches/${encodeURIComponent(id)}?lang=${encodeURIComponent(lang)}`,
    { headers: authHeader(token) },
  );
  try { return await resolveAiResponse(res, lang, token, matchJson); }
  catch (error) { if (error instanceof AiOperationRecovered) return error.state; throw error; }
}

/** The accumulated game log — the whole battle so far, or only the entries newer than
 * `since` (the highest `seq` already held). Used for the running history panel. */
export async function getMatchLog(
  id: string,
  since: number | undefined,
  lang: string,
  token?: string,
): Promise<MatchLog> {
  const sinceParam = since == null ? "" : `&since=${since}`;
  const res = await apiFetch(
    `${API_URL}/v1/matches/${encodeURIComponent(id)}/log?lang=${encodeURIComponent(lang)}${sinceParam}`,
    { headers: authHeader(token) },
  );
  return matchJson<MatchLog>(res);
}

/** Echo a chosen `Action` (taken verbatim from `legal_actions`) back to the engine. */
export async function postAction(
  id: string,
  action: Action,
  lang: string,
  token?: string,
  presentationViewer?: number,
  revision?: number,
): Promise<MatchState> {
  return submitMatch(
    `${API_URL}/v1/matches/${encodeURIComponent(id)}/action?lang=${encodeURIComponent(lang)}`,
    {
      method: "POST",
      headers: { "content-type": "application/json", ...authHeader(token), ...(revision == null ? {} : { "X-Match-Revision": String(revision) }) },
      body: JSON.stringify({ action, presentation_viewer: presentationViewer }),
      signal: AbortSignal.timeout(MATCH_POST_TIMEOUT_MS),
    },
    lang, token, matchJson,
  );
}

/** Answer the pending decision. */
export async function postAnswer(
  id: string,
  answer: Answer,
  lang: string,
  token?: string,
  presentationViewer?: number,
  revision?: number,
): Promise<MatchState> {
  return submitMatch(
    `${API_URL}/v1/matches/${encodeURIComponent(id)}/answer?lang=${encodeURIComponent(lang)}`,
    {
      method: "POST",
      headers: { "content-type": "application/json", ...authHeader(token), ...(revision == null ? {} : { "X-Match-Revision": String(revision) }) },
      body: JSON.stringify({ answer, presentation_viewer: presentationViewer }),
      signal: AbortSignal.timeout(MATCH_POST_TIMEOUT_MS),
    },
    lang, token, matchJson,
  );
}

/** `seat` concedes (the opponent wins); the finished match's replay is persisted. */
export async function postConcede(
  id: string,
  seat: number,
  lang: string,
  token?: string,
  revision?: number,
): Promise<MatchState> {
  return submitMatch(
    `${API_URL}/v1/matches/${encodeURIComponent(id)}/concede?lang=${encodeURIComponent(lang)}`,
    {
      method: "POST",
      headers: { "content-type": "application/json", ...authHeader(token), ...(revision == null ? {} : { "X-Match-Revision": String(revision) }) },
      body: JSON.stringify({ seat }),
    },
    lang, token, matchJson,
  );
}

export function synchronizeAiOperation(id: string, lang: string, token?: string, matchId?: string): Promise<MatchState> {
  return recoverAiOperation(id, lang, token, matchJson, matchId);
}
