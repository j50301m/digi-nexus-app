"""Check local file/heading links in the App handbooks."""

import os
import re
import sys
import unicodedata
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent


def without_code(text: str) -> str:
    return re.sub(r"^(`{3,}|~{3,})[^\n]*\n.*?^\1\s*$", "", text, flags=re.M | re.S)


def anchors(text: str) -> set[str]:
    found = set(re.findall(r'<a\s+(?:id|name)=["\x27]([^"\x27]+)', text))
    counts: dict[str, int] = {}
    for title in re.findall(r"^#{1,6}\s+(.+?)\s*#*$", without_code(text), re.M):
        title = re.sub(r"<[^>]+>", "", title).replace("`", "").replace("*", "").lower()
        slug = "".join(c for c in title if c in "-_" or not unicodedata.category(c).startswith(("P", "S", "C")))
        slug = slug.replace(" ", "-")
        count = counts.get(slug, 0)
        counts[slug] = count + 1
        found.add(slug + (f"-{count}" if count else ""))
    return found


def documents() -> set[Path]:
    required = [ROOT / p for p in ("README.md", "docs/README.md")]
    for path in required:
        if not path.is_file():
            raise ValueError(f"required entry missing: {path.relative_to(ROOT)}")
    active = set(required)
    def unreadable(error: OSError) -> None:
        raise error
    for directory, instructions_only in (("docs", False), ("crates", True)):
        # Unlike Path.glob/rglob, walk surfaces traversal failures instead of returning no files.
        for parent, _, files in os.walk(ROOT / directory, onerror=unreadable):
            active.update(Path(parent) / name for name in files
                          if name == "README.md" or (not instructions_only and name.endswith(".md")))
    for name in ("web/README.md",):
        if (ROOT / name).is_file():
            active.add(ROOT / name)
    for name in ("CONTRIBUTING.md", "SECURITY.md"):
        if (ROOT / name).is_file():
            active.add(ROOT / name)
    return active


def check(paths: set[Path]) -> tuple[int, list[str]]:
    errors: list[str] = []
    count = 0
    for path in sorted(paths):
        text = without_code(path.read_text(encoding="utf-8"))
        destinations = re.findall(r"!?\[[^\]\n]*\]\((<[^>]+>|[^\s)]+)(?:\s+[\"'][^\n]*[\"'])?\)", text)
        destinations += re.findall(r"^ {0,3}\[(?!\^)[^\]\n]+\]:\s*(<[^>]+>|[^\s]+)", text, re.M)
        for destination in destinations:
            raw = destination.strip("<>")
            url = urlsplit(raw)
            if url.scheme or raw.startswith("//"):
                continue
            target = (path.parent / unquote(url.path)).resolve() if url.path else path
            where = str(path.relative_to(ROOT))
            if not target.exists():
                errors.append(f"{where}: missing path {raw}")
                continue
            count += 1
            if url.fragment and target.suffix == ".md" and unquote(url.fragment) not in anchors(target.read_text(encoding="utf-8")):
                errors.append(f"{where}: missing heading {raw}")
    return count, errors


def main() -> int:
    try:
        paths = documents()
        count, errors = check(paths)
    except (OSError, UnicodeError, ValueError) as error:
        print(f"!! documentation check failed: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(f"!! {error}", file=sys.stderr)
    print(f"   {len(paths)} current documents, {count} local links, {len(errors)} broken")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
