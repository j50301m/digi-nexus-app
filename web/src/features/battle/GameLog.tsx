import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import type { CardRef, ClientEvent, FieldEffectView, LogEntry } from "../../types";
import FieldEffects from "./FieldEffects";
import DpExplanationPanel from "./DpExplanation";
import CardImg from "./CardImg";
import CardInspector, { NO_LABEL, type InspectSubject } from "./CardInspector";
import EffectText from "../../components/EffectText";
import { describeEvent, describeLogAction, type CardMap } from "./format";

const LOG_POS_KEY = "battleLogPos";
const LOG_W = 352; // matches `.log` w-[22rem]

/** Keep the panel fully on-screen: a stale saved position (from a wider window) must never park
 * it off the right/bottom edge — that read as "the log disappeared". */
function clampLogPos(p: { x: number; y: number }): { x: number; y: number } {
  const w = typeof window !== "undefined" ? window.innerWidth : 1200;
  const h = typeof window !== "undefined" ? window.innerHeight : 800;
  return {
    x: Math.min(Math.max(12, p.x), Math.max(12, w - LOG_W - 12)),
    y: Math.min(Math.max(12, p.y), Math.max(12, h - 56)),
  };
}

/** The log's floating position — restored from localStorage, else docked top-right; always
 * clamped into the current viewport. */
function initialLogPos(): { x: number; y: number } {
  try {
    const raw = localStorage.getItem(LOG_POS_KEY);
    if (raw) {
      const p = JSON.parse(raw) as { x: number; y: number };
      if (typeof p.x === "number" && typeof p.y === "number") return clampLogPos(p);
    }
  } catch {
    /* ignore malformed / unavailable storage */
  }
  const w = typeof window !== "undefined" ? window.innerWidth : 1200;
  // y clears the match control row (names + concede,) — at 80 the collapsed log
  // covered those buttons on a fresh profile until the player happened to drag it away.
  return { x: Math.max(12, w - LOG_W - 16), y: 132 };
}

/** A feed event after collapsing runs of same-direction SuspendChanged (the turn-start mass
 * unsuspend would otherwise be one line per Digimon) into a single line. */
type FeedEvent = ClientEvent | { SuspendRun: { suspended: boolean; cards: CardRef[] } };

function collapseSuspendRuns(events: ClientEvent[]): FeedEvent[] {
  const out: FeedEvent[] = [];
  for (const ev of events) {
    const last = out.at(-1);
    if (typeof ev === "object" && "SuspendChanged" in ev) {
      const sc = ev.SuspendChanged;
      if (last && typeof last === "object" && "SuspendRun" in last && last.SuspendRun.suspended === sc.suspended) {
        last.SuspendRun.cards.push(sc.card);
        continue;
      }
      out.push({ SuspendRun: { suspended: sc.suspended, cards: [sc.card] } });
      continue;
    }
    out.push(ev);
  }
  return out;
}

/** Whole-feed line budget above which activation groups collapse. 12 ≈ what the log body shows
 * without scrolling — short resolutions keep today's flat, one-glance rendering (zero
 * regression), and only genuinely long chains pay a click per activation to unfold. */
const GROUP_COLLAPSE_THRESHOLD = 12;

/** An activation group: an `EffectActivated` line (by feed index) heading the consequence lines
 * that follow it, up to the next activation. `headerIdx: null` = the preamble lines before the
 * first activation or after a turn transition (they stay top-level). */
interface ActivationGroup {
  headerIdx: number | null;
  itemIdxs: number[];
}

function groupByActivation(feed: FeedEvent[]): ActivationGroup[] {
  const out: ActivationGroup[] = [];
  for (let i = 0; i < feed.length; i++) {
    if ("EffectActivated" in feed[i]) {
      out.push({ headerIdx: i, itemIdxs: [] });
      continue;
    }
    if ("TurnEndBeforeUnsuspend" in feed[i] || "TurnEndPostponed" in feed[i]) {
      out.push({ headerIdx: null, itemIdxs: [i] });
      continue;
    }
    const last = out.at(-1);
    if (last) last.itemIdxs.push(i);
    else out.push({ headerIdx: null, itemIdxs: [i] });
  }
  return out;
}

