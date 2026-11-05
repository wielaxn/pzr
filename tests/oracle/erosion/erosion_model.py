"""Reference model of the erosion of one natural square (spec writer check for spec/data/erosion.md).

Not engine code. It turns what the map leaves on a square (the object list before erosion), the square's position numbers
(noise value, soil class, draw number), the erosion clock and the season state into the square's erosion records and its object
list after erosion, so that the rules of the spec can be compared with the oracle square by square (`check_model.py`).
The tables it uses are the spec's committed tables under `spec/data/erosion-*.tsv` and the draw table from
`.local/golden/erosion/draw-table-90x90.tsv` (never committed); nothing is read from the oracle's per-square data.
32-bit float arithmetic is emulated where a floor of a product could fall either side of an integer.
"""
import csv
import math
from pathlib import Path

import numpy as np

F32 = np.float32
ROOT = Path(__file__).resolve().parents[3]
DATA = ROOT / "spec" / "data"


def read_tsv(name):
    with open(DATA / name, newline="") as f:
        return list(csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"))


def load_draw_table():
    rows = (ROOT / ".local/golden/erosion/draw-table-90x90.tsv").read_text().split("\n")
    return [int(v) for row in rows if row.strip() for v in row.split("\t")]


LISTS = {}
for row in read_tsv("erosion-lists.tsv"):
    LISTS.setdefault((row["category"], int(row["soil"])), {})[int(row["slot"])] = int(row["kind"])
LISTS = {k: [v[i] for i in range(len(v))] for k, v in LISTS.items()}

KINDS = {}
for row in read_tsv("erosion-kinds.tsv"):
    KINDS[(row["category"], int(row["kind"]))] = row

CHANCE = {"tree": [0] * 100, "bush": [0] * 100, "plant": [0] * 100}
for row in read_tsv("erosion-chances.tsv"):
    e = int(row["noise"])
    for k in CHANCE:
        CHANCE[k][e] = int(row[k])

TREE_N, BUSH_N, PLANT_N = 11, 16, 24
SEASON_TABLE = {   # season id -> (display1, display2, split) per category family
    "tree": {5: (0, 0, False), 1: (1, 0, False), 2: (2, 3, True), 4: (4, 0, True)},
    "bush": {5: (0, 0, False), 1: (1, 0, False), 2: (2, 2, True), 4: (4, 0, True)},
    "plant": {5: (0, 0, False), 1: (1, 0, False), 2: (2, 2, True), 4: (4, 0, True)},
    "grass": {5: (5, 0, False), 1: (1, 0, False), 2: (2, 3, True), 4: (4, 5, True)},
}
PREVIOUS = {5: 4, 1: 5, 2: 1, 4: 2}


def draw_pick(r, n):
    """Index 0..n-1 drawn for a square whose table value is r."""
    return min(int(F32(F32(r) / F32(100.0)) * F32(n)), n - 1)


def magic_number(r):
    return F32(draw_pick(r, 100)) / F32(100.0)


def display_season(family, season, day, days, m):
    """The picture season of the day for this square (rule E3 generalised)."""
    table = SEASON_TABLE[family]
    s1, s2, split = table[season]
    half = F32(days) / F32(2.0)
    half_m = F32(half * m)
    if split and F32(day) >= F32(half + half_m):
        return s2
    if (split and F32(day) >= half_m) or F32(day) >= F32(F32(days) * m):
        return s1
    p1, p2, psplit = table[PREVIOUS[season]]
    return p2 if psplit else p1


def in_bloom(kind_row, season, day, days, m):
    """Whether a plant or bush of this kind shows its flower today (only in the summer season)."""
    if kind_row["flower"] != "1" or season != 2:
        return False
    half = F32(days) / F32(2.0)
    half_m = F32(half * m)
    total = F32(F32(days) - half_m)
    cur = F32(F32(day) - half_m)
    d_max = F32(total * F32(float(kind_row["bloom_end"])))
    d_min = F32(total * F32(float(kind_row["bloom_start"])))
    split = F32(F32(d_max - d_min) / F32(2.0))
    offset = F32(split * m)
    d_max = F32(F32(d_min + split) + offset)
    d_min = F32(d_min + offset)
    return bool(cur >= d_min and cur <= d_max)


def digits(name, prefix):
    return int(name[len(prefix):])


def floor_grass_type(floor_name):
    """Lower limit of the grass season from the floor under the overlay (1 none, 2 row 4, 3 row 6)."""
    if not floor_name.startswith("blends_natural_01_"):
        return 0
    n = int(floor_name[len("blends_natural_01_"):])
    row, col = n // 8, n % 8
    if row == 4 and (col == 0 or col >= 5):
        return 2
    if row == 6 and (col == 0 or col >= 5):
        return 3
    return 0


class Rec:
    def __init__(self, cat, kind, max_stage, spawn, stage, replaced_in_place, not_grass=False):
        self.cat, self.kind, self.max_stage, self.spawn, self.stage = cat, kind, max_stage, spawn, stage
        self.in_place, self.not_grass = replaced_in_place, not_grass
        self.placed = replaced_in_place   # the object exists in the list (renamed map object) or was added
        self.disp = -1


class PlantCycle:
    """Per plant kind and per list (spring pictures, autumn pictures): how many pictures have been handed out."""

    def __init__(self):
        self.next = {}

    def pick(self, kind, season):
        lst = 0 if season == 1 else 1
        i = (self.next.get((kind, lst), -1) + 2) % 8      # a placement asks the list twice and shows the second answer
        self.next[(kind, lst)] = i
        return 8 * lst + i


def tree_picture(kind_row, stage, disp):
    sheet = kind_row["sheet"]
    base = f"{sheet}_{stage}" if stage < 4 else None
    if stage == 4 or stage == 5:
        base = f"{sheet.replace('_1', 'JUMBO_1')}_{stage - 4}"
    elif stage == 6:
        base = f"{sheet.replace('_1', 'JUMBOXL_1')}_0"
    elif stage == 7:
        base = f"{sheet.replace('_1', 'JUMBOXXL_1')}_0"
    child = None
    if kind_row["seasonal"] == "1" and disp != 0:
        idx = {1: 2, 2: 3, 3: 4, 4: 5}[disp]
        if stage < 4:
            sid = idx * 4 + stage
            child = f"{sheet}_{sid}"
        elif stage in (4, 5):
            child = f"{sheet.replace('_1', 'JUMBO_1')}_{idx * 2 + stage - 4}"
        elif stage == 6:
            child = f"{sheet.replace('_1', 'JUMBOXL_1')}_{idx}"
        else:
            child = f"{sheet.replace('_1', 'JUMBOXXL_1')}_{idx}"
    return base, child


def bush_picture(kind, stage, disp, bloom, has_flower):
    trunk = kind % 8
    base = f"f_bushes_1_{trunk + 8 * stage}"
    child = None
    if disp == 1:
        child = f"f_bushes_1_{32 + trunk + 8 * stage}"
    elif disp == 4:
        child = f"f_bushes_1_{48 + trunk + 8 * stage}"
    elif disp == 2:
        child = f"f_bushes_1_{64 + kind + 32 * stage}"
    flower = f"f_bushes_1_{80 + kind + 32 * stage}" if (bloom and has_flower) else None
    return base, child, flower


def plant_picture(kind, disp, cycle):
    if disp in (1, 4):
        return f"d_plants_1_{cycle.pick(kind, disp)}"
    if disp == 2:
        offset = 16 if kind < 8 else (24 if kind < 16 else 32)
        return f"d_plants_1_{offset + kind}"
    return ""


def plant_flower(kind):
    offset = 16 if kind < 8 else (24 if kind < 16 else 32)
    return f"d_plants_1_{offset + kind + 8}"


def grass_picture(column, block, k):
    return f"e_newgrass_1_{24 * block + 8 * k + column}"


def process_square(pre, ext, e, soil, r, state, cycle, has_wall=False):
    """pre: list of sprite names before erosion; returns (records, post object texts, attached texts) or None if untouched.
    state: dict season, day, days, etick."""
    if not pre:
        return None
    floor_name = None
    for n in pre:     # the first solid floor
        if n.startswith(("blends_natural_01", "blends_street", "floors_", "blends_")):
            floor_name = n
            break
    if floor_name is None or not floor_name.startswith("blends_natural_01") or not ext:
        return None
    m = magic_number(r)
    objs = [[n, None] for n in pre]      # [sprite, name]
    recs = []
    size = len(objs)

    def rec_for(cat):
        for q in recs:
            if q.cat == cat:
                return q
        return None

    # --- the four natural categories in order, stop at the first that applies
    def trees_replace():
        for i in range(len(objs) - 1, 0, -1):
            n = objs[i][0]
            if n.startswith("jumbo_tree_01"):
                lst = LISTS[("tree", soil)]
                kind = lst[draw_pick(r, len(lst))] - 1
                ms = 5 + e // 51 - 1
                q = Rec("tree", kind, ms, 0, ms, True)
                recs.append(q)
                objs[i][1] = KINDS[("tree", kind)]["name"]
                return True
            if n.startswith("vegetation_trees"):
                lst = LISTS[("tree", soil)]
                kind = lst[draw_pick(r, len(lst))] - 1
                ms = 3 + e // 51 - 1
                q = Rec("tree", kind, ms, 0, ms, True)
                recs.append(q)
                objs[i][1] = KINDS[("tree", kind)]["name"]
                return True
            for t in range(TREE_N):
                sheet = KINDS[("tree", t)]["sheet"]
                if n.startswith(sheet):
                    recs.append(Rec("tree", t, 3, 0, 3, False))
                    del objs[i]
                    return True
                if n.startswith(sheet.replace("_1", "JUMBO_1")):
                    idx = int(n.rsplit("_", 1)[1])
                    recs.append(Rec("tree", t, 5, 0, 4 if idx % 2 == 0 else 5, False))
                    del objs[i]
                    return True
                for tag, ms in (("JUMBOXL_1", 6), ("JUMBOXXL_1", 7)):
                    if n.startswith(sheet.replace("_1", tag)):
                        recs.append(Rec("tree", t, ms, 0, ms, False))
                        del objs[i]
                        return True
        return False

    limit = 2 if has_wall else 1

    def trees_spawn():
        if size > limit:
            return False
        ch = CHANCE["tree"][e]
        if ch > 0 and draw_pick(r, 101) < ch:
            lst = LISTS[("tree", soil)]
            kind = lst[draw_pick(r, len(lst))] - 1
            recs.append(Rec("tree", kind, 2 + (e - 50) // 17 - 1, 130 - e, 0, False))
            return True
        return False

    def bush_replace():
        replaced = False
        for i in range(len(objs) - 1, 0, -1):
            n = objs[i][0]
            if n.startswith("vegetation_foliage"):
                lst = LISTS[("bush", soil)]
                kind = lst[draw_pick(r, len(lst))] - 1
                ms = e // 60
                q = rec_for("bush")
                if q is None:
                    q = Rec("bush", kind, ms, 0, ms, False)
                    recs.append(q)
                q.kind, q.max_stage, q.stage, q.spawn = kind, ms, ms, 0
                del objs[i]
                replaced = True
            elif n.startswith("f_bushes_1_"):
                q = rec_for("bush")
                if q is None:
                    q = Rec("bush", 0, 1, 0, 1, False)
                    recs.append(q)
                q.kind, q.max_stage, q.stage, q.spawn = int(n[len("f_bushes_1_"):]) % 16, 1, 1, 0
                del objs[i]
                replaced = True
        return replaced

    def bush_spawn():
        if size > limit:
            return False
        if draw_pick(r, 101) < CHANCE["bush"][e]:
            lst = LISTS[("bush", soil)]
            kind = lst[draw_pick(r, len(lst))] - 1
            recs.append(Rec("bush", kind, e // 60, 100 - e, 0, False))
            return True
        return False

    def plants_replace():
        for i in range(len(objs) - 1, 0, -1):
            n = objs[i][0]
            if n.startswith("d_plants_1_"):
                pid = int(n[len("d_plants_1_"):])
                kind = pid % 8 if pid < 32 else (pid % 8 + 8 if pid < 48 else pid % 8 + 16)
                recs.append(Rec("plant", kind, 0, 0, 0, False))
                del objs[i]
                return True
            if n in ("vegetation_groundcover_01_16", "vegetation_groundcover_01_17") or n in tuple(
                    f"vegetation_groundcover_01_{k}" for k in range(18, 24)):
                kind = 21 if n.endswith(("_16", "_17")) else draw_pick(r, PLANT_N)
                recs.append(Rec("plant", kind, 0, 0, 0, False))
                del objs[i]
                j = i - 1
                while j > 0:
                    if objs[j][0].startswith("vegetation_groundcover_01_"):
                        del objs[j]
                    j -= 1
                return True
        return False

    def plants_spawn():
        if size > limit:
            return False
        if draw_pick(r, 101) < CHANCE["plant"][e]:
            lst = LISTS[("plant", soil)]
            recs.append(Rec("plant", lst[draw_pick(r, len(lst))] - 1, 0, 100 - e, 0, False))
            return True
        return False

    def grass_replace():
        for i in range(len(objs) - 1, 0, -1):
            n = objs[i][0]
            if n.startswith("blends_grassoverlays_01"):
                idx = int(n.rsplit("_", 1)[1])
                if 0 <= idx <= 21:
                    n2 = 24 + idx
                elif 22 <= idx <= 45:
                    n2 = 48 + idx - 22
                elif 48 <= idx <= 69:
                    n2 = 72 + idx - 48
                else:
                    n2 = None
                if n2 is not None and (n2 % 24) % 8 <= 5:
                    n = f"e_newgrass_1_{n2}"
                    objs[i][0] = n
            if n.startswith("e_newgrass_1_"):
                num = int(n[len("e_newgrass_1_"):])
                col, k = (num % 24) % 8, (num % 24) // 8      # k: picture row 0 grown, 1 half, 2 young
                if col <= 5:
                    recs.append(Rec("grass", col, 2, 0, 2 - k, True))
                    objs[i][1] = "Grass"
                    return True
        return False

    for replace, spawn in ((trees_replace, trees_spawn), (bush_replace, bush_spawn), (plants_replace, plants_spawn), (grass_replace, lambda: False)):
        if replace() or spawn():
            break
    if not recs:
        return None

    # --- the update pass
    attached = {}
    season, day, days, etick = state["season"], state["day"], state["days"], state["etick"]
    for q in recs:
        if etick < q.spawn:
            continue
        if q.cat == "grass":
            stage = min(q.max_stage, int(math.floor((etick - q.spawn) / (60 / (q.max_stage + 1.0)))))
            if q.stage == q.max_stage:
                stage = q.max_stage
            disp = display_season("grass", season, day, days, m)
            g = floor_grass_type(floor_name)
            if g == 2:
                disp = max(disp, 3)
            elif g == 3:
                disp = max(disp, 4)
            block = disp - 1
            for o in objs:
                if o[1] == "Grass" and o[0].startswith("e_newgrass_1_"):
                    o[0] = grass_picture(q.kind, block, 2 - stage)
                    break
            q.stage, q.disp = stage, disp
        elif q.cat in ("tree", "bush"):
            kind_row = KINDS[(q.cat, q.kind)]
            cyc = float(kind_row["cycle"])
            stage = int(math.floor((etick - q.spawn) / (cyc / (q.max_stage + 1.0))))
            stage = max(stage, q.stage)
            stage = min(stage, q.max_stage)
            fam = "tree" if q.cat == "tree" else "bush"
            disp = display_season(fam, season, day, days, m)
            bloom = in_bloom(kind_row, season, day, days, m) if q.cat == "bush" else False
            if q.cat == "tree":
                base, child = tree_picture(kind_row, stage, disp)
                flower = None
            else:
                base, child, flower = bush_picture(q.kind, stage, disp, bloom, kind_row["flower"] == "1")
            name = kind_row["name"]
            att = [x for x in (child, flower) if x]
            if q.in_place:
                for o in objs:
                    if o[1] == name:
                        o[0] = base
                        attached[id(o)] = att
                        break
            else:
                o = [base, name]
                objs.append(o)
                attached[id(o)] = att
            q.stage, q.disp = stage, disp
        else:  # plant
            kind_row = KINDS[("plant", q.kind)]
            disp = display_season("plant", season, day, days, m)
            bloom = in_bloom(kind_row, season, day, days, m)
            pic = plant_picture(q.kind, disp, cycle)
            o = [pic, kind_row["name"]]
            objs.append(o)
            attached[id(o)] = [plant_flower(q.kind)] if bloom else []
            q.stage, q.disp = 0, disp
    texts = ["|".join(n for n in [o[0] + (("~" + o[1]) if o[1] is not None else "")]) for o in objs]
    att_texts = ["+".join(attached.get(id(o), [])) for o in objs]
    return recs, texts, att_texts


def record_text(q):
    """The record in the dump's text form (class|field=value;...)."""
    cls = {"tree": "NatureTrees", "bush": "NatureBush", "plant": "NaturePlants", "grass": "NatureGeneric"}[q.cat]
    if q.cat == "plant":
        return f"{cls}|gameObj={q.kind};spawnTime={q.spawn}"
    if q.cat == "grass":
        return f"{cls}|gameObj={q.kind};maxStage={q.max_stage};notGrass=false;spawnTime={q.spawn}"
    return f"{cls}|gameObj={q.kind};maxStage={q.max_stage};spawnTime={q.spawn}"
