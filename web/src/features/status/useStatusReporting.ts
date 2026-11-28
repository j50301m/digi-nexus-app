import { useEffect } from "react";
import { API_URL } from "../../lib/apiOrigin";

const ID_KEY = "dtcg:status-browser";
const UUID = /^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/;
const INTERVAL = 60_000;

function readOrCreateId(): string | null {
  try {
    const saved = localStorage.getItem(ID_KEY);
    if (saved && UUID.test(saved)) return saved;
    if (typeof crypto.randomUUID !== "function") return null;
    const id = crypto.randomUUID();
    localStorage.setItem(ID_KEY, id);
    return id;
  } catch {
    return null;
  }
}

function browserId(): Promise<string | null> {
  return navigator.locks ? navigator.locks.request(ID_KEY, readOrCreateId) : Promise.resolve(readOrCreateId());
}

function report(path: string, options: RequestInit = {}): Promise<Response> {
  // Optional analytics must not activate the game's API outage overlay.
  return fetch(API_URL + path, {
    method: "POST",
    credentials: "include",
    redirect: "error",
    signal: AbortSignal.timeout(5000),
    ...options,
  });
}

function listenForForeground(onForeground: () => void): () => void {
  const active = () => {
    if (document.visibilityState === "visible") onForeground();
  };
  const timer = window.setInterval(active, INTERVAL);
  document.addEventListener("visibilitychange", active);
  return () => {
    window.clearInterval(timer);
    document.removeEventListener("visibilitychange", active);
  };
}

export function useVisitorReporting() {
  useEffect(() => {
    let mounted = true;
    let sending = false;
    const send = async () => {
      if (sending) return;
      sending = true;
      try {
        const browser = await browserId();
        if (!mounted || !browser) return;
        await report("/v1/site/visit", {
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ browser, foreground: document.visibilityState === "visible" }),
        });
      } catch {
        // Collection is best effort; gameplay is independent of observations.
      } finally {
        sending = false;
      }
    };
    void send();
    const stop = listenForForeground(() => void send());
    return () => {
      mounted = false;
      stop();
    };
  }, []);
}

export function useBotViewReporting(matchId: string | undefined, token: string | null, unfinished: boolean) {
  useEffect(() => {
    if (!matchId || !token || !unfinished) return;
    const send = () => {
      void report(`/v1/matches/${encodeURIComponent(matchId)}/presence`, {
        headers: { Authorization: `Bearer ${token}` },
      }).catch(() => {});
    };
    if (document.visibilityState === "visible") send();
    return listenForForeground(send);
  }, [matchId, token, unfinished]);
}
