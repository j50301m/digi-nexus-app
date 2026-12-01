import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { cardMetaFromSearchHit, fetchCardMeta, decodeDeck, encodeDeck, isNotFound } from "../../api/client";
import { CardHoverProvider } from "../../components/CardHoverPreview";
import {
  addCard,
  cardName,
  changeCountById,
  copyCapHit,
  emptyDeck,
  fromCodec,
  isEmptyDeck,
  newId,
  pileFor,
  toCodec,
  validate,
  type CardMeta,
  type DeckData,
  type DeckEntry,
  type Pile,
} from "../../lib/deck";
import type { SearchDoc } from "../../types";
import { useDeckSync } from "./useDeckSync";
import { STARTER_DECKS, starterDeck } from "./starterDecks";
import { useGuestDecks } from "./useGuestDecks";
import { DeckPicker } from "./DeckPicker";
import type { DeckSource } from "./DeckSourceTabs";
import { AuthApiError } from "../../api/auth";
import { groupColors, groupMain } from "./grouping";
import { StackGroup } from "./StackGroup";
import { AddPanel } from "./AddPanel";
import { LegalityBar } from "./LegalityBar";
import type { RefusedAdd, RefusedMeta } from "./CapReachedLine";
import { useRulesMeta } from "../../hooks/useRulesMeta";
import { useFocusTrap } from "../../hooks/useFocusTrap";
import { aliasesFromMetas } from "../../lib/cardNumbers";
import { checkRestrictions, countCopies } from "../../lib/restriction";
import { useAuth } from "../auth/AuthProvider";

/** Fetches of one card's meta the builder makes on its own per session before it stops asking.
 * A retry the player asks for is not counted against it. */
const MAX_AUTO_META_ATTEMPTS = 3;

const deckEntry = (data = emptyDeck()): DeckEntry => ({ id: newId(), data, updatedAt: Date.now() });
const hasDraftContent = (entry: DeckEntry) => !isEmptyDeck(entry) || entry.data.name !== emptyDeck().name;

