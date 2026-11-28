// Password-reset landing: the mailed link points here with ?token=. Thin shell —
// one form (new password ×2), submits to /v1/auth/reset, then offers login.
import { useState, type FormEvent } from "react";
import { useSearchParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { AuthApiError, resetPassword } from "../api/auth";
import { useAuth } from "../features/auth/AuthProvider";

export default function AuthResetPage() {
  const { t } = useTranslation();
  const [params] = useSearchParams();
  const auth = useAuth();
  const [pw, setPw] = useState("");
  const [pw2, setPw2] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);
  const [busy, setBusy] = useState(false);

  const token = params.get("token");
  // A mailed link always carries a token — without one the form can't succeed; say so up
  // front instead of after the user already typed a password.
  if (!token && !done) {
    return (
      <div className="mx-auto max-w-md p-6">
        <div className="panel flex flex-col gap-3 p-4">
          <p className="text-danger-text">{t("auth.resetLinkInvalid")}</p>
        </div>
      </div>
    );
  }

  const submit = async (ev: FormEvent) => {
    ev.preventDefault();
    setError(null);
    if (pw !== pw2) {
      setError(t("auth.error.passwordMismatch"));
      return;
    }
    if (!token) {
      setError(t("auth.resetLinkInvalid"));
      return;
    }
    setBusy(true);
    try {
      await resetPassword(token, pw);
      setDone(true);
    } catch (e) {
      // 400 = expired / already-used link (salt rotated); anything else = transient.
      setError(
        e instanceof AuthApiError && e.status === 400
          ? t("auth.resetLinkInvalid")
          : t("auth.error.network"),
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="mx-auto max-w-md p-6">
      <div className="console flex flex-col gap-3 p-5">
        <h1 className="section-title text-base">{t("auth.resetTitle")}</h1>
        {done ? (
          <>
            <p className="font-medium text-accent-2-text">✓ {t("auth.resetDone")}</p>
            <button type="button" className="btn btn-accent self-start" onClick={auth.openLogin}>
              {t("auth.login")}
            </button>
          </>
        ) : (
          <form onSubmit={submit} className="flex flex-col gap-3">
            <label htmlFor="rp-new" className="flex flex-col gap-1">
              <span className="text-sm font-medium text-fg">{t("auth.newPassword")}</span>
              <input
                id="rp-new"
                type="password"
                value={pw}
                required
                autoComplete="new-password"
                onChange={(e) => setPw(e.target.value)}
                className="field"
              />
            </label>
            <label htmlFor="rp-new2" className="flex flex-col gap-1">
              <span className="text-sm font-medium text-fg">{t("auth.passwordConfirm")}</span>
              <input
                id="rp-new2"
                type="password"
                value={pw2}
                required
                autoComplete="new-password"
                onChange={(e) => setPw2(e.target.value)}
                className="field"
              />
            </label>
            {error && <p className="text-sm text-danger-text">{error}</p>}
            <button type="submit" className="btn btn-accent self-start" disabled={busy}>
              {busy ? t("auth.working") : t("auth.setNewPassword")}
            </button>
          </form>
        )}
      </div>
    </div>
  );
}
