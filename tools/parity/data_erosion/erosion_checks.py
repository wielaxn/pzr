"""The checks of harness data_erosion (spec/data/erosion.md, Harness): 0 and A to F.

Each check returns a `Tally`: counts for the report, a few readable differences, and a list of harness problems (the
goldens or the spec tables disagree with the spec's own counts, which is a harness fault and not an engine one).
Python 3.11+, standard library only.
"""
import calendar
import collections
import datetime
import hashlib
import json

import erosion_golden as gold

EXPECTED_TABLE_SHA256 = "ef2ff90d696f8434db218fd1d0f90b2f2c2025bbf708a7c9e16a4cecf7b688ab"
EXPECTED_TABLE_SIZE = gold.TABLE_SIDE * gold.TABLE_SIDE
EXPECTED_WALL_VINES = 5
SOIL_CLASSES = range(12)
TEMPERATURES = (1, 2, 3, 4, 5)
DEFAULT_TEMPERATURE = 3
FIRST_YEAR, LAST_YEAR = 1970, 2060
DATES_PER_TEMPERATURE = 33238
RUNS_PER_TEMPERATURE = 455
UTC_CALENDAR_DUMP = "cal_t3_UTC"
SEASON_IDS = {"spring": 1, "summer": 2, "autumn": 4, "winter": 5}
NAME_OF_SEASON = {v: k for k, v in SEASON_IDS.items()}
CLOCK_DEFAULTS = {"ErosionSpeed": 4, "ErosionDays": 0}
SHOWN_DIFFERENCES = 12

# Ken Perlin's reference permutation of 0 to 255 ("Improving Noise", 2002; public domain).
PERLIN = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69, 142, 8, 99, 37, 240,
    21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219, 203, 117, 35, 11, 32, 57, 177, 33, 88,
    237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175, 74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83,
    111, 229, 122, 60, 211, 133, 230, 220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216,
    80, 73, 209, 76, 132, 187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173, 186,
    3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206, 59, 227, 47, 16, 58,
    17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44, 154, 163, 70, 221, 153, 101, 155, 167, 43, 172, 9,
    129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232, 178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193,
    238, 210, 144, 12, 191, 179, 162, 241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157,
    184, 84, 204, 176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141, 128,
    195, 78, 66, 215, 61, 156, 180
]
NOISE_OF_TSV = {"square": "noiseMain", "moisture": "noiseMoisture", "minerals": "noiseMinerals", "kudzu": "noiseKudzu"}
SEED_KEY_OF_NOISE = {"noiseMain": "seedMain", "noiseMoisture": "seedMoisture", "noiseMinerals": "seedMinerals", "noiseKudzu": "seedKudzu"}
LIST_CATEGORY_OF_RULES = {"trees": "tree", "bush": "bush", "plants": "plant"}
KIND_COUNTS = {"tree": 11, "bush": 16, "plant": 24}
TSV_ROW_COUNTS = {"erosion-permutation.tsv": 256, "erosion-soil.tsv": 100, "erosion-chances.tsv": 100, "erosion-calendar.tsv": 91,
                  "erosion-noise.tsv": 15, "erosion-kinds.tsv": 51}


class Tally:
    """Counts, readable differences (capped) and harness problems of one check."""

    def __init__(self, name):
        self.name = name
        self.counts = collections.Counter()
        self.differences = []
        self.problems = []

    def differ(self, label, text):
        self.counts["differences"] += 1
        self.counts[f"differences in {label}"] += 1
        if len(self.differences) < SHOWN_DIFFERENCES:
            self.differences.append(f"{label}: {text}")

    def problem(self, text):
        self.problems.append(text)

    def failed(self):
        return bool(self.counts["differences"] or self.problems)

    def merge(self, other):
        self.counts.update(other.counts)
        self.differences = (self.differences + other.differences)[:SHOWN_DIFFERENCES]
        self.problems += other.problems


def same_float(expected, got):
    return isinstance(got, (int, float)) and not isinstance(got, bool) and gold.f32(expected) == gold.f32(got)


def same_int(expected, got):
    return isinstance(got, int) and not isinstance(got, bool) and expected == got


def short(value, limit=160):
    text = json.dumps(value, separators=(",", ":")) if not isinstance(value, str) else value
    return text if len(text) <= limit else text[:limit] + "..."


# ---- check 0: the prepare step and the committed tables ---------------------------------------------------------------

