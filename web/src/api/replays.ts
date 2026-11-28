// Replay endpoints. A single replay is public (by id); the history list is
// owner-scoped, so it takes the session token (the AuthProvider owns it — same pattern as
// `decks.ts`).
import { API_URL } from "./client";
import { apiFetch } from "./http";
import type { ReplayDetail, ReplayListItem } from "../types";

/** A single replay by id (public link). Throws `not_found` on 404. */
export async function getReplay(id: string, lang: string): Promise<ReplayDetail> {
  const res = await apiFetch(
    `${API_URL}/v1/replays/${encodeURIComponent(id)}?lang=${encodeURIComponent(lang)}`,
  );
  if (res.status === 404) throw new Error("not_found");
  if (!res.ok) throw new Error(`replay failed: ${res.status}`);
  return res.json() as Promise<ReplayDetail>;
}

/** The member's replays (either seat), newest first. `before` is an epoch-ms cursor for paging. */
export async function listReplays(
  token: string,
  opts: { limit?: number; before?: number } = {},
): Promise<ReplayListItem[]> {
  const qs = new URLSearchParams();
  if (opts.limit != null) qs.set("limit", String(opts.limit));
  if (opts.before != null) qs.set("before", String(opts.before));
  const res = await apiFetch(`${API_URL}/v1/replays?${qs.toString()}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(`replays failed: ${res.status}`);
  return res.json() as Promise<ReplayListItem[]>;
}