/** Disclosure chip for an activation line's printed effect text: the always-on italic block
 * drowned long feeds, so the text now sits behind a per-line toggle (state is local — it
 * resets with the component, never persisted). */
function EffectDetailToggle({ open, onToggle, rule = false, label }: { open: boolean; onToggle: () => void; rule?: boolean; label?: string }) {
  const { t } = useTranslation();
  return (
    <button
      type="button"
      className="log-detail-btn"
      aria-expanded={open}
      title={rule || label ? undefined : t("play.log.effectTextTip")}
      onClick={onToggle}
    >
      <span aria-hidden="true">{open ? "▾" : "▸"}</span>
      {label ?? t(rule ? "play.leaveReason.details" : "play.log.effectText")}
    </button>
  );
}

/** One feed line — top-level or inside an activation group: the SuspendRun many-card summary,
 * or a described event with its effect-text disclosure. */
function FeedLine({
  ev,
  cards,
  iidTop,
  viewer,
  onInspectCard,
}: {
  ev: FeedEvent;
  cards: CardMap;
  iidTop: Map<number, string>;
  viewer: number;
  onInspectCard: (number: string, trigger: HTMLButtonElement) => void;
}) {
  const { t, i18n } = useTranslation();
  const [detailOpen, setDetailOpen] = useState(false);
  if ("SuspendRun" in ev) {
    const run = ev.SuspendRun;
    if (run.cards.length === 1) {
      // Render exactly like a plain SuspendChanged line (shared path).
      ev = { SuspendChanged: { card: run.cards[0], suspended: run.suspended } };
    } else {
      const cardNames = run.cards
        .map((c) => c.card ?? (c.iid != null ? iidTop.get(c.iid) : null))
        .filter((c): c is string => c != null)
        .map((c) => cards[c]?.name || c)
        .join(t("common.listSeparator"));
      return (
        <li className="text-xs text-fg-muted">
          {t(run.suspended ? "play.event.suspendedMany" : "play.event.unsuspendedMany", {
            cards: cardNames,
            count: run.cards.length,
          })}
        </li>
      );
    }
  }
  const line = describeEvent(ev as ClientEvent, { cards, iidTop, viewer, t, lang: i18n.language });
  if ("CardDeclared" in ev) {
    const number = ev.CardDeclared.card;
    return (
      <li>
        <button type="button"
          className="flex min-h-10 items-center gap-2 rounded text-left text-sm text-accent underline underline-offset-4 focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
          onClick={event => onInspectCard(number, event.currentTarget)}>
          <span className="h-8 w-6 shrink-0 overflow-hidden rounded border border-border">
            <CardImg number={number} cards={cards} className="h-full w-full" />
          </span>
          {line.text}
        </button>
      </li>
    );
  }
  const dpExplanation = "Deleted" in ev ? ev.Deleted.dp_explanation : undefined;
  return (
    <li className="flex items-start gap-2 text-xs text-fg-muted">
      {line.card && (
        <div className="h-6 w-4 shrink-0 overflow-hidden rounded border border-border">
          <CardImg number={line.card} cards={cards} className="h-full w-full" />
        </div>
      )}
      <div className="flex min-w-0 flex-col gap-0.5">
        <span>
          {line.text}
          {(line.detail || dpExplanation) && <EffectDetailToggle rule={"LeftField" in ev} label={dpExplanation ? t("play.dpCause.details") : undefined} open={detailOpen} onToggle={() => setDetailOpen((o) => !o)} />}
        </span>
        {dpExplanation && detailOpen && <DpExplanationPanel explanation={dpExplanation} cards={cards} viewer={viewer} />}
        {line.detail && detailOpen && (
          <span className="whitespace-pre-line italic text-fg-muted">
            <EffectText text={line.detail} origin={line.detailOrigin} />
          </span>
        )}
      </div>
    </li>
  );
}

/** A collapsible activation group (engaged only past GROUP_COLLAPSE_THRESHOLD): the
 * `EffectActivated` line is the disclosure header; its consequence lines hide behind it.
 * The chevron + "+N" count carry the collapsed state — never colour alone. */
