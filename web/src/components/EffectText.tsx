import CardRevisionNote from "./CardRevisionNote";
import type { TextOrigin } from "../types";
import { Fragment } from "react";
import { classifyToken, TOKEN_SPLIT } from "../lib/keywordGlossary";
import { useKeywordGlossary } from "./KeywordGlossaryPopover";

/** Renders printed effect text with its tags highlighted — keywords and timing in distinct
 *  colours. Shared by the battle overlays (log / inspector / decision) and the card detail.
 *  The tokenizer itself lives in lib/keywordGlossary so the pipeline checker
 *  (tools/check-keyword-glossary.mjs) bundles and validates the same code path.
 *
 *  A tag with a glossary entry becomes a button that floats the official description
 *  (KeywordGlossaryProvider); an unknown tag renders exactly as before (fail-open).
 *  `interactive={false}` keeps every tag a plain span — for effect text that already sits
 *  inside a clickable option (a button must not nest a button). */
export default function EffectText({
  text,
  origin,
  interactive = true,
}: {
  text: string;
  origin?: TextOrigin | null;
  interactive?: boolean;
}) {
  const glossary = useKeywordGlossary();
  return (
    <>
      {text.split(TOKEN_SPLIT).map((part, i) => {
        const kind = classifyToken(part);
        if (!kind) return <Fragment key={i}>{part}</Fragment>;
        const cls = kind === "kw" ? "eff-kw" : "eff-timing";
        const entry = interactive ? glossary.lookup(part) : null;
        if (!entry) {
          return (
            <span key={i} className={cls}>
              {part}
            </span>
          );
        }
        return (
          <button
            key={i}
            type="button"
            className={`${cls} eff-term`}
            aria-haspopup="dialog"
            onClick={(e) => {
              // Effect text can sit inside larger click surfaces (inspector rows) — a
              // glossary click must not double as the row's activation.
              e.stopPropagation();
              glossary.open(entry, e.currentTarget);
            }}
          >
            {part}
          </button>
        );
      })}
      <CardRevisionNote origin={origin} interactive={interactive} />
    </>
  );
}
