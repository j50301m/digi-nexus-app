// The create-room dialog — name prefilled with "{displayName}'s Room", plus an
// optional 4-12 alphanumeric password (blank = public). The server re-validates both; the
// inline hint here is UX, not the gate.
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { useFocusTrap } from "../../hooks/useFocusTrap";

export const ROOM_PASSWORD_RE = /^[A-Za-z0-9]{4,12}$/;

export default function CreateRoomDialog({
  defaultName,
  disabled = false,
  syncRecovery,
  onCreate,
  onClose,
}: {
  disabled?: boolean;
  syncRecovery?: React.ReactNode;
  defaultName: string;
  /** Fires with the trimmed name ("" = let the server pick its default) + optional password. */
  onCreate: (name: string, password?: string) => void;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [name, setName] = useState(defaultName);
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

  const pwInvalid = password !== "" && !ROOM_PASSWORD_RE.test(password);
  const submit = (ev: FormEvent) => {
    ev.preventDefault();
    if (disabled || pwInvalid) return;
    onCreate(name.trim(), password || undefined);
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
        aria-label={t("online.lobby.create")}
        tabIndex={-1}
        className="console w-full max-w-sm p-5 outline-none"
      >
        <h2 className="section-title mb-4 text-base">{t("online.lobby.create")}</h2>
        <form onSubmit={submit} className="flex flex-col gap-3">
          {syncRecovery}
          <label htmlFor="room-name" className="flex flex-col gap-1">
            <span className="text-sm font-medium text-fg">{t("online.lobby.roomNameLabel")}</span>
            <input
              id="room-name"
              value={name}
              onChange={(e) => setName(e.target.value.slice(0, 40))} // server cap (service.rs take(40))
              className="field"
            />
          </label>
          <label htmlFor="room-password" className="flex flex-col gap-1">
            <span className="text-sm font-medium text-fg">{t("online.lobby.passwordLabel")}</span>
            {/* type=text on purpose: a casual short-lived PIN players read aloud to
                friends — masking it would only hurt (see service.rs hashing note). */}
            <input
              id="room-password"
              type="text"
              inputMode="text"
              autoComplete="off"
              value={password}
              onChange={(e) => setPassword(e.target.value.slice(0, 12))}
              placeholder={t("online.lobby.passwordPlaceholder")}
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
            <button type="submit" className="btn btn-accent" disabled={disabled || pwInvalid}>
              {t("online.lobby.create")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