function FeedGroup({
  header,
  items,
  cards,
  iidTop,
  viewer,
  onInspectCard,
}: {
  header: ClientEvent;
  items: FeedEvent[];
  cards: CardMap;
  iidTop: Map<number, string>;
  viewer: number;
  onInspectCard: (number: string, trigger: HTMLButtonElement) => void;
}) {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(false);
  const [detailOpen, setDetailOpen] = useState(false);
  const line = describeEvent(header, { cards, iidTop, viewer, t, lang: i18n.language });
  return (
    <li className="log-group">
      <div className="log-group__head">
        <button type="button" className="log-group__toggle" aria-expanded={open} onClick={() => setOpen((o) => !o)}>
          <span className="log-group__chev" aria-hidden="true">
            {open ? "▾" : "▸"}
          </span>
          {line.card && (
            <div className="h-6 w-4 shrink-0 overflow-hidden rounded border border-border">
              <CardImg number={line.card} cards={cards} className="h-full w-full" />
            </div>
          )}
          <span className="min-w-0">
            {line.text}
            {!open && <span className="log-group__count">{t("play.log.groupMore", { count: items.length })}</span>}
          </span>
        </button>
        {line.detail && <EffectDetailToggle rule={"LeftField" in header} open={detailOpen} onToggle={() => setDetailOpen((o) => !o)} />}
      </div>
      {line.detail && detailOpen && (
        <div className="log-group__detail">
          <EffectText text={line.detail} origin={line.detailOrigin} />
        </div>
      )}
      {open && (
        <ul className="log-group__body">
          {items.map((ev, i) => (
            <FeedLine key={i} ev={ev} cards={cards} iidTop={iidTop} viewer={viewer} onInspectCard={onInspectCard} />
          ))}
        </ul>
      )}
    </li>
  );
}

/** The indented sub-line feed shared by a committed entry's resolution facts and the
 * "in progress" section (an uncommitted action's delivered events). */
function EventFeed({
  events,
  cards,
  iidTop,
  viewer,
  onInspectCard,
}: {
  events: ClientEvent[];
  cards: CardMap;
  iidTop: Map<number, string>;
  viewer: number;
  onInspectCard: (number: string, trigger: HTMLButtonElement) => void;
}) {
  const feed = collapseSuspendRuns(events.filter((event) => !("AttackReady" in event)));
  const grouped = feed.length > GROUP_COLLAPSE_THRESHOLD ? groupByActivation(feed) : null;
  return (
    <ul className="ml-2 flex flex-col gap-0.5 border-l border-border pl-3">
      {grouped == null
        ? feed.map((ev, i) => <FeedLine key={i} ev={ev} cards={cards} iidTop={iidTop} viewer={viewer} onInspectCard={onInspectCard} />)
        : grouped.flatMap((g) => {
            // Preamble lines (before the first activation) stay top-level. An activation with no
            // consequence lines — the feed's last line, or back-to-back activations — has nothing
            // to hide, so it renders flat too: no pointless disclosure chrome.
            if (g.headerIdx == null)
              return g.itemIdxs.map((idx) => (
                <FeedLine key={idx} ev={feed[idx]} cards={cards} iidTop={iidTop} viewer={viewer} onInspectCard={onInspectCard} />
              ));
            if (g.itemIdxs.length === 0)
              return [<FeedLine key={g.headerIdx} ev={feed[g.headerIdx]} cards={cards} iidTop={iidTop} viewer={viewer} onInspectCard={onInspectCard} />];
            return [
              <FeedGroup
                key={g.headerIdx}
                header={feed[g.headerIdx] as ClientEvent}
                items={g.itemIdxs.map((idx) => feed[idx])}
                cards={cards}
                iidTop={iidTop}
                viewer={viewer}
                onInspectCard={onInspectCard}
              />,
            ];
          })}
    </ul>
  );
}

/** The accumulated battle log: the whole match so far, grouped by turn, in a right-docked
 * collapsible panel. Each entry shows a headline (who did what, border-tinted by the actor's
 * side) with its resolution facts nested beneath. Server-authoritative — the running history
 * lives in the match record, so it survives a reload. Complements `EventSpotlight`. */
