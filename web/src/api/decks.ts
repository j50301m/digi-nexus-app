// Saved-deck endpoints. Token passed in explicitly (AuthProvider owns it).
import { API_URL } from "./client";
import { apiFetch } from "./http";
import { AuthApiError } from "./auth";

export interface SavedDeck {
  id: string;
  name: string;
  code: string;
  updated_at: number;
}

async function call<T>(
  path: string,
  token: string,
  opts: { method?: string; body?: unknown } = {},
): Promise<T> {
  const res = await apiFetch(`${API_URL}${path}`, {
    method: opts.method ?? "GET",
    headers: {
      Authorization: `Bearer ${token}`,
      ...(opts.body !== undefined ? { "content-type": "application/json" } : {}),
    },
    body: opts.body !== undefined ? JSON.stringify(opts.body) : undefined,
  });
  if (!res.ok) {
    let message = `${res.status}`;
    try {
      message = ((await res.json()) as { error?: string }).error ?? message;
    } catch {
      /* non-json body */
    }
    throw new AuthApiError(res.status, message);
  }
  return res.json() as Promise<T>;
}

export const listSavedDecks = (token: string) => call<SavedDeck[]>("/v1/decks", token);

export const createSavedDeck = (token: string, name: string, code: string, draftId?: string) =>
  call<SavedDeck>("/v1/decks", token, { method: "POST", body: { name, code, draft_id: draftId } });

export const updateSavedDeck = (token: string, id: string, body: { name?: string; code?: string }) =>
  call<SavedDeck>(`/v1/decks/${id}`, token, { method: "PUT", body });

export const deleteSavedDeck = (token: string, id: string) =>
  call<{ deleted: boolean }>(`/v1/decks/${id}`, token, { method: "DELETE" });
