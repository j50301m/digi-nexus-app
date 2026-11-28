// Browser-local pointer to the ONE in-progress hotseat/bot match. The server keeps the
// match itself (Redis, 12h sliding TTL — every action renews it), but the client never
// remembered the id, so leaving the table meant the play nav could only offer a new-match
// form. Pure, framework-free, fault-tolerant like localReplays (storage may be disabled /
// corrupt); the nav reads this to point "Play" back INTO the running match.
const KEY = "dtcg:activeMatch";

export interface ActiveMatch {
  matchId: string;
  /** Epoch ms when the match was created. */
  startedAt: number;
}

export function getActiveMatch(): ActiveMatch | null {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return null;
    const v = JSON.parse(raw) as ActiveMatch;
    if (!v || typeof v.matchId !== "string" || !v.matchId) return null;
    return v;
  } catch {
    return null;
  }
}

export function setActiveMatch(entry: ActiveMatch): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(entry));
  } catch {
    /* storage disabled / full — non-fatal, resume just won't be offered */
  }
}

/** Clear the pointer — only when it still points at `matchId` (another tab may have
 * started a different match; its pointer must survive this tab's finish). */
export function clearActiveMatch(matchId: string): void {
  try {
    if (getActiveMatch()?.matchId === matchId) localStorage.removeItem(KEY);
  } catch {
    /* ignore */
  }
}
