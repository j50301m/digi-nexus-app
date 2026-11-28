import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const languages = ["en", "ja", "zh-Hant", "zh-Hans"];
const fields = ["effect", "inherited_effect", "security_effect"];

function readCards(text) {
  const cards = text.split(/\r?\n/).filter(line => line.trim()).map(line => JSON.parse(line));
  if (!cards.length) throw new Error("The official corpus is empty");
  const numbers = new Set();
  for (const card of cards) {
    if (typeof card.card_number !== "string" || !card.card_number || numbers.has(card.card_number)
      || !card.localizations || typeof card.localizations !== "object" || Array.isArray(card.localizations))
      throw new Error("The official corpus has an invalid or duplicate card");
    if (!languages.some(language => card.localizations[language] != null))
      throw new Error(`${card.card_number} has no localization text`);
    numbers.add(card.card_number);
    for (const language of languages) {
      const face = card.localizations[language];
      if (face == null) continue;
      if (typeof face !== "object" || Array.isArray(face))
        throw new Error(`${card.card_number}/${language} must be a localization`);
      for (const field of [...fields, "name"])
        if (face[field] != null && typeof face[field] !== "string")
          throw new Error(`${card.card_number}/${language}/${field} must be text`);
      if (![...fields, "name"].some(field => typeof face[field] === "string" && face[field].trim()))
        throw new Error(`${card.card_number}/${language} has no text`);
    }
  }
  return cards;
}

function count(cards, language, pattern) {
  let localized = 0;
  const totals = { effect_cards: 0, effect_occurrences: 0, name_cards: 0, name_occurrences: 0 };
  const examples = [];
  for (const card of cards) {
    const face = card.localizations[language];
    if (!face) continue;
    localized += 1;
    const matches = text => [...(text ?? "").matchAll(pattern)].length;
    const effects = fields.reduce((sum, field) => sum + matches(face[field]), 0);
    const names = matches(face.name);
    totals.effect_cards += Number(effects > 0);
    totals.effect_occurrences += effects;
    totals.name_cards += Number(names > 0);
    totals.name_occurrences += names;
    if (effects && examples.length < 8) examples.push(card.card_number);
  }
  if (!localized) throw new Error(`The official corpus has no ${language} cards`);
  return { total_cards: cards.length, localized_cards: localized, ...totals, examples };
}

function selfTest() {
  const cards = readCards([
    { card_number: "A", localizations: { ja: { name: "消滅", effect: "消滅 消滅", inherited_effect: "消滅" } } },
    { card_number: "B", localizations: { ja: { name: "消滅", security_effect: "別の語" } } },
    { card_number: "C", localizations: { en: { effect: "delete" } } },
  ].map(card => JSON.stringify(card)).join("\n"));
  assert.deepEqual(count(cards, "ja", /消滅/gu), {
    total_cards: 3, localized_cards: 2, effect_cards: 1, effect_occurrences: 3,
    name_cards: 2, name_occurrences: 2, examples: ["A"],
  });
  assert.equal(count(cards, "ja", /消(?:滅|去)/gu).effect_occurrences, 3);
  assert.throws(() => count(cards, "zh-Hans", /消滅/gu), /no zh-Hans/);
  assert.throws(() => readCards(""), /empty/);
  assert.throws(() => readCards("not json"));
  assert.throws(() => readCards([cards[0], cards[0]].map(card => JSON.stringify(card)).join("\n")), /duplicate/);
  assert.throws(() => readCards(JSON.stringify({ card_number: "A", localizations: { ja: { effect: 1 } } })), /must be text/);
  assert.throws(() => readCards(JSON.stringify({ card_number: "A", localizations: { ja: "bad" } })), /must be a localization/);
  assert.throws(() => readCards(JSON.stringify({ card_number: "A", localizations: { ja: {} } })), /no text/);
  assert.throws(() => readCards(JSON.stringify({ card_number: "A", localizations: { ja: { name: " ", effect: "\n" } } })), /no text/);
  assert.throws(() => readCards(JSON.stringify({ card_number: "A", localizations: {} })), /no localization/);
  console.log("Official-term counter self-test passed");
}

try {
  const args = process.argv.slice(2);
  if (args.length === 1 && args[0] === "--self-test") selfTest();
  else {
    const [language, term, mode] = args;
    if (!languages.includes(language) || !term || args.length > 3 || (mode && mode !== "--regex"))
      throw new Error("Usage: node tools/count-official-terms.mjs LANGUAGE TERM [--regex]");
    const source = mode ? term : term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const pattern = new RegExp(source, "gu");
    if (pattern.test("")) throw new Error("The search term must not match empty text");
    const path = fileURLToPath(new URL("../storage/cards.jsonl", import.meta.url));
    const bytes = readFileSync(path);
    const cards = readCards(bytes.toString("utf8"));
    console.log(JSON.stringify({ language, term, regex: Boolean(mode),
      corpus_sha256: createHash("sha256").update(bytes).digest("hex"),
      ...count(cards, language, pattern) }, null, 2));
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
