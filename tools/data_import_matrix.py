#!/usr/bin/env python3
"""Import matrix of `crates/libs/data/src`: which top-level module uses which, and which edges point upward.

Reads every Rust file under crates/libs/data/src (no game files), finds `crate::<module>` paths (also inside
`use crate::{a, b::c}` groups) and prints the edges that cross a top-level module with their counts, test
files counted apart. An edge is "upward" when the module it points to sits in a crate of the planned split
(docs/design/data-split.md, section 2) that the importing module's crate may not depend on.

    python3 tools/data_import_matrix.py            # matrix and upward edges, exit 1 if any upward edge
    python3 tools/data_import_matrix.py --matrix   # only the full matrix
"""

import re
import sys
from collections import Counter
from pathlib import Path

SRC = Path(__file__).resolve().parent.parent / "crates" / "libs" / "data" / "src"

# Planned crate of each top-level module (data-split.md section 2). Anything not listed is its own name.
CORE = ["script", "xml", "hashing", "tables", "json", "text_number", "misc_formats", "profanity", "error", "test_support"]
GROUPS = {
	"core": CORE,
}
# Crates a crate may depend on besides itself and `core`.
MAY_USE = {}
GROUP_OF = {module: group for group, modules in GROUPS.items() for module in modules}

PATH = re.compile(r"\bcrate::(\{[^;]*?\}\s*;|\w+)", re.S)
NAME = re.compile(r"(?:^|[,{\s])(\w+)(?=\s*(?:::|,|\}|$))")


def top_module(path):
	first = path.relative_to(SRC).parts[0]
	return first[:-3] if first.endswith(".rs") else first


def is_test_file(path):
	rel = path.relative_to(SRC).parts
	return any(part in ("tests.rs", "tests", "testing.rs", "testing", "test_support.rs") for part in rel)


def targets(text):
	"""Top-level modules named after `crate::` in the text."""
	found = []
	for match in PATH.finditer(text):
		body = match.group(1)
		if body.startswith("{"):
			depth, names, start = 0, [], 1
			for index, char in enumerate(body):
				if char == "{":
					depth += 1
				elif char == "}":
					depth -= 1
				elif char == "," and depth == 1:
					names.append(body[start:index])
					start = index + 1
			names.append(body[start:].rstrip("}; \t\n"))
			found += [re.match(r"\s*(\w+)", name).group(1) for name in names if re.match(r"\s*(\w+)", name)]
		else:
			found.append(body)
	return found


def survey():
	edges = {}
	modules = {top_module(p) for p in SRC.rglob("*.rs")}
	for path in sorted(SRC.rglob("*.rs")):
		source = top_module(path)
		kind = "test" if is_test_file(path) else "code"
		for target in targets(path.read_text()):
			if target in modules and target != source:
				edges.setdefault((source, target), Counter())[kind] += 1
	return edges


def is_upward(source, target):
	source_group, target_group = GROUP_OF.get(source, source), GROUP_OF.get(target, target)
	if source_group == target_group or target_group == "core":
		return False
	return target_group not in MAY_USE.get(source_group, set())


def main():
	edges = survey()
	print("module -> module (code imports, test imports); UP marks an edge the split cannot keep")
	for (source, target), count in sorted(edges.items()):
		mark = "UP  " if is_upward(source, target) else "    "
		print(f"{mark}{source:20} -> {target:20} {count['code']:3} {count['test']:3}")
	if "--matrix" in sys.argv:
		return 0
	upward = [(s, t) for (s, t) in edges if is_upward(s, t)]
	print(f"\n{len(edges)} edges, {len(upward)} upward")
	for source, target in upward:
		print(f"  upward: {source} -> {target}")
	return 1 if upward else 0


if __name__ == "__main__":
	sys.exit(main())
