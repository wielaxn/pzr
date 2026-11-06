#!/usr/bin/env python3
"""Checks the lighting rules of spec/render/lighting.md (Li8 and later) against golden screen runs of the scenes `r_lt_*`.

    python3 tests/oracle/render/check_lighting.py [--run NAME=RUN_ID ...] [--only SECTION ...] [--list]

Every section prints `agree X of Y, differ Z`; the exit status is 1 when any section has a difference. Sections marked "info" print a measurement
that the spec states as a fact with a count but that no model reproduces exactly (those never change the exit status).
The runs are golden folders under `.local/golden/screens/` (never committed): the scenes are made by `tools/oracle/screen_scenes/make_light_scenes.py`
and run by `tools/oracle/screens.py` (see the header of that file for the command of each run).  Python 3.11+, numpy, Pillow.
"""
import argparse
import collections
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import light_reader as L  # noqa: E402
import model_light as M   # noqa: E402
from common import Run    # noqa: E402

# default run per part (golden folders); override with --run NAME=RUN_ID
RUNS = {
    "lamps": "lt-e8", "sweep": "lt-e8", "interior": "lt-e8", "torch": "lt-e8", "source": "lt-e8", "switch": "lt-e8",
    "colours": "lt-c1", "place": "lt-e6", "alpha": "lt-e6", "objects": "lt-e6", "weather": "lt-e6", "windows": "lt-e6",
    "natural": "lt-e5", "day": "lt-day4,lt-e19,lt-w3,lt-w5", "season": "lt-p1b,lt-p10,lt-q4,lt-q7,lt-q10", "finalpass": "lt-e11", "sprites": "lt-e11", "generator": "lt-e11", "nightvision": "lt-e12", "vision": "lt-e9", "rain": "lt-e12", "flow": "lt-e6", "moon": "lt-e6", "heldlight": "lt-r7", "nightdark": "lt-ndw1", "conemodel": "lt-r5",
}
FIELD = (10652, 9311)
DOORWAY = (10700, 9383)
LIT = 12                      # flags: could see (4) and seen (8): the squares that carry the ground light
RESULTS = []


def report(name, agree, total, info=False, note=""):
    differ = total - agree
    RESULTS.append((name, agree, total, info))
    tag = "info" if info else ("ok  " if differ == 0 else "FAIL")
    print(f"[{tag}] {name}: agree {agree} of {total}, differ {differ}" + (f"  ({note})" if note else ""))


def outdoor_ground(sq):
    """The light bytes most open lit squares without objects share (the ground light of the scene)."""
    vals = [tuple(np.rint(r * 255).astype(int)) for r, f, o in zip(sq.rgb, sq.flags, sq.objects)
            if (f & LIT) == LIT and (f & 16) and r[0] >= 0 and "|" not in o]
    return np.array(collections.Counter(vals).most_common(1)[0][0])


def climate_of(run, shot):
    cam = L.camera(run, shot)
    ext = cam["colours"]["globalColour"]["ext"]
    alpha = ext[3] if len(ext) > 3 and ext[3] >= 0 else 1.0
    return cam["ambient"], cam["night"], ext[:3], alpha


# ---------------------------------------------------------------- Li8, Li9: plain lamps
def sec_lamps(run):
    for scene in ("r_lt_lamps", "r_lt_lamps_a25"):
        lit_ok = lit_n = edge_ok = edge_n = 0
        for shot in sorted(n for n in run.sidecars if n.startswith(scene + "__")):
            sc = run.sidecars[shot]
            phase = sc["scene"]["phases"][sc["phase"]["phase"] - 1]
            sq = L.squares(run, shot)
            read = sq.read()
            amb, night, colour, alpha = climate_of(run, shot)
            base = M.ground_light(colour, alpha, amb, night)
            lamps = phase["lamps"]
            lamp_max = M.stack([M.lamp_light(sq.x - l["x"], sq.y - l["y"], l["radius"], tuple(1 if v >= 0.5 else 0 for v in (l["r"], l["g"], l["b"]))) for l in lamps])
            lit = (sq.flags & LIT) == LIT
            got = np.rint(sq.rgb * 255).astype(int)
            pred = np.where(lit[:, None], np.maximum(lamp_max, base), lamp_max)
            good = (pred == got).all(axis=1)
            lit_n += int((lit & read).sum())
            lit_ok += int((lit & read & good).sum())
            # squares never seen and next to seen ones carry a fraction of the base: Li2 (a half or two thirds of it, with a lamp's light on top)
            edge = ~lit & read & ~good
            frac = [np.floor(base * f).astype(int) for f in (0.25, 0.5, 2 / 3, 0.75)]
            for i in np.where(edge)[0]:
                edge_n += 1
                if any((np.maximum(lamp_max[i], fr) == got[i]).all() for fr in frac):
                    edge_ok += 1
        report(f"Li8/Li9 {scene}: squares seen and could-see = the strongest of base and lamps", lit_ok, lit_n)
        report(f"Li2/Li9 {scene}: unseen squares that differ from the lamps alone are a quarter, half, two thirds or three quarters of the base", edge_ok, edge_n,
               info=False)


