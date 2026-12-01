#!/usr/bin/env python3
"""Validate relative links in the public documentation."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP_DIRS = {
    "node_modules",
    "target",
    "dist",
    "coverage",
    ".git",
    ".scratch",
    ".opencode",
    ".gitnexus",
    ".claude",
}
LINK = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")


def markdown_files() -> list[Path]:
    files = list(ROOT.glob("*.md"))
    docs = ROOT / "docs"
    if docs.exists():
        files.extend(docs.rglob("*.md"))
    return sorted({path.resolve() for path in files})


def resolve_link(source: Path, raw: str) -> Path | None:
    target = raw.strip().split(" ", 1)[0].strip("<>")
    if not target:
        return None
    if target.startswith(("http://", "https://", "mailto:", "#")):
        return None
    target = target.split("#", 1)[0]
    if not target:
        return None
    return (source.parent / target).resolve()


def main() -> int:
    errors: list[str] = []
    for source in markdown_files():
        try:
            text = source.read_text(encoding="utf-8")
        except OSError as error:
            errors.append(f"{source}: cannot read: {error}")
            continue
        for raw in LINK.findall(text):
            path = resolve_link(source, raw)
            if path is None:
                continue
            if not path.exists():
                errors.append(f"{source.relative_to(ROOT)}: missing {raw}")
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    print("documentation links: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
