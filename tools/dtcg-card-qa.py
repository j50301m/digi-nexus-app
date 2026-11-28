#!/usr/bin/env python3
"""dtcg-card-qa — print a Digimon card's OFFICIAL effect text + official Q&A (rulings).

A `.claude`-only authoring aid (NOT part of the shipped project): when implementing a card in
`crates/engine-core/src/cards/`, run this to read the official wording and the official Q&A so
the engine handler matches the real ruling instead of a guess.

Source: the EN official site `world.digimoncard.com`. Its card-list page per set embeds, for each
card, a `popupCol` block with the effect text AND a `cardFaqList` of official Q&A. We fetch the
card's set page (cached on disk), find its `popupCol` by `id=<cardno>`, and print effect + Q&A.

Usage:
    tools/dtcg-card-qa.py ST7-02              # one card
    tools/dtcg-card-qa.py ST7-02 BT3-014      # several
    tools/dtcg-card-qa.py ST7                 # every card in a set
    tools/dtcg-card-qa.py --refresh ST7-02    # ignore cache (force re-fetch)
    tools/dtcg-card-qa.py --qa-only ST7-02    # print only cards that HAVE Q&A

Stdlib only (urllib/re/html) — no install needed. Cache: tools/.cache/dcg/.
"""
from __future__ import annotations

import argparse
import html
import os
import re
import sys
import time
import urllib.request

BASE = "https://world.digimoncard.com"
UA = "Mozilla/5.0 (dtcg-card-qa; engine-authoring aid)"
CACHE_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), ".cache", "dtcg")
CACHE_TTL = 7 * 24 * 3600  # re-fetch a cached page after a week


# ── fetch + cache ─────────────────────────────────────────────────────────────
def _get(url: str, cache_name: str, refresh: bool) -> str:
    os.makedirs(CACHE_DIR, exist_ok=True)
    path = os.path.join(CACHE_DIR, cache_name)
    if not refresh and os.path.exists(path) and (time.time() - os.path.getmtime(path)) < CACHE_TTL:
        with open(path, encoding="utf-8") as f:
            return f.read()
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=30) as resp:  # noqa: S310 (trusted official site)
        body = resp.read().decode("utf-8", "replace")
    with open(path, "w", encoding="utf-8") as f:
        f.write(body)
    return body


# ── set code ↔ category id ────────────────────────────────────────────────────
def _norm_set(code: str) -> str:
    """Canonicalise a set code so card prefixes and the site's bracket codes compare equal:
    'ST-7' → 'ST7', 'BT07' → 'BT7', 'ST17' → 'ST17'. Returns '' if it isn't a plain set code."""
    m = re.match(r"^([A-Za-z]+)[-]?0*([0-9]+)$", code.strip())
    return f"{m.group(1).upper()}{int(m.group(2))}" if m else ""


def category_map(refresh: bool) -> dict[str, str]:
    """{normalised-set-code: category-id} parsed from the search page's <option> list."""
    page = _get(f"{BASE}/cards/index.php?search=true", "search.html", refresh)
    out: dict[str, str] = {}
    for value, label in re.findall(r'<option value="(\d+)"[^>]*>([^<]*)</option>', page):
        for bracket in re.findall(r"\[([^\]]+)\]", label):
            key = _norm_set(bracket)
            # First match wins → the dedicated single-set category (e.g. [BT07]) over a
            # multi-set reprint category (e.g. [BT01-03], which doesn't normalise to a card prefix).
            if key and key not in out:
                out[key] = value
    return out


def set_of(cardno: str) -> str:
    """'ST7-02' → 'ST7' (the part before the dash)."""
    return cardno.split("-", 1)[0]


