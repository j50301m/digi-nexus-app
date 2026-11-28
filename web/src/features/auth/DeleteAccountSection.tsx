import { retryErrorKey } from "../../lib/serverError";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useTranslation } from "react-i18next";
import { AuthApiError, deleteAccount } from "../../api/auth";
import { useAuth } from "./AuthProvider";

export default function DeleteAccountSection({ onDeleted }: { onDeleted: () => void }) {
  const { t } = useTranslation();
  const auth = useAuth();
  const [password, setPassword] = useState("");
  const [confirmed, setConfirmed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const errorRef = useRef<HTMLParagraphElement>(null);
  useEffect(() => { if (error) errorRef.current?.scrollIntoView?.({ block: "nearest" }); }, [error]);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (!auth.token || !confirmed || !password || busy) return;
    const deletingToken = auth.token;
    setBusy(true);
    setError(null);
    try {
      await deleteAccount(deletingToken, password);
      if (auth.logout(deletingToken)) onDeleted();
    } catch (reason) {
      let key = "auth.delete.error";
      if (reason instanceof AuthApiError) {
        if (reason.message === "active_match") key = "auth.delete.activeMatch";
        else if (reason.message === "invalid_current_password") key = "auth.error.wrongCurrentPassword";
        else if (reason.status === 401) { key = "auth.delete.sessionExpired"; void auth.refreshMe(); }
        else if (retryErrorKey(reason.message)) key = retryErrorKey(reason.message)!;
        else if (reason.status === 429) key = "auth.error.tooMany";
        else if (reason.message === "deletion_pending") key = "auth.delete.pending";
      }
      setError(t(key));
    } finally { setBusy(false); }
  };

  return (
    <section className="border-t border-border pt-4" aria-labelledby="delete-account-title">
      <h3 id="delete-account-title" className="text-sm font-semibold text-danger-text">{t("auth.delete.title")}</h3>
      <p className="mt-2 text-sm text-fg-muted" id="delete-account-consequences">{t("auth.delete.consequences")}</p>
      <form onSubmit={submit} className="mt-3 flex flex-col gap-3" aria-describedby="delete-account-consequences" aria-busy={busy}>
        <label className="flex flex-col gap-1 text-sm">
          {t("auth.currentPassword")}
          <input type="password" autoComplete="current-password" className="field" required value={password}
            onChange={(e) => setPassword(e.target.value)} disabled={busy} />
        </label>
        <label className="flex min-h-10 items-center gap-2 text-sm">
          <input type="checkbox" checked={confirmed} onChange={(e) => setConfirmed(e.target.checked)} disabled={busy} />
          {t("auth.delete.confirm")}
        </label>
        <button type="submit" className="btn btn-ghost text-danger-text" disabled={busy || !confirmed || !password}>
          {t(busy ? "auth.delete.deleting" : "auth.delete.action")}
        </button>
        {error && <p ref={errorRef} role="alert" className="text-sm text-danger-text">{error}</p>}
      </form>
    </section>
  );
}
