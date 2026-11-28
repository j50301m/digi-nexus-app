// One deck input: pick a saved deck or paste a code — either way the deck is
// ingested IMMEDIATELY (debounced decode; the old blur-commit is gone), and once in force
// the whole block becomes a summary card (name + counts) with a "change" affordance.
// Shared by the hotseat starter (×2) and the online room (×1). The DRAFT text is
// component-internal; the parent owns only the ACTIVE code (`activeCode` — for online that
// is the server echo `you.deck_code`, so what this card shows is by construction the deck
// that will actually play).
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { cardMetaFromDetail, decodeDeck, encodeDeck, getCardDetail, getRulesMeta, isNotFound } from "../../api/client";
import type { CardMeta, CodecDeck, ConstructionViolation, DeckEntry } from "../../lib/deck";
import { constructionViolation, toCodec } from "../../lib/deck";
import type { CardNumberAliases } from "../../lib/cardNumbers";
import { cardLabel } from "./cardLabel";
import { useRulesMeta } from "../../hooks/useRulesMeta";
import { checkRestrictions, countCopies } from "../../lib/restriction";

const DECODE_DEBOUNCE_MS = 400;

/** What the gate learned about the deck's cards: the metas it could read, and the numbers whose
 * lookup failed for a reason other than "not a card" — those may resolve on another try, so no
 * verdict that needs them is final. */
interface CardFacts {
  metas: Record<string, CardMeta>;
  unavailable: string[];
  aliases?: CardNumberAliases;
}
/** The construction gate reads two facts that live on the card, not in the code: its printed
 * copy cap (§2-3-4-6) and its category (§2-2-3…2-2-6). Resolve them for every distinct number
 * through the shared per-card query cache (the hover preview's key), so a re-pick costs nothing.
 * A number the API does not know is left out: the gate then treats it as unknown — default cap,
 * no placement check — exactly as the server does for a number its registry lacks. A lookup
 * that failed otherwise is reported as unavailable instead. */
async function resolveMetas(queryClient: ReturnType<typeof useQueryClient>, deck: CodecDeck): Promise<CardFacts> {
  const numbers = [...new Set([...(deck["digi-eggs"] ?? []), ...(deck.deck ?? [])].map((c) => c.number))];
  const facts: CardFacts = { metas: {}, unavailable: [] };
  await Promise.all(
    numbers.map((n) =>
      queryClient
        .fetchQuery({ queryKey: ["card", n], queryFn: () => getCardDetail(n), staleTime: Infinity, retry: false })
        .then((d) => {
          facts.metas[n] = cardMetaFromDetail(d);
        })
        .catch((e: unknown) => {
          if (!isNotFound(e)) facts.unavailable.push(n);
        }),
    ),
  );
  const rules = await queryClient.fetchQuery({ queryKey: ["rulesMeta"], queryFn: getRulesMeta, staleTime: Infinity, retry: false }).catch(() => null);
  facts.aliases = rules?.card_number_aliases;
  return facts;
}

/** Why a pick did not go in force: the rule it breaks (with the card facts to name the card), or
 * that the facts a verdict would need could not be read this time. */
type Verdict =
  | { kind: "illegal"; violation: ConstructionViolation; metas: Record<string, CardMeta> }
  | { kind: "unavailable" };

/** The gate's answer for a deck. An over-copies finding on a card whose data could not be read
 * is not a verdict — the default cap stood in for a fact — so the deck is first judged with those
 * caps out of the question: every other rule holds regardless of the missing cards, and a
 * finding there is not to hide behind "try again". Only a deck clean on every judged rule is
 * reported as unavailable when its cap or additional card numbers remain unknown. */
function judge(deck: CodecDeck, facts: CardFacts): Verdict | null {
  const violation = constructionViolation(deck, facts.metas, new Set(facts.unavailable), facts.aliases);
  if (violation) return { kind: "illegal", violation, metas: facts.metas };
  return (facts.unavailable.length && !facts.aliases) || constructionViolation(deck, facts.metas, undefined, facts.aliases) ? { kind: "unavailable" } : null;
}

