#!/usr/bin/env python3
"""Generate crates/engine-core/src/internals/display_name/generated.rs from the corpus.

    python3 tools/gen-display-names.py            # rewrite the file
    python3 tools/gen-display-names.py --stdout   # print it (what the guard compares against)

WHY THIS EXISTS. The engine compares a card's name, a trait and a 記述 token on the JAPANESE
printed string (ADR-0015), so the string a digivolution requirement or a DigiXros material slot
holds is an identifier to three of the four languages. Printing it in the pick label showed
them a word their own cards are not printed with. This table is what turns the identifier into
the wording that language's faces use.

The key is the comparison string itself (Japanese); the four cells are en / ja / zh-Hant /
zh-Hans. Sources, in the order the resolver tries them:

  name   the card whose localizations.ja.name IS the key — its four printed names.
  trait  the card faces' digi_types aligned BY POSITION across the four languages, majority
         vote per Japanese trait (the official pages mis-transcribe a cell here and there).
  token  a 記述 token is a Japanese card name or a Japanese trait, so it resolves through
         the two tables above.

A SPLIT SPELLING FOLLOWS THE REFERENCING CARD. One name can have two official spellings in a
language (ドルルモン is 多魯路獸 on BT19-033 and 多路路獸 on BT10-034), and the row above can hold
only one. So for every site that prints a key — a card file's requirement, DigiXros slot,
＜Partition＞ slot or self-naming line — and every language, this script checks the row's cell
against THAT card's own face; when the cell is not there but another official spelling of the
key is, it emits a per-card override row, and the engine prints the spelling the player is
looking at. A site whose face prints no spelling at all keeps the row's cell, and the guard asks
residue.rs to say why.

EVERY UNCERTAINTY FAILS LOUD. A key with no source, a tie the majority vote cannot break, or a
face printing two official spellings at once has to be written into residue.rs by hand with the
face each cell was read off — this script refuses to emit a table that silently drops one.
"""

import json
import os
import argparse
import subprocess
import tempfile
import sys

LANGS = ["en", "ja", "zh-Hant", "zh-Hans"]

def display_manifest(root, path):
    if path == "-":
        return json.load(sys.stdin)
    if path:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    with tempfile.TemporaryDirectory(prefix="engine-display-") as directory:
        output = os.path.join(directory, "manifest.json")
        env = dict(os.environ, ENGINE_DISPLAY_MANIFEST=output)
        subprocess.run(
            ["cargo", "test", "-p", "engine-core", "--lib", "cards::guard::export_display_manifest",
             "--", "--ignored", "--exact"],
            cwd=root, env=env, check=True, stdout=sys.stderr,
        )
        with open(output, encoding="utf-8") as handle:
            return json.load(handle)


def corpus(root):
    with open(os.path.join(root, "storage/cards.jsonl"), encoding="utf-8") as handle:
        current = subprocess.run(
            ["node", os.path.join(root, "tools/text-sources.mjs"), "--corpus-stdin"],
            stdin=handle, capture_output=True, text=True, check=True,
        )
    return [json.loads(line) for line in current.stdout.splitlines() if line.strip()]


def vote(counted, key, kind):
    """The winning row, or None when nothing won outright (the caller sends it to the residue)."""
    ranked = counted.get(key)
    if not ranked:
        return None
    ordered = sorted(ranked.items(), key=lambda kv: -kv[1])
    if len(ordered) > 1 and ordered[0][1] == ordered[1][1]:
        return None
    del kind
    return list(ordered[0][0])


def name_votes(cards):
    """Japanese printed name → the four-name rows the pool prints for it, with counts."""
    counted = {}
    for card in cards:
        loc = card.get("localizations") or {}
        row = [((loc.get(lang) or {}).get("name") or "").strip() for lang in LANGS]
        if not all(row):
            continue
        counted.setdefault(row[1], {}).setdefault(tuple(row), 0)
        counted[row[1]][tuple(row)] += 1
    return counted


def trait_votes(cards):
    """Japanese trait → the four-trait rows the pool prints for it, aligned by position."""
    counted = {}
    for card in cards:
        loc = card.get("localizations") or {}
        lists = [(loc.get(lang) or {}).get("digi_types") or [] for lang in LANGS]
        # Position is the only thing that pairs the cells, so a card whose lists disagree in
        # length pairs nothing: skip it rather than align the wrong words.
        if not lists[1] or any(len(one) != len(lists[1]) for one in lists):
            continue
        for index, japanese in enumerate(lists[1]):
            row = tuple(one[index].strip() for one in lists)
            counted.setdefault(japanese.strip(), {}).setdefault(row, 0)
            counted[japanese.strip()][row] += 1
    return counted


