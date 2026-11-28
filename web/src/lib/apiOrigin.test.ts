// @vitest-environment jsdom
import { afterEach, expect, it, vi } from "vitest";
afterEach(() => vi.unstubAllEnvs());

it("opens only the configured API verification route", async () => {
  vi.resetModules(); vi.stubEnv("VITE_API_URL", "https://api.example.test");
  const {siteVerificationUrl} = await import("./apiOrigin");
  expect(siteVerificationUrl()).toBe("https://api.example.test/_gateway/reauth");
});

it.each(["https://user:secret@api.example.test", "javascript:alert(1)", "https://api.example.test/redirect?next=https://other.test"])("rejects an invalid API origin: %s", async value => {
  vi.resetModules(); vi.stubEnv("VITE_API_URL", value);
  const {siteVerificationUrl} = await import("./apiOrigin");
  expect(() => siteVerificationUrl()).toThrow("Invalid API origin");
});
