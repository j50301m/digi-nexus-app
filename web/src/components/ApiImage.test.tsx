// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, it, vi } from "vitest";
import ApiImage from "./ApiImage";
import { clearDown, reportSiteAccessRequired } from "../lib/maintenance";

afterEach(() => { clearDown(); vi.unstubAllGlobals(); });

it("joins image-only probes and retries only failed images after site recovery", async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  const request = vi.fn().mockResolvedValue(new Response(null, { status: 403, headers: { "x-diginexus-gateway-auth": "required" } }));
  vi.stubGlobal("fetch", request);
  const host = document.createElement("div");
  const root = createRoot(host);
  try {
    await act(async () => root.render(<><ApiImage src="/images/one.png" /><ApiImage src="/images/two.png" /><ApiImage src="/images/healthy.png" /></>));
    const original = [...host.querySelectorAll("img")];
    await act(async () => {
      original[0].dispatchEvent(new Event("error"));
      original[1].dispatchEvent(new Event("error"));
    });
    expect(request).toHaveBeenCalledTimes(1);
    await act(async () => { reportSiteAccessRequired(); clearDown(); });
    const recovered = [...host.querySelectorAll("img")];
    expect(recovered[0]).not.toBe(original[0]);
    expect(recovered[1]).not.toBe(original[1]);
    expect(recovered[2]).toBe(original[2]);
    expect(recovered.map(image => image.src)).toEqual(original.map(image => image.src));
  } finally { act(() => root.unmount()); }
});
