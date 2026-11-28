import type { TFunction } from "i18next";
import map from "./world-map.json";

type Origin = { region: string; count: number };

export default function VisitorMap({ origins, language, t }: { origins: Origin[]; language: string; t: TFunction }) {
  const counts = new Map(origins.map(({ region, count }) => [region, count]));
  const max = Math.max(1, ...counts.values());
  const formatter = new Intl.NumberFormat(language);
  const names = new Intl.DisplayNames([language], { type: "region" });
  const name = (region: string) => region === "XX" ? t("siteStatus.unknownRegion") : names.of(region) ?? region;
  return (
    <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_12rem] lg:items-start">
      <svg viewBox="0 0 720 300" role="img" aria-label={t("siteStatus.origins")} className="site-status-map">
        <title>{t("siteStatus.origins")}</title>
        {map.map(([region, outline], index) => {
          const total = region ? counts.get(region) ?? 0 : 0;
          return <path key={index} d={outline ?? ""} fillRule="evenodd"
            data-intensity={total === 0 ? "none" : total === max ? "high" : "mid"}>
            {region && total > 0 && <title>{name(region)} · {formatter.format(total)}</title>}
          </path>;
        })}
      </svg>
      {origins.length === 0 ? <p className="text-sm text-fg-muted">{t("siteStatus.noOrigins")}</p> : (
        <ul className="site-status-origins text-sm">
          {[...origins].sort((a, b) => b.count - a.count || a.region.localeCompare(b.region)).map(({ region, count }) => (
            <li key={region} className="flex justify-between gap-2">
              <span>{name(region)}</span><span className="font-mono">{formatter.format(count)}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
