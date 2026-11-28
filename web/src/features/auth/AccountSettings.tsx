import { retryErrorKey } from "../../lib/serverError";
import { useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { AuthApiError, resendVerify, updateMe, type MeChange } from "../../api/auth";
import DeleteAccountSection from "./DeleteAccountSection";
import { useAuth } from "./AuthProvider";
import { useFocusTrap } from "../../hooks/useFocusTrap";

export default function AccountSettings({ onClose, onDeleted }: { onClose: () => void; onDeleted: () => void }) {
  const { t } = useTranslation();
  const auth = useAuth();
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

  if (!auth.user || !auth.token) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-bg/70 p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={t("auth.accountSettings")}
        tabIndex={-1}
        className="panel max-h-[90vh] w-full max-w-md overflow-y-auto p-4 shadow-lg outline-none"
      >
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-base font-semibold text-fg">{t("auth.accountSettings")}</h2>
          <button type="button" className="btn btn-ghost px-2" onClick={onClose} aria-label={t("auth.close")}>
            ✕
          </button>
        </div>

        <div className="flex flex-col gap-4">
          <DisplayNameSection />
          <PasswordSection />
          <EmailSection />
          <DeleteAccountSection onDeleted={onDeleted} />
        </div>
      </div>
    </div>
  );
}