# ── HTML helpers ──────────────────────────────────────────────────────────────
def _text(fragment: str) -> str:
    """Strip tags (→ readable text), decode entities, collapse whitespace."""
    s = re.sub(r"(?i)<br\s*/?>", "\n", fragment)
    # The FAQ text writes keywords as bare ASCII angle brackets (`<Digi-Burst 2>`), which the tag
    # stripper below eats — silently turning "Trashing by <Digi-Burst> is also trashing by an
    # effect" into a sentence with the ruling's subject missing. Effect text uses fullwidth ＜＞ and
    # was never affected, so this only ever bit the Q&A. Real tags here are lowercase or carry
    # attributes; a keyword starts uppercase and has no `=`.
    s = re.sub(r"<([A-Z][^<>=]*)>", r"＜\1＞", s)
    s = re.sub(r"<[^>]+>", "", s)
    s = html.unescape(s)
    s = re.sub(r"[ \t]+", " ", s)
    return "\n".join(line.strip() for line in s.splitlines()).strip()


def _popup_block(set_html: str, cardno: str) -> str | None:
    """The `<div class="popupCol" id="CARDNO">…</div>` block (up to the next popupCol or end)."""
    start = set_html.find(f'<div class="popupCol" id="{cardno}"')
    if start == -1:
        return None
    nxt = set_html.find('<div class="popupCol"', start + 1)
    return set_html[start : (nxt if nxt != -1 else len(set_html))]


def _info_pairs(block: str) -> list[tuple[str, str]]:
    """Top-level dt(label)/dd(value) info rows (Color, Cost, DP, Digivolve Cost, Form, …)."""
    pairs = re.findall(
        r'<dt class="cardInfoTit"[^>]*>(.*?)</dt>\s*<dd class="cardInfoData[^"]*"[^>]*>(.*?)</dd>',
        block,
        re.S,
    )
    return [(_text(k), _text(v)) for k, v in pairs]


def _effects(block: str) -> list[tuple[str, str]]:
    """Effect sections: each (label, text) from the small info boxes ([Effect], [Inherited
    Effect], [Security], …)."""
    out = []
    for k, v in re.findall(
        r'<dt class="cardInfoTitSmall"[^>]*>(.*?)</dt>\s*<dd class="cardInfoData"[^>]*>(.*?)</dd>',
        block,
        re.S,
    ):
        out.append((_text(k), _text(v)))
    return out


def _faqs(block: str) -> list[tuple[str, str, str, str]]:
    """Official Q&A items: (num, date, question, answer).

    Items are split on the OPENING `<li class="cardFaqListItem">` tags, not on `</li>`. An answer
    that cites other cards carries a "Related Cards" `<ul>` INSIDE its own `<dd>`, so a non-greedy
    `</li>` ends the item at the first nested `<li>` — before the answer's `</dd>`. The answer regex
    then found nothing and the tool printed a BLANK answer, which reads exactly like "the official
    site published no answer". The rulings that suffered were the ones naming another card, i.e. the
    interaction rulings this tool exists to surface (Q5586 was blank for that reason).
    """
    starts = [m.end() for m in re.finditer(r'<li class="cardFaqListItem">', block)]
    bounds = [m.start() for m in re.finditer(r'<li class="cardFaqListItem">', block)][1:] + [
        len(block)
    ]
    out = []
    for start, end in zip(starts, bounds):
        it = block[start:end]
        num = re.search(r'class="cardFaqNum"[^>]*>(.*?)</p>', it, re.S)
        date = re.search(r'class="cardFaqDate"[^>]*>(.*?)</p>', it, re.S)
        q = re.search(r'class="cardFaqQuestion"[^>]*>(.*?)</dt>', it, re.S)
        a = re.search(r'class="cardFaqAnswer"[^>]*>(.*?)</dd>', it, re.S)
        # An answer's own `<dd>` may wrap a "Related Cards" box; keep only the prose before it.
        answer = _text(re.split(r'<div class="relatedBox"', a.group(1), 1)[0]) if a else ""
        out.append(
            (
                _text(num.group(1)) if num else "?",
                _text(date.group(1)) if date else "",
                _text(q.group(1)) if q else "",
                answer,
            )
        )
    return out


