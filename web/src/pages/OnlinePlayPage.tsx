import { matchResult } from "../lib/matchResult";
// Wait for authoritative synchronization before declaring a match absent.
import { useEffect, useRef, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { getMatchState } from "../api/client";
import { useAuth } from "../features/auth/AuthProvider";
import MatchView from "../features/battle/MatchView";
import type { MatchController } from "../features/battle/controller";
import { OnlineSyncRetry, useOnline } from "../features/online/OnlineProvider";
import type { Answer, Decision, MatchState } from "../types";

export default function OnlinePlayPage() {
  const { t, i18n } = useTranslation();
  const { token } = useAuth();
  const { matchId: urlMatchId } = useParams<{ matchId: string }>();
  const navigate = useNavigate();
  const online = useOnline();
  const { state, errorText } = online;
  const match = state.match?.matchId === urlMatchId ? state.match : null;
  const recovering = state.room?.phase === "Recovering";
  const interruptedRoom = state.room?.phase === "Interrupted" && state.room.match_id === urlMatchId;
  const [checkedLink, setCheckedLink] = useState<{ id: string; token: string; interrupted: boolean } | null>(null);
  const checkLink = !match && !interruptedRoom && !!urlMatchId && !!token && /^[a-f0-9]{32}$/i.test(urlMatchId);
  const linkResult = checkedLink?.id === urlMatchId && checkedLink?.token === token ? checkedLink : null;
  useEffect(() => {
    if (state.sync !== "ready" || !checkLink || !urlMatchId || !token || linkResult) return;
    let current = true;
    const finish = (interrupted: boolean) => {
      if (current) setCheckedLink({ id: urlMatchId, token, interrupted });
    };
    void getMatchState(urlMatchId, i18n.language, token).then(
      () => finish(false),
      (error: unknown) => finish(error instanceof Error && error.message === "service_interrupted"),
    );
    return () => { current = false; };
  }, [state.sync, checkLink, urlMatchId, i18n.language, token, linkResult]);
  const interrupted = interruptedRoom || linkResult?.interrupted;

  // Deep links wait for a synchronized snapshot and request one after transport opens.
  const hasMatch = match != null;
  const nudged = useRef(false);
  useEffect(() => {
    if (hasMatch || state.conn !== "open" || nudged.current) return;
    nudged.current = true;
    online.resync();
  }, [hasMatch, state.conn, online]);


  // ── Simultaneous mulligan: while the OPPONENT's mulligan is the open decision,
  // pre-show OUR OWN mulligan prompt; buffer the answer locally and auto-submit it the
  // moment our real decision opens. The engine stays strictly sequential — only the second
  // player's THINKING is parallelised. (Null-tolerant: these hooks also run pre-rehydrate.)
  const ms = match?.state;
  const mySeat = match?.yourSeat ?? -1;
  const matchId = match?.matchId;
  const [mulligan, setMulligan] = useState<{ matchId: string; seat: number; serviceEpoch: string | null; buffered: Answer | null } | null>(null);
  // A batched snapshot can change matches before effects run.
  const ownMulligan = mulligan?.matchId === matchId && mulligan?.seat === mySeat && mulligan.serviceEpoch === state.serviceEpoch ? mulligan : null;
  const mullBuffered = ownMulligan?.buffered;
  const mullAnswered = ownMulligan != null;
  const myRealMulligan = ms?.decision?.prompt.intent === "Mulligan";
  useEffect(() => {
    if (recovering) setMulligan(null);
  }, [recovering]);
  // Auto-submit the buffered answer when our own mulligan opens.
  useEffect(() => {
    if (!recovering && myRealMulligan && mullBuffered && state.conn === "open" && state.sync === "ready") {
      online.answer(mullBuffered);
      setMulligan(current => current?.matchId === matchId && current?.seat === mySeat
        ? { ...current, buffered: null } : current);
    }
  }, [recovering, myRealMulligan, mullBuffered, online, state.conn, state.sync, matchId, mySeat]);

  if (state.conn === "closed" && !match) {
    return (
      <div className="flex flex-col items-start gap-2 p-6">
        <p className="text-danger-text">{t("online.disconnected")}</p>
        <button type="button" className="btn btn-accent" onClick={() => window.location.reload()}>
          {t("online.reconnect")}
        </button>
      </div>
    );
  }
  if (!match || !ms) {
    if (urlMatchId && (state.sync !== "ready" || checkLink && !linkResult)) {
      // Waiting for the rehydrate snapshot — a skeleton, not a dead end.
      return (
        <div className="panel m-6 flex flex-col items-start gap-2 p-4">
          <p className="text-fg-muted">⟳ {t("online.resuming")}</p>
          {errorText && <p role="status" className="text-warning-text">{errorText}</p>}
        </div>
      );
    }
    // Only a completed synchronization can establish that there is no current match.
    return (
      <div className="flex flex-col items-start gap-2 p-6">
        <p role="status" className="text-fg-muted">{t(
          interrupted ? "online.recoveryInterrupted" : "online.noMatch",
        )}</p>
        {interruptedRoom ? (
          <button type="button" className="btn btn-accent" disabled={state.sync !== "ready"} onClick={() => {
            online.exitMatch();
            navigate("/lobby");
          }}>
            ← {t("online.backToLobby")}
          </button>
        ) : <Link to="/lobby" className="btn btn-accent">← {t("online.backToLobby")}</Link>}
      </div>
    );
  }

  const reconnecting = state.conn !== "open";

  const preMulligan =
    !recovering &&
    ms.pending_intent === "Mulligan" &&
    ms.pending_chooser != null &&
    ms.pending_chooser !== mySeat &&
    !mullAnswered &&
    // nonce 1 = the opening push, NO answer consumed yet — so our mulligan is genuinely
    // still ahead. A reconnect AFTER we answered arrives with nonce >= 2 (no re-prompt).
    match.nonce === 1;
  // The synthetic prompt: our own seat + the system mulligan intent — the existing
  // DecisionModal already renders this kind (incl. showing our opening hand).
  const syntheticMulligan: Decision = {
    chooser: mySeat,
    kind: "YesNo",
    prompt: { source: null, timing: null, intent: "Mulligan" },
  };
  // A fresh snapshot may contain a question whose previous answer was never accepted.
  const viewState: MatchState =
    preMulligan ? { ...ms, decision: syntheticMulligan } : myRealMulligan && mullAnswered && state.pending ? { ...ms, decision: null } : ms;

  const controller: MatchController = {
    state: viewState,
    nonce: match.nonce,
    allowAnimationCatchUp: true,
    textReviewRequired: state.textReviewRequired,
    log: state.log,
    pending: state.pending,
    inputBlocked: recovering || state.conn !== "open" || state.sync !== "ready",
    // The opponent holds the game (their turn, or their open choice) — persistent note.
    waitingOpponent: matchResult(ms) == null && (ms.pending_chooser ?? ms.to_act) !== mySeat,
    inFlight: state.inFlight,
    inputError: errorText,
    // The board's way out of a desync — a `Resync` answers with the full snapshot,
    // which claims no base and therefore re-bases this client's board stream.
    refetch: online.resync,
    onAct: online.act,
    onAnswer: preMulligan
      ? (a) => {
          // Buffered locally; submitted automatically when our decision opens.
          setMulligan({ matchId: match.matchId, seat: mySeat, serviceEpoch: state.serviceEpoch, buffered: a });
        }
      : myRealMulligan
        ? (a) => {
            // Answering our REAL mulligan (we are the first chooser): also mark it answered,
            // or the synthetic prompt would pop again while the opponent takes theirs.
            setMulligan({ matchId: match.matchId, seat: mySeat, serviceEpoch: state.serviceEpoch, buffered: null });
            online.answer(a);
          }
        : online.answer,
  };

  // Seat-indexed display names from the room snapshot: mine + the opponent's.
  const names: Record<number, string> = {};
  if (state.room) {
    names[mySeat] = state.room.you.display_name;
    if (state.room.opponent) names[1 - mySeat] = state.room.opponent.display_name;
  }

  const over = matchResult(ms) != null;
  // The old status banner is gone — turn-state hints ride the centre HUD bar's
  // note slot instead. Distinct online states only; the generic "opponent's turn" case
  // falls through to the centre bar's own default waiting text.
  const statusHint = over ? null : ms.pending_intent === "Mulligan" &&
      mullAnswered &&
      ms.pending_chooser !== mySeat ? (
    // Our buffered mulligan answer is locked in; submitted the moment our turn opens.
    <>✓ {t("online.mulliganLocked")}</>
  ) : !preMulligan && ms.pending_chooser != null && ms.pending_chooser !== mySeat ? (
    // The opponent holds an open decision (an effect is resolving) — a persistent,
    // distinct hint instead of dead air. ⏳ + text: not colour-only.
    <span className="font-medium text-warning-text">⏳ {t("online.opponentDeciding")}</span>
  ) : null;

  return (
    <>
      {/* Connection alerts float above the layout: global-level warnings, not part
          of the board's flow. Below the concede confirm (z-70), above the result overlay. */}
      {(recovering || reconnecting || (!over && state.oppOffline)) && (
        // top-32 clears the control row's vertical band (~85-121px) on every width — at
        // top-16 the centered strip could cover the concede button on narrow screens.
        <div className="pointer-events-none fixed inset-x-0 top-32 z-[65] flex flex-col items-center gap-2 px-4">
          {recovering && (
            <div role="status" className="panel border-warning p-2 text-center text-sm font-semibold text-warning-text">
              {t("online.recoveryWaiting")}
            </div>
          )}
          {reconnecting && (
            <div role="status" className="panel border-warning p-2 text-center text-sm font-semibold text-warning-text">
              ⟳ {t(state.conn === "closed" ? "online.disconnected" : "online.reconnecting")}
              {state.conn === "closed" && <button type="button" className="btn btn-ghost pointer-events-auto ml-2"
                onClick={() => window.location.reload()}>{t("online.reconnect")}</button>}
            </div>
          )}
          {!recovering && !over && state.oppOffline && (
            <div className="panel border-warning p-2 text-center text-sm text-warning-text">
              ⚠ {t("online.opponentLeft", { secs: state.oppOffline.graceSecs })}
            </div>
          )}
        </div>
      )}
      <MatchView
        inputNotice={<OnlineSyncRetry />}
        controller={controller}
        state={viewState}
        names={names}
        statusHint={statusHint}
        // The opponent moves this table on their turns: a board this client cannot move on is
        // theirs, not dead.
        standalone={false}
        // The seat argument is the hotseat "acting seat" contract — online always concedes
        // its own fixed seat, so it's ignored here.
        onConcede={recovering ? undefined : () => online.leaveMatch()}
        // exitMatch clears the match+room slices BEFORE navigating — without it the
        // lobby/room pages bounce right back to this dead board (issue 6).
        exitAction={{
          label: `← ${t("online.backToLobby")}`,
          onClick: () => {
            online.exitMatch();
            navigate("/lobby");
          },
        }}
      />
    </>
  );
}
