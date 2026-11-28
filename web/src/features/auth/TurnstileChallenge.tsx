import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

declare global {
  interface Window {
    turnstile?: {
      render: (container: HTMLElement, options: {
        sitekey: string; action: string; theme: string; language: string;
        size: "compact" | "flexible";
        appearance: "always";
        callback: (token: string) => void;
        "expired-callback": () => void;
        "error-callback": () => void;
      }) => string;
      remove: (id: string) => void;
    };
  }
}

export default function TurnstileChallenge({ siteKey, onToken }: { siteKey: string; onToken: (token: string | null) => void }) {
  const { t, i18n } = useTranslation();
  const language = ({ "zh-Hant": "zh-tw", "zh-Hans": "zh-cn", ja: "ja", en: "en" } as Record<string, string>)[i18n.language] ?? "en";
  const container = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<"compact" | "flexible">();
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    const element = container.current;
    if (!element) return;
    const measure = () => setSize(element.clientWidth >= 300 ? "flexible" : "compact");
    measure();
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    observer?.observe(element);
    return () => observer?.disconnect();
  }, []);
  useEffect(() => {
    if (!size) return;
    let disposed = false;
    let widget: string | undefined;
    setFailed(false);
    onToken(null);
    const fail = () => { if (!disposed) { onToken(null); setFailed(true); } };
    const timeout = window.setTimeout(() => { if (script) script.dataset.failed = "true"; fail(); }, 10_000);
    const render = () => {
      window.clearTimeout(timeout);
      if (disposed || !container.current) return;
      if (!window.turnstile) { if (script) script.dataset.failed = "true"; fail(); return; }
      try {
        widget = window.turnstile.render(container.current, {
          sitekey: siteKey,
          action: "register",
          theme: document.documentElement.dataset.theme === "light" ? "light" : "dark",
          language,
          size,
          appearance: "always",
          callback: token => { if (!disposed) { setFailed(false); onToken(token); } },
          "expired-callback": () => { if (!disposed) onToken(null); },
          "error-callback": fail,
        });
      } catch { fail(); }
    };
    let script = document.querySelector<HTMLScriptElement>('script[data-turnstile]');
    if (script?.dataset.failed) { script.remove(); script = null; }
    const scriptError = () => { if (script) script.dataset.failed = "true"; fail(); };
    if (window.turnstile) render();
    else {
      if (!script) {
        script = document.createElement("script");
        // A distinct documented callback prevents reuse of a stalled script download.
        const callback = `diginexusTurnstileReady${crypto.randomUUID().replaceAll("-", "")}`;
        const releaseCallback = () => { Reflect.deleteProperty(window, callback); };
        Reflect.set(window, callback, releaseCallback);
        script.addEventListener("error", releaseCallback, { once: true });
        script.src = `https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit&onload=${callback}`;
        script.async = true;
        script.dataset.turnstile = "true";
        document.head.append(script);
      }
      script.addEventListener("load", render);
      script.addEventListener("error", scriptError);
    }
    return () => {
      disposed = true;
      window.clearTimeout(timeout);
      script?.removeEventListener("load", render);
      script?.removeEventListener("error", scriptError);
      if (widget !== undefined) window.turnstile?.remove(widget);
    };
  }, [siteKey, onToken, attempt, language, size]);
  return <div>
    <div ref={container} className={size === "compact" ? "flex justify-center" : undefined} />
    {failed && <div className="flex flex-col items-start gap-2 text-sm text-warning-text" role="alert">
      <span>{t("auth.error.verificationUnavailable")}</span>
      <button type="button" className="btn btn-ghost" onClick={() => setAttempt(value => value + 1)}>{t("play.retry")}</button>
    </div>}
  </div>;
}
