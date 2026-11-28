import { describe, expect, it } from "vitest";
import { HEALTH_BUCKETS, healthPeriods, healthView, isSiteStatusSnapshot, type SiteStatusSnapshot, usable } from "./snapshot";

const now = 1_800_000_000;
const snapshot: SiteStatusSnapshot = {
  version: 1, publishedAt: now,
  health: {
    checkedAt: now, state: "up", currentLoad: 61, bucketEnd: now,
    buckets: [...Array<null>(HEALTH_BUCKETS - 2).fill(null), "offline", 61],
  },
  visitors: { at: now, total: 1, online: 0, since: now - 7200, origins: [{ region: "TW", count: 1 }] },
  human: { at: now, count: 0 },
  bot: null,
};

describe("public status snapshots", () => {
  it("normalizes freshness without mistaking zero for unavailable", () => {
    expect(isSiteStatusSnapshot(snapshot)).toBe(true);
    expect(usable(snapshot.human, now + 299)?.count).toBe(0);
    expect(usable(snapshot.human, now + 300)).toBeNull();
    expect(usable(snapshot.bot, now)).toBeNull();
  });

  it("preserves history while adding gaps when an old snapshot is served", () => {
    const stale = healthView(snapshot, now + 600);
    expect(stale.current).toBe("unknown");
    expect(stale.checkedAt).toBe(now);
    expect(stale.buckets.slice(-4)).toEqual(["offline", 61, null, null]);
    expect(healthView(snapshot, now + 43200).buckets.every(bucket => bucket === null)).toBe(true);
  });

  it("rejects oversized or malformed observation windows", () => {
    expect(isSiteStatusSnapshot({ ...snapshot, health: { ...snapshot.health, buckets: ["up"] } })).toBe(false);
    expect(isSiteStatusSnapshot({ ...snapshot, visitors: { ...snapshot.visitors, origins: [{ region: "TW", count: -1 }] } })).toBe(false);
    expect(isSiteStatusSnapshot({ ...snapshot, health: { ...snapshot.health, checkedAt: Number.MAX_SAFE_INTEGER } })).toBe(false);
  });

  it("keeps the snapshot's time alignment on a slightly slow browser and groups adjacent intervals", () => {
    const view = healthView(snapshot, now - 1);
    expect(view.bucketEnd).toBe(now);
    expect(healthPeriods([23, 23, "offline"], now)).toEqual([
      { start: now - 900, end: now - 300, value: 23 },
      { start: now - 300, end: now, value: "offline" },
    ]);
  });
});
