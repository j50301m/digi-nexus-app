// Lobby room-list endpoint. The list is a POLLED, paginated projection —
// no WS push; the client re-polls the page it is viewing (member-gated, like the WS
// lobby flow it replaced).
import { API_URL } from "./client";
import { apiFetch } from "./http";
import type { LobbyRoomsPage } from "../types";

export async function getLobbyRooms(
  token: string,
  opts: { offset?: number; q?: string } = {},
): Promise<LobbyRoomsPage> {
  const qs = new URLSearchParams();
  if (opts.offset) qs.set("offset", String(opts.offset));
  if (opts.q) qs.set("q", opts.q);
  const res = await apiFetch(`${API_URL}/v1/lobby/rooms?${qs.toString()}`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  if (!res.ok) throw new Error(`lobby rooms failed: ${res.status}`);
  return res.json() as Promise<LobbyRoomsPage>;
}