def check_zero(golden=gold.GOLDEN_DIR, cache=gold.CACHE_FILE):
    tally = Tally("0")
    table = cache_problems(tally, cache, golden)
    tables = [json.loads(t) for t in (golden / "tables.jsonl").read_text().splitlines()]
    for name, expected in TSV_ROW_COUNTS.items():
        rows = len(gold.read_tsv(name))
        if name == "erosion-soil.tsv":
            rows *= 10
        tally.counts["table files"] += 1
        if rows != expected:
            tally.problem(f"spec/data/{name} has {rows} rows, expected {expected}")
    soil_table_problems(tally, tables)
    noise_problems(tally, tables)
    list_problems(tally, golden)
    calendar_table_problems(tally, golden)
    return tally, table


def cache_problems(tally, cache, golden):
    """The prepare step's file: present, 8,100 bytes, the fingerprint, equal to the oracle's own table dump."""
    if not cache.is_file():
        tally.problem(f"{cache} is missing: run tools/erosion_prepare.py (the engine refuses to run erosion without it)")
        return gold.golden_table_bytes(golden)
    data = cache.read_bytes()
    if len(data) != EXPECTED_TABLE_SIZE:
        tally.problem(f"{cache} has {len(data)} bytes, expected {EXPECTED_TABLE_SIZE}")
    elif hashlib.sha256(data).hexdigest() != EXPECTED_TABLE_SHA256:
        tally.problem(f"{cache} has SHA-256 {hashlib.sha256(data).hexdigest()}, expected {EXPECTED_TABLE_SHA256}")
    elif data != gold.golden_table_bytes(golden):
        tally.problem(f"{cache} differs from the oracle's table dump tables.jsonl")
    else:
        tally.counts["draw table bytes"] = len(data)
    return data


def soil_table_problems(tally, tables):
    game = {t["row"]: t["v"] for t in tables if t["kind"] == "soiltab"}
    rows = [r for r in gold.read_tsv("erosion-soil.tsv")]
    for row in rows:
        moisture = int(row["moisture\\minerals"])
        for minerals in range(10):
            tally.counts["soil cells"] += 1
            if int(row[str(minerals)]) + 1 != game[moisture][minerals]:
                tally.problem(f"soil table cell {moisture},{minerals} differs from the game's table")


def permutation_of_layer(lookup, seed):
    """The 256 numbers a 512 entry lookup was built from: lookup[(seed + i) mod 256] = P[i]."""
    return [lookup[(seed + i) % 256] for i in range(256)]


def noise_problems(tally, tables):
    seeds = next(t for t in tables if t["kind"] == "seeds")
    layers = collections.defaultdict(dict)
    for t in tables:
        if t["kind"] == "layer":
            layers[t["noise"]][t["index"]] = t
    season = {t["index"]: t for t in tables if t["kind"] == "season_layer"}
    season_seeds = next(t for t in tables if t["kind"] == "season_seeds")
    perm = {int(r["index"]): int(r["value"]) for r in gold.read_tsv("erosion-permutation.tsv")}
    tally.counts["permutation entries"] = len(perm)
    if [perm.get(i) for i in range(256)] != PERLIN:
        tally.problem("spec/data/erosion-permutation.tsv differs from Perlin's reference permutation")
    for row in gold.read_tsv("erosion-noise.tsv"):
        index, seed, freq, weight = int(row["layer"]), int(row["seed"]), float(row["frequency"]), float(row["weight"])
        tally.counts["noise layers"] += 1
        if row["noise"] == "season":
            game, game_seed = season[index], [season_seeds[k] for k in "abc"][index]
            if game["p0"] != PERLIN[(0 - seed) % 256]:
                tally.problem(f"season layer {index}: the game's lookup does not start with the permutation rotated by seed {seed}")
        else:
            key = NOISE_OF_TSV[row["noise"]]
            game, game_seed = layers[key][index], seeds[f"{SEED_KEY_OF_NOISE[key]}{index}"]
            if permutation_of_layer(game["p"], seed) != PERLIN or game["p"][256:] != game["p"][:256]:
                tally.problem(f"{row['noise']} layer {index}: the game's lookup is not Perlin's permutation rotated by seed {seed}")
        if game_seed != seed or not same_float(game["freq"], freq) or not same_float(game["amp"], weight):
            tally.problem(f"{row['noise']} layer {index}: seed, frequency or weight differs from the game's")


