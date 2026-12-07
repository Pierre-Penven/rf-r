#!/usr/bin/env python3
"""Report public functions, structs, enums and traits without a doc-test example.

Every public item must carry a fenced code block in its `///` docs, so that
`cargo test` runs an example of it. Test modules (`#[cfg(test)]` at the top
level of a file) are skipped.
"""

import re
import sys
from pathlib import Path

PUBLIC_ITEM = re.compile(r"^\s*pub (?:const )?(?:fn|struct|enum|trait) (\w+)")
TEST_MODULE = re.compile(r"^#\[cfg\(test\)\]")
DOC_OR_ATTRIBUTE = re.compile(r"^\s*(?:///|#\[)")


def has_example(lines: list[str], item_index: int) -> bool:
    """Tell whether the doc block right above `lines[item_index]` holds a code fence."""
    index = item_index - 1
    while index >= 0 and DOC_OR_ATTRIBUTE.match(lines[index]):
        if "```" in lines[index]:
            return True
        index -= 1
    return False


def missing_examples(source: Path) -> list[str]:
    """List `file:line: item` for each public item of `source` without an example."""
    missing = []
    lines = source.read_text(encoding="utf-8").splitlines()
    for index, line in enumerate(lines):
        if TEST_MODULE.match(line):
            break
        item = PUBLIC_ITEM.match(line)
        if item and not has_example(lines, index):
            missing.append(f"{source}:{index + 1}: {item.group(1)}")
    return missing


def main(root: Path) -> int:
    missing = [entry for source in sorted(root.rglob("*.rs")) for entry in missing_examples(source)]
    for entry in missing:
        print(f"MISSING doc example: {entry}", file=sys.stderr)
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1] if len(sys.argv) > 1 else "src")))
