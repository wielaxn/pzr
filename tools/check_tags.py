#!/usr/bin/env python3
"""Checks the `pzr:` tags that mark where our code differs from the original, and the registries behind them.

Rule (docs/dev/conventions.md, "Tags for non-vanilla changes"): any change that is not vanilla behaviour, even an
optimization, carries a one-line comment tag and a registry row. One grep lists them all: grep -rn 'pzr:' crates

Grammar, one comment line, after the comment marker of the language (// /* # --):

    pzr:fix   Q### text                  a fix of an original defect; the row (docs/parity/fixes.md) names the switch
    pzr:quirk Q### faithful.x.y text     a deliberate copy of an original quirk on top of a correct core; names the leaf namespace
    pzr:opt   D### text (proof)          an optimization with identical results; ends with the harness or test that proves it
    pzr:dev   D### text                  an implementation difference with an observable effect, even a small one
    pzr:ext   D### text                  an extension beyond the original, off in the faithful profile (a Q### row is also allowed)

A D### row lives in docs/parity/deviations.md. A tag states behaviour and reason in plain words and never names the
original's code: the words are run through tools/spec_names.py and a class B name fails.
The older family `pzr: text; patch NNNN` inside the LuaJIT patch series (space after the colon) is only counted.

    python3 tools/check_tags.py             check, print problems and a summary; exit 1 on a problem
    python3 tools/check_tags.py --list      every tag as file:line kind id
    python3 tools/check_tags.py --todo      the retro-tag worklist: rows whose code has no tag yet, with their paths

Scanned: crates, xtask and tools (rs, wgsl, lua, py, toml, sh, c, h, dasc). Tests: python3 -m unittest tests/test_check_tags.py
Standard library only.
"""
import argparse
import os
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import spec_names  # noqa: E402  (the class B names rule is reused, not copied)

ROOT = spec_names.ROOT
FIXES_FILE = Path("docs") / "parity" / "fixes.md"
DEVIATIONS_FILE = Path("docs") / "parity" / "deviations.md"
SCAN_ROOTS = ("crates", "xtask", "tools")
SCAN_EXTENSIONS = (".rs", ".wgsl", ".lua", ".py", ".toml", ".sh", ".c", ".h", ".dasc")
SKIPPED_DIRS = {"target", ".git", "__pycache__", "node_modules"}
OWN_FILE = Path("tools") / "check_tags.py"
PATCH_DIR = Path("crates") / "libs" / "lua" / "luajit-patches"

# What each kind may point at: Q rows live in fixes.md, D rows in deviations.md.
KIND_ID_PREFIXES = {"fix": "Q", "quirk": "Q", "opt": "D", "dev": "D", "ext": "QD"}
D_KINDS = ("opt", "dev", "ext")
D_STATUSES = ("active", "planned", "closed")
D_CODE_TAG_STATES = ("untagged", "partial", "tagged", "none")
MIN_TEXT_WORDS = 4

COMMENT_BEFORE_TAG = re.compile(r"(//|/\*|#|--|^\s*\*)")
TAG_START = re.compile(r"pzr:(?=[a-z])")
TAG = re.compile(r"pzr:(?P<kind>[a-z]+)(?:\s+(?P<id>[A-Z]\d{3,4}))?(?:\s+(?P<text>.*))?$")
NAMESPACE = re.compile(r"faithful(?:\.[a-z][a-z0-9_-]*)*$")
PROOF_AT_END = re.compile(r"\([^()]+\)\.?$")
PATH_IN_CELL = re.compile(r"`([^`]+)`")
ROW_ID = re.compile(r"[QD]\d{3,4}$")
PATCH_MARK = re.compile(r"^\+.*pzr:", re.M)

NEEDS_TAG_STATUS_WORDS = ("fixed", "built", "implemented", "introduced", "deviation", "corrected", "fix")


# ---------------------------------------------------------------------------------------------------------
# Tags in source

class Tag:
    def __init__(self, path, line, kind, row_id, text):
        self.path, self.line, self.kind, self.id, self.text = path, line, kind, row_id, text

    def place(self):
        return f"{self.path}:{self.line}"


