#!/usr/bin/env python3
"""Require execution coverage for every registered handler, field, effect box and persistent.

Usage: engine-coverage.py <trace-file> [--census]
A census reports missing coverage without acting as acceptance. Normal runs have no exemptions.
"""

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CARDS = ROOT / "crates/engine-core/src/cards"

def card_paths() -> dict[str, Path]:
    """File existence only; semantics come from the compiled registry."""
    return {p.stem.replace("_", "-"): p for p in CARDS.rglob("*.rs")
            if p.stem[:1].isupper()}


def traced_sources(
    trace: Path,
) -> tuple[set[str], set[str], set[str], set[str], dict[str, str], dict[str, list[str]], int]:
    """(handler-dim cards, field-dim cards, mod-dim cards, covered boxes, box universe, registry,
    line count).

    The source key identifies a card and its box: `#3` is `effects[3]`,
    `#d0` is the first dual Option effect and `#kw` is engine keyword work.
    `UNIV` records the box population. `REG` lists all cards, including
    those without boxes. Registry membership alone does not count as coverage.

    `MOD` records carry `card#p<index>` for the contributing persistent entry in a committed
    run. They cover that box, but never vouch for handlers or sibling persistent entries.
    """
    sources: set[str] = set()
    fields: set[str] = set()
    mods: set[str] = set()
    boxes: set[str] = set()
    universe: dict[str, str] = {}
    registry: dict[str, list[str]] = {}
    threads: set[str] = set()
    lines = 0
    with trace.open(encoding="utf-8", errors="replace") as fh:
        for line in fh:
            cols = line.split("\t")
            if len(cols) < 5:
                continue
            lines += 1
            threads.add(cols[0])
            kind, src = cols[2], cols[3]
            if src == "-":
                continue
            if kind == "UNIV":
                universe[src] = cols[4].strip()
            elif kind == "REG":
                try:
                    capabilities = json.loads(cols[4])
                except (ValueError, IndexError):
                    sys.exit(f"!! invalid REG capabilities for {src}")
                if (not isinstance(capabilities, list)
                        or not all(isinstance(c, str) and c for c in capabilities)
                        or len(set(capabilities)) != len(capabilities)):
                    sys.exit(f"!! invalid REG capabilities for {src}")
                if src in registry and registry[src] != capabilities:
                    sys.exit(f"!! conflicting REG capabilities for {src}")
                registry[src] = capabilities
            elif kind == "FLD":
                fields.add(src)
            elif kind == "MOD":
                mods.add(src)
                boxes.add(src)
            else:
                card, _, box = src.partition("#")
                if box != "kw":
                    sources.add(card)
                if box and box != "kw":
                    boxes.add(src)
    if lines == 0:
        sys.exit(f"!! {trace} has no parsable records — the gate would pass without looking")
    # libtest names each thread after the test it runs, but `--test-threads=1` runs everything on
    # `main`. Attribution to a test would silently become attribution to nothing.
    if threads <= {"main", "?"}:
        sys.exit("!! trace has no per-test thread names (single-threaded run?) — refusing to judge")
    if not universe:
        sys.exit("!! trace has no UNIV records — run the full suite (dump_box_universe emits the"
                 " box population); a box gate with no population would pass without looking")
    if not registry:
        sys.exit("!! trace has no REG records — dump_box_universe emits one per printed card"
                 " (box-less ones included); a stray check with no registry population would"
                 " pass without looking")
    if universe and not boxes:
        sys.exit("!! UNIV records exist but not one box was ever exercised — the THREADING is"
                 " dead across the board, not the tests. An instrument this broken must fail loud,"
                 " not read as \"coverage 0\"")
    if not mods:
        sys.exit("!! not one MOD record in the whole trace — the PersistentScan instrument is"
                 " dead, not the tests (hundreds of Engine-driven tests fold a contributing"
                 " persistent). An instrument this broken must fail loud, not read as"
                 " \"coverage 0\"")
    return sources, fields, mods, boxes, universe, registry, lines


def judge(scope: dict[str, Path], sources: set[str], fix: str,
          universe: set[str]) -> tuple[bool, list[str]]:
    uncovered = sorted(set(scope) - sources)
    strays = sorted((sources & universe) - set(scope))
    print(f"   {len(scope) - len(uncovered)} of {len(scope)} exercised, {len(uncovered)} missing")
    for number in uncovered:
        print(f"!! uncovered {number}: {fix}", file=sys.stderr)
    for number in strays:
        print(f"!! {number} produced records but is outside this dimension", file=sys.stderr)
    return bool(uncovered or strays), uncovered