# ---------------------------------------------------------------- Li10, Li11: the ground light law
def sec_sweep(run):
    ok = n = 0
    for shot in sorted(x for x in run.sidecars if x.startswith("r_lt_sweep__")):
        sq = L.squares(run, shot)
        amb, night, colour, alpha = climate_of(run, shot)
        got = outdoor_ground(sq)
        ok += int((M.ground_light(colour, alpha, amb, night) == got).all())
        n += 1
    report("Li10 ground light law, white colour, 87 combinations of ambient (0 to 0.7) and night strength (0, 0.5, 1)", ok, n)


def sec_override(run, prefix, label):
    ok = n = 0
    for shot in sorted(x for x in run.sidecars if x.startswith(prefix)):
        sq = L.squares(run, shot)
        amb, night, colour, alpha = climate_of(run, shot)
        ok += int((M.ground_light(colour, alpha, amb, night) == outdoor_ground(sq)).all())
        n += 1
    report(label, ok, n)


def sec_colours(run):
    ok = n = 0
    for shot in sorted(x for x in run.sidecars if x.startswith("r_lt_c_") and not x.endswith("none")):
        sq = L.squares(run, shot)
        amb, night, colour, alpha = climate_of(run, shot)
        ok += int((M.ground_light(colour, 1.0, amb, night) == outdoor_ground(sq)).all())     # these overrides carry alpha 1
        n += 1
    report("Li11 climate colour with alpha 1 (white, greys, red, green, blue, black): channel order and cap", ok, n)


def sec_place(run):
    sec_override(run, "r_lt_loc_", "Li10 the ground law at eight places, three states each (no dependence on where the player stands)")


def sec_alpha(run):
    sec_override(run, "r_lt_al_", "Li11 colour alpha 0 to 1.5 at the night state and at a lit-ground state")


def sec_natural(run):
    """The natural night (the game's own colour, alpha 0.8, read from the server probe l5) and the same numbers put back by overrides (alpha 1): the law with the right alpha."""
    ok = n = 0
    for shot in sorted(x for x in run.sidecars if x.startswith("r_lt_id_")):
        sq = L.squares(run, shot)
        amb, night, colour, alpha = climate_of(run, shot)
        if not shot.endswith("_colour"):
            alpha = 0.8
        ok += int((M.ground_light(colour, alpha, amb, night) == outdoor_ground(sq)).all())
        n += 1
    report("Li11 natural night (colour alpha 0.8) and, in the last scene, the same colour put back by an override (alpha 1)", ok, n)


def sec_day(run, label=""):
    """Every trace sample of the whole-day runs: the open square of the trace against the law with the climate numbers the client held at that frame (alpha recorded).
    The light follows the held numbers within 3 bytes at this frame or at the frame 150 before (the ground changes in one step up to about 100 frames after the numbers do, and the
    slow drift of the evening colour is followed a little behind); the count of exact samples is printed."""
    by = {}
    for row in run_rows(run, "trace"):
        by.setdefault(row["scene"], []).append(row)
    exact = within = n = 0
    worst = 0
    for rows in by.values():
        rows.sort(key=lambda r: r["n"])
        preds = []
        for row in rows:
            cam = row["cam"]
            ext = cam["colours"]["globalColour"]["ext"]
            preds.append(M.ground_light(ext[:3], ext[3], cam["ambient"], cam["night"]) if len(ext) > 3 and ext[3] >= 0 else None)
        for i, row in enumerate(rows):
            sample = [q for q in row["sq"] if (q[0], q[1]) == (DOORWAY[0] + 6, DOORWAY[1] - 6)]
            if not sample or sample[0][3] & LIT != LIT or preds[i] is None:
                continue
            got = np.rint(np.array(sample[0][4:7]) * 255).astype(int)
            d0 = int(np.abs(preds[i] - got).max())
            d1 = int(np.abs(preds[i - 1] - got).max()) if i > 0 and preds[i - 1] is not None else 99
            n += 1
            exact += int(d0 == 0)
            within += int(min(d0, d1) <= 3)
            worst = max(worst, d0)
    report(f"Li10/Li11 natural trace samples {label}(dusk, night, dawn, day), within 3 bytes of the law at this frame or 150 frames before", within, n,
           note=f"{exact} samples exact; largest difference at one frame {worst} bytes")


