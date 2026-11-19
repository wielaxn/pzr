#!/usr/bin/env python3
"""Checks that the code and the behaviour ledger (spec/ledger/*.tsv) tell the same story.

Rule (docs/dev/conventions.md, "Ledger tags"): the comment that carries a behaviour (a doc comment, the line above a test, the
line above the system) names its ledger row in one line, after the comment marker of the language:

    // ledger: sim.weather.front.001
    // ledger: sim.inventory.hands.001, sim.inventory.drop.001 the hand and drop rows of the probe

One or several ids, separated by spaces or commas; the first word that is no id ends the list (prose may follow).

What it checks (standard library only, no build, read-only):

  a. FAIL    a tag names an id that no ledger row has.
  b. WARN    a tag names a row that is below `implemented` (specified, source-only, unspecified, open, waived) or `spec-verified`
             (which has no engine code by definition): the code exists, the row did not move.
  c. WARN    `verified` or `implemented` rows that no tag and no parity harness folder (tools/parity/NAME) back; the default
             run prints the count per area, `--list AREA` the rows.
  d. --changed   the rows named by the tags of the files changed in the working tree (git status), for the finish step.

    python3 tools/check_ledger.py                 check, print problems, warnings and a summary; exit 1 on a problem
    python3 tools/check_ledger.py --list AREA     the unbacked verified or implemented rows of one area (`all` for every area)
    python3 tools/check_ledger.py --changed       the rows the changed files name, with their status
    python3 tools/check_ledger.py --tags          every tag as file:line id status

Scanned: crates, xtask, tools and tests (rs, wgsl, lua, py, toml, sh, c, h, dasc). Tests: python3 -m unittest tests/test_check_ledger.py
"""
import argparse
import csv
import os
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LEDGER_DIR = Path("spec") / "ledger"
PARITY_DIR = Path("tools") / "parity"
SCAN_ROOTS = ("crates", "xtask", "tools", "tests")
SCAN_EXTENSIONS = (".rs", ".wgsl", ".lua", ".py", ".toml", ".sh", ".c", ".h", ".dasc")
SKIPPED_DIRS = {"target", ".git", "__pycache__", "node_modules"}
OWN_FILES = (Path("tools") / "check_ledger.py", Path("tests") / "test_check_ledger.py")

BUILT_STATUSES = ("verified", "implemented")
COUNTED_STATUSES = ("verified", "implemented", "partial")
UNMOVED_STATUSES = ("specified", "source-only", "unspecified", "open", "waived", "spec-verified")
UNMOVED_REASON = {"spec-verified": "spec-verified has no engine code by definition"}

COMMENT_BEFORE_TAG = re.compile(r"(//|/\*|#|--|^\s*\*)")
TAG_START = re.compile(r"\bledger:\s+(?=[A-Za-z0-9_-]+\.)")
ID_WORD = re.compile(r"[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)+")
TRAILING_PUNCTUATION = ".,;"
PARITY_MENTION = re.compile(r"(?:tools/parity/|parity\.py run\s+)([a-z][a-z0-9_]*)")
HARNESS_WORD = re.compile(r"[a-z][a-z0-9_]*")


# ---------------------------------------------------------------------------------------------------------
# The ledger

class Row:
    def __init__(self, row_id, area, status, harness, notes, file):
        self.id, self.area, self.status = row_id, area, status
        self.harness, self.notes, self.file = harness, notes, file


def read_ledger(root):
    """Every row of spec/ledger/*.tsv by id."""
    rows = {}
    for path in sorted((root / LEDGER_DIR).glob("*.tsv")):
        with open(path, newline="", encoding="utf-8") as handle:
            for record in csv.DictReader(handle, delimiter="\t"):
                row_id = (record.get("id") or "").strip()
                if row_id:
                    rows[row_id] = Row(row_id, (record.get("area") or "").strip() or "other", (record.get("status") or "").strip(),
                                       record.get("harness") or "", record.get("notes") or "", path.name)
    return rows


def parity_folders(root):
    folder = root / PARITY_DIR
    return {path.name for path in folder.iterdir() if path.is_dir()} if folder.is_dir() else set()


def harness_names_of(row, folders):
    """The parity folders a row names in its harness cell (a word that is a folder, or the start of its name) or its notes (a path or a runner command)."""
    found = set()
    for word in HARNESS_WORD.findall(row.harness):
        if word in folders:
            found.add(word)
        elif "_" in word:
            found |= {folder for folder in folders if folder.startswith(word + "_")}
    found |= {name for name in PARITY_MENTION.findall(row.notes) if name in folders}
    return found


# ---------------------------------------------------------------------------------------------------------
# Tags in source

class Tag:
    def __init__(self, path, line, row_id):
        self.path, self.line, self.id = path, line, row_id

    def place(self):
        return f"{self.path}:{self.line}"


def source_files(root):
    for top in SCAN_ROOTS:
        for folder, dirs, files in os.walk(root / top):
            dirs[:] = sorted(d for d in dirs if d not in SKIPPED_DIRS)
            for name in sorted(files):
                path = Path(folder) / name
                if path.suffix in SCAN_EXTENSIONS and path.relative_to(root) not in OWN_FILES:
                    yield path


def ids_of_tag_text(text):
    """The ids at the start of the text of a tag: the first word that is no id ends the list."""
    ids = []
    for word in text.replace(",", " ").split():
        word = word.rstrip(TRAILING_PUNCTUATION)
        if not ID_WORD.fullmatch(word):
            break
        ids.append(word)
    return ids


def tags_in_text(rel, text):
    for number, line in enumerate(text.splitlines(), 1):
        found = TAG_START.search(line)
        if found and COMMENT_BEFORE_TAG.search(line[:found.start()]):
            for row_id in ids_of_tag_text(line[found.end():]):
                yield Tag(rel, number, row_id)


