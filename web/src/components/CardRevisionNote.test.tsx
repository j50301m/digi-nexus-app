// @vitest-environment jsdom
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { expect, it } from "vitest";
import i18n from "../i18n";
import type { CardRevision, TextOrigin } from "../types";
import CardRevisionNote from "./CardRevisionNote";
import EffectText from "./EffectText";

it("keeps effect-option buttons free of nested links and provides a source in details", async () => {
  const host = document.createElement("div");
  const root = createRoot(host);
  const note: CardRevision = { kind: "draw_memory_order", source_url: "https://digimoncard.com/rule/revised/" };
  for (const lang of ["en", "ja", "zh-Hant", "zh-Hans"]) {
    await i18n.changeLanguage(lang);
    flushSync(() => root.render(<button><CardRevisionNote note={note} interactive={false} /></button>));
    expect(host.querySelector("button a")).toBeNull();
    expect(host.textContent).toContain(i18n.t("cardRevision.draw_memory_order"));
    expect(host.textContent).not.toContain("cardRevision.");
    flushSync(() => root.render(<CardRevisionNote note={note} />));
    expect(host.querySelector("a")?.getAttribute("href")).toBe(note.source_url);
  }
  flushSync(() => root.render(<CardRevisionNote />));
  expect(host.textContent).toBe("");
  flushSync(() => root.unmount());
});

it("marks translated quotations in every UI language, preserving official text and button semantics", async () => {
  const host = document.createElement("div");
  const root = createRoot(host);
  const origin: TextOrigin = { kind: "unofficial_translation", reference: { card: "P-010", language: "ja", field: "effect", source_url: "https://digimoncard.com/cards/?free=P-010&search=true", source_sha256: "source" }, reviewed_by: "reviewer", reviewed_at: "2026-10-04", text_sha256: "translation" };
  for (const language of ["en", "ja", "zh-Hant", "zh-Hans"]) {
    await i18n.changeLanguage(language);
    flushSync(() => root.render(<EffectText text="Reviewed translation" origin={origin} />));
    expect(host.textContent).toContain(i18n.t("cardRevision.unofficialTranslation"));
    expect(host.querySelector("a")?.href).toBe(origin.reference.source_url);
    flushSync(() => root.render(<button><EffectText text="Reviewed translation" origin={origin} interactive={false} /></button>));
    expect(host.textContent).toContain(i18n.t("cardRevision.unofficialTranslation"));
    expect(host.querySelector("button a")).toBeNull();
    flushSync(() => root.render(<EffectText text="Official text" origin={{ kind: "official_correction", reference: origin.reference }} />));
    expect(host.textContent).toBe("Official text");
    flushSync(() => root.render(<EffectText text="Official text" />));
    expect(host.textContent).toBe("Official text");
  }
  flushSync(() => root.unmount());
});
