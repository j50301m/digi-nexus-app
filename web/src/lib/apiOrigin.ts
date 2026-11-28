export const API_URL = import.meta.env.VITE_API_URL ?? "http://localhost:8080";

export function siteVerificationUrl(): string {
  const base = new URL(API_URL || window.location.origin);
  if (!["http:", "https:"].includes(base.protocol) || base.username || base.password ||
      base.pathname !== "/" || base.search || base.hash) {
    throw new Error("Invalid API origin");
  }
  return new URL("/_gateway/reauth", base).href;
}
