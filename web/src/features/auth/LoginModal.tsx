// Login / Register popup with a forgot-password sub-view. Opened from the header
// button (and by the PvP route guard). Full-screen overlay modal: focus moves
// into the panel, Escape/backdrop closes, labels on every field (frontend a11y rules).
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { useQuery } from "@tanstack/react-query";
import TurnstileChallenge from "./TurnstileChallenge";
import { AuthApiError, getAuthConfig, requestReset, type VerificationMail } from "../../api/auth";
import { useAuth } from "./AuthProvider";
import { useFocusTrap } from "../../hooks/useFocusTrap";

type View = "login" | "register" | "forgot";

export default function LoginModal() {
  const { t, i18n } = useTranslation();
  const auth = useAuth();
  const [view, setView] = useState<View>("login");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [password2, setPassword2] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [resetSent, setResetSent] = useState(false);
  const panelRef = useRef<HTMLDivElement>(null);
  const [registration, setRegistration] = useState<VerificationMail | null>(null);
  const [challengeToken, setChallengeToken] = useState<string | null>(null);
  const [challengeAttempt, setChallengeAttempt] = useState(0);
  const config = useQuery({ queryKey: ["authConfig"], queryFn: getAuthConfig, enabled: auth.loginOpen && view === "register", retry: false });
  const siteKey = config.data?.turnstile_site_key;
  const configurationReady = typeof siteKey === "string";
  const registrationBlocked = view === "register" && (config.isPending || config.isError || !configurationReady || !!siteKey && !challengeToken);

  // Reset transient state each open; focus the panel for keyboard users.
  useEffect(() => {
    if (!auth.loginOpen) return;
    setView("login");
    setRegistration(null);
    setChallengeToken(null);
    setError(null);
    setResetSent(false);
    setPassword("");
    setPassword2("");
    panelRef.current?.focus();
  }, [auth.loginOpen]);

  const { loginOpen, closeLogin } = auth;
  useFocusTrap(panelRef, loginOpen);
  useEffect(() => {
    if (!loginOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeLogin();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [loginOpen, closeLogin]);

  if (!auth.loginOpen) return null;

  const fail = (e: unknown) => {
    if (e instanceof AuthApiError) {
      if (e.message === "session_changed") setError(t("auth.error.sessionChanged"));
      else if (e.message === "resource_busy" || e.message === "protection_unavailable") setError(t("common.temporarilyBusy"));
      else if (e.status === 429) setError(t("auth.error.tooMany"));
      else if (e.status === 401) setError(t("auth.error.badCredentials"));
      else if (e.status === 409) setError(t("auth.error.emailTaken"));
      else if (e.message === "verification_unavailable") setError(t("auth.error.verificationUnavailable"));
      else if (e.message === "verification_failed") setError(t("auth.error.verificationFailed"));
      else if (e.status === 400) setError(t("auth.error.invalidInput"));
      else setError(t("auth.error.network"));
    } else {
      setError(t("auth.error.network"));
    }
  };

  const submit = async (ev: FormEvent) => {
    ev.preventDefault();
    setError(null);
    if (busy || registrationBlocked) return;
    if (view === "register" && password !== password2) {
      setError(t("auth.error.passwordMismatch"));
      return;
    }
    setBusy(true);
    try {
      if (view === "login") {
        await auth.login(email.trim(), password);
        auth.closeLogin();
      } else if (view === "register") {
        setRegistration(await auth.register(email.trim(), password, displayName.trim(), challengeToken ?? undefined));
      } else {
        await requestReset(email.trim(), i18n.language);
        setResetSent(true);
      }
    } catch (e) {
      setChallengeToken(null);
      setChallengeAttempt(value => value + 1);
      fail(e);
    } finally {
      setBusy(false);
    }
  };

  const tab = (v: View, label: string) => (
    <button
      type="button"
      className={`seg__btn ${view === v ? "is-active" : ""}`}
      onClick={() => {
        setView(v);
        setError(null);
      }}
    >
      {label}
    </button>
  );

  return (
    <div
      className="modal-scrim fixed inset-0 z-50 flex items-center justify-center p-2 sm:p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) auth.closeLogin();
      }}
    >
      <div
        ref={panelRef}
        role="dialog"
        aria-modal="true"
        aria-label={t("auth.title")}
        tabIndex={-1}
        className="console max-h-[calc(100dvh-1rem)] w-full max-w-sm overflow-y-auto p-3 outline-none [scrollbar-gutter:stable] after:right-0 sm:max-h-[calc(100dvh-2rem)] sm:p-5"
      >
        {!registration && <div className="seg mb-4">
          {tab("login", t("auth.login"))}
          {tab("register", t("auth.register"))}
        </div>}

        {registration ? (
          <div className="flex flex-col gap-3" role="status">
            <p className="text-sm text-fg">{t(registration === "sent" ? "auth.registeredVerify" : "auth.registeredMailPending")}</p>
            <button type="button" className="btn btn-accent" onClick={auth.closeLogin}>{t("detail.close")}</button>
          </div>
        ) : view === "forgot" && resetSent ? (
          <div className="flex flex-col gap-3">
            <p className="text-sm text-fg">{t("auth.resetSent")}</p>
            <button type="button" className="btn btn-accent" onClick={() => setView("login")}>
              {t("auth.backToLogin")}
            </button>
          </div>
        ) : (
          <form onSubmit={submit} className="flex flex-col gap-3">
            <Field
              id="auth-email"
              label={t("auth.email")}
              type="email"
              value={email}
              onChange={setEmail}
              autoComplete="email"
            />
            {view !== "forgot" && (
              <Field
                id="auth-password"
                label={t("auth.password")}
                type="password"
                value={password}
                onChange={setPassword}
                autoComplete={view === "login" ? "current-password" : "new-password"}
              />
            )}
            {view === "register" && (
              <>
                <Field
                  id="auth-password2"
                  label={t("auth.passwordConfirm")}
                  type="password"
                  value={password2}
                  onChange={setPassword2}
                  autoComplete="new-password"
                />
                <Field
                  id="auth-displayname"
                  label={t("auth.displayName")}
                  type="text"
                  value={displayName}
                  onChange={setDisplayName}
                  hint={t("auth.displayNameHint")}
                />
              </>
            )}

            {view === "register" && config.isPending && <p className="text-sm text-fg-muted" role="status">{t("auth.working")}</p>}
            {view === "register" && (config.isError || config.isSuccess && !configurationReady) && <div className="text-sm text-warning-text" role="alert">
              <p>{t("auth.error.verificationUnavailable")}</p>
              <button type="button" className="btn btn-ghost" onClick={() => void config.refetch()}>{t("play.retry")}</button>
            </div>}
            {view === "register" && siteKey && !registration && <TurnstileChallenge key={challengeAttempt} siteKey={siteKey} onToken={setChallengeToken} />}
            {error && <p className="text-sm text-danger-text">{error}</p>}

            <button type="submit" className="btn btn-accent justify-center" disabled={busy || registrationBlocked}>
              {busy
                ? t("auth.working")
                : view === "login"
                  ? t("auth.login")
                  : view === "register"
                    ? t("auth.register")
                    : t("auth.sendResetLink")}
            </button>

            {view === "login" && (
              <button
                type="button"
                className="focus-ring-visible self-start rounded-sm text-sm text-fg-muted underline-offset-2 hover:text-fg hover:underline"
                onClick={() => {
                  setView("forgot");
                  setError(null);
                }}
              >
                {t("auth.forgotPassword")}
              </button>
            )}
            {view === "forgot" && (
              <button
                type="button"
                className="focus-ring-visible self-start rounded-sm text-sm text-fg-muted underline-offset-2 hover:text-fg hover:underline"
                onClick={() => setView("login")}
              >
                <span aria-hidden="true">←</span> {t("auth.backToLogin")}
              </button>
            )}
          </form>
        )}
      </div>
    </div>
  );
}

function Field({
  id,
  label,
  type,
  value,
  onChange,
  autoComplete,
  hint,
}: {
  id: string;
  label: string;
  type: string;
  value: string;
  onChange: (v: string) => void;
  autoComplete?: string;
  hint?: string;
}) {
  return (
    <label htmlFor={id} className="flex flex-col gap-1">
      <span className="text-sm font-medium text-fg">{label}</span>
      <input
        id={id}
        type={type}
        value={value}
        required
        autoComplete={autoComplete}
        onChange={(e) => onChange(e.target.value)}
        className="field"
      />
      {hint && <span className="text-xs text-fg-muted">{hint}</span>}
    </label>
  );
}
