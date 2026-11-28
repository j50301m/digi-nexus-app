// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { DndContext } from "@dnd-kit/core";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import HandFan from "./HandFan";
import CardImg from "./CardImg";
import { useHandOrder } from "./handOrder";
import { BoardAnchorProvider } from "./battleAnchors";
import i18n from "../../i18n";
let root: Root;
let host: HTMLDivElement;
let move: (from: number, to: number) => void;
function Hand() {
  const hand = useHandOrder(["A", "B", "C"], 0);
  move = hand.move;
  return <DndContext><BoardAnchorProvider><HandFan hand={hand.entries} cards={{}}
    drawingIndices={new Set([2])} onInspect={() => {}} scaleRef={{ current: 1 }} /></BoardAnchorProvider></DndContext>;
}
beforeEach(async () => {
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(Response.json({ status: "ok" })));
  await i18n.changeLanguage("en");
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal("matchMedia", () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });
it("sorting an existing card keeps the airborne card masked", () => {
  act(() => root.render(<Hand />));
  expect(host.querySelector(".is-drawing")?.getAttribute("data-hand-index")).toBe("2");
  act(() => move(0, 2));
  expect([...host.querySelectorAll(".hand-slot")].map(n => n.getAttribute("data-hand-index"))).toEqual(["1", "2", "0"]);
  expect(host.querySelector(".is-drawing")?.getAttribute("data-hand-index")).toBe("2");
});
it("control: hand rendering keeps canonical masks before sorting", () => {
  act(() => root.render(<Hand />));
  expect(host.querySelector(".is-drawing")?.getAttribute("data-hand-index")).toBe("2");
});
it("a failed prior face does not suppress a different card image", () => {
  const cards = { A: { name: "A", colors: [], card_type: "Digimon" as const, image_path: "cards/en/A.png" }, B: { name: "B", colors: [], card_type: "Digimon" as const, image_path: "cards/en/B.png" } };
  act(() => root.render(<CardImg number="A" cards={cards} />));
  act(() => host.querySelector("img")!.dispatchEvent(new Event("error")));
  expect(host.querySelector("img")).toBeNull();
  act(() => root.render(<CardImg number="B" cards={cards} />));
  expect(host.querySelector("img")?.getAttribute("alt")).toBe("B");
});