export default function DeckCodeInput({
  label,
  decks,
  activeCode,
  onCommit,
  onAttempt,
  warnRestrictions = false,
  rejected = false,
  disabled,
}: {
  label: string;
  decks: DeckEntry[];
  /** The deck currently IN FORCE (hotseat: parent state; online: the server echo). */
  activeCode: string | null | undefined;
  /** Fired the moment a pasted/picked code decodes successfully. */
  onCommit: (code: string) => void;
  /** Fired when a NEW pick attempt starts (paste debounce / saved-deck pick),
   * BEFORE any gate — lets the online room clear a stale server rejection even when the
   * attempt ends up blocked client-side and never reaches pickDeck. */
  onAttempt?: () => void;
  /** Hot-seat only: official-list violations as a warning line on the summary card
   * (online never warns here — the server rejects and the room shows the details). */
  warnRestrictions?: boolean;
  /** Online: the last pick was rejected server-side — mirror it on the input itself. */
  rejected?: boolean;
  disabled?: boolean;
}) {
  const { t, i18n } = useTranslation();
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState("");
  const [selected, setSelected] = useState("");
  // Forces the input UI while a deck is already in force (the "change" affordance).
  const [editing, setEditing] = useState(false);
  const [decodeFailed, setDecodeFailed] = useState(false);
  // The pick violates deck-construction rules — blocked BEFORE commit, in every
  // mode (the old flow let hot-seat carry a 0-card deck all the way to the Start button).
  // The violation itself is kept so the player is told WHICH rule, not just that one broke;
  // a pick whose facts could not be read is kept apart from one that broke a rule.
  const [verdict, setVerdict] = useState<Verdict | null>(null);
  const [decoding, setDecoding] = useState(false);
  const debounceRef = useRef<number | null>(null);
  // A decode result only counts if the draft hasn't changed since it was sent.
  const draftSeq = useRef(0);

  useEffect(() => {
    if (selected && !decks.some((d) => `saved:${d.id}` === selected)) setSelected("");
  }, [decks, selected]);

  // A newly in-force deck collapses the input back to the summary card and ends the
  // "waiting for the server echo" phase.
  useEffect(() => {
    if (activeCode) {
      setEditing(false);
      setDecodeFailed(false);
      setVerdict(null);
    }
    setDecoding(false);
  }, [activeCode]);
  // A server-side rejection also ends the waiting phase (the room shows the details;
  // the input mirrors it with the error border).
  useEffect(() => {
    if (rejected) setDecoding(false);
  }, [rejected]);

  // Abandoning a draft (keep-current, saved-deck pick, change, disable, unmount) must also
  // abandon its pending debounce AND any in-flight decode — otherwise the stale result lands
  // later and silently swaps the deck (online: replaces the seat and un-readies it).
  const cancelPending = () => {
    if (debounceRef.current != null) {
      window.clearTimeout(debounceRef.current);
      debounceRef.current = null;
    }
    draftSeq.current += 1;
    setDecoding(false);
  };
  useEffect(
    () => () => {
      if (debounceRef.current != null) window.clearTimeout(debounceRef.current);
      draftSeq.current += 1; // discard in-flight decode results after unmount
    },
    [],
  );
  useEffect(() => {
    if (disabled) cancelPending();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [disabled]);

  const tryIngest = (raw: string) => {
    const code = raw.trim();
    const seq = ++draftSeq.current;
    // The previous attempt's verdict describes another attempt — the retry of an unavailable
    // pick comes through here too, and its line must not outlive the attempt that answers it.
    setVerdict(null);
    if (!code) {
      setDecoding(false);
      setDecodeFailed(false);
      return;
    }
    onAttempt?.();
    setDecoding(true);
    void decodeDeck(code)
      .then(async (decoded) => {
        if (seq !== draftSeq.current) return; // superseded by newer input
        // Construction gate at pick time — an illegal deck never goes in force.
        const verdict = judge(decoded, await resolveMetas(queryClient, decoded));
        if (seq !== draftSeq.current) return; // superseded while the card facts loaded
        if (verdict) {
          setDecoding(false);
          setVerdict(verdict);
          return;
        }
        // Prime the summary card's cache — the validation decode IS the data it needs.
        queryClient.setQueryData(["decodedDeck", code], decoded);
        setDecodeFailed(false);
        // Collapse to the summary DIRECTLY — re-submitting the SAME code leaves the
        // activeCode value unchanged, so the [activeCode] effect alone would never fire
        // and the input would hang in edit mode with zero feedback. `decoding` stays on
        // until the (online) server echo or rejection arrives; hotseat commits update
        // activeCode synchronously so the effect clears it at once.
        setEditing(false);
        setDraft("");
        onCommit(code);
      })
      .catch(() => {
        if (seq !== draftSeq.current) return;
        setDecoding(false);
        setDecodeFailed(true);
      });
  };

  const onDraftChange = (value: string) => {
    setDraft(value);
    setSelected("");
    setDecodeFailed(false);
    setVerdict(null);
    // Also invalidates any IN-FLIGHT decode of the previous draft — its late result must
    // not commit a half-edited value.
    cancelPending();
    debounceRef.current = window.setTimeout(() => tryIngest(value), DECODE_DEBOUNCE_MS);
  };

  const onPick = async (value: string) => {
    if (!value.startsWith("saved:")) return;
    cancelPending();
    // Taken right after the bump above: a later cancelPending (draft typed, change, keep-current,
    // disable, another pick) or unmount makes this pick's late results void.
    const seq = draftSeq.current;
    try {
      const d = decks.find((x) => x.id === value.slice("saved:".length));
      if (d) {
        onAttempt?.();
        // The pick is shown at once: the dropdown holds the chosen deck and the "checking" line
        // covers the per-card lookups the gate needs (one request per distinct number). Left
        // until the await, a re-render in between snaps the controlled select back to the old
        // option, and the player waits on a silent dropdown. The previous attempt's verdict ends
        // here too, as on a typed draft: it describes another deck, and would sit next to this
        // pick for the whole wait.
        setSelected(value);
        setDecoding(true);
        setDecodeFailed(false);
        setVerdict(null);
        // A saved-but-illegal deck (e.g. a 0-card work in progress) is blocked
        // right here — same gate as the pasted-code path.
        const codec = toCodec(d.data);
        const verdict = judge(codec, await resolveMetas(queryClient, codec));
        if (seq !== draftSeq.current) return; // superseded while the card facts loaded
        if (verdict) {
          setDecoding(false);
          setDraft("");
          setDecodeFailed(false);
          setVerdict(verdict);
          return;
        }
        const encoded = await encodeDeck(codec);
        if (seq !== draftSeq.current) return; // superseded while encoding
        setDraft("");
        setDecodeFailed(false);
        setVerdict(null);
        setEditing(false); // same-code re-pick must not hang in edit mode either
        // `decoding` stays on: online it now waits for the server echo (cleared by the effects).
        onCommit(encoded);
      }
    } catch {
      // A superseded pick's failure belongs to nobody: the newer attempt owns the indicator.
      if (seq !== draftSeq.current) return;
      setSelected("");
      setDecoding(false);
      setDecodeFailed(true);
    }
  };

  // The same attempt again, for a pick whose card facts could not be read. Re-choosing the
  // option already selected fires no change event, so the retry is its own control.
  const retry = () => (selected ? void onPick(selected) : tryIngest(draft));

  const showSummary = !!activeCode && !editing;
  // While EDITING over an in-force deck, that deck silently remains the one that plays —
  // say so, or an abandoned/failed draft reads as "no deck" while Start/Ready still works.
  const { data: activeDeck } = useQuery({
    queryKey: ["decodedDeck", activeCode ?? ""],
    queryFn: () => decodeDeck(activeCode ?? ""),
    staleTime: Infinity,
    enabled: !!activeCode && editing,
  });
  return (
    <div className="panel flex flex-col gap-2 p-3">
      <h2 className="font-semibold">{label}</h2>
      {showSummary ? (
        <ActiveDeckCard
          code={activeCode}
          warnRestrictions={warnRestrictions}
          disabled={disabled}
          onChangeDeck={() => {
            cancelPending();
            setEditing(true);
            setDraft("");
            setSelected("");
            setDecodeFailed(false);
            setVerdict(null);
          }}
        />
      ) : (
        <>
          <select
            aria-label={label}
            className="panel px-2 py-1 text-fg"
            value={selected}
            disabled={disabled}
            onChange={(e) => void onPick(e.target.value)}
          >
            <option value="">{t("play.start.choose")}</option>
            {decks.map((d) => (
              <option key={d.id} value={`saved:${d.id}`}>
                {d.data.name || d.id}
              </option>
            ))}
          </select>
          <textarea
            aria-label={label}
            value={draft}
            onChange={(e) => onDraftChange(e.target.value)}
            placeholder={t("play.start.codePlaceholder")}
            rows={2}
            disabled={disabled}
            className={`field stat px-2 py-1 text-xs ${decodeFailed || rejected || verdict?.kind === "illegal" ? "border-danger" : ""}`}
          />
          {decoding && <p className="text-xs text-fg-muted">{t("deckInput.decoding")}</p>}
          {decodeFailed && <p className="text-sm text-danger-text">{t("deckInput.badCode")}</p>}
          {verdict?.kind === "illegal" && (
            <>
              {/* The card and rule first; the general recital is context, so it comes smaller, after. */}
              <p className="text-sm text-danger-text">
                {violationText(t, verdict.violation, violationCard(t, verdict.violation, verdict.metas, i18n.language))}
              </p>
              <p className="text-xs text-danger-text">{t("online.error.DeckIllegal")}</p>
            </>
          )}
          {verdict?.kind === "unavailable" && (
            <div className="flex flex-wrap items-center gap-2">
              <p className="text-sm text-warning-text" role="status">
                {t("deckInput.metaUnavailable")}
              </p>
              <button type="button" className="btn btn-ghost px-2 py-1" disabled={disabled} onClick={retry}>
                {t("deckInput.retry")}
              </button>
            </div>
          )}
          {editing && !!activeCode && (
            <p className="text-sm text-fg-muted">
              {t("deckInput.stillActive", {
                name: activeDeck ? activeDeck.name || t("deckInput.unnamed") : "…",
              })}
            </p>
          )}
          {editing && !!activeCode && (
            <button
              type="button"
              className="btn btn-ghost self-start"
              onClick={() => {
                cancelPending();
                setDraft("");
                setDecodeFailed(false);
                setVerdict(null);
                setEditing(false);
              }}
            >
              {t("deckInput.keepCurrent")}
            </button>
          )}
        </>
      )}
    </div>
  );
}

type T = (key: string, opts?: Record<string, unknown>) => string;

/** The card a violation names, or nothing for a rule about the whole pile. */
function violationCard(t: T, v: ConstructionViolation, metas: Record<string, CardMeta>, lang: string): string {
  if (v.kind !== "misplaced" && v.kind !== "overCopies") return "";
  return v.kind === "overCopies" && v.numbers?.length ? v.numbers.join("／") : cardLabel(t, v.number, metas, lang);
}

/** The rule a blocked deck breaks, in the player's words (mirrors the server's messages). */
function violationText(t: T, v: ConstructionViolation, card: string): string {
  switch (v.kind) {
    case "mainSize":
      return t("deckInput.illegal.mainSize", { count: v.count });
    case "eggSize":
      return t("deckInput.illegal.eggSize", { count: v.count });
    case "misplaced":
      return v.pile === "eggs" ? t("deckInput.illegal.nonEggInEggs", { card }) : t("deckInput.illegal.eggInMain", { card });
    case "overCopies":
      return t("deckInput.illegal.overCopies", { card, count: v.count, limit: v.limit });
  }
}

/** The in-force deck as a summary card: name + main/egg counts (decoded once per code,
 * cached) + the change affordance; hot-seat adds an official-list warning line. */
function ActiveDeckCard({
  code,
  warnRestrictions,
  disabled,
  onChangeDeck,
}: {
  code: string;
  warnRestrictions: boolean;
  disabled?: boolean;
  onChangeDeck: () => void;
}) {
  const { t } = useTranslation();
  const { data: deck } = useQuery({
    queryKey: ["decodedDeck", code],
    queryFn: () => decodeDeck(code),
    staleTime: Infinity,
  });
  const rules = useRulesMeta();
  const violations =
    warnRestrictions && deck && rules.data
      ? checkRestrictions(countCopies([...(deck["digi-eggs"] ?? []), ...(deck.deck ?? [])], rules.data.card_number_aliases), rules.data.restriction)
      : [];
  const mainCount = deck?.deck?.reduce((s, c) => s + c.count, 0);
  const eggCount = deck?.["digi-eggs"]?.reduce((s, c) => s + c.count, 0);
  return (
    <div className="flex flex-col gap-1 rounded-md border border-accent bg-surface-raised p-2.5">
      <div className="flex items-center gap-2">
        <span aria-hidden="true" className="font-bold text-accent-2-text">
          ✓
        </span>
        <span className="min-w-0 flex-1 truncate text-sm font-semibold text-fg">
          {deck ? deck.name || t("deckInput.unnamed") : "…"}
        </span>
        <button
          type="button"
          className="btn btn-ghost px-2 py-1"
          disabled={disabled}
          onClick={onChangeDeck}
        >
          {t("deckInput.change")}
        </button>
      </div>
      <p className="stat text-xs text-fg-muted">
        {t("deckInput.counts", { main: mainCount ?? "…", egg: eggCount ?? "…" })}
      </p>
      {violations.length > 0 && (
        <p className="text-sm text-warning-text">
          ⚠{" "}
          {t("deckInput.restrictionWarn", {
            parts: [
              [violations.filter((v) => v.kind === "banned").length, "deckInput.warnBanned"],
              [violations.filter((v) => v.kind === "over_limit").length, "deckInput.warnOverLimit"],
              [violations.filter((v) => v.kind === "banned_pair").length, "deckInput.warnPair"],
            ]
              .filter(([n]) => (n as number) > 0)
              .map(([n, key]) => t(key as string, { n }))
              .join(t("common.listSeparator")),
          })}
        </p>
      )}
    </div>
  );
}
