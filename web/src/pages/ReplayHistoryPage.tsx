import { matchResult } from "../lib/matchResult";
// Member-scoped finished-game history and recording readiness.
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useQuery } from "@tanstack/react-query";
import { useAuth } from "../features/auth/AuthProvider";
import { listReplays } from "../api/replays";

export default function ReplayHistoryPage() {
  const { t } = useTranslation();
  const { token, openLogin } = useAuth();

  const { data, isLoading, error } = useQuery({
    queryKey: ["replays", token],
    queryFn: () => listReplays(token as string),
    enabled: !!token,
    refetchOnWindowFocus: true,
    refetchInterval: (query) => query.state.data?.some((row) => row.status === "pending") ? 5000 : false,
    refetchIntervalInBackground: false,
  });

  return (
    <div className="mx-auto max-w-3xl p-4 sm:p-6">
      <h1 className="page-title mb-4">{t("replay.title")}</h1>

      {/* Member history (hotseat / bot / online). */}
      <section>
        <h2 className="mb-2 text-sm font-semibold text-fg-muted">{t("replay.history.title")}</h2>
        {!token ? (
          <div className="panel flex flex-col items-start gap-3 p-4">
            <p className="text-fg-muted">{t("replay.history.loginNeeded")}</p>
            <button type="button" className="btn btn-accent" onClick={openLogin}>
              {t("replay.history.login")}
            </button>
          </div>
        ) : isLoading ? (
          <p className="text-fg-muted">{t("replay.loading")}</p>
        ) : error && !data ? (
          <p className="text-danger-text">{t("replay.error")}</p>
        ) : !data || data.length === 0 ? (
          <p className="empty-state">{t("replay.history.empty")}</p>
        ) : (
          <ul className="flex flex-col gap-2">
            {data.map((r) => {
              const status = r.status ?? "ready";
              const result = status === "interrupted" ? null : matchResult(r);
              const player0 = r.player0_deleted ? t("replay.deletedPlayer") : r.player0_name;
              const player1 = r.player1_deleted ? t("replay.deletedPlayer") : r.player1_name;
              const winnerName =
                result?.kind === "win" ? result.player === 0 ? player0 : player1 : null;
              const ready = status === "ready";
              const rowClass = "panel flex items-center justify-between gap-3 rounded-lg p-3";
              const content = <>
                <div className="min-w-0">
                  <p className="truncate font-medium">
                    {player0} <span className="text-fg-muted">{t("replay.vs")}</span>{" "}{player1}
                  </p>
                  <p className="stat text-xs text-fg-muted">
                    {new Date(r.created_at).toLocaleString()}{status === "interrupted" ? "" : ` · ${t("replay.turns", { n: r.turn_count })}`}
                  </p>
                </div>
                <div className="flex shrink-0 flex-col items-end gap-1">
                  {!ready && <span role="status" className={status === "pending" ? "text-sm text-fg-muted" : "text-sm text-danger-text"}>
                    {t(status === "pending" ? "replay.preparing" : status === "interrupted" ? "replay.interrupted" : "replay.unavailable")}
                  </span>}
                  {result?.kind === "draw" && <span className="text-sm text-fg-muted">{t("play.draw")}</span>}
                  {winnerName && <span className="rounded-md border border-accent px-2 py-0.5 text-xs font-medium text-accent-text">
                    {t("replay.winnerOf", { name: winnerName })}
                  </span>}
                </div>
              </>;
              return (
                <li key={r.id}>
                  {ready ? <Link
                    to={`/replay/${r.id}`}
                    className={`${rowClass} focus-ring-visible transition-colors hover:bg-surface-raised`}
                  >
                    {content}
                  </Link> : <div className={rowClass}>{content}</div>}
                </li>
              );
            })}
          </ul>
        )}
      </section>
    </div>
  );
}