def run_rows(run, kind):
    import json
    path = run.dir / "mod_output.jsonl"
    return [r for r in (json.loads(l) for l in path.read_text().splitlines() if f'"kind": "{kind}"' in l)]


# ---------------------------------------------------------------- Li12: objects
def undo_contrast(c):
    return np.clip((c - 0.4) / 1.2 + 0.4, 0, 1)


def sec_objects(run):
    off = run.image("r_lt_obj_off") / 255.0
    fld = run.image("r_lt_field_off") / 255.0
    mask = (np.abs(off - fld).max(axis=2) > 0.08) & (fld.sum(axis=2) > 0.05) & (off.min(axis=2) > 0.15)
    ok = n = 0
    for k in range(5):
        shot = f"r_lt_obj_on__a{k}"
        on = run.image(shot) / 255.0
        sq = L.squares(run, shot)
        light = float(sq.at(FIELD[0], FIELD[1] - 2)[0])
        ratio = undo_contrast(on[mask]) / np.maximum(undo_contrast(off[mask]), 1e-3)
        n += 1
        ok += int(abs(float(np.median(ratio)) - light) <= 0.004)
    report("Li12 sprite pixels (walls, door, window, table, chair, bed, floor) = sprite colour x square light, five light levels, median ratio within 0.004", ok, n)


# ---------------------------------------------------------------- Li13: the final pass and the desaturation float
def sec_finalpass(run):
    ref = run.image("r_lt_fp_rest").astype(float)
    mask = ref.sum(axis=2) > 30
    ok = n = 0
    for tag, d in (("des35", 0.35), ("des70", 0.7), ("des100", 1.0)):
        im = run.image("r_lt_fp_" + tag).astype(float)
        pred = M.final_pass_extra_desaturation(ref, d, L.camera(run, "r_lt_fp_" + tag)["daylight"])
        within = (np.abs(pred - im).max(axis=2) <= 2)[mask]
        n += int(within.size)
        ok += int(within.sum())
    report("Li13 picture moved toward its luma by the desaturation value times the daylight strength: pixels within 2 of 255", ok, n, info=True,
           note="98.5 to 98.8 percent; the rest are the rain streaks and the one-pixel filter")


def sec_season(run_id):
    """Li13: worlds started in January, April, July and October with the lighting off: the picture with the desaturation overridden to 0.038 moved by w = d x daylight to the natural d
    (and to the overrides 0.36 and 1.0 where the run has them) reproduces the other pictures: pixels within 2 of 255."""
    run = Run(run_id)
    source = "r_lt_m_d038"
    for dst in ("r_doorway", "r_lt_m_d360", "r_lt_m_d100"):
        if dst not in run.sidecars or source not in run.sidecars:
            continue
        a, b = run.image(source).astype(float), run.image(dst).astype(float)
        cs, cd = L.camera(run, source), L.camera(run, dst)
        ws, wd = cs["desaturation"] * cs["daylight"], cd["desaturation"] * cd["daylight"]
        y = (a @ M.LUMA)[..., None]
        pred = (1 - wd) * ((a - ws * y) / (1 - ws)) + wd * y
        mask = (a.sum(axis=2) > 60) & (b.sum(axis=2) > 60)
        within = (np.abs(pred - b).max(axis=2) <= 2)[mask]
        report(f"Li13 season [{run_id}] picture at d={cd['desaturation']:.3f}, daylight {cd['daylight']:.3f} from the picture at d=0.038: pixels within 2 of 255", int(within.sum()), int(within.size), info=True)


def sec_sprites(run):
    """Li13: the sprites of r_sprites with the desaturation value overridden to 0, 0.35 and 1.0: the total desaturation of the final pass is 1 - 0.9 (1 - d x daylight)."""
    import check_final_pass as F
    from common import Sprites
    sprites = Sprites()
    ts = np.arange(0.0, 0.7, 0.01)
    ok = 0
    notes = []
    for prefix, d in (("r_lt_spr_d00__", 0.0), ("r_lt_spr_d35__", 0.35), ("r_lt_spr_d100__", 1.0)):
        errs = []
        for name in sorted(run.names(prefix)):
            got = F.sprite_pixels(run, sprites, name)
            if got is None:
                continue
            pad, mask, stock = got
            h, w = mask.shape
            e = []
            for t in ts:
                y = (F.resample(pad) @ F.LUMA)[..., None]
                c = F.resample(pad) * (1 - t) + y * t
                pred = np.clip(F.CONTRAST * (c - F.GREY) + F.GREY, 0, 1)[2:h + 2, 2:w + 2] * 255
                e.append(np.abs(pred[mask] - stock[mask]).mean())
            if min(e) < 3.0:        # the sprites that sit where the model puts them
                errs.append(e)
        best = float(ts[np.mean(errs, axis=0).argmin()])
        model = 1 - 0.9 * (1 - d * L.camera(run, [x for x in sorted(run.names(prefix))][0])["daylight"])
        ok += int(abs(best - model) <= 0.011)
        notes.append(f"d={d}: best {best:.2f} model {model:.3f} on {len(errs)} sprites")
    report("Li13 total desaturation of the final pass = 1 - 0.9 (1 - d x daylight) (best fitting value within 0.011)", ok, 3, info=True, note="; ".join(notes))


