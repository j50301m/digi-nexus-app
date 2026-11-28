// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import EffectText from "./EffectText";
import { KeywordGlossaryProvider } from "./KeywordGlossaryPopover";

// `.hover-card` is invisible by default (opacity: 0, fade contract) — a consumer
// that renders one without toggling `is-shown` produces a popover the user can never see,
// while it still intercepts clicks. This locks the glossary popover to the contract.
describe("KeywordGlossaryPopover", () => {
  it("applies is-shown to the popover after clicking a glossary tag", () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    act(() => {
      root.render(
        <KeywordGlossaryProvider>
          <EffectText text="＜Blocker＞" />
        </KeywordGlossaryProvider>,
      );
    });

    const btn = host.querySelector("button.eff-term");
    expect(btn).not.toBeNull();
    act(() => {
      btn?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    const popover = document.getElementById("kw-glossary-popover");
    expect(popover).not.toBeNull();
    expect(popover?.classList.contains("is-shown")).toBe(true);

    act(() => root.unmount());
    host.remove();
  });

  // `interactive={false}` is the escape hatch for effect text rendered inside a click surface
  // (inspector rows, decision options). If it ever emits a button again, those call sites go
  // back to invalid nested-button DOM and the tag steals the row's click.
  it("renders no button when interactive is false", () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    act(() => {
      root.render(
        <KeywordGlossaryProvider>
          <button type="button">
            <EffectText text="＜Blocker＞" interactive={false} />
          </button>
        </KeywordGlossaryProvider>,
      );
    });

    expect(host.querySelectorAll("button button").length).toBe(0);
    expect(host.querySelector(".eff-kw")?.tagName).toBe("SPAN");

    act(() => root.unmount());
    host.remove();
  });
});
