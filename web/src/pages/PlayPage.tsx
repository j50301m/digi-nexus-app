import { retryErrorKey } from "../lib/serverError";
import { matchResult } from "../lib/matchResult";
import { useState, useLayoutEffect, useMemo, useRef } from "react";
import { useQuery } from "@tanstack/react-query";
import { getAiOperation } from "../api/aiOperations";
import { useNavigate } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { createMatch, decodeDeck, fetchCardMeta, getMatchState, postConcede, synchronizeAiOperation } from "../api/client";
import { AiOperationUncertain, AiOperationRecovered, createFault } from "../lib/serverError";
import { useRulesMeta } from "../hooks/useRulesMeta";
import { checkRestrictions, countCopies, violationNumbers } from "../lib/restriction";
import {
  RestrictionPrecheckModal,
  type DeckViolations,
} from "../features/deck/RestrictionPrecheckModal";
import { clearActiveMatch, getActiveMatch, setActiveMatch, type ActiveMatch } from "../lib/activeMatch";
import { useDeckChoices } from "../features/deck/useDeckChoices";
import SavedDeckStatus from "../features/deck/SavedDeckStatus";
import DeckCodeInput from "../features/deck/DeckCodeInput";
import MemberGate from "../features/auth/MemberGate";
import { useAuth } from "../features/auth/AuthProvider";

type Mode = "hotseat" | "bot";
type Difficulty = "easy" | "medium" | "hard" | "expert";

export default function PlayPage() {
  return (
    <MemberGate
      loginTitleKey="play.guard.loginTitle"
      loginBodyKey="play.guard.loginBody"
      verifyTitleKey="play.guard.verifyTitle"
      verifyBodyKey="play.guard.verifyBody"
    >
      <StartForm />
    </MemberGate>
  );
}

