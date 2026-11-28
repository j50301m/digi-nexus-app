// Host-only in-room dialog to set or change the room password. Same field rules
// and console styling as CreateRoomDialog's password input; removal is a direct button on
// the password row (no dialog needed).
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../../hooks/useFocusTrap";
import { ROOM_PASSWORD_RE } from "./CreateRoomDialog";

export default function RoomPasswordDialog({
  initial,
  disabled = false,
  syncRecovery,
  onSave,
  onClose,
}: {
  disabled?: boolean;
  syncRecovery?: React.ReactNode;
  /** The current password ("" when the room is public). */
  initial: string;
  onSave: (password: string) => void;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [password, setPassword] = useState(initial);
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

  const pwInvalid = password !== "" && !ROOM_PASSWORD_RE.test(password);
  const submit = (ev: FormEvent) => {
    ev.preventDefault();
    if (disabled || !password || pwInvalid) return;
    onSave(password);
    onClose();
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
        aria-label={t("online.room.passwordLabel")}
        tabIndex={-1}
        className="console w-full max-w-sm p-5 outline-none"
      >
        <h2 className="section-title mb-4 text-base">{t("online.room.passwordLabel")}</h2>
        <form onSubmit={submit} className="flex flex-col gap-3">
          {syncRecovery}
          <label htmlFor="room-password-edit" className="flex flex-col gap-1">
            {/* type=text on purpose: a casual short-lived PIN the host reads aloud to
                friends — masking it would only hurt (see Room::password rationale). */}
            <input
              id="room-password-edit"
              aria-label={t("online.room.passwordLabel")}
              type="text"
              inputMode="text"
              autoComplete="off"
              value={password}
              onChange={(e) => setPassword(e.target.value.slice(0, 12))}
              className={`field stat ${pwInvalid ? "border-danger" : ""}`}
            />
            <span className={`text-xs ${pwInvalid ? "text-danger-text" : "text-fg-muted"}`}>
              {t("online.lobby.passwordHint")}
            </span>
          </label>
          <div className="mt-1 flex justify-end gap-2">
            <button type="button" className="btn btn-ghost" onClick={onClose}>
              {t("online.lobby.dialogCancel")}
            </button>
            <button type="submit" className="btn btn-accent" disabled={disabled || !password || pwInvalid}>
              {t("online.room.passwordSave")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
