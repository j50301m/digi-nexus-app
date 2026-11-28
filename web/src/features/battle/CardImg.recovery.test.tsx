// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import CardImg from "./CardImg";
import { clearDown, reportSiteAccessRequired } from "../../lib/maintenance";

beforeEach(() => vi.stubGlobal("fetch", vi.fn().mockResolvedValue(Response.json({ status: "ok" }))));
afterEach(() => vi.unstubAllGlobals());

Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

it("retries a failed image at the same URL after access recovery without remounting the table", () => {
  const host = document.createElement("div");
  document.body.append(host);
  const root = createRoot(host);
  try {
    act(() => root.render(<CardImg number="sample" cards={{sample:{name:"Sample",card_type:"Digimon",colors:[],image_path:"cards/sample.png"}}} />));
    const original = host.querySelector("img")!;
    const url = original.src;
    act(() => original.dispatchEvent(new Event("error")));
    expect(host.querySelector("img")).toBeNull();
    act(() => reportSiteAccessRequired());
    expect(host.querySelector("img")).toBeNull();
    act(() => clearDown());
    expect(host.querySelector("img")?.src).toBe(url);
    expect(host.querySelector("img")).not.toBe(original);
    const recovered = host.querySelector("img");
    act(() => clearDown());
    expect(host.querySelector("img")).toBe(recovered);
  } finally {
    act(() => { clearDown(); root.unmount(); });
    host.remove();
  }
});
