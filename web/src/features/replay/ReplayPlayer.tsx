// The replay player: transport controls (to-start / step / play-pause / step / to-end,
// a seek bar, speed, flip) above the shared `MatchView`. MatchView renders each frame exactly
// like a live step — the replay just feeds it one synthesized state per frame (see `useReplay`).
import { useTranslation } from "react-i18next";
import MatchView from "../battle/MatchView";
import type { ReplayUi } from "./useReplay";

const SPEEDS = [0.5, 1, 2] as const;

export default function ReplayPlayer({ ui }: { ui: ReplayUi }) {
  const { t } = useTranslation();
  if (!ui.state) return null;

  const atStart = ui.cursor <= 0;
  const atEnd = ui.cursor >= ui.frameCount - 1;
  const cycleSpeed = () => {
    const i = SPEEDS.indexOf(ui.speed as (typeof SPEEDS)[number]);
    ui.setSpeed(SPEEDS[(i + 1) % SPEEDS.length] ?? 1);
  };

  const names = { 0: ui.player0Name, 1: ui.player1Name };

  return (
    <div className="flex h-full min-h-0 w-full flex-col">
      {/* Transport bar — utility-composed layout; controls reuse the design-system .btn/.stat. */}
      <div className="flex flex-none items-center gap-1 border-b border-border bg-surface px-2 py-1.5 sm:gap-2 sm:px-3">
        <button
          type="button"
          className="btn btn-ghost px-2"
          aria-label={t("replay.toStart")}
          onClick={() => ui.goTo(0)}
          disabled={atStart}
        >
          ⏮
        </button>
        <button
          type="button"
          className="btn btn-ghost px-2"
          aria-label={t("replay.stepBack")}
          onClick={() => ui.step(-1)}
          disabled={atStart}
        >
          ‹
        </button>
        <button
          type="button"
          className="btn btn-accent px-3"
          aria-label={ui.playing ? t("replay.pause") : t("replay.play")}
          onClick={ui.togglePlay}
        >
          {ui.playing ? "⏸" : "▶"}
        </button>
        <button
          type="button"
          className="btn btn-ghost px-2"
          aria-label={t("replay.stepFwd")}
          onClick={() => ui.step(1)}
          disabled={atEnd}
        >
          ›
        </button>
        <button
          type="button"
          className="btn btn-ghost px-2"
          aria-label={t("replay.toEnd")}
          onClick={() => ui.goTo(ui.frameCount - 1)}
          disabled={atEnd}
        >
          ⏭
        </button>

        <input
          type="range"
          className="mx-1 min-w-0 flex-1 accent-accent"
          min={0}
          max={Math.max(0, ui.frameCount - 1)}
          value={ui.cursor}
          onChange={(e) => ui.goTo(Number(e.target.value))}
          aria-label={t("replay.seek")}
        />
        <span className="stat shrink-0 text-xs text-fg-muted" aria-live="off">
          {ui.cursor + 1} / {ui.frameCount}
        </span>

        <button
          type="button"
          className="btn btn-ghost stat shrink-0 px-2"
          aria-label={t("replay.speed")}
          onClick={cycleSpeed}
        >
          {ui.speed}×
        </button>
        <button
          type="button"
          className="btn btn-ghost shrink-0 px-2"
          aria-pressed={ui.flipped}
          onClick={ui.toggleFlip}
        >
          {t("replay.flip")}
        </button>
      </div>

      <div className="min-h-0 flex-1">
        <MatchView
          key={ui.presentationEpoch}
          controller={ui.controller}
          state={ui.state}
          names={names}
          spectator
          // The tape moves this table; no board on it is ever the viewer's to move.
          standalone={false}
          cutInSpeed={ui.speed}
          pauseAtStage={ui.pauseAtStage}
          flipped={ui.flipped}
        />
      </div>
    </div>
  );
}
