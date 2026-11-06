"""Reference model of the could-see rule (spec/render/vision.md), a spec-writer check and not engine code.

Builds the per-edge sight blocking of a square listing (the `vis` rows of the screen goldens) from the sprite flags of the install's tile
dump, and answers: is a line from the player's square to a target square blocked?  Several line algorithms are available so they can be
compared with the game's could-see flags (`flags & 4`).

Object states come from the sprite name: an open door is a sprite with the flag `open`; a curtain sprite with the property `IsClosedState`
is a closed curtain.  (The listing does not carry anything else; spec R-los-state is answered by this.)
"""
import glob
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GOLDEN = ROOT / ".local" / "golden" / "screens"

BLOCKED, CLEAR, THROUGH_WINDOW, THROUGH_OPEN_DOOR, THROUGH_CLOSED_DOOR = 0, 1, 2, 3, 4
IN_DIAG = [False]                # set while the two orthogonal steps of a diagonal step are tested
MID_SOLID = [True]               # hypothesis switch: do solid squares beside a diagonal step block it
DIAG_MODE = ["both"]            # how a diagonal step is tested (hypothesis switch of the boundary study)


def load_sprites():
    runs = sorted(glob.glob(str(ROOT / ".local" / "golden" / "tiles_dump" / "*" / "snapshots.jsonl")))
    out = {}
    for line in Path(runs[-1]).read_text().splitlines():
        d = json.loads(line)
        if d.get("kind") == "sprite":
            out[d["name"]] = {"flags": set(d["flags"]), "props": dict(d["props"]), "type": d["values"].get("getTileType", "o:").split(":", 1)[1]}
    return out


class Obj:
    """A special object (door, window, curtain, barricade) on one square."""

    def __init__(self, kind, north, open_=False, trans=False, edge_far=False):
        self.kind, self.north, self.open, self.trans, self.edge_far = kind, north, open_, trans, edge_far


class Sq:
    def __init__(self, x, y, z, flags, objects, sprites):
        self.x, self.y, self.z, self.flags = x, y, z, flags
        self.exists = bool(flags & 1)
        self.names = []
        self.fl = set()
        self.strips = set()
        self.special = []
        self.sprite_missing = []
        if not objects:
            return
        for entry in objects.split("|"):
            name = entry.split("#")[0].split(":")[0]
            listed_open = None                       # the open state the game holds ("op=1/0" after the "#"; absent in older listings)
            if "#" in entry:
                for kv in entry.split("#", 1)[1].split(";"):
                    if kv.startswith("op="):
                        listed_open = kv[3:] == "1"
            self.names.append(name)
            sp = sprites.get(name)
            if sp is not None:
                for axis in "NW":
                    # a tile with the cut flag of an edge and no transparent flag of that edge takes the square's transparent flag of that edge away (V31)
                    if f"cut{axis}" in sp["flags"] and f"transparent{axis}" not in sp["flags"] and "WallSE" not in sp["flags"]:
                        self.strips.add(f"transparent{axis}")
            if sp is None and name == "Curtain" and listed_open is not None:
                # a curtain the scene closed with the game's toggle has no sprite in the listing (only its class name); the scenes put such curtains on a north edge
                self.special.append(Obj("curtain", True, open_=listed_open, edge_far=False))
                continue
            if sp is None:
                self.sprite_missing.append(name)
                continue
            self.fl |= sp["flags"]
            ttype, props = sp["type"], sp["props"]
            if ttype in ("doorN", "doorW") and "DoorWallN" not in props and "DoorWallW" not in props:
                trans = "doorTrans" in props
                is_open = "open" in sp["flags"] if listed_open is None else listed_open
                garage = "GarageDoor" in props
                self.special.append(Obj("door", ttype == "doorN", is_open, trans or (garage and is_open)))
            elif "windowN" in sp["flags"] or "windowW" in sp["flags"]:
                if ttype not in ("wall",) and "WallN" not in props and "WallW" not in props:
                    self.special.append(Obj("window", "windowN" in sp["flags"]))
            elif ttype.startswith("curtain"):
                far = ttype in ("curtainE", "curtainS")
                self.special.append(Obj("curtain", ttype in ("curtainN", "curtainS"), open_=("IsClosedState" not in props) if listed_open is None else listed_open, edge_far=far))

    def has(self, f):
        return f in self.fl and f not in self.strips


