import { useId, useRef } from "react";
import type { ChoiceConsequence } from "./noEffect";

/** Native popovers provide light dismissal and stay above the scrolling decision panel. */
export default function ChoiceConsequences({ items }: { items?: ChoiceConsequence[] }) {
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const popup = useRef<HTMLDivElement>(null);
  if (!items?.length) return null;
  const details = items.filter(item => item.detail);
  const showDetails = () => {
    const anchor = trigger.current?.getBoundingClientRect();
    const el = popup.current;
    if (!anchor || !el) return;
    el.style.setProperty("--hint-x", `${Math.max(12, Math.min(anchor.left, window.innerWidth - Math.min(320, window.innerWidth - 24) - 12))}px`);
    el.style.setProperty("--hint-y", `${anchor.bottom}px`);
    el.showPopover();
    const rect = el.getBoundingClientRect();
    if (rect.bottom > window.innerHeight - 12) {
      el.style.setProperty("--hint-y", `${Math.max(12, anchor.top - rect.height)}px`);
    }
  };
  const lines = items.map((item, i) => <span key={i} className={`block ${item.warning ? "decision-warning text-warning-text" : "text-sm text-fg-muted"}`}>
    {item.warning && <span className="hint-warning-icon">⚠ </span>}{item.text}
  </span>);
  return <div className="choice-hints"
      onMouseLeave={() => { if (document.activeElement !== trigger.current) popup.current?.hidePopover(); }}
      onBlur={e => { if (!e.currentTarget.contains(e.relatedTarget)) popup.current?.hidePopover(); }}
      onKeyDown={e => {
        if (e.key === "Escape" && popup.current?.matches(":popover-open")) {
          e.preventDefault(); e.stopPropagation(); popup.current.hidePopover();
        }
      }}>
    {details.length > 0
      ? <button ref={trigger} type="button" className="hint-lines hint-trigger min-w-0" aria-describedby={id}
          onMouseEnter={showDetails} onFocus={showDetails}
          onClick={e => { e.stopPropagation(); showDetails(); }}>{lines}</button>
      : <div className="hint-lines min-w-0">{lines}</div>}
    {details.length > 0 && <div ref={popup} id={id} popover="auto" role="tooltip"
        className="panel hint-popover">
        {items.map((item, i) => <p key={i}>{item.detail ?? item.text}</p>)}
      </div>}
  </div>;
}
