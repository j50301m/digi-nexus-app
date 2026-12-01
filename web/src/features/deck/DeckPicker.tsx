import { useId, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { usePopover } from "../../hooks/usePopover";
import type { DeckEntry } from "../../lib/deck";
import { DeckSourceTabs, type DeckSource } from "./DeckSourceTabs";

export function DeckPicker({
  accountDecks,
  drafts,
  currentId,
  currentSource,
  disabled,
  loadFailed,
  onChoose,
  onCreateDraft,
}: {
  accountDecks?: DeckEntry[];
  drafts: DeckEntry[];
  currentId: string;
  currentSource: DeckSource;
  disabled: boolean;
  loadFailed: boolean;
  onChoose: (id: string) => void;
  onCreateDraft: () => void;
}) {
  const { t } = useTranslation();
  const { open, setOpen, wrapRef } = usePopover();
  const [source, setSource] = useState<DeckSource>(currentSource);
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const panelId = useId();
  const entries = source === "account" ? accountDecks ?? [] : drafts;
  const sourceLabel = source === "account" ? "deck.accountDecks" : "deck.localDrafts";

  useLayoutEffect(() => {
    const viewport = list.current;
    const selected = viewport?.querySelector('[aria-current="true"]');
    if (!open || !viewport || !selected) return;
    const { top, bottom } = viewport.getBoundingClientRect();
    const row = selected.getBoundingClientRect();
    if (row.top < top) viewport.scrollTop += row.top - top;
    else if (row.bottom > bottom) viewport.scrollTop += row.bottom - bottom;
  }, [currentId, open, source]);

  const close = () => {
    setOpen(false);
    trigger.current?.focus();
  };

  return (
    <div ref={wrapRef} className="sm:relative" onBlur={event => {
      if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget)) setOpen(false);
    }}>
      <button type="button" ref={trigger} className="btn btn-ghost border border-border-strong"
        aria-expanded={open} aria-controls={panelId} disabled={disabled}
        onClick={() => {
          if (!open) setSource(currentSource);
          setOpen(!open);
        }}>
        {t("deck.switchDeck")}
        <span aria-hidden="true" className="text-fg-muted">▾</span>
      </button>
      <div id={panelId} hidden={!open}
        className="panel absolute inset-x-0 top-full z-30 mt-2 p-2 shadow-lg sm:right-auto sm:w-80">
        {accountDecks && (
          <div className="mb-2">
            <DeckSourceTabs source={source} disabled={disabled} onChange={setSource} />
          </div>
        )}
        {entries.length > 0 ? (
          <ul ref={list} aria-label={t(sourceLabel)} className="deck-picker-list">
            {entries.map(entry => (
              <li key={entry.id}>
                <button type="button" className="deck-picker-entry" aria-current={entry.id === currentId ? "true" : undefined} disabled={disabled}
                  onClick={() => {
                    onChoose(entry.id);
                    close();
                  }}>
                  <span className="min-w-0 break-words">{entry.data.name || "—"}</span>
                  {entry.id === currentId && <span aria-hidden="true" className="text-accent">✓</span>}
                </button>
              </li>
            ))}
          </ul>
        ) : source === "draft" ? (
          <div className="flex flex-col items-start gap-2 px-2.5 py-2">
            <p className="text-sm text-fg-muted">{t("deck.noLocalDrafts")}</p>
            <button type="button" className="btn btn-accent" disabled={disabled}
              onClick={() => { onCreateDraft(); close(); }}>{t("deck.createLocalDraft")}</button>
          </div>
        ) : (
          <p role="status" className="px-2.5 py-2 text-sm text-fg-muted">
            {t(loadFailed ? "deck.loadError" : "deck.loading")}
          </p>
        )}
      </div>
    </div>
  );
}
