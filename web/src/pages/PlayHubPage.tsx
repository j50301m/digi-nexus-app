// Battle hub: the single landing for everything battle-flavoured — local match, online
// lobby, replays. Deliberately NOT member-gated: the cards tell visitors what exists;
// each destination keeps its own gate.
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { getActiveMatch } from "../lib/activeMatch";
import { useRulesMeta } from "../hooks/useRulesMeta";

export default function PlayHubPage() {
  const { t } = useTranslation();
  // Which official rules/restriction versions this simulator implements.
  const rulesMeta = useRulesMeta();
  // The nav no longer jumps straight into a running match — this banner is where the
  // resume affordance lives now, so it must be impossible to miss.
  const active = getActiveMatch();

  return (
    <div className="mx-auto max-w-3xl p-4 sm:p-6">
      <h1 className="page-title mb-5">{t("hub.title")}</h1>

      {active && (
        <Link
          to={`/play/${active.matchId}`}
          className="nav-card nav-card--resume focus-ring-visible mb-4 flex-row items-center justify-between gap-3"
        >
          <div className="min-w-0">
            <p className="font-semibold text-accent-text">{t("hub.resumeTitle")}</p>
            <p className="mt-0.5 text-sm text-fg-muted">{t("hub.resumeHint")}</p>
          </div>
          <span aria-hidden="true" className="nav-card__arrow shrink-0 text-lg">
            →
          </span>
        </Link>
      )}

      <div className="grid gap-3 sm:grid-cols-3">
        <HubCard to="/play/local" title={t("hub.localTitle")} hint={t("hub.localHint")} />
        <HubCard to="/lobby" title={t("hub.onlineTitle")} hint={t("hub.onlineHint")} />
        <HubCard to="/replays" title={t("hub.replaysTitle")} hint={t("hub.replaysHint")} />
      </div>

      {/* Implemented rules + restriction-list versions — small print, not a control. */}
      {rulesMeta.data && (
        <p className="mt-6 border-t border-border pt-3 text-xs text-fg-muted">
          {t("hub.rulesLine", {
            version: rulesMeta.data.rules_version,
            updated: rulesMeta.data.rules_updated,
          })}
          {" · "}
          {t("hub.restrictionLine", { effective: rulesMeta.data.restriction.effective })}
        </p>
      )}
    </div>
  );
}

function HubCard({ to, title, hint }: { to: string; title: string; hint: string }) {
  return (
    <Link to={to} className="nav-card focus-ring-visible min-h-32 p-5">
      <span className="font-semibold">{title}</span>
      <span className="text-sm leading-relaxed text-fg-muted">{hint}</span>
      <span aria-hidden="true" className="nav-card__arrow mt-auto self-end">
        →
      </span>
    </Link>
  );
}
