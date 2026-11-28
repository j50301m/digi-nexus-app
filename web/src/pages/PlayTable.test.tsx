// @vitest-environment jsdom
// The creation's failure marker travels here as router state, and router state lives in
// `history.state` — it survives a reload. Left in place it would put the creation's error back on
// a table the player has since played on, so the page takes it out of the history entry once the
// hook has its own copy.
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LocalMatch } from "../features/battle/useLocalMatch";

const navigate = vi.fn();
let location: { pathname: string; state: unknown } = { pathname: "/play/m1", state: null };

vi.mock("react-i18next", () => ({ useTranslation: () => ({ t: (k: string) => k }) }));
vi.mock("react-router-dom", () => ({
  Link: () => null,
  useNavigate: () => navigate,
  useLocation: () => location,
  useParams: () => ({ matchId: "m1" }),
}));
vi.mock("../lib/activeMatch", () => ({ clearActiveMatch: vi.fn() }));
vi.mock("../features/battle/MatchView", () => ({ default: () => null }));
vi.mock("../features/battle/useLocalMatch", () => ({
  useLocalMatch: () => controller,
}));

import PlayTable from "./PlayTable";

/** A loaded, playable table — the page renders `MatchView` and nothing else matters here. */
const controller = {
  isLoading: false,
  loadError: null,
  state: { opening_committed: true },
  concede: () => {},
  refetch: () => {},
} as unknown as LocalMatch;

describe("PlayTable", () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    navigate.mockReset();
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });

  // REVERT-PROOF: drop the `navigate(..., { state: null })` effect and nothing clears the entry.
  it("takes the creation's error back out of the history entry", () => {
    location = { pathname: "/play/m1", state: { stepError: "engine step failed" } };
    act(() => {
      root.render(<PlayTable />);
    });
    expect(navigate).toHaveBeenCalledWith("/play/m1", { replace: true, state: null });
  });

  it("leaves the history entry alone when the creation reported nothing", () => {
    location = { pathname: "/play/m1", state: null };
    act(() => {
      root.render(<PlayTable />);
    });
    expect(navigate).not.toHaveBeenCalled();
  });
});
