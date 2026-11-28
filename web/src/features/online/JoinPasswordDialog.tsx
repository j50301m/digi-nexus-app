// Joining a locked room — asks for the password; a server "wrong password"
// verdict shows inline and the player can retry without reopening the dialog.
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../../hooks/useFocusTrap";

export default function JoinPasswordDialog({
  roomName,
  disabled = false,
  syncRecovery,
  errorText,
  onJoin,
  onClose,
}: {
  disabled?: boolean;
  syncRecovery?: React.ReactNode;
  roomName: string;
  /** The localized RoomPasswordWrong message when the last attempt bounced, else null. */
  errorText: string | null;
  onJoin: (password: string) => void;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [password, setPassword] = useState("");
  const panelRef = useRef<HTMLDivElement>(null);
  useFocusTrap(panelRef, true);
  useEffect(() => {
    panelRef.current?.focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [onClose]);

  const submit = (ev: FormEvent) => {
    ev.preventDefault();
    if (disabled || !password) return;
    onJoin(password);
  };

  return (
    <div
      className="modal-scrim fixed inset-0 z-50 flex items-center justify-center p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={t("online.lobby.joinPasswordTitle")}
        tabIndex={-1}
        className="console w-full max-w-sm p-5 outline-none"
      >
        <h2 className="section-title mb-1 text-base">{t("online.lobby.joinPasswordTitle")}</h2>
        <p className="mb-3 truncate text-sm text-fg-muted">{roomName}</p>
        <form onSubmit={submit} className="flex flex-col gap-3">
          {syncRecovery}
          <input
            aria-label={t("online.lobby.joinPasswordLabel")}
            type="text"
            autoComplete="off"
            value={password}
            onChange={(e) => setPassword(e.target.value.slice(0, 12))}
            className={`field stat ${errorText ? "border-danger" : ""}`}
          />
          {errorText && <p className="text-sm text-danger-text">{errorText}</p>}
          <div className="mt-1 flex justify-end gap-2">
            <button type="button" className="btn btn-ghost" onClick={onClose}>
              {t("online.lobby.dialogCancel")}
            </button>
            <button type="submit" className="btn btn-accent" disabled={disabled || !password}>
              {t("online.lobby.join")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
