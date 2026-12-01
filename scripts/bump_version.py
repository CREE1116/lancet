#!/usr/bin/env python3
"""Set the release version everywhere it is written down.

Usage: python3 scripts/bump_version.py 0.2.9

Rewrites Cargo.toml, Cargo.lock, site/assets/playground.json, and turns the
CHANGELOG's "## Unreleased" heading into "## <version> — <today>". Then: open the
release PR, merge it, and push the tag `v<version>`; release.yml does the rest
(binaries, GitHub release, Homebrew formula, crates.io, benchmark, docs numbers).
"""

from __future__ import annotations

import datetime
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def sub(rel: str, pattern: str, repl: str, count: int = 1) -> None:
    p = ROOT / rel
    text, n = re.subn(pattern, repl, p.read_text(encoding="utf-8"), count=count, flags=re.M)
    if n == 0:
        sys.exit(f"bump_version: no match in {rel} for {pattern!r}")
    p.write_text(text, encoding="utf-8")


def main() -> None:
    if len(sys.argv) != 2 or not re.fullmatch(r"\d+\.\d+\.\d+", sys.argv[1]):
        sys.exit("usage: bump_version.py X.Y.Z")
    v = sys.argv[1]
    # CHANGELOG first: without an Unreleased section there is nothing to release.
    sub("CHANGELOG.md", r"^## Unreleased$", f"## {v} — {datetime.date.today().isoformat()}")
    sub("Cargo.toml", r'^version = "[^"]+"', f'version = "{v}"')
    sub("Cargo.lock", r'(name = "lancet"\nversion = )"[^"]+"', rf'\1"{v}"')
    sub("site/assets/playground.json", r'"version": "lancet [^"]+"', f'"version": "lancet {v}"')
    print(f"bumped to {v}")


if __name__ == "__main__":
    main()
