"""Check narrow acceptance scopes and select quick checks for a main push."""

import argparse
import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
FORMAL_DOCS = {
    "docs/official-terms.md",
    "docs/official-card-text-overrides.md",
}


def git(*args: str) -> bytes:
    result = subprocess.run(
        ["git", "-C", str(ROOT), *args], capture_output=True, check=True
    )
    if result.stderr.strip():
        raise ValueError(result.stderr.decode().strip())
    return result.stdout


def changed_paths(base: str | None) -> tuple[str, set[str]]:
    ref = base or git("merge-base", "HEAD", "main").decode().strip()
    commit = git("rev-parse", "--verify", f"{ref}^{{commit}}").decode().strip()
    raw = git("diff", "--name-only", "-z", "--no-renames", commit, "HEAD", "--")
    raw += git("diff", "--cached", "--name-only", "-z", "--no-renames", "--")
    raw += git("diff", "--name-only", "-z", "--no-renames", "--")
    raw += git("ls-files", "--others", "--exclude-standard", "-z")
    paths = {p.decode() for p in raw.split(b"\0") if p}
    if not paths:
        raise ValueError("no changed files; specify the actual comparison with --base")
    return commit, paths


def is_document(name: str) -> bool:
    path = PurePosixPath(name)
    if name in FORMAL_DOCS or path.suffix != ".md":
        return False
    return (
        name in {"README.md", "CONTRIBUTING.md", "SECURITY.md"}
        or name.startswith(("docs/",))
    )


def is_frontend(name: str) -> bool:
    path = PurePosixPath(name)
    # API contracts, generated/formal data and dependencies require the full gate.
    if name == "web/src/types.ts" or name.startswith("web/src/api/"):
        return False
    if name.startswith("web/src/locales/"):
        return path.suffix == ".json"
    return name.startswith("web/src/") and path.suffix in {".ts", ".tsx", ".css"}


def validate(scope: str, paths: set[str]) -> None:
    bad = sorted(p for p in paths if not is_document(p) and not (scope == "frontend" and is_frontend(p)))
    if bad:
        raise ValueError(f"{scope} scope cannot cover: " + ", ".join(bad) + "; run the full gate")
    if scope == "frontend" and not any(is_frontend(p) for p in paths):
        raise ValueError("frontend scope has no frontend change")


def ci_scope(before: str | None) -> str:
    try:
        if not before or not re.fullmatch(r"[0-9a-f]{40}", before):
            raise ValueError("missing or invalid push base")
        git("merge-base", "--is-ancestor", before, "HEAD")
        base, paths = changed_paths(before)
    except (subprocess.CalledProcessError, UnicodeError, ValueError) as error:
        print(f"   Cannot narrow CI to changed paths ({error}); running all quick checks.", file=sys.stderr)
        return "quick"

    git("diff", "--check", base, "HEAD", "--")
    if all(is_document(path) for path in paths):
        return "docs"
    if all(is_document(path) or is_frontend(path) for path in paths):
        return "frontend"
    return "quick"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--scope", choices=("docs", "frontend"))
    mode.add_argument("--ci", action="store_true")
    parser.add_argument("--base")
    args = parser.parse_args()
    try:
        if args.ci:
            print(ci_scope(args.base))
            return 0
        base, paths = changed_paths(args.base)
        validate(args.scope, paths)
        git("diff", "--check", base, "HEAD", "--")
        git("diff", "--cached", "--check", "--")
        git("diff", "--check", "--")
    except (subprocess.CalledProcessError, UnicodeError, ValueError) as error:
        print(f"!! scope preflight failed: {error}", file=sys.stderr)
        return 1
    print(f"   {args.scope} scope: {len(paths)} changed paths against {base[:12]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
