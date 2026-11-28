// Email-verification landing: the mailed link points here with ?token=. Thin
// shell — verifies once on mount, shows the outcome, links home.
import { useEffect, useRef, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { verifyEmail } from "../api/auth";
import { useAuth } from "../features/auth/AuthProvider";

export default function AuthVerifyPage() {
  const { t } = useTranslation();
  const [params] = useSearchParams();
  const auth = useAuth();
  const [state, setState] = useState<"working" | "ok" | "bad">("working");
  const fired = useRef(false);

  const token = params.get("token");
  useEffect(() => {
    if (fired.current) return; // StrictMode double-mount guard: verify exactly once
    fired.current = true;
    if (!token) {
      setState("bad");
      return;
    }
    verifyEmail(token)
      .then(() => {
        setState("ok");
        // The header badge / settings banner read the profile — refresh it.
        void auth.refreshMe();
      })
      .catch(() => setState("bad"));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div className="mx-auto max-w-md p-6">
      <div className="panel flex flex-col items-start gap-3 p-4">
        {state === "working" && <p className="text-fg-muted">⟳ {t("auth.verifying")}</p>}
        {state === "ok" && <p className="font-medium text-accent-2-text">✓ {t("auth.verified")}</p>}
        {state === "bad" && <p className="text-danger-text">{t("auth.verifyFailed")}</p>}
        <Link to="/" className="btn btn-accent">
          {t("auth.goHome")}
        </Link>
      </div>
    </div>
  );
}