function EmailVerificationStatus() {
  const { t, i18n } = useTranslation();
  const auth = useAuth();
  const [msg, setMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  if (!auth.user || auth.user.email_verified) return null;

  const resend = async () => {
    if (!auth.token) return;
    setBusy(true);
    setMsg(null);
    try {
      await resendVerify(auth.token, i18n.language);
      setMsg(t("auth.verifySent"));
    } catch (e) {
      setMsg(
        e instanceof AuthApiError && retryErrorKey(e.message) ? t(retryErrorKey(e.message)!) : e instanceof AuthApiError && e.status === 429 ? t("auth.error.tooMany") : e instanceof AuthApiError && e.message === "mail_unavailable" ? t("auth.error.mailUnavailable") : t("auth.error.network"),
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="panel flex flex-col items-start gap-2 border-warning p-3">
      <p className="text-sm text-warning-text">⚠ {t("auth.unverifiedNotice")}</p>
      <button type="button" className="btn btn-ghost text-sm" onClick={resend} disabled={busy}>
        {t("auth.resendVerify")}
      </button>
      {msg && <p className="text-sm text-fg-muted" role="status">{msg}</p>}
    </div>
  );
}

/** Shared one-change form chrome: submit → updateMe → refresh profile → success/error line. */
function Section({
  title,
  children,
  makeChange,
  onDone,
}: {
  title: string;
  children: ReactNode;
  makeChange: () => MeChange | string; // string = local validation error
  onDone?: () => void;
}) {
  const { t, i18n } = useTranslation();
  const auth = useAuth();
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [busy, setBusy] = useState(false);

  const submit = async (ev: FormEvent) => {
    ev.preventDefault();
    setMsg(null);
    const change = makeChange();
    if (typeof change === "string") {
      setMsg({ ok: false, text: change });
      return;
    }
    if (!auth.token) return;
    setBusy(true);
    try {
      const result = await updateMe(auth.token, change, i18n.language);
      await auth.refreshMe();
      setMsg({ ok: true, text: t(result.verification_mail && result.verification_mail !== "sent" ? "auth.emailUpdatedMailPending" : "auth.saved") });
      onDone?.();
    } catch (e) {
      if (e instanceof AuthApiError) {
        if (e.status === 401) {
          setMsg({ ok: false, text: t("auth.error.wrongCurrentPassword") });
          // A 401 can ALSO be an expired session (extractor) — probe /v1/me: if the session
          // is dead, refreshMe clears the token, the provider drops to logged-out, and this
          // modal's owner unmounts it (the global 401-clears-token contract).
          void auth.refreshMe();
        } else if (e.status === 409) setMsg({ ok: false, text: t("auth.error.emailTaken") });
        else if (retryErrorKey(e.message)) setMsg({ ok: false, text: t(retryErrorKey(e.message)!) });
        else if (e.status === 429) setMsg({ ok: false, text: t("auth.error.tooMany") });
        else setMsg({ ok: false, text: e.message });
      } else {
        setMsg({ ok: false, text: t("auth.error.network") });
      }
    } finally {
      setBusy(false);
    }
  };

  return (
    <form onSubmit={submit} className="flex flex-col gap-2 border-t border-border pt-3">
      <h3 className="text-sm font-semibold text-fg">{title}</h3>
      {children}
      <div className="flex items-center gap-2">
        <button type="submit" className="btn btn-accent text-sm" disabled={busy}>
          {busy ? t("auth.working") : t("auth.save")}
        </button>
        {msg && (
          <span className={`text-xs ${msg.ok ? "text-accent-2-text" : "text-danger-text"}`}>{msg.text}</span>
        )}
      </div>
    </form>
  );
}

function Input({
  id,
  label,
  type,
  value,
  onChange,
  autoComplete,
}: {
  id: string;
  label: string;
  type: string;
  value: string;
  onChange: (v: string) => void;
  autoComplete?: string;
}) {
  return (
    <label htmlFor={id} className="flex flex-col gap-1">
      <span className="text-sm text-fg-muted">{label}</span>
      <input
        id={id}
        type={type}
        value={value}
        required
        autoComplete={autoComplete}
        onChange={(e) => onChange(e.target.value)}
        className="field"
      />
    </label>
  );
}

function DisplayNameSection() {
  const { t } = useTranslation();
  const auth = useAuth();
  const [name, setName] = useState(auth.user?.display_name ?? "");
  // Keep the field in sync with the saved profile (refreshMe after a save).
  const saved = auth.user?.display_name ?? "";
  useEffect(() => setName(saved), [saved]);
  return (
    <Section title={t("auth.displayName")} makeChange={() => ({ change: "display_name", display_name: name.trim() })}>
      <Input id="as-name" label={t("auth.displayName")} type="text" value={name} onChange={setName} />
    </Section>
  );
}

function PasswordSection() {
  const { t } = useTranslation();
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [next2, setNext2] = useState("");
  return (
    <Section
      title={t("auth.changePassword")}
      makeChange={() =>
        next !== next2
          ? t("auth.error.passwordMismatch")
          : { change: "password", current_password: current, new_password: next }
      }
      onDone={() => {
        setCurrent("");
        setNext("");
        setNext2("");
      }}
    >
      <Input id="as-curpw" label={t("auth.currentPassword")} type="password" value={current} onChange={setCurrent} autoComplete="current-password" />
      <Input id="as-newpw" label={t("auth.newPassword")} type="password" value={next} onChange={setNext} autoComplete="new-password" />
      <Input id="as-newpw2" label={t("auth.passwordConfirm")} type="password" value={next2} onChange={setNext2} autoComplete="new-password" />
    </Section>
  );
}

function EmailSection() {
  const { t } = useTranslation();
  const auth = useAuth();
  const [email, setEmail] = useState(auth.user?.email ?? "");
  const [current, setCurrent] = useState("");
  const saved = auth.user?.email ?? "";
  useEffect(() => setEmail(saved), [saved]);
  return (
    <Section
      title={t("auth.changeEmail")}
      makeChange={() => ({ change: "email", current_password: current, email: email.trim() })}
      onDone={() => setCurrent("")}
    >
      <EmailVerificationStatus key={saved} />
      <p className="text-xs text-fg-muted">{t("auth.changeEmailHint")}</p>
      <Input id="as-email" label={t("auth.email")} type="email" value={email} onChange={setEmail} autoComplete="email" />
      <Input id="as-email-pw" label={t("auth.currentPassword")} type="password" value={current} onChange={setCurrent} autoComplete="current-password" />
    </Section>
  );
}