class Grid:
    def __init__(self, vis, sprites):
        self.sq = {}
        for x, y, z, flags, r, g, b, objects in vis["squares"]:
            self.sq[(x, y, z)] = Sq(x, y, z, flags, objects, sprites)
        self._edge = {}

    def get(self, x, y, z):
        s = self.sq.get((x, y, z))
        return s if s is not None and s.exists else None

    # ---- static blocking of one edge (the squares' flags)
    def static_blocked(self, a, b):
        if abs(b.x - a.x) > 1 or abs(b.y - a.y) > 1:
            return False
        if b.has("trans") or a.has("trans"):
            return False
        if a.z != b.z:
            return self.level_blocked(a, b)
        col_n = b.y < a.y and a.has("collideN") and not a.has("transparentN") and not a.has("doorN")
        col_w = b.x < a.x and a.has("collideW") and not a.has("transparentW") and not a.has("doorW")
        col_s = b.y > a.y and b.has("collideN") and not b.has("transparentN") and not b.has("doorN")
        col_e = b.x > a.x and b.has("collideW") and not b.has("transparentW") and not b.has("doorW")
        if col_n or col_w or col_s or col_e:
            return True
        if (b.has("solid") or b.has("blocksight")) and not (IN_DIAG[0] and not MID_SOLID[0]):
            return True
        if b.x != a.x and b.y != a.y:
            ba, bb = self.get(a.x, b.y, a.z), self.get(b.x, a.y, a.z)
            for mid in (ba, bb):
                if mid is None:
                    continue
                if mid is not a and mid is not b:
                    pass
            IN_DIAG[0] = True
            try:
                for s1, s2 in ((a, ba), (a, bb), (b, ba), (b, bb)):
                    if s2 is not None and self.static_blocked(s1, s2):
                        return True
            finally:
                IN_DIAG[0] = False
        return False

    def level_blocked(self, a, b):
        if b.z > a.z:
            if b.has("solidfloor") and not b.has("transparentFloor"):
                return True
            if a.has("noStart"):
                return True
            s = self.get(a.x, a.y, b.z)
            return s is not None and s.has("solidfloor") and not s.has("transparentFloor")
        if a.has("solidfloor") and not a.has("transparentFloor"):
            return True
        if a.has("noStart"):
            return True
        s = self.get(b.x, b.y, a.z)
        return s is not None and s.has("solidfloor") and not s.has("transparentFloor")

    # ---- special objects
    @staticmethod
    def object_effect(obj, owner, frm, to):
        """BLOCKED, 'clear' (unblocked) or None (no effect) of one special object for the step frm to `to`."""
        if to.z != frm.z:
            return None
        here = frm is owner
        if obj.kind == "door":
            north = (not obj.north) if obj.open else obj.north
            passes = obj.trans or obj.open
            if here:
                hit = (north and to.y < frm.y) or (not north and to.x < frm.x)
            else:
                hit = (north and to.y > frm.y) or (not north and to.x > frm.x)
            return None if not hit else ("clear" if passes else BLOCKED)
        if obj.kind == "window":
            if here:
                hit = (obj.north and to.y < frm.y) or (not obj.north and to.x < frm.x)
            else:
                hit = (obj.north and to.y > frm.y) or (not obj.north and to.x > frm.x)
            return "clear" if hit else None
        if obj.kind == "curtain":
            low_side = (here and not obj.edge_far) or ((not here) and obj.edge_far)
            if low_side:
                hit = (obj.north and to.y < frm.y) or (not obj.north and to.x < frm.x)
            else:
                hit = (obj.north and to.y > frm.y) or (not obj.north and to.x > frm.x)
            return BLOCKED if hit and not obj.open else None
        return None

    def test_adjacent(self, a, dx, dy, dz=0, diag=False, ignore_doors=False):
        """testVisionAdjacent from square a towards (a.x+dx, a.y+dy)."""
        if not (-1 <= dx <= 1 and -1 <= dy <= 1 and -1 <= dz <= 1):
            return BLOCKED
        if dx != 0 and dy != 0 and diag:
            mode = DIAG_MODE[0]                      # 'both' (reference), 'a' (from the near square only), 'b' (from the far square only), 'none'
            if mode == "none":
                t = CLEAR
            elif mode == "b":
                t = CLEAR
            else:
                t = self.diag_check(a, dx, dy, dz, ignore_doors)
            if t != BLOCKED and mode in ("both", "b"):
                b = self.get(a.x + dx, a.y + dy, a.z + dz)
                if b is not None:
                    t = self.diag_check(b, -dx, -dy, -dz, ignore_doors)
            return t
        b = self.get(a.x + dx, a.y + dy, a.z + dz)
        ret = CLEAR
        if b is not None and b.z == a.z:
            for owner in (a, b):
                for obj in owner.special:
                    eff = self.object_effect(obj, owner, a, b)
                    if eff is None:
                        continue
                    if eff == "clear":
                        ret = THROUGH_WINDOW if obj.kind == "window" else (THROUGH_OPEN_DOOR if obj.open else THROUGH_CLOSED_DOOR)
                    elif eff == BLOCKED:
                        if obj.kind == "door" and ignore_doors:
                            continue
                        return BLOCKED
        elif b is not None and dz > 0 and b.has("exterior") and not a.has("exterior"):
            ret = BLOCKED
        if b is None:
            return ret if self.static_edge_none(a, dx, dy) else BLOCKED
        return BLOCKED if self.static_blocked(a, b) else ret

    def static_edge_none(self, a, dx, dy):
        return True

    def diag_check(self, a, x, y, z, ignore_doors):
        IN_DIAG[0] = True
        try:
            r1 = self.test_adjacent(a, x, 0, z, False, ignore_doors)
            if r1 == BLOCKED:
                return BLOCKED
            r2 = self.test_adjacent(a, 0, y, z, False, ignore_doors)
            if r2 == BLOCKED:
                return BLOCKED
        finally:
            IN_DIAG[0] = False
        if r1 == THROUGH_WINDOW or r2 == THROUGH_WINDOW:
            return THROUGH_WINDOW
        return self.test_adjacent(a, x, y, z, False, ignore_doors)

    # ---- line algorithms
    def line_clear(self, tx, ty, px, py, z, ignore_doors=False):
        """The game's own stepping (a line function Lua can call): from the target square towards the player's square, the major axis
        in whole squares, the minor coordinate floor(0.5 + start + slope * steps)."""
        x0, y0 = tx, ty
        dx, dy = px - x0, py - y0
        b = self.get(x0, y0, z)
        test = CLEAR
        if dx == 0 and dy == 0:
            return CLEAR
        steps = []
        if abs(dx) > abs(dy):
            m = dy / dx
            t = 0.5 + y0
            sx = 1 if dx > 0 else -1
            m *= sx
            while x0 != px:
                x0 += sx
                t += m
                steps.append((x0, int(t // 1)))
        else:
            m = dx / dy
            t = 0.5 + x0
            sy = 1 if dy > 0 else -1
            m *= sy
            while y0 != py:
                y0 += sy
                t += m
                steps.append((int(t // 1), y0))
        for (sx_, sy_) in steps:
            a = self.get(sx_, sy_, z)
            if a is not None and b is not None:
                new = self.test_adjacent(a, b.x - a.x, b.y - a.y, 0, True, ignore_doors)
                if new == BLOCKED:
                    return BLOCKED
                if test == CLEAR or (new == THROUGH_WINDOW and test == THROUGH_OPEN_DOOR):
                    test = new
                elif new == THROUGH_CLOSED_DOOR and test == THROUGH_OPEN_DOOR:
                    test = new
            b = a
        return test


def phase_names(run):
    """{(scene, phase index): phase name} from the `ready` rows of a golden run."""
    out = {}
    for line in open(GOLDEN / run / "mod_output.jsonl"):
        if '"kind": "ready"' not in line and '"kind":"ready"' not in line:
            continue
        d = json.loads(line)
        if d.get("kind") == "ready":
            out[(d["scene"], d.get("phase", 1))] = d.get("phase_name") or ""
    return out


def load_scene(run, scene=None, phase=None):
    """Yield (scene name, sidecar dict) of the `vis` rows of a golden run."""
    for line in open(GOLDEN / run / "mod_output.jsonl"):
        if '"kind": "vis"' not in line and '"kind":"vis"' not in line:
            continue
        d = json.loads(line)
        if d.get("kind") != "vis":
            continue
        if scene and d["scene"] != scene:
            continue
        if phase and d.get("phase") != phase:
            continue
        yield d["scene"], d


def line_squares(sx, sy, ex, ey):
    """Squares stepped from (sx, sy) to (ex, ey) by the game's own stepping (excluding the start)."""
    x0, y0 = sx, sy
    dx, dy = ex - x0, ey - y0
    out = []
    if dx == 0 and dy == 0:
        return out
    if abs(dx) > abs(dy):
        m = dy / dx
        t = 0.5 + y0
        step = 1 if dx > 0 else -1
        m *= step
        while x0 != ex:
            x0 += step
            t += m
            out.append((x0, int(t // 1)))
    else:
        m = dx / dy
        t = 0.5 + x0
        step = 1 if dy > 0 else -1
        m *= step
        while y0 != ey:
            y0 += step
            t += m
            out.append((int(t // 1), y0))
    return out


def walk_clear(grid, path, z=0, ignore_doors=False):
    """Walk a list of squares (including the start first) with the pairwise test; True when no step is blocked."""
    prev = None
    for (x, y) in path:
        a = grid.get(x, y, z)
        if prev is not None and a is not None:
            new = grid.test_adjacent(a, prev.x - a.x, prev.y - a.y, 0, True, ignore_doors)
            if new == BLOCKED:
                return False
        prev = a if a is not None else prev
    return True


from fractions import Fraction as F


def supercover(x0, y0, x1, y1, corner="diag"):
    """Squares crossed by the segment from the centre of (x0, y0) to the centre of (x1, y1), in order (exact arithmetic).
    corner: 'diag' = a ray through a grid corner steps diagonally; 'both' = it steps through both orthogonal squares (x first, then y)."""
    out = [(x0, y0)]
    x, y = x0, y0
    dx, dy = x1 - x0, y1 - y0
    sx = 1 if dx > 0 else -1
    sy = 1 if dy > 0 else -1
    # parametric: crossing x boundary k at t = (k*|..|) ; use integer scaling t in units of 1/(2*max)
    ax, ay = abs(dx), abs(dy)
    if ax == 0 and ay == 0:
        return out
    nx = ny = 0  # boundaries crossed so far
    while (x, y) != (x1, y1):
        # next x boundary at t = (2*nx+1)/(2*ax) ; next y boundary at t = (2*ny+1)/(2*ay)
        tx = F(2 * nx + 1, 2 * ax) if ax else None
        ty = F(2 * ny + 1, 2 * ay) if ay else None
        if tx is not None and (ty is None or tx < ty):
            x += sx
            nx += 1
        elif ty is not None and (tx is None or ty < tx):
            y += sy
            ny += 1
        else:
            if corner == "diag":
                x += sx
                y += sy
            else:
                x += sx
                out.append((x, y))
                y += sy
            nx += 1
            ny += 1
        out.append((x, y))
    return out


def line_squares_eps(sx, sy, ex, ey, eps):
    """Like line_squares but the minor coordinate is floor(t + eps) in exact arithmetic (eps tiny: its sign picks the side at a corner)."""
    x0, y0 = sx, sy
    dx, dy = ex - x0, ey - y0
    out = []
    if dx == 0 and dy == 0:
        return out
    if abs(dx) > abs(dy):
        m = F(dy, dx)
        t = F(1, 2) + y0
        step = 1 if dx > 0 else -1
        m *= step
        while x0 != ex:
            x0 += step
            t += m
            out.append((x0, int((t + eps) // 1)))
    else:
        m = F(dx, dy)
        t = F(1, 2) + x0
        step = 1 if dy > 0 else -1
        m *= step
        while y0 != ey:
            y0 += step
            t += m
            out.append((int((t + eps) // 1), y0))
    return out


EPS = F(1, 1000000)
# Line variants. corner_low / corner_high: the line from the target T to the player P, a line that lands exactly on a square corner takes the lower
# (north or west) / the higher square. fwd_low / fwd_high: the same stepping but starting at P (the squares visited differ), walked from T back to P.
# and_low / or_low: both directions with the low corner rule, required / either allowed. The 2025 hypotheses of vision.md V13 are tested with these.
VARIANTS = ("java", "corner_low", "corner_high", "fwd_low", "fwd_high", "and_low", "or_low", "and_all", "or_all")


def target_visible(grid, x, y, px, py, z, variant="corner_low"):
    """Could-see of one target square for a player on (px, py): the reference line rule.
    java        the game's own stepping as it is (minor coordinate floor of start + slope times steps, in floats)
    corner_low  the same with exact arithmetic where a line that lands exactly on a square corner takes the lower (north or west) square"""
    if (x, y) == (px, py):
        return True
    if variant == "java":
        return grid.line_clear(x, y, px, py, z) != BLOCKED
    if variant == "corner_low":
        return walk_clear(grid, [(x, y)] + line_squares_eps(x, y, px, py, -EPS), z)
    if variant == "corner_high":
        return walk_clear(grid, [(x, y)] + line_squares_eps(x, y, px, py, EPS), z)
    if variant in ("fwd_low", "fwd_high"):
        eps = -EPS if variant == "fwd_low" else EPS
        return walk_clear(grid, list(reversed([(px, py)] + line_squares_eps(px, py, x, y, eps))), z)
    parts = {"and_low": ("corner_low", "fwd_low"), "or_low": ("corner_low", "fwd_low"), "and_all": ("corner_low", "corner_high", "fwd_low", "fwd_high"),
             "or_all": ("corner_low", "corner_high", "fwd_low", "fwd_high")}[variant]
    results = [target_visible(grid, x, y, px, py, z, v) for v in parts]
    return all(results) if variant.startswith("and") else any(results)


def could_see_set(grid, px, py, z=0, variant="corner_low"):
    return {(s.x, s.y, s.z) for s in grid.sq.values() if s.exists and s.z == z and target_visible(grid, s.x, s.y, px, py, z, variant)}
