#!/usr/bin/env python3
"""Gate 18: design pages stay true to the tree.

Checks, in order:
  1. every page in docs/subsystems/ is listed in its README index;
  2. every page carries the six required sections;
  3. every repository path a page names inside backticks exists;
  4. every unit under crates/, plugins/, apps/ and packages/ is owned by a page.

A page that outlives the code it describes is the failure this gate exists for.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "docs" / "subsystems"
INDEX = PAGES / "README.md"
ROOTS = ("crates", "plugins", "apps", "packages", "scripts", "tests", "schema", "assets", "docs", ".github")
SECTIONS = (
    "## Responsibilities",
    "## Boundaries",
    "## Source map",
    "## Invariants",
    "## Verification",
    "## Change log",
)
PATH_TOKEN = re.compile(r"`([A-Za-z0-9_.\-/]+)`")


def fail(message: str) -> None:
    print(f"gate 18: {message}", file=sys.stderr)
    sys.exit(1)


def main() -> None:
    if not INDEX.is_file():
        fail("docs/subsystems/README.md is missing")

    pages = sorted(p for p in PAGES.glob("*.md") if p.name != "README.md")
    if not pages:
        fail("no design pages found")

    index_text = INDEX.read_text(encoding="utf-8")
    indexed = set(re.findall(r"\]\(([A-Za-z0-9_.\-]+\.md)\)", index_text))

    bodies: dict[str, str] = {}
    problems: list[str] = []

    for page in pages:
        text = page.read_text(encoding="utf-8")
        bodies[page.name] = text
        if page.name not in indexed:
            problems.append(f"{page.name} is not listed in docs/subsystems/README.md")
        for section in SECTIONS:
            if section not in text:
                problems.append(f"{page.name} is missing the section {section!r}")

    for name in sorted(indexed - {p.name for p in pages}):
        problems.append(f"README.md links {name}, which does not exist")

    referenced = "\n".join(bodies.values())
    for page in pages:
        for token in set(PATH_TOKEN.findall(bodies[page.name])):
            # A bare file name (plugins.toml, gates.sh) is not a repository path.
            if "/" not in token or not token.startswith(ROOTS):
                continue
            token = token.rstrip("/")
            if not (ROOT / token).exists():
                problems.append(f"{page.name} points at a missing path: {token}")

    for group in ("crates", "plugins", "apps", "packages"):
        base = ROOT / group
        if not base.is_dir():
            continue
        for unit in sorted(p for p in base.iterdir() if p.is_dir()):
            rel = f"{group}/{unit.name}"
            if rel not in referenced:
                problems.append(f"{rel} has no design page (add it to the index and a page)")

    if problems:
        for problem in problems:
            print(f"gate 18: {problem}", file=sys.stderr)
        sys.exit(1)

    print(f"gate 18: ok ({len(pages)} design pages, all paths and units covered)")


if __name__ == "__main__":
    main()
