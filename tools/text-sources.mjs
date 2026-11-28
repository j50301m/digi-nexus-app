import { createHash } from "node:crypto";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
export const sha = value => createHash("sha256").update(value).digest("hex");
export const canonical = value => JSON.stringify(value, (_key, item) => item && typeof item === "object" && !Array.isArray(item)
  ? Object.fromEntries(Object.keys(item).sort().map(key => [key, item[key]])) : item);
const read = path => JSON.parse(readFileSync(root + path, "utf8"));
const fields = ["effect", "inherited_effect", "security_effect"];
function verifiedFrozenCards(bytes, manifest) {
  if (sha(bytes) !== manifest.official_corpus_sha256)
    throw new Error("Reviewed card snapshot changed; independent review required");
  const rows = bytes.toString("utf8").split("\n").filter(line => line.trim()).map(line => JSON.parse(line));
  const cards = new Map(rows.map(card => [card.card_number, card]));
  const entries = new Map(manifest.cards.map(entry => [entry.card_number, entry]));
  if (cards.size !== rows.length || entries.size !== manifest.cards.length || cards.size !== entries.size
    || [...cards.keys()].some(number => !entries.has(number)))
    throw new Error("Reviewed card snapshot roster changed; independent review required");
  for (const [number, card] of cards) {
    const entry = entries.get(number);
    if (Object.keys(entry.languages).sort().join() !== ["en", "ja", "zh-Hans", "zh-Hant"].sort().join())
      throw new Error(`${number}: reviewed snapshot languages changed`);
    for (const [language, state] of Object.entries(entry.languages)) {
      const localization = card.localizations[language];
      if (Boolean(localization) !== state.available
        || Object.keys(state.fields_sha256).sort().join() !== (state.available ? [...fields].sort().join() : ""))
        throw new Error(`${number}/${language}: reviewed snapshot language presence changed`);
      for (const [field, expected] of Object.entries(state.fields_sha256)) {
        if (sha(localization?.[field] ?? "") !== expected)
          throw new Error(`${number}/${language}/${field}: reviewed snapshot field changed; independent review required`);
      }
    }
  }
  return cards;
}

export function supplementReviewedCards(cards, requestedNumbers) {
  const current = new Map(cards);
  const missing = [...new Set(requestedNumbers)].filter(number => !current.has(number));
  if (!missing.length) return current;
  const frozen = verifiedFrozenCards(readFileSync(root + "crates/engine-core/data/text-sources/reviewed-corpus/cards.jsonl"), read("crates/engine-core/data/text-sources/reviewed-corpus/manifest.json"));
  for (const number of missing) {
    const card = frozen.get(number);
    if (!card) throw new Error(`${number}: official card data missing from the reviewed snapshot`);
    current.set(number, structuredClone(card));
  }
  return current;
}

export const bindingSourceNumbers = bindings => [...new Set(Object.entries(bindings).flatMap(([number, binding]) =>
  binding.effects.flatMap(effect => Object.values(effect.text).map(range => range.source_card ?? number))))];

const printReview = read("crates/engine-core/data/card-text-source-prints.json");
if (printReview.review_status !== "reviewed" || !printReview.reviewed_by || !printReview.reviewed_at || sha(canonical(printReview.fields)) !== printReview.fields_sha256)
  throw new Error("Print source snapshots changed; independent review required");
for (const record of printReview.fields) {
  if ((record.official_prints ?? []).some(pid => record.prints[pid] == null))
    throw new Error(`${record.number}: official print needs a reviewed snapshot`);
}
function officialPrints(number, language, field) {
  return printReview.fields.find(r => r.number === number && r.language === language && r.field === field)?.official_prints ?? [];
}
function printSnapshots(number, language, field, corpus) {
  const record = printReview.fields.find(r => r.number === number && r.language === language && r.field === field);
  if (!record) return {};
  if (sha(corpus) !== record.corpus_sha256) throw new Error(`${number}/${language}/${field}: print baseline changed; review required`);
  return record.prints;
}
function reference(card, language, field, text, source_url) {
  const url = new URL(source_url);
  if (url.protocol !== "https:" || (!/^(?:[^.]+\.)?digimoncard\.(?:com|cn)$/.test(url.hostname) && url.hostname !== "digimoncard-1258002530.file.myqcloud.com"))
    throw new Error(`${card}/${language}/${field}: invalid official source URL`);
  return { card, language, field, source_url, source_sha256: sha(text) };
}

