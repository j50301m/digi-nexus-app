import { retryErrorKey } from "../lib/serverError";
// Local hotseat table (/166): the HTTP transport + the shared MatchView.
import { useEffect } from "react";
import { Link, useLocation, useNavigate, useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { clearActiveMatch } from "../lib/activeMatch";
import { useLocalMatch } from "../features/battle/useLocalMatch";
import MatchView from "../features/battle/MatchView";

export default function PlayTable() {
  const { t } = useTranslation();
  const { matchId } = useParams();
  const navigate = useNavigate();
  // A match whose bot opening the server abandoned is created anyway (201) and reports the
  // failure in its body. The start form carries that marker here as router state, so the error
  // line is already on the table when the player arrives — there is no request of theirs for it
  // to hang on.
  const location = useLocation();
  const openingError = (location.state as { stepError?: string } | null)?.stepError ?? null;
  const controller = useLocalMatch(matchId, openingError);
  // Then take it back out of the history entry. React Router keeps location state in
  // `history.state`, so it survives a reload — and would put the creation's error back on a table
  // the player has since played on. The hook has its own copy by now, so the line stays up.
  useEffect(() => {
    if (openingError) navigate(location.pathname, { replace: true, state: null });
  }, [openingError, location.pathname, navigate]);

  // #22 End battle: abandon without recording — no server call (so no replay persists), just
  // drop the resume pointer and leave the table. The match idles out on its own server TTL.
  const endBattle = () => {
    if (matchId) clearActiveMatch(matchId);
    navigate("/play");
  };

  // The match no longer exists server-side (expired past its 12h idle TTL, or a
  // memory-store restart) — the play nav must stop pointing here. Matched on the server's
  // canonical not-found body so a transient network error doesn't drop the pointer.
  const gone =
    controller.loadError instanceof Error && controller.loadError.message === "match not found";
  // An owned match read with an EXPIRED session 401s (the server deliberately answers
  // "log in again", not 404) — a generic "unable to load" with a retry that can never
  // succeed read as a dead end. Point the player at the login gate instead.
  const expired =
    controller.loadError instanceof Error && controller.loadError.message === "unauthorized";
  // The record is structurally broken (its §5-2 opening is unaccounted for), so the
  // server refuses to serve it. Retrying can never help — say what happened and stop offering it.
  const damaged =
    controller.loadError instanceof Error &&
    controller.loadError.message === "match record is damaged";
  const interrupted =
    controller.loadError instanceof Error && controller.loadError.message === "service_interrupted";
  useEffect(() => {
    if ((gone || damaged || interrupted) && matchId) clearActiveMatch(matchId);
  }, [gone, damaged, interrupted, matchId]);

  if (controller.isLoading) {
    return <p className="p-6 text-fg-muted">{t("play.loading")}</p>;
  }
  if (controller.loadError || !controller.state) {
    return (
      <div className="flex flex-col items-start gap-2 p-6">
        <p className="text-danger-text">
          {t(
            gone
              ? "play.matchGone"
              : expired
                ? "play.sessionExpired"
                : damaged
                  ? "play.matchDamaged"
                  : retryErrorKey(controller.loadError instanceof Error ? controller.loadError.message : null) ?? "play.error",
          )}
        </p>
        <div className="flex gap-2">
          {!gone && !expired && !damaged && !interrupted && (
            <button type="button" className="btn btn-accent" onClick={() => controller.refetch()}>
              {t("play.retry")}
            </button>
          )}
          <Link to="/play" className="btn btn-ghost">
            ← {t("hub.title")}
          </Link>
        </div>
      </div>
    );
  }

  return (
    <MatchView
      controller={controller}
      state={controller.state}
      // Hot-seat, bot or playground: nobody else moves this table.
      standalone
      // Before the opening commits there is nothing to surrender — the server refuses
      // a pre-start concede (409), so don't offer a control that can only fail. "End battle"
      // stays available and is the right exit: it abandons without recording anything.
      onConcede={controller.state.opening_committed ? controller.concede : undefined}
      onEndBattle={endBattle}
    />
  );
}