def list_problems(tally, golden):
    rules = json.loads((golden / "rules.json").read_text())
    rows = gold.read_tsv("erosion-lists.tsv")
    tsv = collections.defaultdict(dict)
    for row in rows:
        tsv[(row["category"], int(row["soil"]))][int(row["slot"])] = int(row["kind"])
    for key, category in LIST_CATEGORY_OF_RULES.items():
        for soil in SOIL_CLASSES:
            game = rules[key][str(soil)]
            ours = [tsv[(category, soil)][i] for i in range(len(tsv[(category, soil)]))]
            tally.counts["choice lists"] += 1
            if ours != game:
                tally.problem(f"{category} list of soil class {soil} differs from rules.json")
            if any(not 1 <= kind <= KIND_COUNTS[category] for kind in ours):
                tally.problem(f"{category} list of soil class {soil} names a kind that does not exist")
    kinds = collections.Counter(r["category"] for r in gold.read_tsv("erosion-kinds.tsv"))
    if dict(kinds) != KIND_COUNTS:
        tally.problem(f"kinds per category {dict(kinds)}, expected {KIND_COUNTS}")


def calendar_table_problems(tally, golden):
    """spec/data/erosion-calendar.tsv equals the season starts of the UTC temperature 3 dump (the same dates the engine is held to)."""
    expected = calendar_tsv_rows(expected_calendar(golden)[DEFAULT_TEMPERATURE])
    for row in gold.read_tsv("erosion-calendar.tsv"):
        tally.counts["calendar table rows"] += 1
        year = int(row["year"])
        ours = [row["spring_start"], row["summer_start"], row["autumn_start"], row["winter_start"]]
        if expected[year] != ours:
            tally.problem(f"erosion-calendar.tsv {year}: {ours}, the oracle dump gives {expected[year]}")


# ---- checks A, B, C, F: the square cases ------------------------------------------------------------------------------

def parse_engine_lines(lines, tally, case):
    chunks, squares = {}, {}
    for text in lines:
        line = json.loads(text)
        target, key = (chunks, (line.get("cx"), line.get("cy"))) if line.get("kind") == "chunk" else (squares, (line.get("x"), line.get("y")))
        if key in target:
            tally.problem(f"{case}: two engine lines for {line.get('kind')} {key}")
        target[key] = line
    return chunks, squares


def compare_fields(tally, label, where, pairs):
    """pairs: (field, expected, got, equal function); one difference per field that is not equal."""
    for field, expected, got, equal in pairs:
        if not equal(expected, got):
            tally.differ(f"{label} {field}", f"{where}: expected {short(expected)}, got {short(got)}")


def compare_chunks(case, engine_chunks, tally):
    for key, numbers in case.chunks.items():
        got = engine_chunks.get(key, {})
        tally.counts["chunks"] += 1
        compare_fields(tally, "A chunk", f"{case.name} chunk {key}", [
            ("soil", numbers["soil"], got.get("soil"), same_int),
            ("moisture", numbers["moisture"], got.get("moisture"), same_float),
            ("minerals", numbers["minerals"], got.get("minerals"), same_float)])


def compare_position(case, square, got, tally):
    want = square.position
    tally.counts["squares"] += 1
    compare_fields(tally, "A square", f"{case.name} ({square.x},{square.y})", [
        ("e", want["e"], got.get("e"), same_int),
        ("noise", want["noise"], got.get("noise"), same_float),
        ("soil", want["soil"], got.get("soil"), same_int),
        ("magic", want["magic"], got.get("magic"), same_float),
        ("r", want["r"], got.get("r"), same_int)])


def attached_equal(want, got_attached, objects):
    if not isinstance(got_attached, list) or len(got_attached) != len(objects):
        return False
    return all(got_attached[i] == pictures for i, pictures in want.items())


def compare_step(case, square, got, tally, label):
    want = square.step
    tally.counts["squares"] += 1
    compare_fields(tally, f"{label} square", f"{case.name} ({square.x},{square.y}) before {short(want['input']['pre'], 100)}", [
        ("records", want["records"], got.get("records"), lambda a, b: a == b),
        ("objects", want["objects"], got.get("objects"), lambda a, b: a == b),
        ("attached pictures", want["attached"], got.get("attached"),
         lambda a, b: attached_equal(a, b, want["objects"]))])


