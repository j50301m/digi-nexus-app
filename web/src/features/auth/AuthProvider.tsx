// The single owner of the member session: the JWT in localStorage, the /v1/me
// profile, and the login-modal open state (exposed so route guards can summon the modal —
// ). Everything auth-flavoured reads THIS context; no component touches the token
// storage directly.
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import * as authApi from "../../api/auth";
import type { Me } from "../../api/auth";

const TOKEN_KEY = "dtcg.jwt";

function readToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

export interface AuthState {
  /** The session JWT, or null when logged out. Consumers that call authed APIs read this. */
  token: string | null;
  /** The fresh profile (null while logged out or before the first /v1/me完成). */
  user: Me | null;
  /** True while the initial session restore (/v1/me) is in flight. */
  restoring: boolean;
  login: (email: string, password: string) => Promise<void>;
  register: (email: string, password: string, displayName: string, turnstileToken?: string) => Promise<authApi.VerificationMail>;
  logout: (expectedToken?: string) => boolean;
  /** Re-fetch /v1/me (after a profile change). */
  refreshMe: () => Promise<void>;
  /** Login/Register modal control — route guards may summon it. */
  loginOpen: boolean;
  openLogin: () => void;
  closeLogin: () => void;
}

const AuthContext = createContext<AuthState | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const { i18n } = useTranslation();
  const cache = useQueryClient();
  const [token, setToken] = useState<string | null>(readToken);
  const [user, setUser] = useState<Me | null>(null);
  const [restoring, setRestoring] = useState(token != null);
  const [loginOpen, setLoginOpen] = useState(false);
  const currentToken = useRef(token);
  const authRevision = useRef(0);
  const profileRequest = useRef(0);

  const storeToken = useCallback((t: string | null) => {
    authRevision.current += 1;
    if (currentToken.current !== t) {
      void cache.cancelQueries();
      void cache.resetQueries();
      setUser(null);
    }
    currentToken.current = t;
    if (!t) setUser(null);
    try {
      if (t == null) localStorage.removeItem(TOKEN_KEY);
      else localStorage.setItem(TOKEN_KEY, t);
    } catch {
      /* private-mode storage quirks: the in-memory session still works for this tab */
    }
    setToken(t);
  }, [cache]);

  // Session restore + refresh: whenever the token changes, (re)load the profile. A 401
  // means the token is expired/invalid — clear it (silent logout) rather than erroring.
  useEffect(() => {
    if (!token) {
      setUser(null);
      setRestoring(false);
      return;
    }
    let stale = false;
    const request = ++profileRequest.current;
    setRestoring(true);
    authApi
      .getMe(token)
      .then((me) => {
        if (!stale && request === profileRequest.current) setUser(me);
      })
      .catch((e: unknown) => {
        if (stale) return;
        if (currentToken.current === token && request === profileRequest.current && e instanceof authApi.AuthApiError && e.status === 401) storeToken(null);
        // Network errors keep the token: the next refresh retries.
      })
      .finally(() => {
        if (!stale) setRestoring(false);
      });
    return () => {
      stale = true;
    };
  }, [token, storeToken]);

  useEffect(() => {
    const synchronize = (event: StorageEvent) => {
      if (event.key === TOKEN_KEY || event.key === null) {
        const next = readToken();
        void cache.cancelQueries();
        void cache.resetQueries();
        authRevision.current += 1;
        currentToken.current = next;
        setUser(null);
        setToken(next);
      }
    };
    window.addEventListener("storage", synchronize);
    return () => window.removeEventListener("storage", synchronize);
  }, [cache]);

  const login = useCallback(
    async (email: string, password: string) => {
      const revision = ++authRevision.current;
      const { token: t } = await authApi.login(email, password);
      if (revision !== authRevision.current) throw new authApi.AuthApiError(409, "session_changed");
      storeToken(t);
    },
    [storeToken],
  );

  const register = useCallback(
    async (email: string, password: string, displayName: string, turnstileToken?: string) => {
      const revision = ++authRevision.current;
      const { token: t, verification_mail } = await authApi.register(email, password, displayName, i18n.language, turnstileToken);
      if (revision !== authRevision.current) throw new authApi.AuthApiError(409, "session_changed");
      storeToken(t);
      return verification_mail ?? "unavailable";
    },
    [storeToken, i18n.language],
  );

  const logout = useCallback((expectedToken?: string) => {
    if (expectedToken !== undefined && currentToken.current !== expectedToken) return false;
    storeToken(null);
    return true;
  }, [storeToken, cache]);
  const openLogin = useCallback(() => setLoginOpen(true), []);
  const closeLogin = useCallback(() => setLoginOpen(false), []);

  const refreshMe = useCallback(async () => {
    if (!token) return;
    const request = ++profileRequest.current;
    try {
      const profile = await authApi.getMe(token);
      if (currentToken.current === token && request === profileRequest.current) setUser(profile);
    } catch (e) {
      if (currentToken.current === token && request === profileRequest.current && e instanceof authApi.AuthApiError && e.status === 401) storeToken(null);
    }
  }, [token, storeToken]);

  useEffect(() => {
    const refresh = () => {
      if (document.visibilityState === "visible") void refreshMe().catch(() => {});
    };
    window.addEventListener("focus", refresh);
    document.addEventListener("visibilitychange", refresh);
    return () => {
      window.removeEventListener("focus", refresh);
      document.removeEventListener("visibilitychange", refresh);
    };
  }, [refreshMe]);

  const value = useMemo<AuthState>(
    () => ({
      token,
      user,
      restoring,
      login,
      register,
      logout,
      refreshMe,
      loginOpen,
      openLogin,
      closeLogin,
    }),
    [token, user, restoring, login, register, logout, refreshMe, loginOpen, openLogin, closeLogin],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

/** The auth store; throws when used outside the provider (a wiring bug, fail loud). */
export function useAuth(): AuthState {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error("useAuth must be used under AuthProvider");
  return ctx;
}