export default function DeckBuilder() {
  const { t, i18n } = useTranslation();
  const { token, user, openLogin } = useAuth();
  const [decks, setDecks] = useState<DeckEntry[]>([]);
  const { drafts, readDrafts, addDraft, editDraft, removeDraft, storageFailed } = useGuestDecks();
  const [pendingAction, setPendingAction] = useState<"import" | "transfer" | null>(null);
  const actionInFlight = useRef(false);
  const busy = pendingAction !== null;
  const mounted = useRef(false);
  const [transferFeedback, setTransferFeedback] = useState<string | null>(null);
  const [currentId, setCurrentId] = useState("");
  const [metas, setMetas] = useState<Record<string, CardMeta>>({});
  const [panel, setPanel] = useState<null | "import" | "export">(null);
  const [code, setCode] = useState("");
  const [codeErr, setCodeErr] = useState("");
  const [copied, setCopied] = useState(false);
  const [loadFailed, setLoadFailed] = useState(false);
  const [loadAttempt, setLoadAttempt] = useState(0);
  // The last add the copy cap refused. One rule: a refusal lives until the next edit or deck
  // switch — it names one deck at its cap, and either event leaves that moment behind.
  const [refused, setRefused] = useState<RefusedAdd | null>(null);
  // Bumped when a refusal fell back on the default cap for want of the card's data: the click
  // that was refused is the moment to try that fetch again.
  const [metaRetry, setMetaRetry] = useState(0);
  const rulesMeta = useRulesMeta();
  const aliases = rulesMeta.data?.card_number_aliases;
  const [aliasUnavailable, setAliasUnavailable] = useState(false);

  // Delete-confirm dialog open state + a ref to restore focus on close.
  const [confirmId, setConfirmId] = useState<string | null>(null);
  const confirmBtnRef = useRef<HTMLButtonElement>(null);
  const confirmDialogRef = useRef<HTMLDivElement>(null);

  const { hydrate, persist, flush, retry, saveDraft, unsynced, syncing, needsReload, failed } = useDeckSync();

  // A refusal belongs to the deck that was open when it occurred.
  const switchDeck = useCallback((id: string) => {
    setCurrentId(id);
    setRefused(null);
    setAliasUnavailable(false);
    setTransferFeedback(null);
  }, []);

  useEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);

  useEffect(() => {
    let stale = false;
    setLoadFailed(false);
    const local = [...readDrafts()].sort((a, b) => b.updatedAt - a.updatedAt);
    if (!token) {
      const saved = local[0];
      const draft = saved ?? deckEntry();
      if (!saved) addDraft(draft);
      switchDeck(draft.id);
      return;
    }
    const draft = local.find(hasDraftContent);
    if (draft) setCurrentId(id => id || draft.id);
    void hydrate().then((loaded) => {
      if (stale) return;
      const list = loaded.length ? loaded : [deckEntry()];
      setDecks(list);
      setCurrentId(id => id || list[0].id);
    }).catch(() => {
      if (!stale) setLoadFailed(true);
    });
    return () => { stale = true; };
  }, [token, hydrate, switchDeck, loadAttempt, readDrafts, addDraft]);

  useEffect(() => () => { void flush(); }, [flush]);

  // Persist deck edits. Guarded on non-empty so the initial pre-hydration `[]` never
  // clobbers stored decks (deleteDeck always keeps ≥1, so real state is never empty).
  useEffect(() => {
    if (decks.length) persist(decks);
  }, [decks, persist]);

  const selectedDraft = drafts.find(draft => draft.id === currentId);
  const accountDeck = selectedDraft ? undefined : decks.find(saved => saved.id === currentId) ?? decks[0];
  const localDraft = selectedDraft ?? (accountDeck ? undefined : drafts[0]);
  const current = localDraft ?? accountDeck;
  const confirmDraft = confirmId ? drafts.find(entry => entry.id === confirmId) : undefined;
  const confirmDeck = confirmDraft ?? (confirmId ? decks.find(entry => entry.id === confirmId) : undefined);
  const deck = current?.data;
  useFocusTrap(confirmDialogRef, !!confirmDeck);

  // Functional updaters: edits must read the freshest `decks`, or two updates dispatched
  // from the same render (e.g. rapid +/- clicks) would each start from a stale snapshot and
  // the second would drop the first. Every edit goes out through one of these two, so this
  // is also where a refusal ends: a "cap reached" line must not outlive the edit that makes
  // it false (a decrement, an import, a rename).
  const update = (mut: (d: DeckData) => DeckData) => {
    setRefused(null);
    setAliasUnavailable(false);
    if (localDraft) editDraft(localDraft.id, mut);
    else setDecks(prev => prev.map(entry =>
      entry.id === current?.id ? { ...entry, data: mut(entry.data), updatedAt: Date.now() } : entry));
  };

  // Per-number fetch bookkeeping, kept out of state so a failure does not re-render (and, with
  // `metas` a dep, re-fetch forever). A 404 is final: the number is not a card. Any other
  // failure is tried again on a later automatic run, up to a bound — one dropped request must
  // not pin a 50-copy card to the default cap for the rest of the session. The bound counts
  // only the runs the effect makes on its own: those come with every deck or metas change and
  // would spend it before the player's first retry.
  const metaAutoAttempts = useRef(new Map<string, number>());
  const metaNotFound = useRef(new Set<string>());
  const metaPending = useRef(new Set<string>());
  const metaRetrySeen = useRef(0);

  // Resolve metadata for any card numbers we don't know yet (e.g. after import), and for any
  // whose printed copy cap is still unknown — the cap is read fail-closed until it arrives.
  useEffect(() => {
    if (!deck) return;
    // A bumped `metaRetry` is the player's own retry: always one more attempt, and no loop — a
    // failed fetch changes nothing this effect reads.
    const byClick = metaRetry !== metaRetrySeen.current;
    metaRetrySeen.current = metaRetry;
    const nums = [...deck.eggs, ...deck.main, ...deck.sideboard].map((c) => c.number);
    const missing = [...new Set(nums)].filter(
      (n) =>
        metas[n]?.deckCopyLimit === undefined &&
        !metaNotFound.current.has(n) &&
        !metaPending.current.has(n) &&
        (byClick || (metaAutoAttempts.current.get(n) ?? 0) < MAX_AUTO_META_ATTEMPTS),
    );
    if (missing.length === 0) return;
    for (const n of missing) {
      metaPending.current.add(n);
      if (!byClick) metaAutoAttempts.current.set(n, (metaAutoAttempts.current.get(n) ?? 0) + 1);
    }
    const fetchOne = (n: string) =>
      fetchCardMeta(n)
        .catch((e: unknown) => {
          if (isNotFound(e)) {
            metaNotFound.current.add(n);
            // The refusal that asked for this fetch says the data is on its way; a 404 is the
            // answer that it never will be, and nothing else re-renders on it.
            setRefused((cur) => (cur && cur.number === n && cur.meta === "unavailable" ? { ...cur, meta: "notFound" } : cur));
          }
          return null;
        })
        .finally(() => metaPending.current.delete(n));
    Promise.all(missing.map(fetchOne)).then((list) => {
      const got = list.filter((m): m is CardMeta => !!m);
      if (got.length === 0) return; // nothing resolved → don't churn a new `metas` reference
      setMetas((prev) => {
        const next = { ...prev };
        for (const m of got) next[m.number] = m;
        return next;
      });
    });
  }, [deck, metas, metaRetry]);

  // A refusal judged on the default cap for want of the card's data is judged again when that
  // data lands: the line ends if the card's own cap allows the copy, and names that cap if not.
  useEffect(() => {
    if (!deck) return;
    setRefused((cur) => {
      if (!cur || cur.meta === "known") return cur;
      const hit = copyCapHit(deck, cur.pile, cur.number, metas, aliases);
      return hit ? { ...cur, ...hit, meta: hit.resolved ? "known" : cur.meta } : null;
    });
  }, [deck, metas, aliases]);

  const closeConfirm = useCallback(() => {
    setConfirmId(null);
    confirmBtnRef.current?.focus();
  }, []);

  // Esc closes the delete-confirm dialog; restore focus to the trigger on close.
  useEffect(() => {
    if (!confirmId) return;
    if (!confirmDeck) {
      closeConfirm();
      return;
    }
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeConfirm();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [confirmId, confirmDeck, closeConfirm]);

  const newDeck = (source: DeckSource, data?: DeckData) => {
    const entry = deckEntry(data);
    if (source === "account") setDecks(prev => [...prev, entry]);
    else addDraft(entry);
    setPanel(null);
    switchDeck(entry.id);
  };

  if (!deck) return (
    <div className="mx-auto max-w-[1240px] px-4 py-6 sm:px-7">
      <p role="status" className={loadFailed ? "text-danger-text" : "text-fg-muted"}>
        {t(loadFailed ? "deck.loadError" : "deck.loading")}
      </p>
      {loadFailed && (
        <div className="mt-3 flex flex-wrap gap-2">
          <button type="button" className="btn btn-ghost" onClick={() => setLoadAttempt(value => value + 1)}>{t("deck.retry")}</button>
          <button type="button" className="btn btn-accent" onClick={() => newDeck("draft")}>{t("deck.createLocalDraft")}</button>
        </div>
      )}
    </div>
  );

  const lang = i18n.language;
  const metaName = (n: string) => cardName(n, metas, lang) ?? n;
  const metaImage = (n: string) => {
    const m = metas[n];
    return m?.langs[lang]?.image_path ?? m?.langs.en?.image_path ?? null;
  };
  const metaColor = (n: string) => metas[n]?.colors?.[0] ?? "";
  const legality = validate(deck, metas, aliases);
  // Informational only — the builder never blocks on the official list.
  const restrictionViolations = rulesMeta.data
    ? checkRestrictions(countCopies([...deck.eggs, ...deck.main], aliasesFromMetas(metas, aliases)), rulesMeta.data.restriction)
    : [];
  const deckColors = groupColors([...deck.eggs, ...deck.main], metas);

  // One more copy into `pile`, judged against `known` (this render's metas, or those plus a fact
  // the caller already holds): refused at the cap with the reason kept for the player, else the
  // edit runs (which clears any earlier refusal). The pre-check reads this render's deck so the
  // reason can be shown; the edit itself re-checks inside the updater, which stays the gate.
  const addOne = (pile: Pile, number: string, known: Record<string, CardMeta>, edit: (d: DeckData) => DeckData) => {
    setAliasUnavailable(false);
    const hit = copyCapHit(deck, pile, number, known, aliases);
    if (hit) {
      const meta: RefusedMeta = hit.resolved ? "known" : metaNotFound.current.has(number) ? "notFound" : "unavailable";
      setRefused({ ...hit, meta });
      // Only data that may still arrive is worth asking for again.
      if (meta === "unavailable") setMetaRetry((n) => n + 1);
      return;
    }
    if (!aliases && [...deck[pile], { number }].some((card) => known[card.number]?.alsoCardNumbers === undefined)) {
      setAliasUnavailable(true);
      setMetaRetry((n) => n + 1);
      void rulesMeta.refetch();
      return;
    }
    update(edit);
  };
  const changeCount = (pile: Pile, number: string, parallel: number, delta: number) => {
    const edit = (d: DeckData) => changeCountById(d, pile, number, parallel, delta, metas, aliases);
    if (delta > 0) addOne(pile, number, metas, edit);
    else update(edit);
  };

  const addFromResult = (c: SearchDoc) => {
    const hitMeta = cardMetaFromSearchHit(c);
    // A meta already resolved from the card detail is kept: the search hit carries no more than
    // it does.
    setMetas((prev) => (prev[c.card_number] ? prev : { ...prev, [c.card_number]: hitMeta }));
    // The cap is judged with the hit's fact in hand: `setMetas` lands on the next render, and the
    // fallback cap it would fill in is the one the clicked tile's chip already contradicts.
    const withHit = metas[c.card_number] ? metas : { ...metas, [c.card_number]: hitMeta };
    addOne(pileFor(c.card_type), c.card_number, withHit, (d) => addCard(d, c.card_number, c.card_type, withHit, 0, aliases));
  };

  const onImport = async () => {
    if (actionInFlight.current) return;
    setCodeErr("");
    if (!code.trim()) {
      setCodeErr(t("deck.codeEmpty"));
      return;
    }
    actionInFlight.current = true;
    setPendingAction("import");
    try {
      const data = fromCodec(await decodeDeck(code.trim()));
      if (!mounted.current) return;
      if (localDraft && !readDrafts().some(entry => entry.id === localDraft.id)) {
        setCodeErr(t("deck.draftMissing"));
        return;
      }
      update(() => data);
      setPanel(null);
      setCode("");
    } catch {
      if (mounted.current) setCodeErr(t("deck.importError"));
    } finally {
      actionInFlight.current = false;
      if (mounted.current) setPendingAction(null);
    }
  };
  const onExport = async () => {
    setPanel("export");
    setCopied(false);
    setCode(t("deck.loading"));
    try {
      setCode(await encodeDeck(toCodec(deck)));
    } catch {
      setCode(t("deck.exportError"));
    }
  };
  // Copy the export code with a transient "Copied!" confirmation on the button.
  const onCopy = () => {
    navigator.clipboard?.writeText(code);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1500);
  };

  const currentSource: DeckSource = localDraft ? "draft" : "account";
  const canCreateDeck = !busy &&
    (currentSource === "draft" || (user?.email_verified === true && decks.length > 0));
  const deleteDeck = async () => {
    if (!confirmDeck || actionInFlight.current) return;
    const id = confirmDeck.id;
    if (confirmDraft) {
      await removeDraft(id);
      if (!mounted.current) return;
      const next = readDrafts()[0] ?? decks[0];
      if (next) switchDeck(next.id);
      else if (!token) newDeck("draft");
      else switchDeck("");
    } else {
      if (needsReload || !decks.some(entry => entry.id === id)) return;
      const rest = decks.filter(entry => entry.id !== id);
      const next = rest.length ? rest : [deckEntry()];
      setDecks(next);
      switchDeck(next[0].id);
    }
    closeConfirm();
  };

  const transferDraft = async () => {
    if (!localDraft || !user?.email_verified || actionInFlight.current) return;
    actionInFlight.current = true;
    setPendingAction("transfer");
    setTransferFeedback(null);
    try {
      const saved = await saveDraft(localDraft);
      if (!mounted.current) return;
      if (!saved) {
        setTransferFeedback("deck.draftSaveError");
        return;
      }
      const removed = await removeDraft(localDraft.id, localDraft);
      if (!mounted.current) return;
      setDecks(prev => prev.some(entry => entry.id === saved.id) ? prev : [...prev, saved]);
      switchDeck(saved.id);
      setPanel(null);
      setTransferFeedback(removed ? "deck.draftSaved" : "deck.draftSavedKept");
    } catch (error) {
      if (mounted.current) {
        setTransferFeedback(error instanceof AuthApiError && error.status === 422
          ? "deck.draftLimit" : error instanceof AuthApiError && error.message === "draft_already_saved"
            ? "deck.draftAlreadySaved" : "deck.draftSaveError");
      }
    } finally {
      actionInFlight.current = false;
      if (mounted.current) setPendingAction(null);
    }
  };

  return (
    <CardHoverProvider>
    <div className="mx-auto max-w-[1240px] px-4 py-6 sm:px-7">
      {/* top bar */}
      <div className="relative mb-4 flex flex-wrap items-center gap-2.5">
        <h1 className="page-title whitespace-nowrap">{t("deck.pageTag")}</h1>
        <DeckPicker accountDecks={token ? decks : undefined} drafts={drafts}
          currentId={current.id} currentSource={currentSource}
          disabled={busy} loadFailed={loadFailed} onChoose={switchDeck}
          onCreateDraft={() => newDeck("draft")} />
        <div className="flex flex-wrap items-center gap-2.5">
          <button onClick={() => newDeck(currentSource)} disabled={!canCreateDeck} className="btn btn-accent">
            + {t("deck.new")}
          </button>
          {token && localDraft && (
            <button
              type="button"
              className="btn border border-accent bg-accent/10 font-semibold text-fg enabled:hover:bg-accent/20
                disabled:border-border-strong disabled:bg-surface-raised disabled:text-fg-muted disabled:opacity-100"
              onClick={() => void transferDraft()}
              disabled={!user?.email_verified || isEmptyDeck(localDraft) || !deck.name.trim() ||
                panel === "import" || busy || decks.length === 0}
            >
              {t(pendingAction === "transfer" ? "deck.syncing" : "deck.saveDraft")}
            </button>
          )}
        </div>
        {syncing ? (
          <span className="text-xs text-fg-muted" role="status">
            ⟳ {t("deck.syncing")}
          </span>
        ) : unsynced.size > 0 ? (
          <span className="text-sm text-warning-text" role="status">
            ⚠ {t("deck.unsynced", { count: unsynced.size })}
          </span>
        ) : null}
        <div className="ml-auto flex flex-wrap justify-end gap-2.5">
          <button
            disabled={busy}
            onClick={() => {
              setPanel("import");
              setCode("");
              setCodeErr("");
            }}
            className="btn btn-ghost"
          >
            ↧ {t("deck.import")}
          </button>
          <button onClick={onExport} className="btn btn-ghost">
            ↥ {t("deck.export")}
          </button>
          <button ref={confirmBtnRef} onClick={() => setConfirmId(current.id)} disabled={busy || (needsReload && !localDraft)} className="btn btn-danger">
            {t("deck.delete")}
          </button>
        </div>
      </div>

      {transferFeedback && <p role="status" className="mb-4 text-sm text-fg-muted">{t(transferFeedback)}</p>}
      {!token && <p className="mb-4 text-sm text-warning-text">
        {t("deck.loginToSave")}{" "}<button type="button" className="btn btn-ghost text-warning-text hover:text-warning-text" onClick={openLogin}>{t("auth.loginRegister")}</button>
      </p>}
      {token && !user?.email_verified && <p className="mb-4 text-sm text-warning-text" role="status">{t("deck.verifyToSave")}</p>}
      {loadFailed && <div className="mb-4 flex items-center gap-2 text-sm text-warning-text" role="status">
        {t("deck.loadError")}
        <button type="button" className="btn btn-ghost" onClick={() => setLoadAttempt(value => value + 1)}>{t("deck.retry")}</button>
      </div>}
      {storageFailed && <p role="status" className="mb-4 text-sm text-warning-text">{t("deck.draftStorageError")}</p>}
      {!syncing && failed && <div className="mb-4 flex flex-wrap items-center gap-3 text-sm text-warning-text" role="status">
        <span>{t(needsReload ? "deck.reloadBeforeSave" : "deck.unsyncedHint")}</span>
        {!needsReload && <button type="button" className="btn btn-ghost" onClick={retry}>{t("deck.retry")}</button>}
      </div>}

      {aliasUnavailable && <p role="status" className="mb-4 text-sm text-fg-muted">{t("deckInput.metaUnavailable")}</p>}

      {/* deck name */}
      <input
        value={deck.name}
        onChange={(e) => {
          const name = e.target.value;
          update(d => ({ ...d, name }));
        }}
        placeholder={t("deck.namePlaceholder")}
        className="deck-name mb-4"
        aria-label={t("deck.namePlaceholder")}
      />

      {/* import / export deck-code panel */}
      {panel && (
        <div className="panel mb-5 p-3.5">
          <div className="mb-2.5 flex items-center justify-between">
            <span className="text-[11px] font-extrabold uppercase tracking-widest text-fg-muted">
              {panel === "import" ? t("deck.importTitle") : t("deck.exportTitle")}
            </span>
            <button
              onClick={() => setPanel(null)}
              aria-label={t("detail.close")}
              className="text-sm text-fg-muted hover:text-fg"
            >
              ✕
            </button>
          </div>
          <textarea
            value={code}
            onChange={(e) => setCode(e.target.value)}
            readOnly={panel === "export"}
            spellCheck={false}
            placeholder={t("deck.codePlaceholder")}
            className="h-20 w-full resize-none break-all rounded-md border border-border-strong bg-surface p-2.5 font-mono text-xs text-fg outline-none focus:border-accent"
          />
          {codeErr && <div className="mt-2 text-xs text-danger-text">{codeErr}</div>}
          <div className="mt-3 flex gap-2.5">
            {panel === "import" ? (
              <button onClick={onImport} className="btn btn-accent" disabled={busy}>
                {t("deck.import")}
              </button>
            ) : (
              <button onClick={onCopy} className="btn btn-accent" aria-live="polite">
                ⎘ {copied ? t("deck.copied") : t("deck.copy")}
              </button>
            )}
          </div>
        </div>
      )}

      <LegalityBar
        legality={legality}
        deckColors={deckColors}
        metas={metas}
        restriction={restrictionViolations}
        refused={refused}
      />

      <div className="grid items-start gap-6 lg:grid-cols-[1fr_440px]">
        {/* deck zones — cards as stacked art tiles, grouped by level/type */}
        <div className="flex flex-col gap-5">
          <StackGroup
            title={t("deck.egg")}
            count={legality.eggCount}
            cards={deck.eggs}
            metas={metas}
            metaName={metaName}
            metaImage={metaImage}
            metaColor={metaColor}
            onChange={(num, p, delta) => changeCount("eggs", num, p, delta)}
          />
          {groupMain(deck.main, metas).map((g) => (
            <StackGroup
              key={g.label}
              title={g.label}
              count={g.total}
              cards={g.cards}
              metas={metas}
              metaName={metaName}
              metaImage={metaImage}
              metaColor={metaColor}
              onChange={(num, p, delta) => changeCount("main", num, p, delta)}
            />
          ))}
        </div>

        <div className="flex min-w-0 flex-col gap-4">
          <AddPanel onAdd={addFromResult} refused={refused} metas={metas} />
          <div className="panel p-3">
            <label htmlFor="starter-deck" className="mb-2 block text-sm font-semibold">{t("deck.starterDecks")}</label>
            <select id="starter-deck" value="" className="deck-select min-h-10 w-full"
              disabled={!canCreateDeck}
              onChange={event => {
                const data = starterDeck(event.target.value);
                if (data) newDeck(currentSource, data);
              }}>
              <option value="" disabled>{t("deck.chooseStarter")}</option>
              {STARTER_DECKS.map(entry => <option key={entry.set} value={entry.set}>{entry.name}</option>)}
            </select>
          </div>
        </div>
      </div>

      {/* delete confirmation dialog */}
      {confirmDeck && (
        <div
          className="deck-confirm-scrim"
          onClick={(e) => {
            if (e.target === e.currentTarget) closeConfirm();
          }}
        >
          <div ref={confirmDialogRef} className="deck-confirm" role="dialog" aria-modal="true" aria-labelledby="deck-confirm-title">
            <h3 id="deck-confirm-title" className="mb-2 text-lg font-extrabold text-danger-text">
              {t("deck.confirmTitle")}
            </h3>
            <p className="text-sm leading-relaxed text-fg-muted">{t("deck.confirmBody", { name: confirmDeck.data.name || "—" })}</p>
            <div className="mt-5 flex justify-end gap-2.5">
              <button onClick={closeConfirm} className="btn btn-ghost">
                {t("deck.cancel")}
              </button>
              <button autoFocus onClick={() => void deleteDeck()}
                disabled={busy || (needsReload && !confirmDraft)} className="btn btn-danger-solid">
                {t("deck.confirmDelete")}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
    </CardHoverProvider>
  );
}