# ---------------------------------------------------------------- Li14: weather floats
def sec_weather(run):
    base = run.image("r_lt_wx_on__base").astype(float)
    ok = n = 0
    for tag in ("on", "off"):
        for chan in ("cloud", "fog", "rain", "wind"):
            for v in ("025", "050", "075", "100"):
                shot = f"r_lt_wx_{tag}__{chan}{v}"
                sq = L.squares(run, shot)
                n += 1
                ok += int((outdoor_ground(sq) == outdoor_ground(L.squares(run, f"r_lt_wx_{tag}__base"))).all())
    report("Li14 cloud, fog, rain and wind values leave the ground light unchanged (lighting on and off, four strengths each)", ok, n)
    cloud_ok = cloud_n = 0
    for v, c in (("025", 0.25), ("050", 0.5), ("075", 0.75), ("100", 1.0)):
        im = run.image("r_lt_wx_on__cloud" + v).astype(float)
        okm = base.sum(axis=2) > 60
        slope = float((base[okm] * im[okm]).sum() / (base[okm] ** 2).sum())
        cloud_n += 1
        cloud_ok += int(abs(slope - (1 - 0.2 * c)) <= 0.004)
    report("Li14 cloud darkens the picture on average by 1 - 0.2 x cloud (slope through the origin within 0.004)", cloud_ok, cloud_n, info=True)


# ---------------------------------------------------------------- Li15, Li16, Li17: real sources
def sec_source(run):
    sq = L.squares(run, "r_lt_source__fire")
    base = np.array(M.ground_light((0.31, 0.31, 0.31), 1.0, 0.0, 1.0))
    ok = n = 0
    for x, y, rgb, f in zip(sq.x, sq.y, sq.rgb, sq.flags):
        dx, dy = x - (FIELD[0] + 3), y - FIELD[1]
        if rgb[0] < 0 or (f & LIT) != LIT or abs(dx) > 7 or abs(dy) > 7:
            continue
        lamp = M.source_light(np.array([dx]), np.array([dy]), M.FIRE_RADIUS, M.FIRE_COLOUR)[0]
        n += 1
        ok += int((np.maximum(lamp, base) == np.rint(rgb * 255).astype(int)).all())
    report("Li16 a fire: radius 5, colour (255, 89, 0), squares within 7 of it", ok, n)


def sec_switch(run):
    def grid(shot):
        sq = L.squares(run, shot)
        return {(int(x) - DOORWAY[0], int(y) - DOORWAY[1]): np.rint(r * 255).astype(int) for x, y, r in zip(sq.x, sq.y, sq.rgb) if r[0] >= 0}
    asis, off = grid("r_lt_switch__asis"), grid("r_lt_switch__off_10700_9382")
    lamp = (0, -1)
    ok = n = 0
    for k, v in asis.items():
        if k not in off or (v == off[k]).all():
            continue
        st = M.lamp_strength(k[0] - lamp[0], k[1] - lamp[1], M.WALL_LAMP_RADIUS)
        pred = np.maximum(off[k], np.floor(np.float32(st) * np.array(M.WALL_LAMP_COLOUR, dtype=np.float32) * np.float32(255)).astype(int))
        n += 1
        ok += int((pred == v).all())
    report("Li15 the outdoor wall lamp switched off: every square that changes was lit by radius 6, colour (255, 200, 160)", ok, n)
    inside = match = 0
    for k, v in asis.items():
        if k not in off:
            continue
        st = M.lamp_strength(k[0] - lamp[0], k[1] - lamp[1], M.WALL_LAMP_RADIUS)
        if st <= 0:
            continue
        inside += 1
        pred = np.maximum(off[k], np.floor(np.float32(st) * np.array(M.WALL_LAMP_COLOUR, dtype=np.float32) * np.float32(255)).astype(int))
        match += int((pred == v).all())
    report("Li15 squares inside the wall lamp's radius that read the model (the others are behind the house wall and read 0)", match, inside, info=True)
    sq = L.squares(run, "r_lt_switch__asis")
    room = {(int(x) - DOORWAY[0], int(y) - DOORWAY[1]) for x, y, f in zip(sq.x, sq.y, sq.flags) if f & 32}
    on_room = grid("r_lt_switch__asis")
    room_off = grid("r_lt_switch__off_10694_9382")
    changed = [k for k in on_room if k in room and k in room_off and (on_room[k] != room_off[k]).any()]
    plateau = [k for k in changed if (on_room[k] == np.array(M.ROOM_LIGHT_BYTES)).all()]
    # a lit room light puts its colour on every square of its room; the changed squares of the room that are not that colour are the room's edge (half and two thirds of it)
    fractions = {tuple(np.floor(np.array(M.ROOM_LIGHT_BYTES) * f).astype(int)) for f in (0.5, 2 / 3, 0.25, 0.75)}
    edge = [k for k in changed if tuple(on_room[k]) in fractions]
    report("Li17 a lit room light: the room squares it changes are the room colour (229, 216, 209) or a half, two thirds, a quarter or three quarters of it", len(plateau) + len(edge),
           len(changed), note=f"{len(plateau)} full colour, {len(edge)} edge values")


