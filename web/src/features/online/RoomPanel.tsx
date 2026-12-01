import { matchResult } from "../../lib/matchResult";
// One room, pre-game: pick YOUR deck + ready up; the opponent appears as presence/readiness
// only (their deck is server-side — the protocol cannot even carry it here). When both sides
// are ready the server starts the match and pushes MatchStarted; we navigate to the table.
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { fetchCardMeta } from "../../api/client";
import { violationNumbers } from "../../lib/restriction";
import DeckCodeInput from "../deck/DeckCodeInput";
import { useDeckChoices } from "../deck/useDeckChoices";
import SavedDeckStatus from "../deck/SavedDeckStatus";
import { DECK_ERROR_CODES, OnlineSyncRetry, useOnline } from "./OnlineProvider";
import RoomPasswordDialog from "./RoomPasswordDialog";
import LockIcon from "../../components/ui/LockIcon";
import { ViolationLines } from "../deck/RestrictionPrecheckModal";

export default function RoomPanel() {
  const { t, i18n } = useTranslation();
  const navigate = useNavigate();
  const { state, errorText, pickDeck, clearError, setReady, leaveRoom, setRoomPassword } =
    useOnline();
  const savedDecks = useDeckChoices();
  const { decks, drafts, hasAccount } = savedDecks;
  // Host-side password editor dialog.
  const [pwDialogOpen, setPwDialogOpen] = useState(false);
  // Resolve violated card numbers to localized names (same format as the
  // hot-seat precheck modal). Best-effort — unresolved numbers still render as numbers.
  const [violationNames, setViolationNames] = useState<Record<string, string>>({});
  const violations = state.error?.code === "DeckRestricted" ? state.error.violations : undefined;
  useEffect(() => {
    if (!violations?.length) return;
    let stale = false;
    void Promise.all(
      violationNumbers(violations).map(async (n) => {
        try {
          const m = await fetchCardMeta(n);
          return [n, m.langs[i18n.language]?.name ?? m.langs.en?.name ?? n] as const;
        } catch {
          return [n, n] as const;
        }
      }),
    ).then((pairs) => {
      if (!stale) setViolationNames(Object.fromEntries(pairs));
    });
    return () => {
      stale = true;
    };
  }, [violations, i18n.language]);

  const room = state.room;
  const blocked = state.conn !== "open" || state.sync !== "ready";

  // Match started → into the online table. A FINISHED match is not "started" — auto-piping
  // the user back onto a dead board is the issue-6 bounce.
  useEffect(() => {
    if (state.match && matchResult(state.match.state) == null) {
      navigate(`/online/${state.match.matchId}`, { replace: true });
    }
  }, [state.match, navigate]);

  // The room evaporated (other member left) → back to the lobby.
  useEffect(() => {
    if (state.roomClosed || (!blocked && !room)) navigate("/lobby", { replace: true });
  }, [state.roomClosed, blocked, room, navigate]);

  if (state.conn === "closed") {
    return (
      <div className="panel flex flex-col items-start gap-2 p-4">
        <p className="text-danger-text">{t("online.disconnected")}</p>
        <button type="button" className="btn btn-accent" onClick={() => window.location.reload()}>
          {t("online.reconnect")}
        </button>
      </div>
    );
  }
  if (!room) {
    return <p className="p-6 text-fg-muted">{t("online.room.loading")}</p>;
  }
  if (room.phase === "Interrupted") {
    return (
      <div className="panel flex flex-col items-start gap-2 p-4">
        <p role="status" className="text-warning-text">{t("online.recoveryInterrupted")}</p>
        <button type="button" className="btn btn-accent" disabled={blocked} onClick={leaveRoom}>
          {t("online.backToLobby")}
        </button>
      </div>
    );
  }

  const you = room.you;
  const opp = room.opponent;

  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center justify-between">
        <h1 className="page-title min-w-0"><span className="truncate">{room.name}</span></h1>
        <button type="button" className="btn btn-ghost" disabled={blocked} onClick={() => { leaveRoom(); navigate("/lobby"); }}>
          {t("online.room.leave")}
        </button>
      </div>

      {/* Room password — rendered for the HOST only (the guest's view never
          even carries the field). Plaintext on purpose: the host shares it with friends. */}
      {room.your_seat === 0 && (
        <div className="panel flex flex-wrap items-center gap-x-3 gap-y-2 p-3 text-sm">
          <span className="inline-flex items-center gap-1.5 font-medium text-fg">
            <LockIcon className="text-fg-muted" />
            {t("online.room.passwordLabel")}
          </span>
          {you.room_password ? (
            <>
              <span className="stat">{you.room_password}</span>
              <span className="text-xs text-fg-muted">{t("online.room.passwordHostOnly")}</span>
            </>
          ) : (
            <span className="text-fg-muted">{t("online.room.passwordNone")}</span>
          )}
          <span className="ml-auto flex gap-2">
            <button
              type="button"
              className="btn btn-ghost"
              aria-label={
                you.room_password
                  ? t("online.room.passwordChangeAria")
                  : t("online.room.passwordSet")
              }
              disabled={blocked || (room.phase !== "Waiting" && room.phase !== "Selecting")}
              onClick={() => setPwDialogOpen(true)}
            >
              {you.room_password ? t("online.room.passwordChange") : t("online.room.passwordSet")}
            </button>
            {you.room_password && (
              <button
                type="button"
                className="btn btn-ghost"
                aria-label={t("online.room.passwordRemoveAria")}
                disabled={blocked || (room.phase !== "Waiting" && room.phase !== "Selecting")}
                onClick={() => setRoomPassword(undefined)}
              >
                {t("online.room.passwordRemove")}
              </button>
            )}
          </span>
        </div>
      )}
      {pwDialogOpen && (
        <RoomPasswordDialog
          syncRecovery={<OnlineSyncRetry />}
          disabled={blocked}
          initial={you.room_password ?? ""}
          onSave={(p) => setRoomPassword(p)}
          onClose={() => setPwDialogOpen(false)}
        />
      )}

      <SavedDeckStatus {...savedDecks} />
      <div className="grid gap-3 sm:grid-cols-2">
        {/* Your side: deck picker + ready toggle. */}
        <div className="flex flex-col gap-2">
          <DeckCodeInput
            label={`${t("online.room.you")} — ${you.display_name}`}
            decks={decks}
            drafts={drafts}
            hasAccount={hasAccount}
            // The summary card keys off the SERVER echo — what it shows is by
            // construction the deck that will play. A rejected pick clears the seat
            // server-side, so the card falls back to the input state on its own.
            activeCode={you.deck_code}
            onCommit={(c) => pickDeck(c)}
            onAttempt={clearError}
            rejected={state.error != null && DECK_ERROR_CODES.includes(state.error.code)}
            disabled={blocked || you.ready}
          />
          <button
            type="button"
            className={`btn ${you.ready ? "btn-ghost" : "btn-accent"}`}
            disabled={blocked || (!you.ready && you.deck_code == null)}
            onClick={() => setReady(!you.ready)}
          >
            {you.ready ? `✓ ${t("online.room.unready")}` : t("online.room.ready")}
          </button>
        </div>

        {/* Opponent side: presence + booleans only (never their deck). */}
        <div className="panel flex flex-col gap-2 p-3">
          <h2 className="font-semibold">{t("online.room.opponent")}</h2>
          {opp ? (
            <ul className="space-y-1 text-sm">
              <li className="text-fg">{opp.display_name}</li>
              <li className={opp.deck_chosen ? "text-accent-2-text" : "text-fg-muted"}>
                {opp.deck_chosen ? `✓ ${t("online.room.deckChosen")}` : t("online.room.pickingDeck")}
              </li>
              <li className={opp.ready ? "text-accent-2-text" : "text-fg-muted"}>
                {opp.ready ? `✓ ${t("online.room.isReady")}` : t("online.room.notReady")}
              </li>
            </ul>
          ) : (
            <p className="text-sm text-fg-muted">{t("online.room.waitingOpponent")}</p>
          )}
        </div>
      </div>

      {room.phase === "Starting" && (
        <p className="text-center text-sm font-semibold text-accent-text">{t("online.room.starting")}</p>
      )}
      {errorText && <p className="text-sm text-danger-text">{errorText}</p>}
      {violations && violations.length > 0 && (
        <ViolationLines violations={violations} names={violationNames} />
      )}
    </div>
  );
}
