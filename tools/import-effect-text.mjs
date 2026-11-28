#!/usr/bin/env node
// Import reviewed effect ranges. Source hashes make a card-data update require renewed review.
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, mkdtempSync, mkdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { sha as shaForTest, effectiveSource, reviewedSources, legacyReviewedSources, applySourceOverrides, supplementReviewedCards, bindingSourceNumbers } from "./text-sources.mjs";

function printedHeading(text) {
  return text.match(/^(?:(?:\[[^\]]+\]|【[^】]+】|〖[^〗]+〗|［[^］]+］|\{[^}]+\}|｛[^｝]+｝)\s*)+/)?.[0].trim() ?? "";
}

function validateEffectRange(text, identity) {
  const materialCondition = /(?:數碼合體|数码合体|デジクロス|DigiXros|集結|组装|アセンブリ|Assembly)\s*[-−－]\s*\d+\s*[:：]/i;
  const linkCondition = /\n\s*(?:DP\s*[+＋]\s*\d+\s*)?(?:〈(?:リンク|链接|連線)〉|<(?:リンク|链接|連線)>)/;
  if (materialCondition.test(text) || linkCondition.test(text) || /〈(?:ルール|規則|规则)〉|\(Rule\)|<Rule>|<规则>|\[Rule\]/.test(text) || /\n\s*(?:※|〈(?:ルール|規則|规则)〉|<规则>|\(Rule\)|【(?:《)?(?:数码合体|组装)|\[DUAL)/.test(text)) {
    throw new Error(`${identity}: effect range includes a separate card condition, rule or translator note`);
  }
  const heading = printedHeading(text);
  const body = text.slice(heading.length).trimStart();
  if (!/(?:\[Counter\]|【(?:カウンター|反擊|反击)】)/.test(heading) || !/^[＜≪《](?:Blast|ブラスト|BLAST|突风)/.test(body)) return;
  // Blast's reminder and DNA parameters may themselves contain brackets or keywords.
  let parentheses = 0, angles = 0, keywords = 0;
  for (const character of body) {
    if ("（(".includes(character)) parentheses++;
    else if ("）)".includes(character)) parentheses = Math.max(0, parentheses - 1);
    else if (parentheses === 0) {
      if ("＜≪《<".includes(character)) {
        if (angles === 0 && ++keywords > 1)
          throw new Error(`${identity}: Blast Counter range includes a separate keyword`);
        angles++;
      } else if ("＞≫》>".includes(character)) angles = Math.max(0, angles - 1);
    }
  }
}

function validateSourceText(text, identity) {
  // Reject copied multi-effect blocks for review; never deduplicate printed sentences.
  const compact = text.replace(/\s+/g, "");
  if (!compact) return;
  const period = (compact + compact).indexOf(compact, 1);
  if (period === compact.length) return;
  const block = compact.slice(0, period);
  const headings = block.match(/\[[^\]]+\]|【[^】]+】|〖[^〗]+〗/g) ?? [];
  if (printedHeading(block) && new Set(headings).size >= 2)
    throw new Error(`${identity}: repeated effect block; review the official source`);
}

function validateEffectBindings(number, effects) {
  for (const [index, effect] of effects.entries()) {
    for (const other of effects.slice(index + 1)) {
      // Granted text is intentionally nested in the effect that grants it.
      if (effect.section === "Granted" || other.section === "Granted") continue;
      for (const lang of ["en", "ja", "zh-Hant", "zh-Hans"]) {
        const a = effect.text[lang], b = other.text[lang];
        if ((a.source_card ?? number) === (b.source_card ?? number) && a.field === b.field
          && Math.max(a.start_byte, b.start_byte) < Math.min(a.end_byte, b.end_byte))
          throw new Error(`${number}/${lang}: overlapping effect ranges ${effect.id} and ${other.id}`);
      }
    }
  }
}

function effectRangeText(source, locator, identity) {
  const bytes = Buffer.from(source);
  if (!Number.isSafeInteger(locator.start_byte) || !Number.isSafeInteger(locator.end_byte) || locator.start_byte < 0 || locator.end_byte > bytes.length || locator.start_byte >= locator.end_byte)
    throw new Error(`${identity}: invalid range`);
  return new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(locator.start_byte, locator.end_byte));
}

function sourceText(cards, overrides, number, lang, field) {
  return effectiveSource(cards, overrides, [], number, lang, field).text;
}