function StartForm() {
  const { t, i18n } = useTranslation();
  const { token } = useAuth();
  const navigate = useNavigate();
  const savedDecks = useDeckChoices();
  const { decks, drafts, hasAccount } = savedDecks;
  const [mode, setMode] = useState<Mode>("hotseat");
  const [codeA, setCodeA] = useState("");
  const [codeB, setCodeB] = useState("");
  const [first, setFirst] = useState(0);
  const [difficulty, setDifficulty] = useState<Difficulty>("medium");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [unknownCreation, setUnknownCreation] = useState<{ id: string; token: string | null; previous: ActiveMatch | null } | null>(null);
  const rulesMeta = useRulesMeta();
  const [precheck, setPrecheck] = useState<{ decks: DeckViolations[]; names: Record<string, string> } | null>(null);

  const session = useMemo(() => ({ token, alive: false, generation: 0 }), [token]);
  const currentSession = useRef(session);
  currentSession.current = session;
  const inFlight = useRef(false);
  const unknownRef = useRef(unknownCreation);
  unknownRef.current = unknownCreation;
  useLayoutEffect(() => {
    session.alive = true;
    session.generation += 1;
    inFlight.current = false;
    setBusy(false); setError(null); setPrecheck(null); setUnretired(null);
    return () => { session.alive = false; };
  }, [session]);
  const receipt = () => ({ session, generation: session.generation });
  const isCurrent = (owner: ReturnType<typeof receipt>) => currentSession.current === owner.session && owner.session.alive && owner.generation === owner.session.generation;
  const isCurrentUnknown = (owner: ReturnType<typeof receipt>, id: string) => isCurrent(owner) && unknownRef.current?.id === id && unknownRef.current.token === owner.session.token;


  const isBot = mode === "bot";

  // Move the resume pointer only after the new game is confirmed.
  const [active, setActive] = useState(getActiveMatch);
  const [unretired, setUnretired] = useState<string | null>(null);
  const aiOperation = useQuery({
    queryKey: ["aiOperation", token],
    queryFn: () => getAiOperation("current", token ?? undefined),
    enabled: !!token,
    retry: false,
    refetchInterval: query => query.state.data?.phase === "running" ? 2000 : false,
  });
  const resumable = aiOperation.data?.creation && aiOperation.data.match_id !== active?.matchId &&
    (aiOperation.data.phase === "running" || aiOperation.data.phase === "completed" && (aiOperation.data.status ?? 500) < 400)
    ? aiOperation.data : null;

  /** Finish the still-running previous match before opening a new one: concede it so it
   * completes normally (replay persisted) instead of idling in the store until its TTL.
   * Best-effort — an expired/finished match just clears the pointer. */
  const retirePrevious = async (owner: ReturnType<typeof receipt>, prev: ActiveMatch | null) => {
    if (!prev) return;
    try {
      const st = await getMatchState(prev.matchId, i18n.language, token ?? undefined);
      if (!isCurrent(owner)) return;
      if (matchResult(st) == null)
        await postConcede(prev.matchId, st.view.viewer, i18n.language, token ?? undefined, st.revision);
    } catch (error) {
      const closed = error instanceof AiOperationRecovered && matchResult(error.state) != null;
      if (!closed && (!(error instanceof Error) || !["match not found", "match has not started yet", "service_interrupted"].includes(error.message))) throw error;
    }
    if (isCurrent(owner)) clearActiveMatch(prev.matchId);
  };

  /** Pre-match check: warn (never block) when a deck violates the official
   * restriction list. Fail-open — if the meta or a decode is unavailable, just start. */
  const precheckDecks = async (owner: ReturnType<typeof receipt>): Promise<boolean> => {
    const list = rulesMeta.data?.restriction;
    if (!list) return true;
    try {
      const [a, b] = await Promise.all([decodeDeck(codeA.trim()), decodeDeck(codeB.trim())]);
      const decks: DeckViolations[] = [
        { label: t("play.start.deckA"), deck: a },
        { label: isBot ? t("play.start.botDeck") : t("play.start.deckB"), deck: b },
      ].map(({ label, deck }) => ({
        label,
        violations: checkRestrictions(
          countCopies([...(deck["digi-eggs"] ?? []), ...(deck.deck ?? [])], rulesMeta.data?.card_number_aliases),
          list,
        ),
      }));
      if (decks.every((d) => d.violations.length === 0)) return true;
      // Resolve names best-effort so the warning reads as cards, not bare numbers.
      const numbers = violationNumbers(decks.flatMap((d) => d.violations));
      const names: Record<string, string> = {};
      await Promise.all(
        numbers.map(async (n) => {
          try {
            const m = await fetchCardMeta(n);
            const lang = i18n.language as keyof typeof m.langs;
            names[n] = m.langs[lang]?.name ?? m.langs.en?.name ?? n;
          } catch {
            /* unknown card — the number alone still identifies it */
          }
        }),
      );
      if (!isCurrent(owner)) return false;
      setPrecheck({ decks, names });
      return false;
    } catch {
      return true; // decode failed here — createMatch will surface the real error
    }
  };

  const completeCreation = async (state: Awaited<ReturnType<typeof createMatch>>, owner: ReturnType<typeof receipt>, previous: ActiveMatch | null) => {
    if (!isCurrent(owner)) return;
    const current = { matchId: state.match_id, startedAt: Date.now() };
    setActiveMatch(current); setActive(current);
    try { if (previous?.matchId !== state.match_id) await retirePrevious(owner, previous); }
    catch {
      if (isCurrent(owner)) { setUnretired(previous?.matchId ?? null); setError(t("play.previousGameUnconfirmed")); }
      return;
    }
    if (isCurrent(owner)) {
      const fault = createFault(state);
      navigate(`/play/${state.match_id}`, fault ? { state: { stepError: fault } } : undefined);
    }
  };

  const start = async () => {
    if (inFlight.current || unretired || unknownCreation?.token === token) return;
    const owner = receipt();
    inFlight.current = true;
    setError(null); setBusy(true);
    if (!(await precheckDecks(owner))) {
      if (isCurrent(owner)) { setBusy(false); inFlight.current = false; }
      return;
    }
    if (isCurrent(owner)) await startConfirmed(owner);
  };

  const startConfirmed = async (existingOwner?: ReturnType<typeof receipt>) => {
    if ((!existingOwner && inFlight.current) || unknownCreation?.token === token) return;
    const owner = existingOwner ?? receipt();
    if (!isCurrent(owner)) return;
    inFlight.current = true;
    setPrecheck(null); setBusy(true);
    const previous = getActiveMatch();
    try {
      const state = await createMatch({
        deck_a: codeA.trim(), deck_b: codeB.trim(), first,
        ...(isBot ? { bot: { seat: 1, difficulty } } : {}),
      }, i18n.language, token ?? undefined);
      if (isCurrent(owner)) await completeCreation(state, owner, previous);
    } catch (error) {
      if (!isCurrent(owner)) return;
      if (error instanceof AiOperationUncertain) setUnknownCreation({ id: error.operationId, token, previous });
      const message = error instanceof Error ? error.message : String(error);
      const key = retryErrorKey(message);
      setError(key ? t(key) : message);
    } finally {
      if (isCurrent(owner)) { setBusy(false); inFlight.current = false; }
    }
  };

  const syncCreation = async () => {
    const unknown = unknownCreation;
    if (!unknown || unknown.token !== token || inFlight.current) return;
    const owner = receipt();
    inFlight.current = true; setBusy(true);
    try {
      const state = await synchronizeAiOperation(unknown.id, i18n.language, token ?? undefined);
      if (!isCurrentUnknown(owner, unknown.id)) return;
      setUnknownCreation(null); await completeCreation(state, owner, unknown.previous);
    } catch (error) {
      if (!isCurrentUnknown(owner, unknown.id)) return;
      if (!(error instanceof AiOperationUncertain)) setUnknownCreation(null);
      const message = error instanceof Error ? error.message : String(error);
      setError(t(retryErrorKey(message) ?? "play.aiUncertain"));
    } finally {
      if (isCurrent(owner)) { setBusy(false); inFlight.current = false; }
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-4 p-4">
      <h1 className="page-title">{t("play.start.title")}</h1>
      <p className="text-sm text-fg-muted">{t(isBot ? "play.start.botIntro" : "play.start.intro")}</p>

      <fieldset className="flex items-center gap-3 text-sm">
        <legend className="sr-only">{t("play.start.mode")}</legend>
        <span className="text-fg-muted">{t("play.start.mode")}:</span>
        {(["hotseat", "bot"] as Mode[]).map((m) => (
          <label key={m} className="flex items-center gap-1">
            <input type="radio" name="mode" checked={mode === m} onChange={() => setMode(m)} />
            {t(`play.start.mode_${m}`)}
          </label>
        ))}
      </fieldset>

      <SavedDeckStatus {...savedDecks} />
      <div className="grid gap-3 sm:grid-cols-2">
        <DeckCodeInput
          label={t("play.start.deckA")}
          decks={decks}
          drafts={drafts}
          hasAccount={hasAccount}
          activeCode={codeA}
          onCommit={setCodeA}
          warnRestrictions
        />
        <DeckCodeInput
          label={isBot ? t("play.start.botDeck") : t("play.start.deckB")}
          decks={decks}
          drafts={drafts}
          hasAccount={hasAccount}
          activeCode={codeB}
          onCommit={setCodeB}
          warnRestrictions
        />
      </div>

      {isBot && (
        <fieldset className="flex items-center gap-3 text-sm">
          <legend className="sr-only">{t("play.start.botDifficulty")}</legend>
          <span className="text-fg-muted">{t("play.start.botDifficulty")}:</span>
          {(["easy", "medium", "hard", "expert"] as Difficulty[]).map((d) => (
            <label key={d} className="flex items-center gap-1">
              <input
                type="radio"
                name="difficulty"
                checked={difficulty === d}
                onChange={() => setDifficulty(d)}
              />
              {t(`play.start.difficulty_${d}`)}
            </label>
          ))}
        </fieldset>
      )}

      <fieldset className="flex items-center gap-3 text-sm">
        <legend className="sr-only">{t("play.start.first")}</legend>
        <span className="text-fg-muted">{t("play.start.first")}:</span>
        {[0, 1].map((p) => (
          <label key={p} className="flex items-center gap-1">
            <input type="radio" name="first" checked={first === p} onChange={() => setFirst(p)} />
            {isBot ? t(`play.start.side_${p}`) : t("play.start.player", { n: p + 1 })}
          </label>
        ))}
      </fieldset>

      {error && <p className="text-sm text-danger-text">{error}</p>}

      {precheck && rulesMeta.data && (
        <RestrictionPrecheckModal
          decks={precheck.decks}
          names={precheck.names}
          effective={rulesMeta.data.restriction.effective}
          onConfirm={() => void startConfirmed()}
          onCancel={() => {
            setPrecheck(null);
            setBusy(false);
          }}
        />
      )}

      {/* A match is still running (the play nav points back into it) — starting a new one
          concedes it, so say so up front instead of abandoning it silently. */}
      {unknownCreation?.token === token && (
        <button type="button" className="btn btn-ghost" disabled={busy} onClick={() => void syncCreation()}>{t("play.aiSync")}</button>
      )}
      {unretired && (
        <button type="button" className="btn btn-ghost" onClick={() => navigate(`/play/${unretired}`)}>{t("play.viewPreviousGame")}</button>
      )}
      {resumable && (
        <div className="panel flex flex-wrap items-center gap-3 p-4" role="status">
          <p className="text-sm">{t(resumable.phase === "running" ? "play.aiRunning" : "play.aiResume")}</p>
          <button type="button" className="btn btn-ghost" onClick={() => {
            setActiveMatch({ matchId: resumable.match_id, startedAt: Date.now() });
            navigate(`/play/${resumable.match_id}`);
          }}>{t("play.aiResume")}</button>
        </div>
      )}
      {active && (
        <p className="text-sm text-warning-text">
          ⚠ {t("play.start.abandonNote")}{" "}
          <button
            type="button"
            className="rounded underline decoration-dotted underline-offset-2 outline-none focus-visible:ring-2 focus-visible:ring-accent"
            disabled={busy}
            onClick={() => navigate(`/play/${active.matchId}`)}
          >
            {t("play.start.backToMatch")}
          </button>
        </p>
      )}

      <button
        type="button"
        className="btn btn-accent"
        disabled={busy || unretired != null || unknownCreation?.token === token || !codeA.trim() || !codeB.trim()}
        onClick={() => void start()}
      >
        {busy ? t("play.start.starting") : t("play.start.start")}
      </button>
    </div>
  );
}
