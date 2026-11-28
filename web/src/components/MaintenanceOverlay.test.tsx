// @vitest-environment jsdom
import { useRef } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { expect, it } from "vitest";
import { useFocusTrap } from "../hooks/useFocusTrap";
import { clearDown, reportMaintenance, reportSiteAccessRequired } from "../lib/maintenance";
import "../i18n";
import MaintenanceOverlay from "./MaintenanceOverlay";

function DraftModal() {
  const panel = useRef<HTMLDivElement>(null);
  useFocusTrap(panel, true);
  return <div ref={panel}><input defaultValue="unsaved draft" /></div>;
}

it("keeps the draft and keyboard focus while site verification overlays another modal", () => {
  const host = document.createElement("div");
  host.id = "root";
  document.body.append(host);
  const root = createRoot(host);
  let escaped = false;
  const underlyingEscape = (event: KeyboardEvent) => { if (event.key === "Escape") escaped = true; };
  document.addEventListener("keydown", underlyingEscape);
  try {
    flushSync(() => root.render(<MemoryRouter><DraftModal /><MaintenanceOverlay /></MemoryRouter>));
    const draft = host.querySelector("input")!;
    draft.focus();
    flushSync(() => reportSiteAccessRequired());
    const link = document.querySelector<HTMLAnchorElement>("[role=alertdialog] a")!;
    const retry = document.querySelector<HTMLButtonElement>("[role=alertdialog] button")!;
    const announcements = document.querySelector<HTMLAnchorElement>('a[href="/announcements"]')!;
    const status = document.querySelector<HTMLAnchorElement>('a[href="/about#server-status"]')!;
    expect(document.activeElement).toBe(link);
    expect(link.target).toBe("_blank");
    expect(link.rel).toContain("noopener");
    expect(announcements.target).toBe("_blank");
    expect(announcements.rel).toContain("noopener");
    expect(status.target).toBe("_blank");
    expect(status.rel).toContain("noopener");
    const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    link.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(false);
    retry.focus();
    retry.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true }));
    status.focus();
    status.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true }));
    expect(document.activeElement).toBe(link);
    link.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true, cancelable: true }));
    expect(document.activeElement).toBe(status);
    retry.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(escaped).toBe(false);
    expect(draft.value).toBe("unsaved draft");
    flushSync(() => clearDown());
    expect(document.activeElement).toBe(draft);
    expect(host.inert).toBe(false);
  } finally {
    flushSync(() => { clearDown(); root.unmount(); });
    document.removeEventListener("keydown", underlyingEscape);
    host.remove();
  }
});

it.each(["/announcements#notice-maintenance", "/about#server-status"])("leaves %s readable while the game API is down", (path) => {
  const host = document.createElement("div");
  host.id = "root";
  document.body.append(host);
  const root = createRoot(host);
  try {
    flushSync(() => root.render(<MemoryRouter initialEntries={[path]}>
      <main>Announcements</main><MaintenanceOverlay />
    </MemoryRouter>));
    flushSync(() => reportMaintenance());
    expect(document.querySelector("[role=alertdialog]")).toBeNull();
    expect(host.inert).not.toBe(true);
  } finally {
    flushSync(() => { clearDown(); root.unmount(); });
    host.remove();
  }
});
