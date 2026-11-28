import { expect, it } from "vitest";
import { retryErrorKey } from "./serverError";
import en from "../locales/en.json";
import ja from "../locales/ja.json";
import zhHant from "../locales/zh-Hant.json";
import zhHans from "../locales/zh-Hans.json";

it("rate rejection and temporary protection failure give retry guidance in all four languages", () => {
  expect(retryErrorKey("site_access_required")).toBe("maintenance.accessTitle");
  expect(retryErrorKey("too many requests")).toBe("common.rateLimited");
  for (const marker of ["resource_busy", "protection_unavailable"]) expect(retryErrorKey(marker)).toBe("common.temporarilyBusy");
  expect(retryErrorKey("illegal action")).toBeNull();
  for (const locale of [en, ja, zhHant, zhHans]) {
    expect(locale.maintenance.accessTitle.length).toBeGreaterThan(0);
    expect(locale.common.rateLimited).not.toBe(locale.common.temporarilyBusy);
    expect(locale.online.error.RateLimited).toBe(locale.common.rateLimited);
    expect(locale.online.error.ProtectionUnavailable).toBe(locale.common.temporarilyBusy);
  }
});
