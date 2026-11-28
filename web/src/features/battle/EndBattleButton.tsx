// Ending a local battle clears its resume pointer without recording a result.
import { useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../../hooks/useFocusTrap";

export default function EndBattleButton({
  onEndBattle,
  disabled,
}: {
  onEndBattle: () => void;
  disabled?: boolean;
}) {
  const { t } = useTranslation();
  const [confirming, setConfirming] = useState(false);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  useFocusTrap(panelRef, confirming);
  const close = () => {
    setConfirming(false);
    buttonRef.current?.focus();
  };

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className="btn btn-ghost px-2 text-fg-muted"
        disabled={disabled}
        onClick={() => setConfirming(true)}
      >
        {t("play.endBattle")}
      </button>
      {confirming && createPortal(
        <div className="fixed inset-0 z-[70] grid place-items-center p-4"
          onMouseDown={e => e.stopPropagation()}
          onKeyDown={e => { if (e.key === "Escape") { e.stopPropagation(); close(); } }}>
          <div
            className="absolute inset-0 bg-bg/70 backdrop-blur-sm"
            aria-hidden="true"
            onClick={close}
          />
          <div
            ref={panelRef}
            role="dialog"
            aria-modal="true"
            aria-labelledby="end-battle-title"
            className="panel relative w-full max-w-sm border-accent p-6 text-center"
          >
            <p id="end-battle-title" className="text-lg font-semibold text-fg">
              {t("play.endBattleConfirm")}
            </p>
            <p className="mt-2 text-sm text-fg-muted">{t("play.endBattleWarning")}</p>
            <div className="mt-6 flex justify-center gap-3">
              <button
                type="button"
                className="btn btn-ghost text-danger-text"
                disabled={disabled}
                onClick={() => {
                  setConfirming(false);
                  onEndBattle();
                }}
              >
                {t("play.endBattle")}
              </button>
              {/* autoFocus the non-destructive action so a keyboard user lands on Cancel first. */}
              <button type="button" className="btn btn-ghost" autoFocus onClick={close}>
                {t("play.concedeNo")}
              </button>
            </div>
          </div>
        </div>, document.getElementById("root") ?? document.body,
      )}
    </>
  );
}