def source_files(root):
    for top in SCAN_ROOTS:
        for folder, dirs, files in os.walk(root / top):
            dirs[:] = sorted(d for d in dirs if d not in SKIPPED_DIRS)
            for name in sorted(files):
                path = Path(folder) / name
                if path.suffix in SCAN_EXTENSIONS and path.relative_to(root) != OWN_FILE:
                    yield path


def tag_text_of(line, start):
    """The tag from `pzr:` to the end of the comment line, without a closing `*/`."""
    text = line[start:].rstrip()
    if text.endswith("*/"):
        text = text[:-2].rstrip()
    return text


def tags_in_file(root, path):
    rel = path.relative_to(root).as_posix()
    for number, line in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
        found = TAG_START.search(line)
        if found and COMMENT_BEFORE_TAG.search(line[:found.start()]):
            yield rel, number, tag_text_of(line, found.start())


def parse_tag(rel, number, text, problems):
    """A Tag, or None after recording a problem when the line does not fit the grammar."""
    match = TAG.match(text)
    if not match or match.group("kind") not in KIND_ID_PREFIXES:
        problems.append(f"{rel}:{number}: not a known tag kind (fix, quirk, opt, dev, ext): {text[:80]}")
        return None
    kind, row_id = match.group("kind"), match.group("id")
    if not row_id or row_id[0] not in KIND_ID_PREFIXES[kind]:
        problems.append(f"{rel}:{number}: pzr:{kind} needs an id starting with {' or '.join(KIND_ID_PREFIXES[kind])}###")
        return None
    return Tag(rel, number, kind, row_id, match.group("text") or "")


def read_tags(root, problems):
    tags = []
    for path in source_files(root):
        for rel, number, text in tags_in_file(root, path):
            tag = parse_tag(rel, number, text, problems)
            if tag:
                check_tag_wording(tag, problems)
                tags.append(tag)
    return tags


def check_tag_wording(tag, problems):
    words = tag.text.split()
    if tag.kind == "quirk":
        if not words or not NAMESPACE.match(words[0]):
            problems.append(f"{tag.place()}: pzr:quirk names its switch namespace first, for example faithful.sim.combat")
        words = words[1:]
    if len(words) < MIN_TEXT_WORDS:
        problems.append(f"{tag.place()}: the tag must say what differs and why in plain words (at least {MIN_TEXT_WORDS} words)")
    if tag.kind == "opt" and not PROOF_AT_END.search(tag.text):
        problems.append(f"{tag.place()}: pzr:opt ends with its proof in brackets, the harness or test that shows identical results")


def check_original_names(tags, root, problems):
    """No tag text may hold a class B name (spec_names.py: a name of the original's code)."""
    if not tags:
        return
    vocab = spec_names.Vocabulary.load(root)
    for tag in tags:
        unit = spec_names.Unit(tag.path, tag.line, tag.text, [])
        for kind, token in spec_names.occurrences(unit, vocab):
            if kind == "B":
                problems.append(f"{tag.place()}: class B name `{token}` in a tag; say the behaviour, not the original's code")


# ---------------------------------------------------------------------------------------------------------
# The registries

def split_row(line):
    """Cells of a markdown table row; a `|` inside backticks does not split."""
    cells, current, in_code = [], [], False
    for char in line.strip().strip("|"):
        if char == "`":
            in_code = not in_code
        if char == "|" and not in_code:
            cells.append("".join(current).strip())
            current = []
        else:
            current.append(char)
    cells.append("".join(current).strip())
    return cells


def table_rows(path):
    """(header names in lower case, rows as lists of cells) of the first table whose first header is `Id`."""
    header, rows = None, []
    if not path.is_file():
        return [], rows
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|"):
            continue
        cells = split_row(line)
        if header is None and cells[0].lower() == "id":
            header = [c.lower() for c in cells]
        elif header and ROW_ID.match(cells[0]):
            rows.append(cells)
    return header or [], rows


def load_fixes(root):
    """Q id -> {area, status} from the fixes registry."""
    header, rows = table_rows(root / FIXES_FILE)
    area, status = header.index("area"), header.index("status")
    return {r[0]: {"area": r[area], "status": r[status].replace("*", "")} for r in rows if len(r) > status}