def sec_nightvision(run):
    """Li23: with Night Vision the ground follows the law with the ambient value held up to 0.2 (13 states, white colour); without the trait (plain and Eagle Eyed runs) the plain law."""
    ok = n = 0
    for shot in sorted(x for x in run.sidecars if x.startswith("r_lt_vc_nv__")):
        sq = L.squares(run, shot)
        amb, night, colour, alpha = climate_of(run, shot)
        ok += int((M.ground_light((1, 1, 1), 1.0, amb, night, night_vision=True) == outdoor_ground(sq)).all())
        n += 1
    report("Li23 Night Vision: the ground law with the ambient value held up to 0.2", ok, n)
    plain = Run(RUNS["finalpass"])
    ok2 = n2 = 0
    for tag in ("plain", "ee"):
        for shot in sorted(x for x in plain.sidecars if x.startswith(f"r_lt_vc_{tag}__")):
            sq = L.squares(plain, shot)
            amb, night, colour, alpha = climate_of(plain, shot)
            ok2 += int((M.ground_light((1, 1, 1), 1.0, amb, night) == outdoor_ground(sq)).all())
            n2 += 1
    report("Li23 no trait and Eagle Eyed: the plain ground law", ok2, n2)


def sec_generator(run):
    """Li24: with the grid power off a room light is out; a started generator beside the house brings the whole listing back to the grid-on values."""
    def grid(shot):
        sq = L.squares(run, shot)
        return {(int(x), int(y)): tuple(np.rint(r * 255).astype(int)) for x, y, r in zip(sq.x, sq.y, sq.rgb) if r[0] >= 0}
    on, off, gen = grid("r_lt_gen__grid_on"), grid("r_lt_gen__grid_off"), grid("r_lt_gen__grid_off_generator")
    same = sum(1 for k in on if k in gen and on[k] == gen[k])
    report("Li24 grid power off + generator: every listed square equals the grid-on value", same, len([k for k in on if k in gen]))
    room = tuple(M.ROOM_LIGHT_BYTES)
    report("Li24 grid power off alone: no square reads the room light's colour (it reads it on 26 squares with the power on)", int(not any(v == room for v in off.values())) + int(sum(1 for v in on.values() if v == room) == 26), 2)


def sec_torch(run):
    P = FIELD
    rows = []
    for facing, k in (("E", 0), ("N", 0)):
        sq = L.squares(run, f"r_lt_torch_{facing}__a{k}")
        base = int(np.bincount(np.rint(sq.rgb[sq.read()][:, 0] * 255).astype(int)).argmax())
        above = int(((np.rint(sq.rgb[:, 0] * 255) > base + 1) & sq.read()).sum())
        rows.append((facing, base, above))
    report("Li18 a lit hand torch lights a lobe ahead of the player (squares above the base)", sum(1 for r in rows if 180 <= r[2] <= 200), len(rows), info=True,
           note="; ".join(f"facing {f}: base {b}, {a} squares" for f, b, a in rows))


# ---------------------------------------------------------------- Li19, Li20: rooms
def sec_interior(run):
    ok = n = 0
    for tag in ("white", "grey", "night"):
        for ph in ("n0_a0", "n0_a2", "n0_a4", "n0_a6", "n1_a0", "n1_a2", "n1_a4"):
            sq = L.squares(run, f"r_lt_in_{tag}__{ph}")
            ground = outdoor_ground(sq)
            room = (sq.flags & 32 > 0) & (sq.flags & 8 > 0) & sq.read()
            vals = np.rint(sq.rgb[room][:, 0] * 255).astype(int)
            # every room square that no lamp reaches is the ground light minus a whole number of 16 (the loss of one step), down to the 8th step
            plain = vals[(vals <= ground[0])]
            steps = (ground[0] - plain)
            good = ((steps % 16 == 0) & (steps <= 128)) | (plain == 0) | (plain < ground[0] - 128)
            n += int(plain.size)
            ok += int(good.sum())
    report("Li19 room squares in daylight: the ground light minus 16 per step, at most 8 steps (curtains shut, lights off), interior colour irrelevant", ok, n, info=True)