def compare_case(case, lines, tally_a, tally_c, tally_f):
    """Diffs the engine lines of one case against the expectation; adds to the tallies of the checks the case feeds."""
    own = tally_a if "A" in case.checks else (tally_c if "C" in case.checks else tally_f)
    chunks, squares = parse_engine_lines(lines, own, case.name)
    if "A" in case.checks:
        compare_chunks(case, chunks, tally_a)
    for square in case.squares:
        got = squares.pop((square.x, square.y), None)
        if square.position is not None:
            compare_position(case, square, got or {}, tally_a)
        if square.step is not None:
            compare_step(case, square, got or {}, tally_c if "C" in case.checks else tally_f, "C" if "C" in case.checks else "F")
    for key in squares:
        own.differ("unrequested square", f"{case.name}: the engine wrote a line for {key} that was not in the input")
    if "C" in case.checks:
        tally_c.counts["out of scope (counted)"] += case.out_of_scope()
        tally_c.counts["wall vine records dropped"] += case.wall_vines()


def soil_class_problems(tally, soil_seen):
    """Check B: every soil class 0 to 11 occurs in the sample dumps."""
    tally.counts.update({f"chunks of class {c}": soil_seen[c] for c in SOIL_CLASSES})
    for soil in SOIL_CLASSES:
        if not soil_seen[soil]:
            tally.problem(f"soil class {soil} does not occur in the sample dumps")


def miss_problems(cases, tally):
    """Check F wants a tree record only with the exterior flag 1, and the spec's own numbers (noise 64, draw 10)."""
    ext0, ext1 = cases
    inputs = [c.squares[0].step["input"] for c in cases]
    if (inputs[0]["e"], inputs[0]["r"]) != (64, 10) or ext0.squares[0].step["records"] or len(ext1.squares[0].step["records"]) != 1:
        tally.problem("the miss square no longer has noise 64, draw number 10 and a tree with the flag set to 1")


# ---- check D: calendar -------------------------------------------------------------------------------------------------

def read_calendar_dump(name, golden):
    years = {}
    for text in (golden / f"{name}.jsonl").read_text().splitlines():
        line = json.loads(text)
        if line["kind"] == "year":
            years[line["year"]] = line["runs"]
    return years


def expand_runs(year, runs):
    """Per date of the year (from 1 January): season ids, season days and season lengths of the dump's runs."""
    seasons, days, lengths = [], [], []
    for season, month0, day, first, length, count, _clean in runs:
        if datetime.date(year, month0 + 1, day) != datetime.date(year, 1, 1) + datetime.timedelta(days=len(seasons)):
            raise ValueError(f"calendar dump {year}: runs do not follow each other")
        seasons += [season] * count
        days += [first + i for i in range(count)]
        lengths += [length] * count
    if len(seasons) != (366 if calendar.isleap(year) else 365):
        raise ValueError(f"calendar dump {year}: {len(seasons)} dates")
    return {"season": seasons, "day": days, "length": lengths}


def expected_calendar(golden=gold.GOLDEN_DIR):
    """{temperature: {year: {season, day (temperature 3 only), length (same)}}} from the dumps."""
    out = {}
    for temperature in TEMPERATURES:
        years = read_calendar_dump(f"cal_t{temperature}", golden)
        out[temperature] = {year: {"season": expand_runs(year, runs)["season"]} for year, runs in years.items()}
    utc = {year: expand_runs(year, runs) for year, runs in read_calendar_dump(UTC_CALENDAR_DUMP, golden).items()}
    for year, arrays in out[DEFAULT_TEMPERATURE].items():
        if utc[year]["season"] != arrays["season"]:
            raise ValueError(f"calendar {year}: season ids of the UTC dump and the local dump differ")
        arrays["day"], arrays["length"] = utc[year]["day"], utc[year]["length"]
    return out


def run_starts(year, seasons):
    """(month, day, season) where a run of equal season ids starts, 1 January included."""
    starts = []
    for i, season in enumerate(seasons):
        if i == 0 or season != seasons[i - 1]:
            date = datetime.date(year, 1, 1) + datetime.timedelta(days=i)
            starts.append((date.month, date.day, season))
    return starts


def calendar_tsv_rows(by_year):
    """{year: [spring, summer, autumn, winter start as MM-DD]} from season arrays."""
    rows = {}
    for year, arrays in by_year.items():
        first = {}
        for month, day, season in run_starts(year, arrays["season"]):
            name = NAME_OF_SEASON[season]
            if name == "winter" and "autumn" not in first:
                continue      # the winter carried over from the year before
            first.setdefault(name, f"{month:02d}-{day:02d}")
        rows[year] = [first.get(n) for n in ("spring", "summer", "autumn", "winter")]
    return rows


