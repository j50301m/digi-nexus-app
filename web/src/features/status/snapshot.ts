export const STATUS_PATH = "/_content/website-status.json";
export const SERVER_STATUS_PATH = "/about#server-status";
export const HEALTH_STEP = 300;
export const HEALTH_BUCKETS = 144;
export type HealthState = "up" | "down" | "unknown";
export type ServerBucket = number | "offline" | null;

export interface SiteStatusSnapshot {
  version: 1;
  publishedAt: number;
  health: {
    checkedAt: number | null;
    state: HealthState;
    currentLoad: number | null;
    bucketEnd: number;
    buckets: ServerBucket[];
  };
  visitors: {
    at: number;
    total: number;
    online: number;
    since: number;
    origins: { region: string; count: number }[] | null;
  } | null;
  human: { at: number; count: number } | null;
  bot: { at: number; count: number } | null;
}

const count = (value: unknown): value is number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
const epoch = (value: unknown): value is number => count(value) && value <= 8_640_000_000_000;
const state = (value: unknown): value is HealthState => value === "up" || value === "down" || value === "unknown";
const load = (value: unknown): value is number => count(value) && value <= 100;
const bucket = (value: unknown): value is ServerBucket => value === null || value === "offline" || load(value);
const object = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

export function isSiteStatusSnapshot(value: unknown): value is SiteStatusSnapshot {
  if (!object(value) || value.version !== 1 || !epoch(value.publishedAt)) return false;
  const publishedAt = value.publishedAt;
  const health = value.health;
  if (!object(health) || !epoch(health.bucketEnd) || health.bucketEnd > publishedAt
      || health.bucketEnd % HEALTH_STEP !== 0 || !state(health.state)
      || !(health.checkedAt === null || (epoch(health.checkedAt) && health.checkedAt <= publishedAt + 5))
      || !(health.currentLoad === null || load(health.currentLoad))
      || !Array.isArray(health.buckets) || health.buckets.length !== HEALTH_BUCKETS || !health.buckets.every(bucket)) {
    return false;
  }
  const visitors = value.visitors;
  if (visitors !== null) {
    if (!object(visitors) || !epoch(visitors.at) || visitors.at > publishedAt + 5
        || !count(visitors.total) || !count(visitors.online) || visitors.online > visitors.total
        || !epoch(visitors.since) || visitors.since > visitors.at) return false;
    const origins = visitors.origins;
    if (origins !== null && (!Array.isArray(origins) || origins.length > 676 || !origins.every(origin =>
      object(origin) && typeof origin.region === "string" && /^[A-Z]{2}$/.test(origin.region) && count(origin.count)
    ))) return false;
  }
  return [value.human, value.bot].every(match => match === null || (object(match)
    && epoch(match.at) && match.at <= publishedAt + 5 && count(match.count)));
}

export function usable<T extends { at: number }>(sample: T | null, now: number): T | null {
  return sample && sample.at <= now + 5 && sample.at > now - 300 ? sample : null;
}

export function healthView(snapshot: SiteStatusSnapshot, now: number) {
  const { health } = snapshot;
  const latestBucket = Math.max(health.bucketEnd, now - now % HEALTH_STEP);
  const elapsed = Math.max(0, Math.floor((latestBucket - health.bucketEnd) / HEALTH_STEP));
  const expired = Math.min(HEALTH_BUCKETS, elapsed);
  const buckets = health.buckets.slice(expired).concat(Array<ServerBucket>(expired).fill(null));
  const current = health.checkedAt !== null && health.checkedAt <= now + 5 && health.checkedAt > now - 300
    ? health.state : "unknown";
  return { buckets, bucketEnd: latestBucket, checkedAt: health.checkedAt, current };
}

export function healthPeriods<T>(buckets: T[], bucketEnd: number) {
  const periods: { start: number; end: number; value: T }[] = [];
  buckets.forEach((bucket, index) => {
    const end = bucketEnd - (buckets.length - 1 - index) * HEALTH_STEP;
    const previous = periods.at(-1);
    if (previous && previous.value === bucket) previous.end = end;
    else periods.push({ start: end - HEALTH_STEP, end, value: bucket });
  });
  return periods;
}
