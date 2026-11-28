// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ViolationLines } from "./RestrictionPrecheckModal";

// With no resources loaded `t` returns the key; the interpolation values are appended so the
// assertions read which label and separator a line was built from.
vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) =>
      opts ? `${key}(${Object.entries(opts).map(([k, v]) => `${k}=${String(v)}`).join(",")})` : key,
    i18n: { language: "en" },
  }),
}));

describe("ViolationLines", () => {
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

  const lines = () => [...host.querySelectorAll("li")].map((li) => li.textContent);

  // The card label and the list separator used to be one language's — 「Eosmon（BT6-085）」 and
  // 「A、B」 for an English reader. Both now come from the UI language, through the same label
  // every deck surface prints; a card with no name known stays the bare number.
  it("labels a card as name (number) in the UI language, and joins a pair's sides with its separator", () => {
    act(() =>
      root.render(
        <ViolationLines
          names={{ "BT6-085": "Eosmon" }}
          violations={[
            { kind: "banned", number: "BT6-085", count: 1 },
            { kind: "over_limit", number: "ST1-03", limit: 1, count: 2 },
            { kind: "banned_pair", a: ["BT6-085", "ST1-03"], b: ["ST1-02"] },
          ]}
        />,
      ),
    );
    expect(lines()).toEqual([
      "restriction.lineBanned(card=deckInput.cardLabel(name=Eosmon,number=BT6-085))",
      "restriction.lineOverLimit(card=ST1-03,limit=1,count=2)",
      "restriction.linePair(a=deckInput.cardLabel(name=Eosmon,number=BT6-085)common.listSeparatorST1-03,b=ST1-02)",
    ]);
  });
});