export function reviewedSources(cards) {
  const frozen = new Map(readFileSync(root + "crates/engine-core/data/text-sources/reviewed-corpus/cards.jsonl", "utf8").trim().split("\n").map(line => {
    const card = JSON.parse(line); return [card.card_number, card];
  }));
  const patches = read("crates/engine-core/data/text-sources/reviewed-corpus/authoring-overrides.json").patches;
  const reviewDocument = read("crates/engine-core/data/text-sources/reviewed-corpus/overrides-review.json");
  const reviews = reviewDocument.patches;
  const records = [];
  const push = (number, language, field, text, origin, source_language, source_corpus, localization = null) => {
    const card = frozen.get(number);
    const corpus_text = card?.localizations[language]?.[field] ?? "";
    if ((cards.get(number)?.localizations[language]?.[field] ?? corpus_text) !== corpus_text)
      throw new Error(`${number}/${language}/${field}: official target changed; review required`);
    records.push({ number, language, field, corpus_text, text, origin,
      source_language, source_corpus, localization,
      corpus_prints: printSnapshots(number, language, field, corpus_text),
      official_prints: officialPrints(number, language, field),
      source_corpus_prints: printSnapshots(number, source_language, field, source_corpus) });
  };
  for (const translation of read("crates/engine-core/data/text-sources/reviewed-corpus/translations.json")) {
    const number = translation.card_number;
    const card = cards.get(number) ?? frozen.get(number);
    if (translation.review_status !== "reviewed" || translation.review.final_value_review.value_semantic_review !== "pass" || sha(canonical(translation.localization)) !== translation.review.final_localization_sha256)
      throw new Error(`${number}: translation changed; independent review required`);
    for (const field of fields) {
      const raw = card.localizations[translation.source_language]?.[field] ?? "";
      if (sha(raw) !== translation.source_fields_sha256[field]) throw new Error(`${number}/${field}: translation source changed; review required`);
      const text = translation.localization[field];
      const origin = { kind: "unofficial_translation", reference: reference(number, translation.source_language, field, raw, translation.source_url),
        reviewed_by: translation.review.final_value_reviewer, reviewed_at: translation.review.final_value_reviewed_at, text_sha256: sha(text ?? "") };
      push(number, translation.language, field, text, text ? origin : null, translation.source_language, raw, translation.localization);
    }
  }
  for (const patch of patches) {
    if (patch.path.length !== 3 || patch.path[0] !== "localizations" || !fields.includes(patch.path[2])) continue;
    const [_, language, field] = patch.path;
    const number = patch.card_number;
    const card = cards.get(number) ?? frozen.get(number);
    const review = reviews.find(r => r.card_number === number && canonical(r.path) === canonical(patch.path));
    if (patch.review_status !== "reviewed" || review?.value_semantic_review !== "pass" || sha(canonical(patch.value)) !== review.patch_value_sha256)
      throw new Error(`${number}/${language}/${field}: correction changed; independent review required`);
    const corpus = card.localizations[language]?.[field] ?? "";
    if (corpus !== (patch.snapshot_value ?? "")) throw new Error(`${number}/${language}/${field}: corpus changed; review required`);
    const source_language = patch.source_language ?? language;
    const source_corpus = card.localizations[source_language]?.[field] ?? "";
    const source_patch = patches.find(p => p.card_number === number && canonical(p.path) === canonical(["localizations", source_language, field]));
    const effective = source_patch?.value ?? source_corpus;
    const origin = { kind: patch.origin === "unofficial_translation" ? "unofficial_translation" : "official_correction",
      reference: reference(number, source_language, field, effective, patch.sources[0]) };
    if (origin.kind === "unofficial_translation") {
      if (sha(effective) !== patch.source_effective_sha256) throw new Error(`${number}/${language}/${field}: translated correction source changed; review required`);
      Object.assign(origin, { reviewed_by: review.reviewer ?? reviewDocument.reviewer, reviewed_at: review.reviewed_at ?? reviewDocument.reviewed_at, text_sha256: sha(patch.value) });
    }
    push(number, language, field, patch.value, origin, source_language, source_corpus);
  }
  return records;
}

