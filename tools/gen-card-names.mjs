#!/usr/bin/env node
// Generates web/src/lib/card-names.json from storage/cards.jsonl. Run from the repo root after
// adding a card that RENAMES another card:
//
//   node tools/gen-card-names.mjs
//
// Override names use printed Japanese for rules comparisons. This table
// supplies the display name in the selected language.
//
// Scope is deliberately narrow: only names an OverrideCardInfo can actually emit. The full corpus
// map is 1959 names / 200 KB, and shipping that to translate the one name in play is absurd.
//
// EVERY UNCERTAINTY HERE FAILS LOUD. A silent wrong answer is worth less than no answer: the whole
// defect being fixed is a chip that looked fine and wasn't.
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { execFileSync } from "node:child_process";

const LANGS = ["en", "ja", "zh-Hant", "zh-Hans"];

/** Names from the same compiled declarations used to construct rename operations. */
export function emittedNames(root) {
  const directory = mkdtempSync(join(tmpdir(), "engine-renames-"));
  try {
    const manifest = join(directory, "display.json");
    execFileSync("cargo", ["test", "-p", "engine-core", "--lib",
      "cards::guard::export_display_manifest", "--", "--ignored", "--exact"], {
      cwd: root,
      env: { ...process.env, ENGINE_DISPLAY_MANIFEST: manifest },
      stdio: ["ignore", "ignore", "inherit"],
    });
    return JSON.parse(readFileSync(manifest, "utf8")).renames;
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

/** Printed Japanese card name → its four official names, straight from the corpus. */
function corpusNames(root) {
  const byName = new Map();
  for (const line of readFileSync(join(root, "storage/cards.jsonl"), "utf8").split("\n")) {
    if (!line.trim()) continue;
    const loc = JSON.parse(line).localizations ?? {};
    const ja = (loc.ja?.name ?? "").trim();
    if (!ja) continue;
    const tr = {};
    for (const l of LANGS) { const n = (loc[l]?.name ?? "").trim(); if (n) tr[l] = n; }
    if (Object.keys(tr).length < LANGS.length) continue;
    // Some names carry more than one translation set across printings. Keeping the first is a
    // coin flip nothing downstream can detect, so collect them all and let the caller refuse.
    const seen = byName.get(ja) ?? [];
    if (!seen.some((s) => JSON.stringify(s) === JSON.stringify(tr))) seen.push(tr);
    byName.set(ja, seen);
  }
  return byName;
}

export function buildTable(root, names = emittedNames(root)) {
  const corpus = corpusNames(root);
  const out = {};
  const missing = [];
  const ambiguous = [];
  for (const name of [...new Set(names)].sort()) {
    const sets = corpus.get(name);
    if (!sets) { missing.push(name); continue; }
    if (sets.length > 1) { ambiguous.push(`${name}: ${sets.map((s) => JSON.stringify(s)).join(" vs ")}`); continue; }
    out[name] = sets[0];
  }
  if (missing.length) throw new Error(`no card in storage/cards.jsonl is named: ${missing.join(", ")}`);
  if (ambiguous.length) {
    throw new Error(`printings disagree on the translation — pick the one the card face quotes ` +
      `and pin it here:\n  ${ambiguous.join("\n  ")}`);
  }
  return out;
}

// Run directly (not when imported by the test).
if (process.argv[1] && import.meta.url.endsWith(process.argv[1].split("/").pop())) {
  const root = new URL("..", import.meta.url).pathname;
  const names = process.argv.includes("--names-stdin") ? JSON.parse(readFileSync(0, "utf8")) : emittedNames(root);
  const table = buildTable(root, names);
  if (process.argv.includes("--stdout")) {
    process.stdout.write(`${JSON.stringify(table)}\n`);
  } else {
  writeFileSync(join(root, "web/src/lib/card-names.json"), `${JSON.stringify(table, null, 2)}\n`);
  console.log(`card-names.json: ${Object.keys(table).length} name(s) — ${Object.keys(table).join(", ")}`);
  }
}
