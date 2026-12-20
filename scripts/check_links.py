#!/usr/bin/env python3
"""Check relative Markdown links in the Sable Lab repository."""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SKIP = {".git", "target", "__pycache__"}


def main() -> int:
    files = [
        p
        for p in ROOT.rglob("*.md")
        if not any(part in SKIP for part in p.parts)
    ]
    missing = []
    total = 0
    for path in files:
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"\]\(([^)]+)\)", text):
            target = match.group(1).strip()
            if not target or "://" in target or target.startswith("#"):
                continue
            target = target.split("#", 1)[0]
            if not target:
                continue
            total += 1
            if not (path.parent / target).resolve().exists():
                missing.append((path.relative_to(ROOT), target))
    print(f"markdown files: {len(files)}; relative links: {total}; missing: {len(missing)}")
    for path, target in missing:
        print(f"MISSING {path} -> {target}")
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
