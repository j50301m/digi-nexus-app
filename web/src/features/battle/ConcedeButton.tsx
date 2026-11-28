// Surrender requires two confirmations before recording the opponent's win.
import { useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../../hooks/useFocusTrap";

export default function ConcedeButton({
  onConcede,
  disabled,
}: {
  onConcede: () => void;
  disabled?: boolean;
}) {
  const { t } = useTranslation();
  // 0 = closed, 1 = first confirm, 2 = final confirm.
  const [step, setStep] = useState<0 | 1 | 2>(0);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  useFocusTrap(panelRef, step > 0);
  const close = () => {
    setStep(0);
    buttonRef.current?.focus();
  };
  const advance = () => {
    if (step === 1) {
      setStep(2);
    } else {
      close();
      onConcede();
    }
  };

  return (
    <>
      <button
        ref={buttonRef}
        type="button"
        className="btn btn-ghost px-2 text-fg-muted"
        disabled={disabled}
        onClick={() => setStep(1)}
      >
        {t("play.concede")}
      </button>
      {step > 0 && createPortal(
        <div className="fixed inset-0 z-[70] grid place-items-center p-4"
          onMouseDown={e => e.stopPropagation()}
          onKeyDown={e => { if (e.key === "Escape") { e.stopPropagation(); close(); } }}>
          <div className="absolute inset-0 bg-bg/70 backdrop-blur-sm" aria-hidden="true" onClick={close} />
          <div
            ref={panelRef}
            role="dialog"
            aria-modal="true"
            aria-labelledby="concede-title"
            className="panel relative w-full max-w-sm border-accent p-6 text-center"
          >
            <p id="concede-title" className="text-lg font-semibold text-fg">
              {step === 1 ? t("play.concedeConfirm") : t("play.concedeConfirm2")}
            </p>
            <div className="mt-6 flex justify-center gap-3">
              <button type="button" className="btn btn-ghost text-danger-text" disabled={disabled} onClick={advance}>
                {t("play.concedeYes")}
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