def load_deviations(root, problems):
    """D id -> row dict from the deviations registry; malformed rows are recorded as problems."""
    header, rows = table_rows(root / DEVIATIONS_FILE)
    wanted = ("kind", "area", "status", "code tag", "where")
    missing = [w for w in wanted if w not in header]
    if rows and missing:
        problems.append(f"{DEVIATIONS_FILE}: the table lacks the columns {', '.join(missing)}")
        return {}
    deviations = {}
    for cells in rows:
        row = {name: cells[i] if i < len(cells) else "" for i, name in enumerate(header)}
        if cells[0] in deviations:
            problems.append(f"{DEVIATIONS_FILE}: {cells[0]} appears twice")
        deviations[cells[0]] = row
    return deviations


def row_paths(row):
    return PATH_IN_CELL.findall(row.get("where", ""))


def check_deviation_rows(root, deviations, problems):
    for row_id, row in deviations.items():
        label = f"{DEVIATIONS_FILE}: {row_id}"
        if not row_id.startswith("D"):
            problems.append(f"{label}: ids in this file start with D")
        check_row_values(label, row, problems)
        if row["status"] == "active":
            for path in row_paths(row):
                if not (root / path).exists():
                    problems.append(f"{label}: the path {path} does not exist")


def check_row_values(label, row, problems):
    if row["kind"] not in D_KINDS:
        problems.append(f"{label}: kind is one of {', '.join(D_KINDS)}, not `{row['kind']}`")
    if row["status"] not in D_STATUSES:
        problems.append(f"{label}: status is one of {', '.join(D_STATUSES)}, not `{row['status']}`")
    if row["code tag"] not in D_CODE_TAG_STATES:
        problems.append(f"{label}: code tag is one of {', '.join(D_CODE_TAG_STATES)}, not `{row['code tag']}`")
    if row["status"] != "active" and row["code tag"] != "none":
        problems.append(f"{label}: a {row['status']} row has code tag `none` (no code to tag)")
    if row["status"] == "active" and row["code tag"] == "none":
        problems.append(f"{label}: an active row has code, so its code tag is untagged, partial or tagged")


# ---------------------------------------------------------------------------------------------------------
# Tags against the registries

def check_tag_against_fixes(tag, fixes, problems):
    status = fixes[tag.id]["status"]
    first_word = status.split(" ")[0]
    if first_word in ("dropped", "kept", "kept-gap"):
        problems.append(f"{tag.place()}: {tag.id} is `{first_word}` in fixes.md; a kept quirk is the core's behaviour and needs no tag")
    elif tag.kind == "quirk" and "introduced" not in status:
        problems.append(f"{tag.place()}: pzr:quirk {tag.id}, but its status `{first_word}` is not an introduced quirk; use pzr:fix")
    elif tag.kind == "fix" and "introduced" in status:
        problems.append(f"{tag.place()}: pzr:fix {tag.id}, but the row is an introduced quirk; use pzr:quirk")


def check_tag_against_deviations(tag, deviations, problems):
    row = deviations[tag.id]
    if row["kind"] != tag.kind:
        problems.append(f"{tag.place()}: pzr:{tag.kind} {tag.id}, but the row's kind is `{row['kind']}`")
    if row["status"] == "closed":
        problems.append(f"{tag.place()}: {tag.id} is closed; take the tag out")
    if row["code tag"] == "untagged":
        problems.append(f"{tag.place()}: {tag.id} has a tag now; set its code tag to partial or tagged in deviations.md")
    paths = row_paths(row)
    if paths and not any(tag.path == p or tag.path.startswith(p.rstrip("/") + "/") for p in paths):
        print(f"warning: {tag.place()}: {tag.id} is tagged outside the paths of its row")


def check_tags_against_registries(tags, fixes, deviations, problems):
    for tag in tags:
        if tag.id in fixes:
            check_tag_against_fixes(tag, fixes, problems)
        elif tag.id in deviations:
            check_tag_against_deviations(tag, deviations, problems)
        else:
            problems.append(f"{tag.place()}: {tag.id} is in no registry (fixes.md for Q, deviations.md for D)")