def require_coverage(uncovered: list[str], what: str, detail) -> bool:
    for key in uncovered:
        print(f"!! uncovered {what}: {key} ({detail(key)})", file=sys.stderr)
    return bool(uncovered)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", type=Path)
    parser.add_argument("--census", action="store_true", help="report only; not acceptance")
    args = parser.parse_args()
    trace = args.trace
    if not trace.is_file():
        sys.exit(f"!! no trace file at {trace!r} — run the suite with DTCG_TRACE=<path> first")
    census = args.census

    (handler_sources, field_sources, mod_sources, boxes, box_universe, registry,
     lines) = traced_sources(trace)
    paths = card_paths()
    universe = set(paths)
    if set(registry) != universe:
        sys.exit(f"!! REG population differs from card files: missing {sorted(universe - registry.keys())},"
                 f" unknown {sorted(registry.keys() - universe)}")
    cards = {n: paths[n] for n, caps in registry.items() if "handler" in caps}
    fields = {n: (paths[n], [c for c in caps if c != "handler"])
              for n, caps in registry.items() if any(c != "handler" for c in caps)}
    if not cards or not fields:
        sys.exit("!! REG has no handler or field population — refusing to judge")

    print(f"   {lines} traced records")
    print(f"── handler dimension ({len(cards)} cards with a run handler)")
    handler_fail, handler_uncovered = judge(
        cards, handler_sources,
        "Route the test through `Engine` so the effect actually executes",
        universe,
    )
    print(f"── field dimension ({len(fields)} cards with an engine-read field)")
    field_fail, field_uncovered = judge(
        {n: p for n, (p, _) in fields.items()}, field_sources,
        "Drive the field to the point where it CHANGES something — pay the cost, complete the"
        " digivolution, make the lock bite",
        universe,
    )

    box_cards = {k.partition("#")[0] for k in box_universe}
    box_covered = boxes & box_universe.keys()
    box_uncovered = sorted(k for k in box_universe if k not in boxes)
    # Keyword-only cards still belong to the registry, but have no numbered effect box.
    box_strays = sorted(k for k in boxes if k.partition("#")[0] in registry and k not in box_universe)
    print(f"── box dimension ({len(box_universe)} printed boxes across {len(box_cards)} cards,"
          f" registry-dumped)")
    print(f"   {len(box_covered)} of {len(box_universe)} exercised")
    box_fail = False
    if box_strays:
        box_fail = True
        print(f"\n!! {len(box_strays)} records name a box the registry does not have — the"
              f" THREADING is wrong (an index into the wrong slice, or off the end), not the"
              f" tests. Fix the construction site:", file=sys.stderr)
        for key in box_strays:
            print(f"   {key}", file=sys.stderr)
    box_fail |= require_coverage(box_uncovered, "box", lambda k: box_universe[k])

    persistents = {k: v for k, v in box_universe.items() if k.partition("#")[2].startswith("p")}
    if not persistents:
        sys.exit("!! no persistent entries in UNIV — the mod gate would look at nothing")
    mod_uncovered = sorted(k for k in persistents if k not in mod_sources)
    mod_strays = sorted(k for k in mod_sources
                        if k.partition("#")[0] in registry and k not in persistents)
    print(f"── mod dimension ({len(persistents)} persistent entries)")
    print(f"   {len(persistents) - len(mod_uncovered)} of {len(persistents)} exercised")
    mod_fail = bool(mod_strays)
    if mod_strays:
        print("!! MOD records name entries absent from the persistent universe:", file=sys.stderr)
        for key in mod_strays:
            print(f"   {key}", file=sys.stderr)
    mod_fail |= require_coverage(mod_uncovered, "persistent", lambda k: persistents[k])

    if census:
        print("REPORT ONLY: census output is not acceptance")
        for number in handler_uncovered:
            print(f"handler\t{number}\t{cards[number].relative_to(ROOT)}")
        for number in field_uncovered:
            path, found = fields[number]
            print(f"field\t{number}\t{path.relative_to(ROOT)}\t{','.join(found)}")
        for key in box_uncovered:
            print(f"box\t{key}\t{box_universe[key]}")
        for number in mod_uncovered:
            print(f"mod\t{number}\t{persistents[number]}")
        return 0
    return 1 if handler_fail or field_fail or box_fail or mod_fail else 0


if __name__ == "__main__":
    sys.exit(main())
