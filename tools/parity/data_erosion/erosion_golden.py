"""What the oracle dumps say, as engine-format lines (harness data_erosion).

Reads the research dumps under `.local/golden/erosion/` (class B, never committed) and turns them into
 - the input file the engine probe reads (`input_lines`),
 - the lines a perfect engine would write (`ideal_lines`), which are the expectation the compare script diffs against.
The file formats are in tools/parity/data_erosion/README.md. Python 3.11+, standard library only.
"""
import csv
import fnmatch
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GOLDEN_DIR = ROOT / ".local" / "golden" / "erosion"
CACHE_FILE = ROOT / ".local" / "cache" / "erosion" / "draw-table.bin"
SPEC_DATA = ROOT / "spec" / "data"

TABLE_SIDE = 90
OUT_OF_SCOPE_PREFIXES = ("f_flowerbed_1", "vegetation_ornamental_01", "d_generic_1_", "blends_street")
NATURAL_FLOOR_PREFIX = "blends_natural_01"
ERODED_MARK = "~"
CATEGORY_OF_CLASS = {"NatureTrees": "tree", "NatureBush": "bush", "NaturePlants": "plant", "NatureGeneric": "grass"}
DROPPED_CLASSES = ("WallVines",)
# Row layout of a square in a dump (version 2; older dumps stop earlier).
(X, Y, NOISE_INT, NOISE_FLOAT, SOIL, MAGIC, _FLAG_A, _FLAG_B, RECORDS, OBJECTS_AFTER, _EXTERIOR_AFTER, ATTACHED,
 OBJECTS_BEFORE, EXTERIOR_BEFORE) = range(14)
STEP_ROW_LENGTH = 14


def f32(value):
    """The value rounded to a 32-bit float, as a Python float (floats of the dumps are compared in this form)."""
    return struct.unpack("<f", struct.pack("<f", value))[0]


def pick(draw, options):
    """Index of a choice among `options` for a square whose draw number is `draw`."""
    return min(int(f32(f32(draw / 100.0) * f32(options))), options - 1)


def draw_number(table, x, y):
    return table[TABLE_SIDE * (abs(y) % TABLE_SIDE) + abs(x) % TABLE_SIDE]


def read_table(path):
    return path.read_bytes()


def golden_table_bytes(golden=GOLDEN_DIR):
    """The draw table as the oracle's own dump holds it (rows of the dump, row major)."""
    rows = {}
    for text in (golden / "tables.jsonl").read_text().splitlines():
        line = json.loads(text)
        if line["kind"] == "magic":
            rows[line["row"]] = line["v"]
    return bytes(v for row in sorted(rows) for v in rows[row])


def read_tsv(name):
    """Rows of a spec table as dicts (lines starting with # are comments)."""
    with open(SPEC_DATA / name, newline="") as handle:
        return list(csv.DictReader((line for line in handle if not line.startswith("#")), delimiter="\t"))


# ---- the case table ----------------------------------------------------------------------------------------------

class Group:
    """One row of cases.tsv: dumps (globs), the checks they feed and the expected counts."""

    def __init__(self, row):
        self.name = row["group"]
        self.patterns = row["dumps"].split()
        self.checks = row["checks"]
        self.squares = int(row["squares"])
        self.out_of_scope = int(row["out_of_scope"]) if row["out_of_scope"] else None
        self.chunks = int(row["chunks"]) if row["chunks"] else None

    def dumps(self, golden=GOLDEN_DIR):
        names = sorted(p.stem for p in golden.glob("*.jsonl"))
        return sorted({n for pattern in self.patterns for n in fnmatch.filter(names, pattern)})


def read_groups(path=HERE / "cases.tsv"):
    with open(path, newline="") as handle:
        rows = list(csv.DictReader((line for line in handle if not line.startswith("#")), delimiter="\t"))
    return [Group(row) for row in rows]


def case_checks(groups, golden=GOLDEN_DIR):
    """{dump name: checks string} over all groups; a dump may be in several groups (its checks are merged)."""
    found = {}
    for group in groups:
        for name in group.dumps(golden):
            found[name] = "".join(sorted(set(found.get(name, "") + group.checks)))
    return found


