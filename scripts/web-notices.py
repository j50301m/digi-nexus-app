#!/usr/bin/env python3
"""Collect the locked frontend dependency notices into the production build."""

import json
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[1]


def web_notices(dist):
    notices = dist / "licenses/dependencies"
    notices.mkdir(parents=True, exist_ok=True)
    web = ROOT / "web"
    packages = json.loads((web / "package-lock.json").read_text())["packages"]
    missing = []
    inventory = []
    for locator, locked in sorted(packages.items()):
        if not locator or (
            locked.get("dev")
            and locator not in {"node_modules/vite", "node_modules/tailwindcss"}
        ):
            continue
        source = web / locator
        if not source.is_dir() and locked.get("optional"):
            continue
        info = json.loads((source / "package.json").read_text())
        if locked["version"] != info["version"]:
            raise ValueError(f"frontend dependency version mismatch: {locator}")
        inventory.append((locator, info["version"], info.get("license")))
        files = [
            path
            for path in source.iterdir()
            if path.is_file()
            and path.name.lower().startswith(
                ("license", "copying", "notice", "copyright")
            )
        ]
        if not files:
            missing.append(locator)
        for path in files:
            destination = notices / locator / path.name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, destination)
    shutil.copyfile(ROOT / "LICENSE", notices / "LICENSE")
    shutil.copyfile(ROOT / "NOTICE.md", notices / "NOTICE.md")
    (notices / "inventory.json").write_text(
        json.dumps({"packages": inventory, "missing": missing}, indent=2) + "\n"
    )
    return missing


if __name__ == "__main__":
    missing = web_notices(ROOT / "web/dist")
    if missing:
        raise SystemExit("Missing frontend notices: " + ", ".join(missing))