def window_steps(run, shot, ground, door_cost=1):
    """Li19: steps of 16 from the doorway square (0) and from every window square whose curtain is open or missing (1), over four-neighbour steps through the room's squares;
    entering the square of a closed inner door costs `door_cost` steps."""
    import heapq
    rows = run.sidecars[shot]["visibility"]["squares"]
    val, obj = {}, {}
    for x, y, z, f, r, g, b, o in rows:
        k = (x - DOORWAY[0], y - DOORWAY[1])
        val[k], obj[k] = (round(r * 255), f), o
    room = {k for k, (v, f) in val.items() if f & 32 and v > 0}
    src = {(0, 0): 0}
    for k, o in obj.items():
        items = o.split("|")
        curtain = [t for t in items if "curtains" in t]
        window = [t for t in items if "fixtures_windows_01" in t]
        if curtain and "#op=1" in curtain[0] or (window and not curtain):
            src[k] = 1
    doors = {k for k, o in obj.items() if "fixtures_doors_01" in o and k != (0, 0)}
    dist = dict(src)
    queue = [(d, k) for k, d in src.items()]
    heapq.heapify(queue)
    nodes = room | set(src)
    while queue:
        d, k = heapq.heappop(queue)
        if d > dist.get(k, 99):
            continue
        for dd in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            n = (k[0] + dd[0], k[1] + dd[1])
            if n not in nodes:
                continue
            nd = d + (door_cost if n in doors else 1)
            if nd < dist.get(n, 99):
                dist[n] = nd
                heapq.heappush(queue, (nd, n))
    ok = n = 0
    for k in room:
        obs = (ground - val[k][0]) / 16
        if abs(obs - round(obs)) > 0.01 or val[k][0] <= 0:
            continue
        n += 1
        ok += int(dist.get(k) == round(obs))
    return ok, n


def sec_windows(run):
    for cost in (1, 0):
        ok = n = 0
        for shot in ("r_lt_win_day__dark_rooms", "r_lt_win_day__curtain_closed_10692_9384", "r_lt_win_day__front_door_open", "r_lt_win_day__door_open_10698_9382"):
            a, b = window_steps(run, shot, 249, cost)
            ok, n = ok + a, n + b
        report(f"Li19 room squares in the open-curtain state equal the ground (249) minus 16 times the four-neighbour step count (a closed inner door's square costs {cost})", ok, n, info=True,
               note="four phases of the doorway house at ambient 0.4")


def sec_heldlight(run):
    """Li18: held light items. Over a black ground (the exterior colour black) every listed square of the 11 items equals the law of model_light.held_light_bytes within two bytes
    (lt-r7 scene r_lt_tl, zoomed out so the whole lobe is in the picture); over the lit ground (ambient 0 to 0.4, white colour) the hand torch adds to the ground per channel."""
    items = [s for s in sorted(run.sidecars) if s.startswith("r_lt_tl__") and not s.endswith(("_off", "_both", "_secondary", "_c000", "plain"))]
    seen_items, ok, n = set(), 0, 0
    for shot in items:
        item = shot.split("__")[1].split("_c0")[0].split("_c1")[0]
        if item not in M.HELD_LIGHT_ITEMS or item in seen_items:
            continue
        seen_items.add(item)
        sq = L.squares(run, shot)
        for i in range(len(sq.x)):
            if sq.rgb[i, 0] < 0 or not sq.flags[i] & L.CAN_SEE:      # a held light lights only the squares the player can see now
                continue
            ahead, side = int(sq.x[i] - FIELD[0]), int(sq.y[i] - FIELD[1])
            if (ahead, side) == (0, 0) and M.HELD_LIGHT_ITEMS[item][3]:
                continue
            have = np.rint(sq.rgb[i] * 255).astype(int)
            want = np.array(M.held_light_bytes(item, ahead, side))
            n += 1
            ok += int(np.abs(have - want).max() <= 2)
    report("Li18 held light items over a black ground: the squares equal the law within two bytes (11 items)", ok, n, note=f"{len(seen_items)} items")
    ok = n = 0
    for k in range(5):
        shot = f"r_lt_tlg__a{k}"
        sq = L.squares(run, shot)
        ground = outdoor_ground(sq)
        for i in range(len(sq.x)):
            f = sq.flags[i]
            ahead, side = int(sq.x[i] - FIELD[0]), int(sq.y[i] - FIELD[1])
            if sq.rgb[i, 0] < 0 or (f & 12) != 12 or not f & 16 or (ahead, side) == (0, 0):
                continue
            have = np.rint(sq.rgb[i] * 255).astype(int)
            want = np.array(M.held_light_bytes("handtorch", ahead, side, tuple(int(g) for g in ground)))
            n += 1
            ok += int(np.abs(have - want).max() <= 2)
    report("Li18 the hand torch over lit ground adds its light to the ground (five ground levels)", ok, n)