export function effectiveSource(cards, overrides, reviewed, number, language, field) {
  const card = cards.get(number);
  if (!card) throw new Error(`${number}: official card data missing`);
  const corpus = (card.localizations[language]?.[field] ?? "").replace(/enter(?=【)/g, "\n");
  const translated = reviewed.find(r => r.number === number && r.language === language && r.field === field);
  if (translated) return { text: translated.text ?? "", origin: translated.origin };
  const correction = overrides[number]?.[language]?.[field];
  if (!correction) return { text: corpus, origin: null };
  if (sha(corpus) !== correction.corpus_sha256) throw new Error(`${number}/${language}/${field}: corpus changed; review its official correction`);
  if (typeof correction.text !== "string") throw new Error(`${number}/${language}/${field}: correction text missing`);
  if (!correction.text.trim()) {
    const review = correction.review;
    if (correction.text !== "" || correction.translation || !review?.reviewed_by || !review.reviewed_at || review.text_sha256 !== sha(""))
      throw new Error(`${number}/${language}/${field}: empty official correction needs an explicit review`);
  }
  if (correction.review && (!correction.review.reviewed_by || !correction.review.reviewed_at || correction.review.text_sha256 !== sha(correction.text)))
    throw new Error(`${number}/${language}/${field}: correction changed; independent review required`);
  if (correction.evidence && !correction.review)
    throw new Error(`${number}/${language}/${field}: correction evidence needs an explicit review`);
  if (correction.translation) {
    const source_language = correction.source_language;
    if (!source_language || source_language === language) throw new Error(`${number}/${field}: translation needs an original language`);
    if (overrides[number]?.[source_language]?.[field]?.translation) throw new Error(`${number}/${field}: translation cannot use another translation`);
    const source = effectiveSource(cards, overrides, reviewed, number, source_language, field);
    if (source.origin?.kind === "unofficial_translation") throw new Error(`${number}/${field}: translation cannot use another translation`);
    const review = correction.review;
    if (!review?.reviewed_by || !review.reviewed_at || sha(source.text) !== review.source_sha256 || sha(correction.text) !== review.text_sha256)
      throw new Error(`${number}/${language}/${field}: translation changed; independent review required`);
    return { text: correction.text, origin: { kind: "unofficial_translation",
      reference: reference(number, source_language, field, source.text, correction.source_url),
      reviewed_by: review.reviewed_by, reviewed_at: review.reviewed_at, text_sha256: review.text_sha256 } };
  }
  return { text: correction.text, origin: { kind: "official_correction", reference: reference(number, language, field, correction.text, correction.source_url) } };
}

export function legacyReviewedSources(cards, overrides) {
  const records = [];
  for (const [number, languages] of Object.entries(overrides)) {
    for (const [language, boxes] of Object.entries(languages)) {
      for (const [field, correction] of Object.entries(boxes)) {
        const resolved = effectiveSource(cards, overrides, [], number, language, field);
        const card = cards.get(number);
        const source_language = correction.source_language ?? language;
        records.push({ number, language, field, corpus_text: card.localizations[language]?.[field] ?? "",
          corpus_prints: printSnapshots(number, language, field, card.localizations[language]?.[field] ?? ""),
          official_prints: officialPrints(number, language, field),
          source_corpus_prints: printSnapshots(number, source_language, field, card.localizations[source_language]?.[field] ?? ""),
          text: resolved.text, origin: resolved.origin, source_language,
          source_corpus: card.localizations[source_language]?.[field] ?? "", localization: null });
      }
    }
  }
  return records;
}

export function applySourceOverrides(cards, overrides) {
  const records = legacyReviewedSources(cards, overrides);
  const current = new Map([...cards].map(([number, card]) => [number, structuredClone(card)]));
  for (const { number, language, field, text } of records) {
    if (!fields.includes(field)) throw new Error(`${number}/${language}/${field}: unknown correction field`);
    const card = current.get(number);
    card.localizations[language] ??= {};
    card.localizations[language][field] = text;
  }
  return current;
}

if (process.argv[1] && existsSync(process.argv[1]) && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const mode = process.argv[2];
  if (!["--corpus-stdin", "--printed-corpus-stdin"].includes(mode))
    throw new Error("Usage: node tools/text-sources.mjs (--corpus-stdin|--printed-corpus-stdin) [card numbers] < storage/cards.jsonl");
  const rows = readFileSync(0, "utf8").split("\n").filter(line => line.trim()).map(line => JSON.parse(line));
  if (rows.some(card => !card || typeof card.card_number !== "string" || !card.card_number || !card.localizations || typeof card.localizations !== "object" || Array.isArray(card.localizations)))
    throw new Error("Invalid card corpus row");
  const corpus = new Map(rows.map(card => [card.card_number, card]));
  if (corpus.size !== rows.length) throw new Error("Duplicate card number in corpus");
  const requested = process.argv.slice(3);
  if (mode === "--corpus-stdin") requested.push(...bindingSourceNumbers(read("crates/engine-core/data/effect-text-bindings.json")));
  const cards = supplementReviewedCards(corpus, requested);
  const output = mode === "--printed-corpus-stdin" ? cards
    : applySourceOverrides(cards, read("crates/engine-core/data/effect-text-source-overrides.json"));
  process.stdout.write([...output.values()].map(card => JSON.stringify(card)).join("\n") + "\n");
}
