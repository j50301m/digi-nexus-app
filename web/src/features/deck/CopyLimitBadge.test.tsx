// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { CopyLimitBadge, type BadgeCorner } from "./CopyLimitBadge";

// §2-3-4-6 chip: the card's own cap is announced BEFORE the player picks it, and only when it
// differs from the default — the ordinary case must stay quiet.
describe("CopyLimitBadge", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  const render = (limit: number | null | undefined, corner: BadgeCorner = "bottom-right") =>
    act(() => root.render(<CopyLimitBadge limit={limit} corner={corner} />));

  it("shows the printed cap", () => {
    render(50);
    expect(host.textContent).toBe("deck.copyLimitBadge");
  });
  it("shows nothing for the default cap, an unresolved cap, or no printed cap", () => {
    render(4);
    expect(host.textContent).toBe("");
    render(undefined);
    expect(host.textContent).toBe("");
    render(null);
    expect(host.textContent).toBe("");
  });
  // Each tile has one corner its own hover control does not use; the chip goes there. The
  // search tile's "+" hint sits top-right, so the chip must not — it hid the hint.
  it("sits in the corner its tile keeps free", () => {
    render(50, "bottom-right");
    expect(host.querySelector("span")?.className).toContain("bottom-1 right-1");
    expect(host.querySelector("span")?.className).not.toContain("top-1");
    render(50, "top-right");
    expect(host.querySelector("span")?.className).toContain("right-1 top-1");
  });
});