# ---- dumps ---------------------------------------------------------------------------------------------------------

def read_dump(name, golden=GOLDEN_DIR):
    """(header, chunk lines) of one dump file."""
    header, chunks = None, []
    for text in (golden / f"{name}.jsonl").read_text().splitlines():
        line = json.loads(text)
        if line["kind"] == "header":
            header = line
        elif line["kind"] == "chunk":
            chunks.append(line)
    return header, chunks


def in_scope(before_text):
    """Check C scope: a natural floor first, no erosion object yet, none of the pictures the spec leaves out."""
    names = before_text.split("|")
    if not names[0].startswith(NATURAL_FLOOR_PREFIX) or ERODED_MARK in before_text:
        return False
    return not any(name.startswith(OUT_OF_SCOPE_PREFIXES) for name in names)


def parse_records(text):
    """([category, kind, last step, first appearance] per record, number of dropped wall-vine records)."""
    records, dropped = [], 0
    for part in text.split("/") if text else []:
        class_name, _, body = part.partition("|")
        if class_name in DROPPED_CLASSES:
            dropped += 1
            continue
        fields = dict(item.split("=") for item in body.split(";"))
        category = CATEGORY_OF_CLASS.get(class_name, class_name)
        records.append([category, int(fields["gameObj"]), int(fields.get("maxStage", 0)), int(fields["spawnTime"])])
    return records, dropped


def eroded_attached(objects, attached_text):
    """{object index: attached pictures} for the erosion objects (the others carry map blends nobody tracks)."""
    parts = attached_text.split("|")
    return {i: [p for p in parts[i].split("+") if p] for i, name in enumerate(objects) if ERODED_MARK in name}


class SquareExpect:
    """Everything a dump says about one square, in the engine-format fields."""

    def __init__(self, row, chunk, table, with_position, with_step):
        self.x, self.y = row[X], row[Y]
        self.chunk = (chunk["wx"], chunk["wy"])
        self.position = None
        self.step = None
        self.dropped = 0
        self.out_of_scope = False
        if with_position:
            self.position = {"e": row[NOISE_INT], "noise": row[NOISE_FLOAT], "soil": row[SOIL], "magic": row[MAGIC],
                             "r": draw_number(table, self.x, self.y)}
        if with_step:
            self.set_step(row, table)

    def set_step(self, row, table):
        if len(row) < STEP_ROW_LENGTH:
            raise ValueError(f"square ({self.x}, {self.y}): a step check needs version 2 rows of {STEP_ROW_LENGTH} fields")
        if not in_scope(row[OBJECTS_BEFORE]):
            self.out_of_scope = True
            return
        records, self.dropped = parse_records(row[RECORDS])
        objects = row[OBJECTS_AFTER].split("|")
        self.step = {"input": {"pre": row[OBJECTS_BEFORE].split("|"), "ext": row[EXTERIOR_BEFORE], "e": row[NOISE_INT],
                               "soil": row[SOIL], "r": draw_number(table, self.x, self.y)},
                     "records": records, "objects": objects, "attached": eroded_attached(objects, row[ATTACHED])}


class CaseExpect:
    """One dump as a case: header state, chunks (position numbers per chunk) and squares in file order."""

    def __init__(self, name, checks, table, golden=GOLDEN_DIR):
        self.name, self.checks = name, checks
        header, chunk_lines = read_dump(name, golden)
        self.state = {"etick": header["etick"], "season": header["season"], "day": header["seasonDay"],
                      "days": header["seasonDays"]}
        self.chunks = {}      # (cx, cy) -> {soil, moisture, minerals}, only chunks that have data
        self.squares = []
        for chunk in chunk_lines:
            if not chunk["sq"]:
                continue
            key = (chunk["wx"], chunk["wy"])
            self.chunks[key] = {"soil": chunk["soil"], "moisture": chunk["moisture"], "minerals": chunk["minerals"]}
            self.squares.extend(SquareExpect(row, chunk, table, "A" in checks, "C" in checks) for row in chunk["sq"])

    def chunk_order(self):
        return list(self.chunks)

    def wall_vines(self):
        return sum(s.dropped for s in self.squares)

    def out_of_scope(self):
        return sum(1 for s in self.squares if s.out_of_scope)

    def compared_steps(self):
        return sum(1 for s in self.squares if s.step is not None)