function effectTextSpan(source) {
  const match = /\beffect_texts:\s*&\[/.exec(source);
  if (!match) return null;
  let depth = 1;
  const tokens = /"(?:\\[\s\S]|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\/|[\[\]]/g;
  tokens.lastIndex = match.index + match[0].length;
  for (let token; (token = tokens.exec(source));) {
    if (token[0] === "[") depth++;
    else if (token[0] === "]" && --depth === 0) {
      const tail = /^,\s*/.exec(source.slice(tokens.lastIndex));
      if (!tail) throw new Error("effect_texts must end with a comma");
      return [match.index, tokens.lastIndex + tail[0].length];
    }
  }
  throw new Error("unclosed effect_texts array");
}

function registrationHash(source) {
  let production = source.split(/\n#\[cfg\(test\)\]\s*mod tests\b/)[0];
  const span = effectTextSpan(production);
  if (span) production = production.slice(0, span[0]) + production.slice(span[1]);
  return createHash("sha256").update(production).digest("hex");
}

function replaceEffectTexts(source, generated) {
  const field = `effect_texts: &[${generated.join(",\n")}],\n    `;
  const span = effectTextSpan(source);
  if (span) return source.slice(0, span[0]) + field + source.slice(span[1]);
  return /\beffects:/.test(source.split(/\n#\[cfg\(test\)\]/)[0])
    ? source.replace(/(pub static CARD: CardDef =[\s\S]*?)\beffects:/, (_, prefix) => prefix + field + "effects:")
    : source.replace(/(pub static CARD: CardDef =[\s\S]*?)\.\.CardDef::EMPTY/, (_, prefix) => prefix + field + "..CardDef::EMPTY");
}

function formatEffectFields(groups) {
  const stubs = groups.map((generated, index) =>
    replaceEffectTexts("pub static CARD: CardDef = CardDef { effects: &[] };", generated)
      .replace("pub static CARD:", `pub static CARD_${index}:`));
  const formatted = spawnSync("rustfmt", ["--edition", "2024", "--emit", "stdout"], {
    input: stubs.join("\n"), encoding: "utf8", timeout: 60000, maxBuffer: 64 * 1024 * 1024,
  });
  if (formatted.status !== 0) throw new Error(`rustfmt failed: ${formatted.error ?? formatted.stderr}`);
  const cards = formatted.stdout.split(/^pub static CARD_\d+:/m).slice(1);
  if (cards.length !== groups.length) throw new Error("formatted card count changed");
  return cards.map((card, index) => {
    const field = card.match(/\beffect_texts:[\s\S]*?\n    effects:/)?.[0];
    if (!field) throw new Error(`formatted effect field missing at ${index}`);
    return field;
  });
}

if (process.argv.includes("--self-test")) {
  const card = "pub static CARD: CardDef = CardDef { play_stage_effects: &[(1, &STAGE)], effects: &[BODY], ..CardDef::EMPTY };";
  const imported = replaceEffectTexts(card, ["TEXT"]);
  assert.ok(imported.includes("play_stage_effects: &[(1, &STAGE)]"));
  assert.ok(imported.includes("effects: &[BODY]"));
  assert.ok(!imported.includes("play_stage_effect_texts"));
  assert.equal(replaceEffectTexts(imported, ["TEXT"]), imported);
  assert.equal(replaceEffectTexts(imported, ["OTHER"]).match(/effect_texts:/g).length, 1);
  for (const original of [
    "pub static CARD: CardDef = CardDef { properties: &[BLOCKER], ..CardDef::EMPTY };",
    "pub static CARD: CardDef = CardDef { effects: &[BODY], persistent: &[AURA], ..CardDef::EMPTY };\n#[cfg(test)]\nmod tests { static FIXTURE: CardDef = CardDef { effects: &[TEST], ..CardDef::EMPTY }; }",
  ]) {
    const result = replaceEffectTexts(original, ['EffectText { text: "[All Turns] [x]", passive: &[] }']);
    assert.equal(replaceEffectTexts(result, ['EffectText { text: "[All Turns] [x]", passive: &[] }']), result);
    assert.equal(registrationHash(original), registrationHash(result));
    assert.ok(result.includes(original.slice(original.indexOf("..CardDef::EMPTY"))));
    if (original.includes("AURA")) assert.ok(result.includes("persistent: &[AURA]"));
  }
  assert.equal(printedHeading("【登場時】【進化時】抽1張。【消滅時】不能當成前綴"), "【登場時】【進化時】");
  assert.equal(printedHeading("{Hand} [Counter] Blast Digivolve"), "{Hand} [Counter]");
  assert.equal(printedHeading("Grant [On Deletion] Draw 1"), "");
  assert.notEqual(registrationHash('name: "Xros Heart"'), registrationHash('name: "XrosHeart"'));
  assert.equal(registrationHash(card), registrationHash(imported));
  assert.throws(() => validateEffectRange("【登場時】抽1張。\n〈連線〉APP獸：消耗值2", "test"));
  for (const condition of [
    "DP+4000〈連線〉特徴「APP獸」:消耗值3",
    "  DP ＋ 3000 〈連線〉特徴「APP獸」:消耗值2",
    "<链接>特征“应用兽”：费用3",
    "\t<链接>特征“TS”：费用3",
  ]) {
    for (const newline of ["\n", "\r\n"]) {
      assert.throws(() => validateEffectRange(`【登場時】抽1張。${newline}${condition}`, "separate Link condition"), /separate card condition/);
    }
  }
  for (const text of [
    "【链接时】直到回合结束为止，对方1只数码宝贝的DP-7000。",
    "【登場時】\nDP+3000。",
    "【登場時】本效果可搭配〈連線〉。\nDP+3000。",
    "【登場時】獲得「【攻擊時】可連線」的效果。（可與〈連線〉同時適用）",
    "[Your Turn] Your Digimon with <Link> gets +1000 DP.",
  ]) assert.doesNotThrow(() => validateEffectRange(text, "ordinary effect body"));
  assert.throws(() => validateEffectRange("【进化时】内存值+1。\n※译名备注", "test"));
  assert.throws(() => validateEffectRange("【消灭时】抽1张。\n【组装-2：2张卡牌】", "test"));
  assert.throws(() => validateEffectRange("【進化時】抽1張。\n[DUAL顏色]黃", "test"));
  assert.throws(() => validateEffectRange("【登場時】抽1張。〈規則〉名稱：也可視為別名。", "test"));
  assert.doesNotThrow(() => validateEffectRange("【登場時】\n此數碼寶貝可連線。", "test"));
  for (const condition of ["數碼合體-2:甲×乙", "集結-6：甲×乙", "数码合体-2：甲×乙", "组装-2:甲×乙", "デジクロス-2：A×B", "アセンブリ-6:A×B", "DigiXros -2: A × B", "Assembly -6: A × B"]) {
    assert.throws(() => validateEffectRange(`【消滅時】抽1張。${condition}`, "test"));
  }
  assert.doesNotThrow(() => validateEffectRange("[Your Turn] Cards under your Tamers can be used for DigiXros.", "test"));
  assert.doesNotThrow(() => validateEffectRange("【我方回合】我方馴獸師下面的卡片也可以透過該張卡片的數碼合體放置。", "test"));

  assert.throws(() => validateEffectRange("[Hand] [Counter] ＜Blast Digivolve＞＜Blocker＞", "test"), /separate keyword/);
  assert.throws(() => validateEffectRange("{手札}【カウンター】≪ブラスト進化≫（進化できる)≪ブロッカー≫", "test"), /separate keyword/);
  assert.throws(() => validateEffectRange("［手牌］【反擊】《BLAST合體進化《「A」+「B」》》（可進化）《格擋》", "test"), /separate keyword/);
  assert.throws(() => validateEffectRange("[手牌]【反击】《突风进化》（可以进化）\n《阻挡者》", "test"), /separate keyword/);
  assert.doesNotThrow(() => validateEffectRange("[Counter] ＜Blast Digivolve＞ (A reminder with ＜Blocker＞ (nested explanation).)", "test"));
  assert.doesNotThrow(() => validateEffectRange("［手牌］【反擊】《BLAST合體進化《「A」+「B」》》（可進化）", "test"));
  assert.doesNotThrow(() => validateEffectRange("【登場時】【進化時】【カウンター】[ターン1回]「パイシュー」（デジモン・黄・DP6000・≪ブロッカー≫≪守護≫（他の自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない））トークン1体を登場できる。", "EX12-057"));
  const inherited = "【雙方回合】無法使用效果廢除此數碼寶貝的進化元的「X抗體」。【攻擊時】此數碼寶貝，可以耗費消耗值進化為手牌中1張擁有「X抗體」特徵的數碼寶貝卡。";
  assert.throws(() => validateSourceText(`${inherited} ${inherited}`, "BT9-109/zh-Hant/inherited_effect"), /repeated effect block/);
  for (const text of [
    inherited,
    "[On Play] Draw 1. Then, draw 1.",
    "【登場時】抽1張。然後，抽1張。",
    "【進化時】《1抽》《1抽》",
    "[On Play] Draw 1. [When Attacking] Draw 1.",
  ]) assert.doesNotThrow(() => validateSourceText(text, "legitimate repetition"));
  const range = (id, start, end, section = "Main") => ({ id, section,
    text: Object.fromEntries(["en", "ja", "zh-Hant", "zh-Hans"].map(lang =>
      [lang, { field: "effect", start_byte: start, end_byte: end }])) });
  assert.throws(() => validateEffectBindings("TEST", [range("first", 0, 100), range("next", 60, 100)]), /overlapping effect ranges/);
  assert.doesNotThrow(() => validateEffectBindings("TEST", [range("first", 0, 60), range("next", 60, 100)]));
  assert.doesNotThrow(() => validateEffectBindings("TEST", [range("grant", 0, 100), range("granted", 60, 100, "Granted")]));
  const sample = new Map([["TEST", { localizations: { ja: { effect: "old" } } }]]);
  const correction = { TEST: { ja: { effect: { corpus_sha256: createHash("sha256").update("old").digest("hex"), text: "new", source_url: "https://digimoncard.com/cardlist/" } } } };
  assert.equal(sourceText(sample, {}, "TEST", "ja", "effect"), "old");
  assert.equal(sourceText(sample, correction, "TEST", "ja", "effect"), "new");
  const blank = structuredClone(correction);
  blank.TEST.ja.effect.text = "";
  assert.throws(() => sourceText(sample, blank, "TEST", "ja", "effect"), /explicit review/);
  blank.TEST.ja.effect.review = {
    reviewed_by: "self-test reviewer",
    reviewed_at: "2026-10-12",
    text_sha256: shaForTest(""),
  };
  const resolvedBlank = effectiveSource(sample, blank, [], "TEST", "ja", "effect");
  assert.equal(resolvedBlank.text, "");
  assert.equal(resolvedBlank.origin.kind, "official_correction");
  const missing = new Map([["TEST", { localizations: { ja: {} } }]]);
  assert.deepEqual(effectiveSource(missing, {}, [], "TEST", "ja", "effect"), { text: "", origin: null });
  const invalidBlank = change => {
    const invalid = structuredClone(blank);
    change(invalid.TEST.ja.effect);
    return invalid;
  };
  assert.throws(() => effectiveSource(sample, invalidBlank(value => value.corpus_sha256 = shaForTest("changed")), [], "TEST", "ja", "effect"), /corpus changed/);
  assert.throws(() => effectiveSource(sample, invalidBlank(value => delete value.text), [], "TEST", "ja", "effect"), /text missing/);
  assert.throws(() => effectiveSource(sample, invalidBlank(value => value.review.text_sha256 = shaForTest("changed")), [], "TEST", "ja", "effect"), /explicit review/);
  assert.throws(() => effectiveSource(sample, invalidBlank(value => value.translation = true), [], "TEST", "ja", "effect"), /explicit review/);
  assert.throws(() => effectiveSource(sample, invalidBlank(value => value.source_url = "https://untrusted.example/card.png"), [], "TEST", "ja", "effect"), /invalid official source URL/);
  assert.throws(() => effectRangeText(resolvedBlank.text, { start_byte: 0, end_byte: 0 }, "TEST"), /invalid range/);
  assert.equal(effectRangeText("new", { start_byte: 0, end_byte: 3 }, "TEST"), "new");
  sample.get("TEST").localizations.ja.effect = "changed";
  assert.throws(() => sourceText(sample, correction, "TEST", "ja", "effect"), /corpus changed/);
  assert.equal(printedHeading("〖登場時〗抽1張"), "〖登場時〗");
  const fields = formatEffectFields([["FIRST"], ["SECOND"]]);
  assert.equal(fields.length, 2);
  assert.ok(fields[0].includes("FIRST"));
  assert.ok(!fields[0].includes("SECOND"));
  assert.ok(fields[1].includes("SECOND"));
  assert.equal(formatEffectFields([["FIRST"]])[0], fields[0]);
  const snapshotBytes = readFileSync(new URL("../crates/engine-core/data/text-sources/reviewed-corpus/cards.jsonl", import.meta.url));
  const snapshotManifest = JSON.parse(readFileSync(new URL("../crates/engine-core/data/text-sources/reviewed-corpus/manifest.json", import.meta.url), "utf8"));
  const snapshotRows = new Map(snapshotBytes.toString("utf8").trim().split("\n").map(line => {
    const card = JSON.parse(line); return [card.card_number, card];
  }));
  const requested = Array.from({ length: 6 }, (_, index) => `P-${245 + index}`);
  const emptyCorpus = new Map();
  const supplemented = supplementReviewedCards(emptyCorpus, requested);
  assert.equal(emptyCorpus.size, 0);
  assert.notEqual(supplemented, emptyCorpus);
  assert.deepEqual([...supplemented.keys()], requested);
  assert.ok(!supplemented.has("EX13-001"));
  let supplementedFields = 0;
  for (const number of requested) {
    assert.deepEqual(supplemented.get(number), snapshotRows.get(number));
    for (const language of ["en", "ja", "zh-Hant", "zh-Hans"]) {
      for (const field of ["effect", "inherited_effect", "security_effect"]) {
        const text = snapshotRows.get(number).localizations[language][field] ?? "";
        assert.deepEqual(effectiveSource(supplemented, {}, [], number, language, field), { text, origin: null });
        assert.equal(shaForTest(text), snapshotManifest.cards.find(card => card.card_number === number).languages[language].fields_sha256[field]);
        supplementedFields++;
      }
    }
  }
  assert.equal(supplementedFields, 72);
  const existingCard = structuredClone(snapshotRows.get("P-245"));
  existingCard.localizations.ja.effect = "A newer corpus row stays authoritative.";
  const existingCorpus = new Map([["P-245", existingCard]]);
  const beforeExisting = JSON.stringify([...existingCorpus]);
  const existingSupplemented = supplementReviewedCards(existingCorpus, ["P-245", "P-246", "P-246"]);
  assert.equal(existingSupplemented.get("P-245"), existingCard);
  assert.equal(JSON.stringify([...existingCorpus]), beforeExisting);
  assert.equal(existingCorpus.size, 1);
  assert.equal(existingSupplemented.size, 2);
  const printedResult = spawnSync(process.execPath, [fileURLToPath(new URL("./text-sources.mjs", import.meta.url)),
    "--printed-corpus-stdin", "P-245", "P-246", "P-246"], { input: JSON.stringify(existingCard) + "\n", encoding: "utf8" });
  assert.equal(printedResult.status, 0, printedResult.error?.message ?? printedResult.stderr);
  const printedRows = printedResult.stdout.trim().split("\n").map(line => JSON.parse(line));
  assert.deepEqual(printedRows, [existingCard, snapshotRows.get("P-246")]);
  assert.deepEqual([...supplementReviewedCards(existingSupplemented, ["P-245", "P-246"])], [...existingSupplemented]);
  supplemented.get("P-246").localizations.ja.effect = "An isolated projection edit.";
  assert.deepEqual(supplementReviewedCards(new Map(), ["P-246"]).get("P-246"), snapshotRows.get("P-246"));
  for (const unknown of ["P-226", "UNKNOWN-SOURCE"])
    assert.throws(() => supplementReviewedCards(new Map(), [unknown]), /official card data missing/);
  const existingFixture = new Map([["TEST", { card_number: "TEST", localizations: {} }]]);
  assert.equal(supplementReviewedCards(existingFixture, ["TEST"]).get("TEST"), existingFixture.get("TEST"));
  assert.throws(() => effectiveSource(new Map(), {}, [], "UNKNOWN-SOURCE", "ja", "effect"), /official card data missing/);

  // Fresh module processes validate altered fixture bytes without editing the accepted snapshot.
  const sourceFixture = mkdtempSync(join(tmpdir(), "reviewed-card-source-"));
  try {
    for (const directory of ["tools", "crates/engine-core/data/text-sources/reviewed-corpus", "crates/engine-core/data"])
      mkdirSync(join(sourceFixture, directory), { recursive: true });
    writeFileSync(join(sourceFixture, "tools/text-sources.mjs"), readFileSync(new URL("./text-sources.mjs", import.meta.url)));
    writeFileSync(join(sourceFixture, "crates/engine-core/data/card-text-source-prints.json"), readFileSync(new URL("../crates/engine-core/data/card-text-source-prints.json", import.meta.url)));
    const rejectedSnapshot = (bytes, manifest, reason) => {
      writeFileSync(join(sourceFixture, "crates/engine-core/data/text-sources/reviewed-corpus/cards.jsonl"), bytes);
      writeFileSync(join(sourceFixture, "crates/engine-core/data/text-sources/reviewed-corpus/manifest.json"), JSON.stringify(manifest));
      const result = spawnSync(process.execPath, ["--input-type=module", "-e",
        "const source = await import(process.argv[2]); source.supplementReviewedCards(new Map(), ['P-245']);",
        "source-check", join(sourceFixture, "tools/text-sources.mjs")], { encoding: "utf8" });
      assert.equal(result.status, 1, result.error?.message ?? result.stdout);
      assert.match(result.stderr, reason);
      const printed = spawnSync(process.execPath, [join(sourceFixture, "tools/text-sources.mjs"),
        "--printed-corpus-stdin", "P-245"], { input: "", encoding: "utf8" });
      assert.equal(printed.status, 1, printed.error?.message ?? printed.stdout);
      assert.match(printed.stderr, reason);
    };
    rejectedSnapshot(Buffer.concat([snapshotBytes, Buffer.from("\n")]), snapshotManifest, /snapshot changed/);
    const changedField = structuredClone(snapshotManifest);
    changedField.cards.find(card => card.card_number === "P-245").languages.ja.fields_sha256.inherited_effect = shaForTest("changed");
    rejectedSnapshot(snapshotBytes, changedField, /snapshot field changed/);
    const duplicateBytes = Buffer.concat([snapshotBytes, Buffer.from(JSON.stringify(snapshotRows.get("P-245")) + "\n")]);
    const duplicateManifest = structuredClone(snapshotManifest);
    duplicateManifest.official_corpus_sha256 = shaForTest(duplicateBytes);
    rejectedSnapshot(duplicateBytes, duplicateManifest, /snapshot roster changed/);
    const changedLanguage = structuredClone(snapshotManifest);
    changedLanguage.cards.find(card => card.card_number === "P-245").languages.ja.available = false;
    rejectedSnapshot(snapshotBytes, changedLanguage, /snapshot language presence changed/);
  } finally {
    rmSync(sourceFixture, { recursive: true, force: true });
  }
  assert.equal(shaForTest(readFileSync(new URL("../crates/engine-core/data/text-sources/reviewed-corpus/cards.jsonl", import.meta.url))), shaForTest(snapshotBytes));
  const reviewed = reviewedSources(new Map());
  const translated = reviewed.find(r => r.number === "P-009" && r.field === "inherited_effect");
  assert.equal(translated.origin.kind, "unofficial_translation");
  assert.equal(translated.origin.reference.language, "ja");
  assert.equal(shaForTest(translated.text), translated.origin.text_sha256);
  const frozenCard = JSON.parse(readFileSync(new URL("../crates/engine-core/data/text-sources/reviewed-corpus/cards.jsonl", import.meta.url), "utf8").split("\n").find(line => line.includes('"card_number": "P-009"')));
  frozenCard.localizations["zh-Hant"] = { effect: "new official text" };
  assert.throws(() => reviewedSources(new Map([["P-009", frozenCard]])), /official target changed/);
  delete frozenCard.localizations["zh-Hant"];
  frozenCard.localizations.ja.inherited_effect += "changed";
  assert.throws(() => reviewedSources(new Map([["P-009", frozenCard]])), /translation source changed/);
  const legacyCards = new Map(readFileSync(new URL("../storage/cards.jsonl", import.meta.url), "utf8").trim().split("\n").map(line => { const card = JSON.parse(line); return [card.card_number, card]; }));
  const actualBindings = JSON.parse(readFileSync(new URL("../crates/engine-core/data/effect-text-bindings.json", import.meta.url), "utf8"));
  const borrowedBinding = actualBindings["EX5-FujitsumonToken"];
  assert.ok(borrowedBinding);
  assert.ok(borrowedBinding.effects.flatMap(effect => Object.values(effect.text)).every(range => range.source_card === "EX5-058"));
  const requestedBindings = {
    "EX5-FujitsumonToken": borrowedBinding,
    "P-245": { effects: [{ text: { ja: { field: "inherited_effect" } } }] },
  };
  const borrowedSources = bindingSourceNumbers(requestedBindings);
  assert.deepEqual(borrowedSources, ["EX5-058", "P-245"]);
  const borrowedCorpus = supplementReviewedCards(legacyCards, borrowedSources);
  assert.equal(borrowedCorpus.get("EX5-058"), legacyCards.get("EX5-058"));
  assert.deepEqual(borrowedCorpus.get("P-245"), snapshotRows.get("P-245"));
  assert.ok(!borrowedCorpus.has("EX5-FujitsumonToken"));
  for (const effect of borrowedBinding.effects) {
    for (const [language, range] of Object.entries(effect.text)) {
      const source = effectiveSource(borrowedCorpus, {}, [], range.source_card, language, range.field);
      assert.equal(source.origin, null);
      assert.ok(effectRangeText(source.text, range, `borrowed/${language}`).length > 0);
    }
  }
  const unknownBinding = { "TEST-OWNER": { effects: [{ text: { ja: { source_card: "UNKNOWN-SOURCE" } } }] } };
  assert.throws(() => supplementReviewedCards(legacyCards, bindingSourceNumbers(unknownBinding)), /official card data missing/);
  const legacyOverrides = JSON.parse(readFileSync(new URL("../crates/engine-core/data/effect-text-source-overrides.json", import.meta.url), "utf8"));
  const legacy = legacyReviewedSources(legacyCards, legacyOverrides);
  const current = applySourceOverrides(legacyCards, legacyOverrides);
  assert.ok(current.get("P-115").localizations.en.effect.includes("[Nene Amano]/[Yuu Amano]"));
  assert.ok(!current.get("P-115").localizations.en.effect.includes("[Amano]"));
  assert.ok(!current.get("P-115").localizations.en.effect.includes("[Fake Amano]"));
  assert.equal(legacyCards.get("P-115").localizations.en.effect, legacy.find(r => r.number === "P-115" && r.language === "en").corpus_text);
  assert.ok(current.get("P-099").localizations["zh-Hans"].effect.includes("名称中包含“大便兽”"));
  assert.equal(current.get("P-099").localizations["zh-Hans"].inherited_effect, legacyCards.get("P-099").localizations["zh-Hans"].inherited_effect);
  for (const change of [
    correction => correction.corpus_sha256 = shaForTest("changed"),
    correction => correction.review.text_sha256 = shaForTest("changed"),
    correction => { delete correction.review; },
  ]) {
    const invalid = structuredClone(legacyOverrides);
    change(invalid["P-115"].en.effect);
    assert.throws(() => applySourceOverrides(legacyCards, invalid), /corpus changed|independent review required|explicit review/);
  }
  assert.equal(legacy.length, Object.values(legacyOverrides).flatMap(languages => Object.values(languages)).flatMap(boxes => Object.keys(boxes)).length);
  const translations = legacy.filter(record => record.origin.kind === "unofficial_translation");
  const translatedFields = Object.entries(legacyOverrides).flatMap(([number, languages]) =>
    Object.entries(languages).flatMap(([language, boxes]) => Object.entries(boxes)
      .filter(([, correction]) => correction.translation === true)
      .map(([field]) => `${number}/${language}/${field}`))).sort();
  assert.deepEqual(translations.map(record => `${record.number}/${record.language}/${record.field}`).sort(), translatedFields);
  assert.equal(translations.filter(record => /^P-(?:07[23]|089|101|111|114|120)$/.test(record.number)).length, 10);
  assert.ok(legacy.some(record => record.number === "EX10-016" && record.origin.kind === "official_correction"));
  for (const record of translations) {
    assert.equal(record.origin.kind, "unofficial_translation");
    assert.equal(record.origin.reference.language, "ja");
    assert.equal(record.origin.text_sha256, shaForTest(record.text));
  }
  legacyOverrides["ST6-04"]["zh-Hant"].effect.text += "changed";
  assert.throws(() => legacyReviewedSources(legacyCards, legacyOverrides), /independent review required/);
  for (const number of ["BT2-104", "EX3-057"]) {
    const original = structuredClone(legacyCards.get(number));
    legacyCards.get(number).localizations.ja.effect += "changed";
    assert.throws(() => effectiveSource(legacyCards, legacyOverrides, [], number, "zh-Hant", "effect"), /independent review required/);
    legacyCards.set(number, original);
  }
  console.log("Effect-text import placement checks passed.");
  process.exit(0);
}

const root = fileURLToPath(new URL("../", import.meta.url));
const languages = ["en", "ja", "zh-Hant", "zh-Hans"];
const bindings = JSON.parse(readFileSync(`${root}crates/engine-core/data/effect-text-bindings.json`, "utf8"));
const cards = supplementReviewedCards(new Map(readFileSync(`${root}storage/cards.jsonl`, "utf8").trim().split("\n").map(line => {
  const card = JSON.parse(line);
  return [card.card_number, card];
})), bindingSourceNumbers(bindings));
const overrides = JSON.parse(readFileSync(`${root}crates/engine-core/data/effect-text-source-overrides.json`, "utf8"));
const reviewed = [...reviewedSources(cards), ...legacyReviewedSources(cards, overrides)];
const origins = {};
for (const [number, card] of cards) {
  for (const lang of Object.keys(card.localizations)) {
    for (const field of ["effect", "inherited_effect", "security_effect"]) {
      validateSourceText(sourceText(cards, overrides, number, lang, field), `${number}/${lang}/${field}`);
    }
  }
}
const check = process.argv.includes("--check");
const quote = value => JSON.stringify(value).replace(/\\u([0-9a-f]{4})/gi, "\\u{$1}");
const prompt = texts => `PromptText::new(${languages.map(lang => quote(texts[lang])).join(", ")})`;
let count = 0;
const jobs = [];
for (const [number, binding] of Object.entries(bindings)) {
  const { effects } = binding;
  validateEffectBindings(number, effects);
  const path = `${root}crates/engine-core/src/cards/${number.split("-")[0]}/${number.replaceAll("-", "_")}.rs`;
  const original = readFileSync(path, "utf8");
  if (registrationHash(original) !== binding.registration_source_sha256) throw new Error(`${number}: card implementation changed; review the effect registrations before importing`);
  const ids = new Set();
  const registrations = new Set();
  const generated = effects.map(effect => {
    if (!effect.id || ids.has(effect.id)) throw new Error(`${number}: duplicate/empty effect ID`);
    if (!["Main", "Inherited", "Security", "Link", "Granted"].includes(effect.section)) throw new Error(`${number}: invalid effect section`);
    if (!Array.isArray(effect.registrations) || (effect.registrations.length === 0 && !effect.passive?.length)) throw new Error(`${number}: registrations missing`);
    ids.add(effect.id);
    for (const index of effect.registrations) {
      if (!Number.isSafeInteger(index) || index < 0 || registrations.has(index)) throw new Error(`${number}: invalid/duplicate registration ${index}`);
      registrations.add(index);
    }
    const texts = {};
    for (const lang of languages) {
      const locator = effect.text[lang];
      const resolved = effectiveSource(cards, overrides, reviewed, locator.source_card ?? number, lang, locator.field);
      const source = resolved.text;
      if (resolved.origin) ((origins[number] ??= {})[effect.id] ??= {})[lang] = resolved.origin;
      const hash = createHash("sha256").update(source).digest("hex");
      if (hash !== locator.source_sha256) throw new Error(`${number}/${effect.id}/${lang}: official text changed; review its range before importing`);
      texts[lang] = effectRangeText(source, locator, `${number}/${effect.id}/${lang}`);
      validateEffectRange(texts[lang], `${number}/${effect.id}/${lang}`);
    }
    count++;
    const headings = Object.fromEntries(languages.map(lang => [lang, printedHeading(texts[lang])]));
    const heading = languages.some(lang => headings[lang]) ? `Some(${prompt(headings)})` : "None";
    return `EffectText { passive: &[${(effect.passive ?? []).map(([kind, index]) => `PassiveEffectRef::${kind}(${index})`).join(", ")}], id: ${quote(effect.id)}, registrations: &[${effect.registrations.join(", ")}], section: EffectSection::${effect.section}, heading: ${heading}, text: ${prompt(texts)} }`;
  });
  jobs.push({ number, path, original, generated });
}
// Format the generated fields together, preserving the rest of each card and its tests.
const fields = formatEffectFields(jobs.map(job => job.generated));
for (const [index, { number, path, original, generated }] of jobs.entries()) {
  const formattedField = fields[index].replace(/effects:$/, "");
  const replaced = replaceEffectTexts(original, generated);
  const span = effectTextSpan(replaced);
  const updated = replaced.slice(0, span[0]) + formattedField + replaced.slice(span[1]);
  if (readFileSync(path, "utf8") !== original) throw new Error(`${number}: card changed during import; retry`);
  if (!updated.includes("effect_texts:")) throw new Error(`${number}: no card effect array found`);
  if (check && original !== updated) throw new Error(`${number}: run node tools/import-effect-text.mjs`);
  if (!check && original !== updated) writeFileSync(path, updated);
}
console.log(`${check ? "Verified" : "Imported"} ${count} effects on ${Object.keys(bindings).length} cards.`);

const provenancePath = `${root}crates/engine-core/data/card-text-sources.json`;
const provenance = JSON.stringify({ fields: reviewed, effects: origins }, null, 2) + "\n";
if (check && readFileSync(provenancePath, "utf8") !== provenance) throw new Error("Text provenance changed; review and re-import");
if (!check) writeFileSync(provenancePath, provenance);
