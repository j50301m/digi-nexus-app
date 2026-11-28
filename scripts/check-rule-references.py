"""Check citations against the adopted offline Comprehensive Rules."""

import hashlib
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(r"\d+(?:-\d+)*")
SEPARATOR = re.compile(r"[ \t]*(/|／|…|\.{3}|～|–|—|~|[ \t]+-[ \t]+|through\b|to\b|,|、|&|and\b)[ \t]*")
RANGES = {"…", "...", "～", "–", "—", "~", "-", "through", "to"}
TEXT_SUFFIXES = {".rs", ".md", ".txt", ".py", ".ts", ".tsx", ".js", ".jsx", ".mjs",
                 ".mts", ".inc", ".sh", ".toml", ".json", ".html", ".yml", ".yaml", ".css", ".tsv"}


def rule_key(value):
    return tuple(map(int, value.split("-")))


RULES = Path("docs/rules/comprehensive-rules-ja.txt")
RULES_SHA256 = "cc0b736e6aad3c987c7dd174c1bdcd84dfb6233984fd5f32206fb23b68029713"
CITATION = re.compile(r"§[ \t]*(?=-?\d)")


def official_ids(text):
    boundary = re.search(r"(?m)^更新履歴[ \t]*$", text)
    if not boundary:
        raise ValueError("Comprehensive Rules update history missing")
    body = text[:boundary.start()]
    ids = re.findall(r"(?m)(?<!\S)(\d+(?:-\d+)+)\.(?=[ \t]+[^ \t\r\n])", body)
    if not ids or len(ids) != len(set(ids)):
        raise ValueError("Official rules contain no clauses or duplicate clauses")
    chapters = {item.split("-", 1)[0] for item in ids}
    return set(ids) | chapters


def expression(text, start=0):
    match = NUMBER.match(text, start)
    if not match:
        raise ValueError("expected a rule number")
    if re.match(r"(?:-(?![^\W\d_])|\.\d)", text[match.end():]):
        raise ValueError("malformed rule number")
    previous = match[0]
    ids, end = [previous], match.end()
    while separator := SEPARATOR.match(text, end):
        cursor = separator.end()
        operator = separator[1].strip()
        explicit = re.match(r"§[ \t]*(?=-?\d)", text[cursor:])
        if explicit:
            cursor += explicit.end()
        suffix = cursor < len(text) and text[cursor] == "-"
        if suffix:
            cursor += 1
        number = NUMBER.match(text, cursor)
        if not number:
            strict_range = operator in {"…", "...", "～", "~"}
            unfinished = operator in RANGES | {"/", "／"} and not text[cursor:].strip()
            if suffix or explicit or strict_range or unfinished:
                raise ValueError("incomplete rule expression")
            break
        if re.match(r"(?:-(?![^\W\d_])|\.\d)", text[number.end():]):
            raise ValueError("malformed rule number")
        token = number[0]
        if operator in {",", "、", "&", "and"} and "-" not in token:
            break
        if suffix:
            parts = token.split("-")
            if explicit or len(parts) >= len(previous.split("-")):
                raise ValueError("ambiguous relative rule number")
            following = "-".join(previous.split("-")[:-len(parts)] + parts)
        elif "-" not in token and not explicit:
            following = "-".join(previous.split("-")[:-1] + [token])
        else:
            following = token
        if operator in RANGES:
            left, right = rule_key(previous), rule_key(following)
            if left[:-1] != right[:-1] or right[-1] < left[-1] or right[-1] - left[-1] > 2000:
                raise ValueError("range endpoints must be ascending siblings")
            prefix = previous.rsplit("-", 1)[0] + "-" if "-" in previous else ""
            ids.extend(prefix + str(n) for n in range(left[-1] + 1, right[-1] + 1))
        else:
            ids.append(following)
        previous, end = following, number.end()
    return ids, end


def repository_files(root):
    process = subprocess.run(["git", "-C", str(root), "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
                             capture_output=True, check=True,
                             env={k: v for k, v in os.environ.items() if not k.startswith("GIT_")})
    if process.stderr.strip():
        raise ValueError(process.stderr.decode())
    names = sorted(set(n.decode("utf-8") for n in process.stdout.split(b"\0") if n))
    if not names:
        raise ValueError("repository scan returned no files")
    return [root / name for name in names]


def audit(root):
    source = (root / RULES).read_bytes()
    if hashlib.sha256(source).hexdigest() != RULES_SHA256:
        raise ValueError("Official rules source changed; verify the adopted version and update its checksum")
    official = official_ids(source.decode("utf-8"))
    files, count, errors = 0, 0, []
    for path in repository_files(root):
        if path == root / RULES or not path.is_file():
            continue
        relative = path.relative_to(root)
        data = path.read_bytes()
        try:
            content = data.decode("utf-8")
        except UnicodeError:
            if path.suffix in TEXT_SUFFIXES:
                raise
            continue
        files += 1
        cursor = 0
        while match := CITATION.search(content, cursor):
            start, cursor = match.span()
            line = content.count("\n", 0, start) + 1
            count += 1
            try:
                ids, cursor = expression(content, cursor)
                missing = sorted(set(ids) - official, key=rule_key)
                if missing:
                    errors.append(f"{relative}:{line}: unknown rule {', '.join(missing)}")
            except ValueError as error:
                errors.append(f"{relative}:{line}: {error}")
    if not files or not count:
        raise ValueError("No repository citations found")
    return files, count, errors


def main():
    try:
        files, citations, errors = audit(ROOT)
    except (OSError, UnicodeError, ValueError, subprocess.CalledProcessError) as error:
        print(f"!! rule citation check failed: {error}", file=sys.stderr)
        return 2
    for error in errors:
        print(f"!! {error}", file=sys.stderr)
    print(f"   {files} text files, {citations} rule citations, {len(errors)} errors")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
