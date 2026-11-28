#!/usr/bin/env node
// Refresh only after reviewing official revisions and each card's current_languages/effect_ids.
import { readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const root = fileURLToPath(new URL("../", import.meta.url));
const path = `${root}crates/domain/data/card-text-notes.json`;
const notes = JSON.parse(readFileSync(path, "utf8"));
const cards = new Map(readFileSync(`${root}storage/cards.jsonl`, "utf8").trim().split("\n").map(line => {
  const card = JSON.parse(line);
  return [card.card_number, card];
}));
const bindings = JSON.parse(readFileSync(`${root}crates/engine-core/data/effect-text-bindings.json`, "utf8"));
for (const [number, note] of Object.entries(notes)) {
  const card = cards.get(number);
  assert.ok(card, `${number}: card missing; review the catalog`);
  note.snapshots = Object.fromEntries(Object.entries(card.localizations).map(([lang, loc]) => {
    assert.ok(loc.effect, `${number}/${lang}: effect missing`);
    const effects = Object.fromEntries(note.effect_ids.map(id => {
      const locator = bindings[number]?.effects.find(effect => effect.id === id)?.text[lang];
      assert.ok(locator, `${number}/${lang}/${id}: binding missing`);
      assert.equal(locator.source_card ?? number, number, `${number}: review external source`);
      const source = loc[locator.field].replace(/enter(?=【)/g, "\n");
      assert.equal(createHash("sha256").update(source).digest("hex"), locator.source_sha256,
        `${number}/${lang}/${id}: source changed; review the effect binding first`);
      const bytes = Buffer.from(source);
      assert.ok(locator.start_byte >= 0 && locator.end_byte <= bytes.length && locator.start_byte < locator.end_byte);
      return [id, new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(locator.start_byte, locator.end_byte))];
    }));
    return [lang, { printed: loc.effect, effects }];
  }));
}
const output = JSON.stringify(notes, null, 2) + "\n";
if (process.argv.includes("--write")) writeFileSync(path, output);
else assert.equal(readFileSync(path, "utf8"), output,
  "Card text changed: review the official source and note classifications before --write.");
console.log(`Verified ${Object.keys(notes).length} card revision records.`);

// The offline dump contains base prints only; check all DB prints after a crawl.
const apiIndex = process.argv.indexOf("--api");
if (apiIndex !== -1) {
  const api = process.argv[apiIndex + 1];
  assert.ok(api && !api.startsWith("--"), "--api requires the API origin");
  let checked = 0;
  for (const [number, note] of Object.entries(notes)) {
    const response = await fetch(new URL(`/v1/cards/${number}`, api));
    assert.ok(response.ok, `${number}: API returned ${response.status}`);
    const card = await response.json();
    for (const loc of card.localizations) {
      const reviewed = [note.snapshots[loc.language]?.printed,
        ...(note.alternate_prints?.[loc.language] ?? []).map(print => print.printed)];
      assert.ok(loc.effect && reviewed.includes(loc.effect),
        `${number}/${loc.language}/P${loc.parallel_id}: unreviewed print; review its actual text and official revision`);
      checked++;
    }
  }
  console.log(`Verified ${checked} localized prints from the API.`);
}
