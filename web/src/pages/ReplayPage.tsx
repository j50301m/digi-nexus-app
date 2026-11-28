// Replay viewer route: /replay/:replayId. A thin shell — loading / not-found / empty
// states here, the player itself in features/replay.
import { Link, useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useReplay } from "../features/replay/useReplay";
import ReplayPlayer from "../features/replay/ReplayPlayer";

export default function ReplayPage() {
  const { t } = useTranslation();
  const { replayId } = useParams();
  const ui = useReplay(replayId);

  if (ui.isLoading) {
    return <p className="p-6 text-fg-muted">{t("replay.loading")}</p>;
  }
  if (ui.loadError) {
    return (
      <div className="flex flex-col items-start gap-2 p-6">
        <p className="text-danger-text">{t("replay.notFound")}</p>
        <Link to="/replays" className="btn btn-ghost">
          ← {t("replay.history.title")}
        </Link>
      </div>
    );
  }
  // The row loaded but carries no frames — a match that ended before its opening
  // committed. Say that, with the outcome the row DOES carry; reporting "not found" for a replay
  // the server happily returned reads as lost data.
  if (ui.frameCount === 0 || !ui.state) {
    const winnerName = ui.result?.kind === "win" ? ui.result.player === 0 ? ui.player0Name : ui.player1Name : null;
    return (
      <div className="flex flex-col items-start gap-2 p-6">
        <p className="text-fg">{t("replay.empty")}</p>
        {ui.result?.kind === "draw" && <p className="text-sm text-fg-muted">{t("play.draw")}</p>}
        {winnerName && (
          <p className="text-sm text-fg-muted">{t("replay.emptyWinner", { name: winnerName })}</p>
        )}
        <Link to="/replays" className="btn btn-ghost">
          ← {t("replay.history.title")}
        </Link>
      </div>
    );
  }
  return <ReplayPlayer ui={ui} />;
}