def check_rows_have_tags(tags, deviations, problems):
    tagged_ids = {t.id for t in tags}
    for row_id, row in deviations.items():
        if row["code tag"] in ("partial", "tagged") and row_id not in tagged_ids:
            problems.append(f"{DEVIATIONS_FILE}: {row_id} is marked {row['code tag']} but no pzr: tag names it")


# ---------------------------------------------------------------------------------------------------------
# Output

def needs_tag(status):
    first = status.split(" ")[0]
    return first not in ("kept", "kept-gap", "candidate", "dropped", "fix-planned") and any(
        word in status for word in NEEDS_TAG_STATUS_WORDS)


def fixes_without_tag(fixes, tags):
    tagged_ids = {t.id for t in tags}
    return {q: row for q, row in fixes.items() if needs_tag(row["status"]) and q not in tagged_ids}


def count_patch_marks(root):
    folder = root / PATCH_DIR
    if not folder.is_dir():
        return 0
    return sum(len(PATCH_MARK.findall(p.read_text(encoding="utf-8", errors="replace"))) for p in folder.glob("*.patch"))


def area_table(tags, fixes, deviations):
    """area -> kind -> [rows, tags]; the tag counts follow the rows' areas."""
    rows = defaultdict(lambda: defaultdict(lambda: [0, 0]))
    area_of = {q: ("fix", r["area"]) for q, r in fixes.items()}
    area_of.update({d: (r["kind"], r["area"]) for d, r in deviations.items()})
    for row_id, (kind, area) in area_of.items():
        if row_id in deviations:
            rows[area][kind][0] += 1
    for tag in tags:
        if tag.id in area_of:
            rows[area_of[tag.id][1]][tag.kind][1] += 1
    return rows


def print_summary(root, tags, fixes, deviations):
    by_kind = Counter(t.kind for t in tags)
    print("tags by kind: " + "  ".join(f"{k} {by_kind[k]}" for k in KIND_ID_PREFIXES) + f"   (LuaJIT patch family: {count_patch_marks(root)})")
    rows_by_kind = Counter(r["kind"] for r in deviations.values())
    states = Counter(r["code tag"] for r in deviations.values())
    print("deviation rows: " + "  ".join(f"{k} {rows_by_kind[k]}" for k in D_KINDS)
          + "   code tag: " + "  ".join(f"{k} {states[k]}" for k in D_CODE_TAG_STATES))
    print(f"fix rows still without a tag: {len(fixes_without_tag(fixes, tags))} (python3 tools/check_tags.py --todo)")
    table = area_table(tags, fixes, deviations)
    for area in sorted(table):
        cells = "  ".join(f"{k} {table[area][k][0]} rows/{table[area][k][1]} tags" for k in table[area])
        print(f"  {area}: {cells}")


def print_todo(fixes, deviations, tags):
    print("Deviation rows to tag (code tag untagged or partial):")
    for row_id, row in deviations.items():
        if row["status"] == "active" and row["code tag"] in ("untagged", "partial"):
            print(f"  {row_id} pzr:{row['kind']}  {row['where']}")
    print("Fix rows with code and no tag:")
    for q, row in fixes_without_tag(fixes, tags).items():
        print(f"  {q} ({row['area']}): {row['status'][:70]}")


def run(root, args):
    problems = []
    tags = read_tags(root, problems)
    fixes = load_fixes(root)
    deviations = load_deviations(root, problems)
    check_deviation_rows(root, deviations, problems)
    check_tags_against_registries(tags, fixes, deviations, problems)
    check_rows_have_tags(tags, deviations, problems)
    check_original_names(tags, root, problems)
    if args.list:
        for tag in tags:
            print(f"{tag.place()}: {tag.kind} {tag.id}")
    if args.todo:
        print_todo(fixes, deviations, tags)
        return 0
    for problem in problems:
        print(problem)
    print_summary(root, tags, fixes, deviations)
    print(f"{len(problems)} problem(s)")
    return 1 if problems else 0


def main(argv=None, root=ROOT):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--list", action="store_true", help="print every tag")
    parser.add_argument("--todo", action="store_true", help="print the retro-tag worklist and exit")
    return run(root, parser.parse_args(argv))


if __name__ == "__main__":
    sys.exit(main())
