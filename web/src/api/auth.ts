// Member-auth endpoints (against the backend). Plain fetch like the rest
// of `api/` — the session JWT is passed in explicitly by the AuthProvider (the single owner
// of the token); these functions never read storage themselves.
import { API_URL } from "./client";
import { apiFetch } from "./http";

export interface Me {
  email: string;
  display_name: string;
  email_verified: boolean;
}

/** A failed auth call: the HTTP status plus the server's `{error}` message. The status is
 * what the UI branches on (401 bad credentials, 409 email taken, 429 throttled). */
export class AuthApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}

async function call<T>(
  path: string,
  opts: { method?: string; token?: string; body?: unknown; lang?: string } = {},
): Promise<T> {
  const qs = opts.lang ? `?lang=${encodeURIComponent(opts.lang)}` : "";
  const res = await apiFetch(`${API_URL}${path}${qs}`, {
    method: opts.method ?? "POST",
    headers: {
      ...(opts.body !== undefined ? { "content-type": "application/json" } : {}),
      ...(opts.token ? { Authorization: `Bearer ${opts.token}` } : {}),
    },
    body: opts.body !== undefined ? JSON.stringify(opts.body) : undefined,
  });
  if (!res.ok) {
    let message = `${res.status}`;
    try {
      message = ((await res.json()) as { error?: string }).error ?? message;
    } catch {
      /* non-json error body — keep the status string */
    }
    throw new AuthApiError(res.status, message);
  }
  return res.json() as Promise<T>;
}

export type VerificationMail = "sent" | "rate_limited" | "unavailable";
export const getAuthConfig = () => call<{ turnstile_site_key: string }>("/v1/auth/config", { method: "GET" });

export const register = (email: string, password: string, displayName: string, lang: string, turnstileToken?: string) =>
  call<{ token: string; verification_mail: VerificationMail }>("/v1/auth/register", {
    body: { email, password, display_name: displayName, turnstile_token: turnstileToken },
    lang,
  });

export const login = (email: string, password: string) =>
  call<{ token: string }>("/v1/auth/login", { body: { email, password } });

export const getMe = (token: string) => call<Me>("/v1/me", { method: "GET", token });

/** Exactly one profile change per request (mirrors the backend's tagged enum). */
export type MeChange =
  | { change: "display_name"; display_name: string }
  | { change: "password"; current_password: string; new_password: string }
  | { change: "email"; current_password: string; email: string };

export const updateMe = (token: string, body: MeChange, lang: string) =>
  call<Me & { verification_mail?: VerificationMail }>("/v1/me", { method: "PUT", token, body, lang });

export const verifyEmail = (token: string) =>
  call<{ verified: boolean }>("/v1/auth/verify", { body: { token } });

export const resendVerify = (token: string, lang: string) =>
  call<{ sent: boolean }>("/v1/auth/resend-verify", { token, lang });

export const requestReset = (email: string, lang: string) =>
  call<{ accepted: boolean }>("/v1/auth/request-reset", { body: { email }, lang });

export const resetPassword = (token: string, newPassword: string) =>
  call<{ reset: boolean }>("/v1/auth/reset", { body: { token, new_password: newPassword } });

export const deleteAccount = (token: string, currentPassword: string) =>
  call<{ deleted: boolean }>("/v1/me", {
    method: "DELETE", token, body: { current_password: currentPassword, confirm: true },
  });