FACE_FIELDS = ["name", "effect", "inherited_effect", "security_effect"]

# LM-043's zh-Hans evolution sentence prints “D旅团”; its type metadata uses “D-旅团”.
# These spellings are tied to that referring face, never added to the pool's majority vote.
OWN_FACE_SPELLINGS = {
    ("EX13-065", "シスタモン ブラン", "zh-Hant"): "修女獸雪白",
    ("EX13-066", "シスタモン ノワール", "zh-Hant"): "修女獸漆黑",
    ("EX13-066", "シスタモン シエル", "zh-Hant"): "修女獸天藍",
    ("LM-043", "D-ブリガード", "zh-Hans"): "D旅团",
    ("P-203", "ジャスティモン：クリティカルアーム", "zh-Hant"): "裁決獸：致命臂",
    ("P-214", "モドキベタモン", "zh-Hant"): "擬比特獸",
}


def faces(cards, root):
    """Card number → what each language's face prints (the name and the three text boxes): the
    haystack a referencing site's cell is held to."""
    out = {}
    for card in cards:
        loc = card.get("localizations") or {}
        out[card["card_number"]] = [
            "\n".join((loc.get(lang) or {}).get(field) or "" for field in FACE_FIELDS) for lang in LANGS
        ]
    # The crawler currently drops nonnumeric evolution-circle wording. Keep independently
    # read official circle text in the same own-face oracle instead of exempting those labels.
    with open(os.path.join(root, "crates/engine-core/data/text-sources/appmon-circle-texts.json"), encoding="utf-8") as handle:
        circles = json.load(handle)["cards"]
    for circle in circles:
        face = out[circle["card"]]
        for index, lang in enumerate(LANGS):
            text = circle["texts"][lang]
            if not text.strip():
                raise SystemExit(f"{circle['card']}/{lang}: empty official circle evidence")
            face[index] += "\n" + text
    return out


def spellings(by_ja, by_trait, key, index):
    """Every official spelling of `key` in language `index`: that cell of each row the pool
    prints for it."""
    return {row[index] for table in (by_ja, by_trait) for row in table.get(key, {})}


def overrides(rows, sites, by_card, by_ja, by_trait):
    """The per-card rows: `(card, key, cells)` for each site whose card prints another official
    spelling of the key than the table's cell, the differing cells swapped for the one on that
    card's face. A site whose face prints no spelling at all is left to the table (and to the
    guard, which asks residue.rs why)."""
    for (number, key, lang), word in OWN_FACE_SPELLINGS.items():
        face = by_card.get(number)
        if (number, key) not in sites or key not in rows:
            raise SystemExit(f"{number} {key!r} [{lang}]: dead own-face spelling")
        if not face or not word or word not in face[LANGS.index(lang)]:
            raise SystemExit(f"{number} {key!r} [{lang}]: own-face spelling is not printed: {word!r}")
    out = []
    for number, key in sorted(sites):
        face, cells = by_card.get(number), rows.get(key)
        if face is None or cells is None:
            continue
        swapped, changed = list(cells), False
        for index, lang in enumerate(LANGS):
            cell = cells[index]
            pieces = cell.split("/") if index == 0 and "/" in cell else [cell]
            if all(piece in face[index] for piece in pieces):
                continue
            candidates = spellings(by_ja, by_trait, key, index)
            if extra := OWN_FACE_SPELLINGS.get((number, key, lang)):
                candidates.add(extra)
            on_face = sorted(s for s in candidates if s and s in face[index])
            if not on_face:
                continue
            if len(on_face) > 1:
                raise SystemExit(
                    f"{number} {key!r} [{lang}]: the face prints more than one official spelling "
                    f"({on_face}) — this script cannot choose; write the row into residue.rs by hand"
                )
            swapped[index], changed = on_face[0], True
        if changed:
            out.append((number, key, swapped))
    return out