def tags_in_file(root, path):
    rel = path.relative_to(root).as_posix()
    yield from tags_in_text(rel, path.read_text(encoding="utf-8", errors="replace"))


def read_tags(root):
    return [tag for path in source_files(root) for tag in tags_in_file(root, path)]


# ---------------------------------------------------------------------------------------------------------
# The checks

def unknown_id_problems(tags, rows):
    return [f"{tag.place()}: the tag names `{tag.id}`, which no ledger row has" for tag in tags if tag.id not in rows]


def unmoved_row_warnings(tags, rows):
    """One warning per row below `implemented` that a tag names (code exists, the row did not move)."""
    places = defaultdict(list)
    for tag in tags:
        row = rows.get(tag.id)
        if row and row.status in UNMOVED_STATUSES:
            places[tag.id].append(tag.place())
    warnings = []
    for row_id, where in sorted(places.items()):
        row = rows[row_id]
        reason = UNMOVED_REASON.get(row.status, "the code exists, the row did not move")
        warnings.append(f"{where[0]}: `{row_id}` is `{row.status}` ({reason})" + (f" [{len(where)} tags]" if len(where) > 1 else ""))
    return warnings


def unbacked_rows(tags, rows, folders):
    """Verified or implemented rows with no tag and no parity folder behind them."""
    tagged = {tag.id for tag in tags}
    return [row for row in rows.values()
            if row.status in BUILT_STATUSES and row.id not in tagged and not harness_names_of(row, folders)]


def counts_by_area(rows, only_status=BUILT_STATUSES):
    totals = Counter(row.area for row in rows.values() if row.status in only_status)
    return totals


# ---------------------------------------------------------------------------------------------------------
# The working tree

def changed_files(root):
    """Paths (relative to the repository) that git status shows as changed, added, renamed or untracked."""
    result = subprocess.run(["git", "status", "--porcelain", "-uall"], cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        return []
    paths = []
    for line in result.stdout.splitlines():
        entry = line[3:]
        if line[:2].strip() == "D":
            continue
        paths.append(entry.split(" -> ")[-1].strip('"'))
    return paths


def tags_of_changed_files(root, paths):
    tags = []
    for rel in paths:
        path = root / rel
        in_scope = path.suffix in SCAN_EXTENSIONS and rel.split("/")[0] in SCAN_ROOTS and Path(rel) not in OWN_FILES
        if in_scope and path.is_file():
            tags.extend(tags_in_file(root, path))
    return tags


def report_changed(tags, rows, out):
    by_row = defaultdict(set)
    for tag in tags:
        by_row[tag.id].add(tag.path)
    out(f"rows named by the changed files: {len(by_row)}")
    for row_id in sorted(by_row):
        row = rows.get(row_id)
        status = row.status if row else "UNKNOWN ID"
        out(f"  {row_id}  [{status}]  {', '.join(sorted(by_row[row_id]))}")
    if by_row:
        out("move each row your change touches (docs/parity/ledger.md) and add a dated note; then python3 tools/ledger_counts.py --write")


# ---------------------------------------------------------------------------------------------------------
# Output

def print_area_table(rows, unbacked, out):
    built = counts_by_area(rows)
    missing = Counter(row.area for row in unbacked)
    out("verified or implemented rows with no tag and no parity folder behind them, by area (python3 tools/check_ledger.py --list AREA):")
    for area in sorted(missing, key=lambda a: (-missing[a], a)):
        out(f"  {area:<14} {missing[area]:>5} of {built[area]:>5}")
    out(f"  {'all':<14} {len(unbacked):>5} of {sum(built.values()):>5}")


def print_area_list(rows, unbacked, area, out):
    chosen = [row for row in unbacked if area in ("all", row.area)]
    for row in sorted(chosen, key=lambda r: (r.area, r.id)):
        out(f"{row.id}\t{row.area}\t{row.status}\t{row.file}")
    out(f"{len(chosen)} rows")


def run(root, args, out=print):
    rows = read_ledger(root)
    folders = parity_folders(root)
    if args.changed:
        tags = tags_of_changed_files(root, changed_files(root))
        report_changed(tags, rows, out)
        problems = unknown_id_problems(tags, rows)
        for problem in problems:
            out(f"PROBLEM {problem}")
        return 1 if problems else 0
    tags = read_tags(root)
    if args.tags:
        for tag in tags:
            row = rows.get(tag.id)
            out(f"{tag.place()} {tag.id} {row.status if row else 'UNKNOWN ID'}")
        return 0
    unbacked = unbacked_rows(tags, rows, folders)
    if args.list:
        print_area_list(rows, unbacked, args.list, out)
        return 0
    problems = unknown_id_problems(tags, rows)
    for problem in problems:
        out(f"PROBLEM {problem}")
    for warning in unmoved_row_warnings(tags, rows):
        out(f"WARN {warning}")
    out(f"{len(tags)} ledger tags naming {len({t.id for t in tags})} rows in {len({t.path for t in tags})} files; {len(rows)} ledger rows; "
        f"{len(problems)} problems")
    print_area_table(rows, unbacked, out)
    return 1 if problems else 0


def parse_args(argv):
    parser = argparse.ArgumentParser(description="Check the `ledger:` tags in the code against spec/ledger/*.tsv.")
    parser.add_argument("--list", metavar="AREA", help="list the unbacked verified or implemented rows of one area (or `all`)")
    parser.add_argument("--changed", action="store_true", help="the rows named by the tags of the files changed in the working tree")
    parser.add_argument("--tags", action="store_true", help="list every tag as file:line id status")
    return parser.parse_args(argv)


def main(argv=None):
    return run(ROOT, parse_args(argv))


if __name__ == "__main__":
    sys.exit(main())
