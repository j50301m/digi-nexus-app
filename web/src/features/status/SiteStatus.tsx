import { useQuery } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useState, type CSSProperties } from "react";
import { useTranslation } from "react-i18next";
import { HEALTH_STEP, STATUS_PATH, healthPeriods, healthView, isSiteStatusSnapshot, usable, type ServerBucket } from "./snapshot";

const Map = lazy(() => import("./VisitorMap"));

function bucketLabel(value: ServerBucket) {
  if (value === null) return "unknown";
  if (value === "offline") return "down";
  if (value < 50) return "lowLoad";
  if (value < 75) return "mediumLoad";
  return "highLoad";
}

async function readStatus(signal: AbortSignal) {
  const response = await fetch(STATUS_PATH, {
    signal: AbortSignal.any([signal, AbortSignal.timeout(5000)]),
    redirect: "error",
    cache: "no-store",
  });
  if (!response.ok || !response.headers.get("content-type")?.startsWith("application/json")) {
    throw new Error("Status snapshot unavailable");
  }
  const data: unknown = await response.json();
  if (!isSiteStatusSnapshot(data)) throw new Error("Invalid status snapshot");
  return data;
}

export default function SiteStatus() {
  const { t, i18n } = useTranslation();
  const query = useQuery({
    queryKey: ["website-status"],
    queryFn: ({ signal }) => readStatus(signal),
    staleTime: 30_000,
    refetchInterval: 60_000,
    refetchOnWindowFocus: true,
    retry: false,
    networkMode: "always",
  });
  const snapshot = query.data;
  const [, tick] = useState(0);
  useEffect(() => {
    const update = () => tick(value => value + 1);
    const timer = window.setInterval(update, 15_000);
    document.addEventListener("visibilitychange", update);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", update);
    };
  }, []);
  const now = Math.floor(Date.now() / 1000);
  const language = i18n.resolvedLanguage ?? i18n.language;
  const formatDate = new Intl.DateTimeFormat(language, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
  const formatNumber = new Intl.NumberFormat(language);
  const date = (epoch: number) => formatDate.format(epoch * 1000);
  const visitors = usable(snapshot?.visitors ?? null, now);
  const human = usable(snapshot?.human ?? null, now);
  const bot = usable(snapshot?.bot ?? null, now);
  const health = snapshot ? healthView(snapshot, now) : null;
  const counts = [
    ["total", visitors?.total], ["online", visitors?.online], ["human", human?.count], ["bot", bot?.count],
  ] as const;
  return (
    <div className="panel space-y-4 p-4 sm:p-6">
      {query.isPending ? <p role="status">{t("siteStatus.loading")}</p> : (
        <>
          {query.isError && (
            <div className="flex flex-wrap items-center gap-2">
              <p role="status" className="text-sm text-fg-muted">{t("siteStatus.readError")}</p>
              <button type="button" className="btn btn-ghost" disabled={query.isFetching} onClick={() => void query.refetch()}>
                {t("maintenance.retry")}
              </button>
            </div>
          )}
          <div>
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-sm font-semibold">{t("siteStatus.health")}</h3>
              <span data-state={health?.current ?? "unknown"} className="site-status-current text-sm font-semibold">
                {t(`siteStatus.${health?.current ?? "unknown"}`)}
              </span>
            </div>
            {health && (
              <>
                <div className="site-status-timeline" role="img" aria-label={t("siteStatus.timelineSummary", {
                  observed: health.buckets.filter(bucket => typeof bucket === "number").length,
                  down: health.buckets.filter(bucket => bucket === "offline").length,
                  unknown: health.buckets.filter(bucket => bucket === null).length,
                })}>
                  {health.buckets.map((bucket, index) => (
                    <span key={index} data-state={typeof bucket === "number" ? "load" : bucket ?? "missing"}
                      style={typeof bucket === "number" ? { "--server-load": `${bucket}%` } as CSSProperties : undefined}
                      title={`${date(health.bucketEnd - (health.buckets.length - 1 - index) * HEALTH_STEP)} · ${t(`siteStatus.${bucketLabel(bucket)}`)}`} />
                  ))}
                </div>
                <ul className="site-status-legend text-xs text-fg-muted">
                  <li>{t("siteStatus.lowLoad")}<span className="site-status-gradient" />{t("siteStatus.highLoad")}</li>
                  <li><span data-state="offline" />{t("siteStatus.down")}</li>
                  <li><span data-state="missing" />{t("siteStatus.unknown")}</li>
                </ul>
                <details className="mt-2 text-sm text-fg-muted">
                  <summary className="focus-ring-visible min-h-10 cursor-pointer py-2">{t("siteStatus.intervals")}</summary>
                  <ul className="mt-1 grid gap-1">
                    {healthPeriods(health.buckets.map(bucketLabel), health.bucketEnd).map(period => (
                      <li key={period.end}>
                        {date(period.start)} – {date(period.end)} · {t(`siteStatus.${period.value}`)}
                      </li>
                    ))}
                  </ul>
                </details>
              </>
            )}
            <p className="mt-2 text-sm text-fg-muted">
              {t("siteStatus.lastCheck", { time: health?.checkedAt ? date(health.checkedAt) : t("siteStatus.unavailable") })}
            </p>
          </div>

          <dl className="site-status-counts">
            {counts.map(([label, value]) => (
              <div key={label}>
                <dt className="text-sm text-fg-muted">{t(`siteStatus.${label}`)}</dt>
                <dd className={value === undefined ? "text-sm text-fg-muted" : "font-mono text-xl text-fg"}>
                  {value === undefined ? t("siteStatus.unavailable") : formatNumber.format(value)}
                </dd>
              </div>
            ))}
          </dl>
          <p className="text-xs text-fg-muted">{t("siteStatus.activityWindow")}</p>
          {visitors?.since ? <p className="text-sm text-fg-muted">{t("siteStatus.since", { time: date(visitors.since) })}</p> : null}
          <div>
            <h3 className="mb-2 text-sm font-semibold">{t("siteStatus.origins")}</h3>
            {visitors?.origins ? (
              <Suspense fallback={<p className="text-sm text-fg-muted">{t("siteStatus.loading")}</p>}>
                <Map origins={visitors.origins} language={language} t={t} />
              </Suspense>
            ) : <p className="text-sm text-fg-muted">{t("siteStatus.unavailable")}</p>}
          </div>
        </>
      )}
    </div>
  );
}
