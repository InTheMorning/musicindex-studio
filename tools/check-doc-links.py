#!/usr/bin/env python3
"""Check that each relative Markdown link in docs/ and AGENTS.md names a file.

Operator choice of 2026-12-06, after commit 3a15e2a corrected 126 broken
links. Most named an ADR at its old path after the ADR moved to or from
docs/archive/adr.

Usage:
    tools/check-doc-links.py [ROOT]
"""

import pathlib
import re
import sys

LINK = re.compile(r"\]\(([^)#\s]+\.md)(#[^)]*)?\)")


def main() -> int:
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    files = sorted((root / "docs").rglob("*.md"))
    if (root / "AGENTS.md").exists():
        files.append(root / "AGENTS.md")
    broken = []
    for path in files:
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for match in LINK.finditer(line):
                target = match.group(1)
                if "://" in target:
                    continue
                if not (path.parent / target).resolve().exists():
                    broken.append(f"{path.relative_to(root)}:{number}: {target}")
    if broken:
        print("check-doc-links: these links name no file:")
        print("\n".join(f"  {line}" for line in broken))
        print(
            "Correct each path relative to the file that holds the link. An ADR "
            "that was archived is in docs/archive/adr. Find the file with "
            "'find docs -name NAME'."
        )
        return 1
    print(f"check-doc-links: {len(files)} files, no broken link.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