HEADER = '''//! The four-language display cell of every string the engine compares — GENERATED, do not edit.
//!
//! `python3 tools/gen-display-names.py` rewrites this file from `storage/cards.jsonl` and compiled card
//! declarations; `cards::guard` holds the checked-in copy to what the generator produces today. Keys the
//! corpus cannot answer live in [`super::residue`] instead.
//!
//! Sorted by key so the lookup can bisect. Cells are `[en, ja, zh-Hant, zh-Hans]`.

// Generated: the generator decides the layout, and rustfmt reflowing it would make the guard's
// byte-for-byte comparison a comparison of two formatters.
#[rustfmt::skip]
pub(super) static GENERATED: &[(&str, [&str; 4])] = &[
'''

OVERRIDES_HEADER = '''
/// The sites whose card prints ANOTHER official spelling of the key than its row holds —
/// `(card, key, cells)`, sorted by card then key so the lookup can bisect. ドルルモン is 多魯路獸
/// on BT19-033 and 多路路獸 on BT10-034; BT10-013's DigiXros window says 「多路路獸」 because
/// BT10-013's own face does. Every cell is on that card's face in its language.
#[rustfmt::skip]
pub(super) static OVERRIDES: &[(&str, &str, [&str; 4])] = &[
'''


def render(rows, per_card):
    def cells_of(cells):
        return ", ".join(json.dumps(cell, ensure_ascii=False) for cell in cells)

    out = [HEADER]
    for key, cells in rows:
        out.append(f"    ({json.dumps(key, ensure_ascii=False)}, [{cells_of(cells)}]),\n")
    out.append("];\n")
    out.append(OVERRIDES_HEADER)
    for number, key, cells in per_card:
        out.append(f"    ({json.dumps(number)}, {json.dumps(key, ensure_ascii=False)}, [{cells_of(cells)}]),\n")
    out.append("];\n")
    return "".join(out)


def build(root, manifest):
    buckets = {kind: set() for kind in ("name", "trait", "text")}
    sites = set()
    for card, key, kind in manifest["sites"]:
        buckets[kind].add(key)
        sites.add((card, key))
    names, traits, tokens = (buckets[kind] for kind in ("name", "trait", "text"))
    cards = corpus(root)
    if len(cards) < 4000:
        raise SystemExit(f"storage/cards.jsonl parsed to only {len(cards)} cards — refusing to build a table off it")
    by_ja, by_trait = name_votes(cards), trait_votes(cards)
    by_hand = dict(manifest["residue"])
    residue = set(by_hand)

    rows, unresolved = {}, []
    for key in sorted(names):
        row = vote(by_ja, key, "name")
        if row:
            rows[key] = row
        elif key not in residue:
            unresolved.append(f"name {key!r}")
    for key in sorted(traits):
        row = vote(by_trait, key, "trait")
        if row:
            rows[key] = row
        elif key not in residue:
            unresolved.append(f"trait {key!r}")
    for key in sorted(tokens):
        # A 記述 token is a Japanese card name or a Japanese trait — Q5846 asks about the printed
        # card, and both families are printed on it.
        row = vote(by_ja, key, "token") or vote(by_trait, key, "token")
        if row:
            rows[key] = row
        elif key not in residue:
            unresolved.append(f"token {key!r}")
    if unresolved:
        raise SystemExit(
            "the corpus answers none of these, and residue.rs does not carry them either — add a row "
            "per key, quoting the face each cell was read off:\n  " + "\n  ".join(unresolved)
        )
    stale = sorted(residue & set(rows))
    if stale:
        raise SystemExit(
            "the corpus now answers these, so the hand-written row would never be read — take them "
            "out of residue.rs:\n  " + "\n  ".join(repr(key) for key in stale)
        )
    per_card = overrides({**rows, **by_hand}, sites, faces(cards, root), by_ja, by_trait)
    return render(sorted(rows.items()), per_card), len(rows), per_card


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stdout", action="store_true")
    parser.add_argument("--manifest", help="compiled display manifest, or - for stdin")
    args = parser.parse_args()
    text, count, per_card = build(root, display_manifest(root, args.manifest))
    if args.stdout:
        sys.stdout.write(text)
        return
    out = os.path.join(root, "crates/engine-core/src/internals/display_name/generated.rs")
    with open(out, "w", encoding="utf-8") as handle:
        handle.write(text)
    print(f"generated.rs: {count} row(s), {len(per_card)} override row(s)")
    for number, key, cells in per_card:
        print(f"  {number} {key}: {cells}")


if __name__ == "__main__":
    main()