def sec_nightdark(_run):
    """Li10 extended: the ground law under the sandbox option 'darkness during night' 1, 2 and 4 (the default 3 is the sweep): 22 states each (ambient 0 to 0.5, night strength 0 and 1),
    white colour, with the moon float the client reports for the date (runs lt-ndw1, lt-ndw2, lt-ndw4)."""
    ok = n = exact = 0
    for nd, rid in ((1, "lt-ndw1"), (2, "lt-ndw2"), (4, "lt-ndw4")):
        r = Run(rid)
        for shot in sorted(x for x in r.sidecars if x.startswith("r_lt_ndw__") and r.sidecars[x].get("projection")):
            amb, night, _, _ = climate_of(r, shot)
            moon = L.camera(r, shot)["moon"][0]
            got = int(outdoor_ground(L.squares(r, shot))[0])
            want = int(np.floor(min(np.float32(1.0), M.ground_gain_for(amb, night, nd, moon)) * np.float32(255.0)))
            n += 1
            ok += int(abs(got - want) <= 1)
            exact += int(got == want)
    report("Li10 ground law with the sandbox night darkness 1, 2, 4 and the moon float of the date (66 states, within one byte)", ok, n)
    report("Li10 the same, to the byte (the three misses are the ambient values 0.1 and 0.2, one byte low: the 32-bit order of operations differs from the default option's)", exact, n, info=True)


CUT_SHORT_PHASES = {"r_lt_tn_ee__t_d050_n000"}      # read at 240 frames while the smoothed darkness was still moving (reading -0.023, a half-way value between the rest and the target)


def sec_conemodel(_run):
    """Li22: the smoothed-darkness model of vision.md V16b to V16g (tests/oracle/render/cone_darkness_model.py) against the cone read from the can-see flags. Hard: the white-light runs
    without a trait (lt-r5, lt-r8, lt-r14, lt-r17, lt-e16) and the Night Vision and Eagle Eyed grids with a known history (lt-r20, lt-r21) within one degree of the bracket; info: the
    counts of every run (the misses are phases cut short, coloured light of lt-r6, and scenes whose history before the first phase is unknown)."""
    import cone_darkness_model as CM
    ok = n = 0
    for rid in ("lt-r5", "lt-r8", "lt-r14", "lt-r17", "lt-e16", "lt-r20", "lt-r21"):
        for r, _ in CM.run_model(rid):
            if CM.informative(r) and r["name"] not in CUT_SHORT_PHASES:
                n += 1
                ok += int(CM.inside_bracket(r, 1.0))
    report("Li22 smoothed-darkness model: white light, jumps, grids and traits of 7 runs, half angle within a degree of the bracket", ok, n,
           note=f"{len(CUT_SHORT_PHASES)} phase read before the swing had finished: left out")
    ok = n = 0
    for rid in CM.RUNS:
        try:
            for r, _ in CM.run_model(rid):
                if CM.informative(r):
                    n += 1
                    ok += int(CM.inside_bracket(r, 0.0))
        except Exception:
            continue
    report("Li22 smoothed-darkness model, every run on disk, half angle inside the bracket", ok, n, info=True)


def sec_flow(run):
    """Li19: daylight and sources flow into buildings: the value-flood model of flow_light.py (outdoor squares carry the ground, 16 bytes lost per orthogonal step, walls and doors block,
    open windows pass, a shut curtain lets a third through) against every seen room square of the window phases (lt-e6, curtains, inner doors, front door, room lights off) and of
    the interior phases (lt-e8, curtains shut). Hard: no square is darker than the model; info: the squares equal to it (the others are lit by a lamp or a room light)."""
    import flow_light as F
    import model as V
    sprites = V.load_sprites()
    for label, rid, prefixes in (("windows", RUNS["windows"], ("r_lt_win_day__",)), ("interior", RUNS["interior"], ("r_lt_in_white__", "r_lt_in_grey__", "r_lt_in_night__"))):
        r = Run(rid)
        equal = brighter = darker = 0
        for shot in sorted(r.sidecars):
            if not shot.startswith(prefixes) or shot.endswith("lights_on"):
                continue
            vis = r.sidecars[shot]["visibility"]
            ground = F.outdoor_ground(L.squares(r, shot))
            value = F.value_flood(V.Grid(vis, sprites), F.open_curtains(vis, sprites), ground)
            for x, y, z, f, red, g, b, o in vis["squares"]:
                if not (f & 32 and f & 8):
                    continue
                have, want = round(red * 255), max(0, math.floor(value.get((x, y), 0)))
                if abs(have - want) <= 1:
                    equal += 1
                elif have > want:
                    brighter += 1
                else:
                    darker += 1
        report(f"Li19 {label}: no seen room square is darker than the flood model", equal + brighter, equal + brighter + darker)
        report(f"Li19 {label}: seen room squares equal to the flood model (the others have a lamp or a room light)", equal, equal + brighter + darker, info=True)


