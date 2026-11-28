import { useState } from "react";
import type { TFunction } from "i18next";
import type { Answer } from "../../types";

export default function LoopCountPick({ t, disabled, onAnswer }: {
  t: TFunction;
  disabled: boolean;
  onAnswer: (answer: Answer) => void;
}) {
  const [count, setCount] = useState("0");
  const valid = /^[0-9]+$/.test(count);
  return <>
    <div className="numrow">
      <input className="num-input" type="text" inputMode="numeric" pattern="[0-9]+"
        aria-label={t("play.intent.DeclareNumber")} disabled={disabled} value={count}
        onChange={event => setCount(event.target.value)} />
    </div>
    <div className="dlg-actions">
      <button type="button" className="btn btn-accent" disabled={disabled || !valid}
        onClick={() => { if (valid && !disabled) onAnswer({ LoopCount: count.replace(/^0+(?=[0-9])/, "") }); }}>
        {t("play.decision.confirm")}
      </button>
    </div>
  </>;
}
