# Current card-text inputs

These files are read by the text importer, display-name generator and Rust/API
checks. Keep current values and their source qualifications; do not treat them as
build output.

- `reviewed-corpus/`: the frozen four-language corpus, its integrity manifest,
  current corrections/translations and the review records used to validate their
  values. These records have actual field-level consumers. Obsolete assignments,
  completed structured-field patches and attachment/draft fingerprints are not
  inputs. Structured fields are corrected by card-sync before persistence; the
  text importer only owns effect-text corrections.
- `appmon-circle-texts.json`: independently transcribed evolution-circle wording
  omitted by the crawler. The generator and card guards compare against these
  texts and retain their official URLs/language qualifications.
- `../effect-text-source-overrides.json`: current corrected wording, original
  corpus hashes, official source URLs and review/translation qualifications.
  Its `evidence` metadata retains descriptive source notes; it no longer requires
  historical local attachments or validates their file hashes.

Run `node tools/import-effect-text.mjs --self-test`,
`node tools/import-effect-text.mjs --check` and
`node tools/snapshot-card-text-notes.mjs`, followed by `./scripts/check.sh`.
Current corpus/wording hashes, source ranges, reviewer qualifications and
translation-source checks remain enforced.