def calendar_input_lines():
    for temperature in TEMPERATURES:
        yield gold.dumps_line({"kind": "calendar", "temperature": temperature, "first": FIRST_YEAR, "last": LAST_YEAR})


def ideal_calendar_lines(golden=gold.GOLDEN_DIR):
    for temperature, years in expected_calendar(golden).items():
        for year, arrays in sorted(years.items()):
            line = {"kind": "calendar", "temperature": temperature, "year": year, "season": arrays["season"]}
            if temperature == DEFAULT_TEMPERATURE:
                line.update(day=arrays["day"], length=arrays["length"])
            yield gold.dumps_line(line)


def compare_calendar(expected, engine, tally):
    """expected: {temperature: {year: arrays}}; engine: {(temperature, year): line}."""
    for temperature, years in expected.items():
        got_rows = {}
        for year, arrays in years.items():
            got = engine.get((temperature, year), {})
            tally.counts[f"dates at Temperature {temperature}"] += len(arrays["season"])
            tally.counts[f"season runs at Temperature {temperature}"] += len(run_starts(year, arrays["season"]))
            for field in ("season", "day", "length"):
                if field in arrays:
                    compare_dates(tally, temperature, year, field, arrays[field], got.get(field))
            if isinstance(got.get("season"), list) and len(got["season"]) == len(arrays["season"]):
                got_rows[year] = {"season": got["season"]}
        if temperature == DEFAULT_TEMPERATURE:
            compare_calendar_table(tally, got_rows)


def compare_dates(tally, temperature, year, field, want, got):
    if not isinstance(got, list) or len(got) != len(want):
        tally.differ(f"D {field}", f"Temperature {temperature} year {year}: expected {len(want)} values, got {short(got, 60)}")
        return
    wrong = [i for i, (a, b) in enumerate(zip(want, got)) if not same_int(a, b)]
    tally.counts[f"{field} values compared"] += len(want)
    for i in wrong:
        date = datetime.date(year, 1, 1) + datetime.timedelta(days=i)
        tally.differ(f"D {field}", f"Temperature {temperature} {date}: expected {want[i]}, got {got[i]}")


def compare_calendar_table(tally, engine_years):
    """Check D(3): the committed table equals the engine's season starts at Temperature 3."""
    ours = calendar_tsv_rows(engine_years) if len(engine_years) == LAST_YEAR - FIRST_YEAR + 1 else {}
    for row in gold.read_tsv("erosion-calendar.tsv"):
        tally.counts["calendar table rows compared"] += 1
        year = int(row["year"])
        table = [row["spring_start"], row["summer_start"], row["autumn_start"], row["winter_start"]]
        if ours.get(year) != table:
            tally.differ("D calendar table", f"{year}: table {table}, engine {ours.get(year)}")


# ---- check E: clock ------------------------------------------------------------------------------------------------------

def read_clock_cases(golden=gold.GOLDEN_DIR):
    cases = []
    for text in (golden / "clock.jsonl").read_text().splitlines():
        line = json.loads(text)
        settings = {k: int(v) for k, v in (item.split("=") for item in line["combo"].split())}
        cases.append((line["combo"], {**CLOCK_DEFAULTS, **settings}, line["result"]))
    return cases


def clock_input_lines(golden=gold.GOLDEN_DIR):
    for combo, settings, _ in read_clock_cases(golden):
        yield gold.dumps_line({"kind": "clock", "combo": combo, **settings})


def ideal_clock_lines(golden=gold.GOLDEN_DIR):
    for combo, _, result in read_clock_cases(golden):
        yield gold.dumps_line({"kind": "clock", "combo": combo, "start": result["etick"], "after1": result["after1"],
                               "after288": result["after288"]})


def compare_clock(cases, engine, tally):
    for combo, _, result in cases:
        got = engine.get(combo, {})
        tally.counts["sandbox combinations"] += 1
        compare_fields(tally, "E clock", combo, [
            ("start", result["etick"], got.get("start"), same_int),
            ("after 1 step", result["after1"], got.get("after1"), same_int),
            ("after 288 steps", result["after288"], got.get("after288"), same_int)])
