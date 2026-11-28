import { retryErrorKey } from "../../lib/serverError";
// The shared member gate: renders its children only for a logged-in, email-VERIFIED
// member; otherwise shows the login / verify panel (UX layer — the server enforces the
// same gates on its own). Extracted from the PvP route guard so the hotseat/bot play
// page shares one implementation; the title/body copy is parametrized per surface.
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAuth } from "./AuthProvider";
import { AuthApiError, resendVerify } from "../../api/auth";

export default function MemberGate({
  loginTitleKey,
  loginBodyKey,
  verifyTitleKey,
  verifyBodyKey,
  children,
}: {
  loginTitleKey: string;
  loginBodyKey: string;
  verifyTitleKey: string;
  verifyBodyKey: string;
  children: React.ReactNode;
}) {
  const { t } = useTranslation();
  const auth = useAuth();
  if (!auth.restoring && !auth.user) {
    return (
      <div className="mx-auto max-w-md p-6">
        <div className="console flex flex-col items-start gap-3 p-5">
          <h1 className="section-title text-base">{t(loginTitleKey)}</h1>
          <p className="text-sm text-fg-muted">{t(loginBodyKey)}</p>
          <button type="button" className="btn btn-accent" onClick={auth.openLogin}>
            {t("auth.loginRegister")}
          </button>
        </div>
      </div>
    );
  }
  if (auth.user && !auth.user.email_verified) {
    return (
      <div className="mx-auto max-w-md p-6">
        <div className="console flex flex-col items-start gap-3 border-warning p-5 [--console-tick:var(--warning)]">
          <h1 className="text-base font-semibold text-warning-text">⚠ {t(verifyTitleKey)}</h1>
          <p className="text-sm text-fg-muted">{t(verifyBodyKey)}</p>
          <ResendVerifyButton />
        </div>
      </div>
    );
  }
  return <>{children}</>;
}

/** The verify-mail resend button for the member gate (429 shows the cooldown message). */
function ResendVerifyButton() {
  const { t, i18n } = useTranslation();
  const auth = useAuth();
  const [msg, setMsg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const resend = async () => {
    if (!auth.token) return;
    setBusy(true);
    setMsg(null);
    try {
      await resendVerify(auth.token, i18n.language);
      setMsg(t("auth.verifySent"));
    } catch (e) {
      setMsg(e instanceof AuthApiError && retryErrorKey(e.message) ? t(retryErrorKey(e.message)!) : e instanceof AuthApiError && e.status === 429 ? t("auth.error.tooMany") : e instanceof AuthApiError && e.message === "mail_unavailable" ? t("auth.error.mailUnavailable") : t("auth.error.network"));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="flex items-center gap-2">
      <button type="button" className="btn btn-ghost" onClick={resend} disabled={busy}>
        {t("auth.resendVerify")}
      </button>
      {msg && <span className="text-xs text-fg-muted">{msg}</span>}
    </div>
  );
}