# ── render ────────────────────────────────────────────────────────────────────
def render_card(block: str, cardno: str) -> str:
    name = re.search(r'<div class="cardTitle"[^>]*>(.*?)</div>', block, re.S)
    name = _text(name.group(1)) if name else ""
    pairs = _info_pairs(block)
    # "Notes" is just the set name + CARD LIST/PRODUCTS link buttons — noise for authoring.
    meta = " · ".join(f"{k}: {v}" for k, v in pairs if v and k.lower() != "notes")
    lines = [f"═══ {cardno} · {name} ═══"]
    if meta:
        lines.append(meta)
    for label, txt in _effects(block):
        lines.append(f"\n{label}\n  " + txt.replace("\n", "\n  "))
    faqs = _faqs(block)
    if faqs:
        lines.append(f"\n── Official Q&A ({len(faqs)}) ──")
        for num, date, q, a in faqs:
            lines.append(f"\n[{num}] {date}")
            lines.append("  Q: " + q.replace("\n", "\n     "))
            lines.append("  A: " + a.replace("\n", "\n     "))
    else:
        lines.append("\n(no official Q&A for this card)")
    return "\n".join(lines)


def all_cardnos(set_html: str) -> list[str]:
    return re.findall(r'<div class="popupCol" id="([^"]+)"', set_html)


def main() -> int:
    ap = argparse.ArgumentParser(description="Official Digimon card effect + Q&A lookup")
    ap.add_argument("cards", nargs="+", help="card numbers (ST7-02) or set codes (ST7)")
    ap.add_argument("--refresh", action="store_true", help="ignore the disk cache")
    ap.add_argument("--qa-only", action="store_true", help="only show cards that have Q&A")
    args = ap.parse_args()

    try:
        catmap = category_map(args.refresh)
    except Exception as e:  # noqa: BLE001
        print(f"error: could not load the set list from {BASE}: {e}", file=sys.stderr)
        return 2

    # Group requested items by set so each set page is fetched once.
    targets: list[tuple[str, str | None]] = []  # (set_code, cardno or None=whole set)
    for item in args.cards:
        item = item.strip().upper()
        if "-" in item:
            targets.append((set_of(item), item))
        else:
            targets.append((item, None))

    rc = 0
    for set_code, cardno in targets:
        if cardno:
            # Individual card: the exact `card_no=` lookup works for EVERY set (incl. BT1-3,
            # which have no dedicated category), and the response is just that one card.
            try:
                page = _get(
                    f"{BASE}/cards/index.php?search=true&card_no={cardno}",
                    f"card-{cardno}.html",
                    args.refresh,
                )
            except Exception as e:  # noqa: BLE001
                print(f"error: fetch failed for {cardno}: {e}", file=sys.stderr)
                rc = 1
                continue
            block = _popup_block(page, cardno)
            if block is None:
                print(f"error: card {cardno} not found on {BASE}", file=sys.stderr)
                rc = 1
                continue
            if args.qa_only and not _faqs(block):
                continue
            print(render_card(block, cardno))
            print()
            continue
        # Whole-set convenience: needs a dedicated category (BT1-3 have none — list cards instead).
        cat = catmap.get(_norm_set(set_code))
        if not cat:
            print(
                f"error: set '{set_code}' has no dedicated category on {BASE} "
                f"(common for BT1-3 / promos) — pass individual card numbers instead",
                file=sys.stderr,
            )
            rc = 1
            continue
        try:
            set_html = _get(
                f"{BASE}/cards/index.php?search=true&category={cat}", f"{cat}.html", args.refresh
            )
        except Exception as e:  # noqa: BLE001
            print(f"error: fetch failed for set {set_code} (category {cat}): {e}", file=sys.stderr)
            rc = 1
            continue
        for cno in all_cardnos(set_html):
            block = _popup_block(set_html, cno)
            if block is None:
                continue
            if args.qa_only and not _faqs(block):
                continue
            print(render_card(block, cno))
            print()
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