export default function GameLog({
  entries,
  fieldEffects = [],
  inFlight,
  cards,
  iidTop,
  viewer,
  names,
}: {
  entries: LogEntry[];
  fieldEffects?: FieldEffectView[];
  /** Events the CURRENT uncommitted action has already delivered: the server log
   * only records committed actions, so this is the only trace of a half-resolved action —
   * e.g. the opponent's play that paused on OUR decision. Rendered as an "in progress" tail. */
  inFlight?: ClientEvent[];
  cards: CardMap;
  iidTop: Map<number, string>;
  viewer: number;
  /** Seat-indexed member display names (online,). */
  names?: Record<number, string>;
}) {
  const { t } = useTranslation();
  // Collapsed by default — the log starts as a compact header and the player expands it on demand,
  // so it doesn't cover the board at match start.
  const [collapsed, setCollapsed] = useState(true);
  const [panel, setPanel] = useState<"log" | "effects">("log");
  const toggleLog = () => { setPanel("log"); setCollapsed(panel === "log" ? !collapsed : false); };
  const [inspection, setInspection] = useState<InspectSubject | null>(null);
  const inspectTrigger = useRef<HTMLElement | null>(null);
  const logHeader = useRef<HTMLDivElement | null>(null);
  const onInspectCard = useCallback((number: string, trigger: HTMLButtonElement) => {
    inspectTrigger.current = trigger;
    setInspection({ kind: "card", number });
  }, []);
  const closeInspection = useCallback(() => {
    if (!inspectTrigger.current?.isConnected) inspectTrigger.current = logHeader.current;
    setInspection(null);
  }, []);
  const [pos, setPos] = useState(initialLogPos);
  // posRef mirrors the latest position so pointerUp persists the final value (not a stale closure).
  const posRef = useRef(pos);
  // Drag the panel by its header. A drag (moved > 4px) repositions + persists; a plain click toggles.
  const dragRef = useRef<{ sx: number; sy: number; ox: number; oy: number; moved: boolean } | null>(null);
  const onHeaderPointerDown = (e: React.PointerEvent) => {
    dragRef.current = { sx: e.clientX, sy: e.clientY, ox: pos.x, oy: pos.y, moved: false };
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
  };
  const onHeaderPointerMove = (e: React.PointerEvent) => {
    const d = dragRef.current;
    if (!d) return;
    const dx = e.clientX - d.sx;
    const dy = e.clientY - d.sy;
    if (!d.moved && Math.abs(dx) + Math.abs(dy) > 4) d.moved = true;
    if (d.moved) {
      const next = {
        x: Math.max(4, Math.min(window.innerWidth - 80, d.ox + dx)),
        y: Math.max(4, Math.min(window.innerHeight - 40, d.oy + dy)),
      };
      posRef.current = next;
      setPos(next);
    }
  };
  const onHeaderPointerUp = (e: React.PointerEvent) => {
    const d = dragRef.current;
    dragRef.current = null;
    (e.currentTarget as Element).releasePointerCapture?.(e.pointerId);
    if (!d) return;
    if (d.moved) {
      try {
        localStorage.setItem(LOG_POS_KEY, JSON.stringify(posRef.current));
      } catch {
        /* ignore */
      }
    } else {
      toggleLog(); // a plain click toggles collapse
    }
  };

  // Group consecutive entries by turn for a "Turn N" divider; entries are already ordered.
  const groups = useMemo(() => {
    const out: { turn: number; items: LogEntry[] }[] = [];
    for (const e of entries) {
      const last = out[out.length - 1];
      if (last && last.turn === e.turn_count) last.items.push(e);
      else out.push({ turn: e.turn_count, items: [e] });
    }
    return out;
  }, [entries]);

  const pendingEvents = inFlight ?? [];

  // Keep the newest entry in view as the battle unfolds (jump, not smooth — reduced-motion safe).
  const scrollRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = scrollRef.current;
    if (el && !collapsed && panel === "log") el.scrollTop = el.scrollHeight;
  }, [entries.length, pendingEvents.length, collapsed, panel]);

  // Shrinking the window must pull the panel back on-screen (it persisted a wider-window position).
  useEffect(() => {
    const onResize = () => {
      setPos((p) => {
        const c = clampLogPos(p);
        posRef.current = c;
        return c;
      });
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  return (
    <section
      className={`log ${collapsed ? "is-collapsed" : ""}`}
      aria-live="polite"
      style={{ "--log-x": `${pos.x}px`, "--log-y": `${pos.y}px` } as CSSProperties}
    >
      <div className="flex items-stretch">
      <div
        className="log-header min-w-0 flex-1 aria-expanded:bg-surface-raised"
        ref={logHeader}
        role="button"
        tabIndex={0}
        aria-expanded={!collapsed && panel === "log"}
        title={t("play.log.title")}
        onPointerDown={onHeaderPointerDown}
        onPointerMove={onHeaderPointerMove}
        onPointerUp={onHeaderPointerUp}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            toggleLog();
          }
        }}
      >
        <span className="log-grip" aria-hidden="true">
          ⠿
        </span>
        <span className="log-dot" aria-hidden="true" />
        <span className="log-title">{t("play.log.title")}</span>
        <span className="log-count">{entries.length}</span>
        <span className="log-chevron" aria-hidden="true">
          ▾
        </span>
      </div>
      <button type="button" className="btn btn-ghost shrink-0 rounded-none border-l border-border text-xs aria-expanded:bg-surface-raised" aria-expanded={!collapsed && panel === "effects"} onClick={() => {
        setPanel("effects"); setCollapsed(panel === "effects" ? !collapsed : false);
      }}>{t("play.fieldEffects.title")} <span className="stat">{fieldEffects.length}</span></button>
      </div>
      {panel === "effects" ? <div className="log-body"><FieldEffects effects={fieldEffects} cards={cards} viewer={viewer} /></div> : <div ref={scrollRef} className="log-body">
        {entries.length === 0 && pendingEvents.length === 0 ? (
          <p className="text-sm text-fg-muted">{t("play.log.empty")}</p>
        ) : (
          <ol className="flex flex-col">
            {groups.map((g) => (
              <li key={`${g.turn}-${g.items[0].seq}`} className="flex flex-col">
                {/* turn_count is 0-based (matches the HUD's `turn_count + 1` display) */}
                <div className="log-turn">{t("play.log.turn", { n: g.turn + 1 })}</div>
                <ol className="flex flex-col gap-2">
                  {g.items.map((e) => {
                    const head = describeLogAction(e.action, e.actor, { cards, iidTop, viewer, t, events: e.events, names });
                    const filtered = e.events.filter(event => event !== head.foldEvent);
                    return (
                      <li key={e.seq} className={`log-entry log-entry--${e.actor === viewer ? "you" : "opp"} flex flex-col gap-1`}>
                        <div className="flex items-center gap-2 text-sm">
                          {head.card && (
                            <div className="h-8 w-6 shrink-0 overflow-hidden rounded border border-border">
                              <CardImg number={head.card} cards={cards} className="h-full w-full" />
                            </div>
                          )}
                          <span className="font-medium text-fg">{head.text}</span>
                        </div>
                        {filtered.length > 0 && <EventFeed events={filtered} cards={cards} iidTop={iidTop} viewer={viewer} onInspectCard={onInspectCard} />}
                      </li>
                    );
                  })}
                </ol>
              </li>
            ))}
            {/* The current action's delivered-so-far facts — uncommitted, so it has no log
                entry yet; without this tail the opponent's half-resolved action (paused on
                OUR decision) would be invisible here. Replaced by its real entry on commit. */}
            {pendingEvents.length > 0 && (
              <li className="flex flex-col">
                <div className="log-turn">⟳ {t("play.log.inProgress")}</div>
                <EventFeed events={pendingEvents} cards={cards} iidTop={iidTop} viewer={viewer} onInspectCard={onInspectCard} />
              </li>
            )}
          </ol>
        )}
      </div>}
      {inspection && createPortal(<CardInspector subject={inspection} cards={cards}
        actions={[]} describe={NO_LABEL} onAct={() => {}} onInspect={setInspection}
        onClose={closeInspection} returnFocusRef={inspectTrigger} disabled={true} />, document.body)}
    </section>
  );
}