# ---- the miss square (check F) -------------------------------------------------------------------------------------

MISS_SQUARE = (2618, 14082)


def miss_cases(table, golden=GOLDEN_DIR):
    """The two synthetic cases of check F: the square with the exterior flag 0 (as measured) and with 1."""
    header, chunks = read_dump("miss", golden)
    row = next(r for c in chunks for r in c["sq"] if (r[X], r[Y]) == MISS_SQUARE)
    cases = []
    for flag in (0, 1):
        case = CaseExpect.__new__(CaseExpect)
        case.name, case.checks = f"miss_exterior{flag}", "F"
        case.state = {"etick": header["etick"], "season": header["season"], "day": header["seasonDay"], "days": header["seasonDays"]}
        case.chunks = {}
        square = SquareExpect.__new__(SquareExpect)
        square.x, square.y, square.chunk, square.position, square.dropped, square.out_of_scope = (*MISS_SQUARE, (327, 1760), None, 0, False)
        before = row[OBJECTS_AFTER].split("|")
        draw = draw_number(table, *MISS_SQUARE)
        records = miss_growth_records(row[NOISE_INT], row[SOIL], draw) if flag else []
        square.step = {"input": {"pre": before, "ext": flag, "e": row[NOISE_INT], "soil": row[SOIL], "r": draw},
                       "records": records, "objects": before, "attached": {}}
        case.squares = [square]
        cases.append(case)
    return cases


def miss_growth_records(e, soil, draw):
    """Record a plain natural square with the exterior flag 1 would get (rules R20, R21, R23), for check F."""
    chance = int(next(r for r in read_tsv("erosion-chances.tsv") if int(r["noise"]) == e)["tree"])
    if not (chance > 0 and pick(draw, 101) < chance):
        return []
    slots = sorted((int(r["slot"]), int(r["kind"])) for r in read_tsv("erosion-lists.tsv")
                   if r["category"] == "tree" and int(r["soil"]) == soil)
    kind = slots[pick(draw, len(slots))][1] - 1
    return [["tree", kind, 1 + (e - 50) // 17, 130 - e]]


# ---- engine-format lines -------------------------------------------------------------------------------------------

def dumps_line(value):
    return json.dumps(value, separators=(",", ":"))


def input_lines(case):
    """The lines the engine probe reads for one case."""
    yield dumps_line({"kind": "case", "case": case.name, **case.state})
    by_chunk = {}
    for square in case.squares:
        by_chunk.setdefault(square.chunk, []).append(square)
    for (cx, cy), squares in by_chunk.items():
        entries = []
        for square in squares:
            if square.position is None and square.step is None:
                continue
            entry = {"x": square.x, "y": square.y}
            if square.step is not None:
                entry.update(square.step["input"])
            entries.append(entry)
        yield dumps_line({"kind": "chunk", "case": case.name, "cx": cx, "cy": cy, "squares": entries})


def ideal_lines(case):
    """The lines a perfect engine writes for one case (chunk lines for check A, square lines for A and C)."""
    if "A" in case.checks:
        for (cx, cy), numbers in case.chunks.items():
            yield dumps_line({"kind": "chunk", "case": case.name, "cx": cx, "cy": cy, **numbers})
    for square in case.squares:
        line = {"kind": "square", "case": case.name, "x": square.x, "y": square.y}
        if square.position is not None:
            line.update(square.position)
        if square.step is not None:
            attached = square.step["attached"]
            line.update(records=square.step["records"], objects=square.step["objects"],
                        attached=[attached.get(i, []) for i in range(len(square.step["objects"]))])
        if len(line) > 4:
            yield dumps_line(line)