def sec_moon(_run):
    """Li21: the night colour's grey is 0.25 + 0.08 x the moon's float of the date (server probes l1 and l6)."""
    import glob
    import json
    import datetime
    root = Path(__file__).resolve().parents[3] / ".local" / "golden" / "sim"

    def rows(name):
        out = []
        for line in open(sorted(glob.glob(str(root / name / "*" / "out.jsonl")))[-1]):
            try:
                out.append(json.loads(line))
            except ValueError:
                pass
        return out
    moon = {datetime.date(d["y"], d["mo"] + 1, d["d"] + 1): d["mf"] for d in rows("l6_light_moon2") if d.get("tag") == "m"}
    ok = n = 0
    for name in ("l1_light_climate", "l1_clear"):
        for d in rows(name):
            if d.get("tag") == "h" and d["night"] > 0.999 and d["gext"][0] < 0.4:
                n += 1
                ok += abs(0.25 + 0.08 * moon[datetime.date(d["y"], d["mo"] + 1, d["d"] + 1)] - d["gext"][0]) < 0.0025
    report("Li21 night colour grey = 0.25 + 0.08 x moon float of the date (samples whose date the probe had updated)", ok, n, info=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", action="append", default=[], metavar="NAME=RUN_ID")
    ap.add_argument("--only", nargs="*")
    ap.add_argument("--list", action="store_true")
    args = ap.parse_args()
    for item in args.run:
        k, v = item.split("=", 1)
        RUNS[k] = v
    if args.list:
        for k, v in RUNS.items():
            print(k, v)
        return 0
    sections = {
        "lamps": lambda r: sec_lamps(r), "sweep": lambda r: sec_sweep(r), "colours": lambda r: sec_colours(r), "place": lambda r: sec_place(r),
        "alpha": lambda r: sec_alpha(r), "natural": lambda r: sec_natural(r), "day": lambda r: sec_day(r), "objects": lambda r: sec_objects(r),
        "finalpass": lambda r: sec_finalpass(r), "weather": lambda r: sec_weather(r), "source": lambda r: sec_source(r), "switch": lambda r: sec_switch(r),
        "torch": lambda r: sec_torch(r), "generator": lambda r: sec_generator(r), "nightvision": lambda r: sec_nightvision(r), "interior": lambda r: sec_interior(r), "windows": lambda r: sec_windows(r), "flow": lambda r: sec_flow(r), "heldlight": lambda r: sec_heldlight(r), "nightdark": lambda r: sec_nightdark(r), "conemodel": lambda r: sec_conemodel(r), "moon": lambda r: sec_moon(r), "sprites": lambda r: sec_sprites(r), "season": None,
    }
    for name, fn in sections.items():
        if args.only and name not in args.only:
            continue
        if name == "season":
            for rid in RUNS["season"].split(","):
                try:
                    sec_season(rid)
                except (FileNotFoundError, KeyError) as e:
                    print(f"[skip] season: run {rid} lacks what the section reads ({e})")
            continue
        if name == "day":                 # several runs of natural traces: the clear day, a clear dusk, endless rain, endless snow
            for rid in RUNS["day"].split(","):
                try:
                    sec_day(Run(rid), label=f"[{rid}] ")
                except (FileNotFoundError, KeyError) as e:
                    print(f"[skip] day: run {rid} lacks what the section reads ({e})")
            continue
        try:
            run = Run(RUNS[name])
        except Exception as e:  # a run that is not on this machine
            print(f"[skip] {name}: run {RUNS[name]} not available ({e})")
            continue
        try:
            fn(run)
        except (FileNotFoundError, KeyError) as e:     # a run that is not (completely) on this machine
            print(f"[skip] {name}: run {RUNS[name]} lacks what the section reads ({e})")
    hard = [r for r in RESULTS if not r[3]]
    bad = sum(r[2] - r[1] for r in hard)
    print(f"TOTAL (sections without 'info'): agree {sum(r[1] for r in hard)} of {sum(r[2] for r in hard)}, differ {bad}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
