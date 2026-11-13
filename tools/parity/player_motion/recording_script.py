#!/usr/bin/env python3
"""Turns a recorded position log of our client (`pzr --position-log`, window run, a person's hands) into the scripts both sides play: the stock's key,
pointer, aim-button and zoom lines, and the same recording as our headless run can play it (no camera).

    python3 tools/parity/player_motion/recording_script.py LOG.jsonl --name owner_arm --out DIR       # DIR/<name>.jsonl (stock form), DIR/<name>.headless.jsonl, a fit report
    python3 tools/parity/player_motion/recording_script.py LOG.jsonl --fit                              # only the fit report of the pointer track

What a log row gives, per update `n` (script update `u = n - 1`; update 0 is the first update after the settle):
  keys     the held keys (letters W A S D, R run, P sprint, C sneak), exact;
  aim      the player's aiming flag (the flag, not the button: the right button counts after 0.15 s, camera spec P3a), exact;
  facing   while aiming, the direction of the pointer from the chest, as a world angle: the *direction* of the pointer is exact, its distance is not;
  cam      the camera's `zoom` (a ramp between the levels: the wheel steps are read from its turning points), `pan` and `centre` (the pan's shown offsets).
What it does not give, and what this script makes up (each a named gap, printed in the fit report):
  - the pointer's distance from the chest. The pan reads the pointer's place in the window (spec P3: nothing inside the dead zone, beyond it seven times
    the distance past the zone), so the pan says how far the pointer was: the distance is found by inverting the pan's target (the pan follows its target
    by the fraction 0.6875 x zoom x dt of the rest an update, so the target is read ahead over `LOOK` updates). Inside the dead zone the pointer is put on its edge.
  - the pointer's path while the aim direction swings fast (the pointer crosses the chest): on the ray of the log's own aim direction of each update, at a height
    that moves at a steady speed between the last steady place before and the first after (the directions say on which side of the chest the pointer passes), `swing`
    windows in the report.
  - the wheel steps: from the turning points of the zoom ramps, on the zoom levels of a fresh profile (0.5 0.75 1.0 1.25 1.5 1.75 2.0, which are also levels of
    the stock's own ten); a ramp that turns back before its target is read as aimed at the next level beyond it.
  - the aim button's press: the button counts as the aim input 0.15 s after it went down, so the press is put `PRESS_LEAD` updates before the flag turns on (the stock's
    chain of events measured 11 updates in `armleft_*`); its release `RELEASE_LEAD` before the flag turns off.
  - nothing says whether the pan key, the aim key (control) or the right button was used: the right button is assumed.
Python 3.11+, standard library only."""
import argparse
import json
import math
import sys
from pathlib import Path

ZOOM_LEVELS = (0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0)
PRESS_LEAD = 11          # updates: the stock's button-down to the aim flag (armleft_*: 11; ours live 10)
RELEASE_LEAD = 1         # updates: the stock's mouse-up lands one update after the flag it ends (armleft AML4 text)
POINTER_LATENCY = 2      # updates: a real pointer move is applied this many updates after its line (the runner polls every 20 ms; measured in the fit run)
LOOK = 10                # updates: how far ahead the pan is read to find its target
HALF_TILE = (64.0, 32.0) # camera units: one tile east is (64, 32) units on the screen at zoom 1 (spec F1)
FEET_BELOW_CENTRE = 56.0 # units (camera spec F1, F6)
CHEST_ABOVE_FEET = 94.6  # units (player-aiming AIM-F4)
AIM_PAN_REACH = 7.0      # spec P3
REFERENCE_WIDTH = 1366.0
MIN_TARGET = 20.0        # units: a pan target under this (the shown pan is whole numbers) says nothing about the pointer's place but that it is inside the dead zone
BIG_PAN = 150.0          # units: a pan target this large moves the chest on the window by an amount only the pan says
DIRECTION_CHECK_RAD = 0.35   # the place read from the pan's direction must give the log's aim direction from the modelled chest within this, else the ray from the chest is used
SWING_RAD = 0.25         # a change of the aim direction faster than this per update is a swing of the pointer across the chest
EDGE_INSET = 4.0         # px: a pointer in the dead zone is put this far inside its edge
SWING_MAX_PX = 400.0     # px: the longest reach of the pointer from the chest taken inside a swing
HEADLESS_MIN_REACH = 4000.0  # world px: the shortest pointer offset the headless script uses (its direction is the log's, its length is not played)
REFINE_MIN_PX = 30.0     # px: the shortest reach of the refined pointer from the chest outside a swing
JUMP_PX = 150.0          # px: see `glide`
GLIDE_UPDATES = 12
MIN_MOVE_PX = 2          # px: a pointer line is written when the place moved at least this far since the last one


def read_rows(path):
    rows = [json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]
    header = next(r for r in rows if r.get("kind") == "header")
    updates = [r for r in rows if r.get("kind") == "update"]
    return header, updates


def key_letters(row):
    keys = set(row.get("keys") or "")
    if row.get("sneak"):
        keys.add("C")
    return "".join(k for k in "WASDRPC" if k in keys)


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# the chest on the window and the pan's target
def chest_on_window(row, window):
    """The chest's place in window pixels from the row's player place, camera centre and zoom: the camera looks at `centre`, the feet sit 56 units below it."""
    zoom = row["cam"]["zoom"]
    px, py = row["pos"][0], row["pos"][1]
    cx, cy = row["cam"]["centre"]
    across = HALF_TILE[0] * ((px - cx) - (py - cy))
    down = HALF_TILE[1] * ((px + py) - (cx + cy))
    return window[0] / 2 + across / zoom, window[1] / 2 + (FEET_BELOW_CENTRE + down - CHEST_ABOVE_FEET) / zoom


def aim_direction_on_screen(angle):
    """The unit screen direction (right, down) of a world direction (east cos, south sin): a step east is (32, 16), a step south (-32, 16)."""
    east, south = math.cos(angle), math.sin(angle)
    dx, dy = 32.0 * (east - south), 16.0 * (east + south)
    length = math.hypot(dx, dy)
    return dx / length, dy / length


def pan_geometry(window):
    """The ratio of spec P3: `r`, the dead zone and the reach limit (the shorter side over 2), for a window."""
    width, height = window
    ratio = height / width if width > height else width / height
    ratio = ratio * width / REFERENCE_WIDTH
    side = min(width, height)
    return ratio, side / 2.0 - side / 6.0, side / 2.0


def scaled_length(point, window):
    """The length P3 measures a mouse place by: its offset from the window centre with the longer axis scaled by the shorter over the longer."""
    width, height = window
    dx, dy = point[0] - width / 2, point[1] - height / 2
    if width > height:
        dx *= height / width
    else:
        dy *= width / height
    return math.hypot(dx, dy)


def pan_target_length(point, window):
    """The size of the pan target for a mouse place (P3), in the pan's own units."""
    ratio, dead, reach = pan_geometry(window)
    length = scaled_length(point, window)
    if length < dead:
        return 0.0
    return AIM_PAN_REACH * (min(length, reach) - dead) / ratio


def length_for_target(target, window):
    """The scaled length of a mouse place whose pan target has this size (the inverse of `pan_target_length`)."""
    ratio, dead, reach = pan_geometry(window)
    if target < 1.0:
        return dead - EDGE_INSET
    return min(dead + target * ratio / AIM_PAN_REACH, reach)


def point_with_scaled_length(chest, direction, wanted, window):
    """The point on the ray from the chest along `direction` whose scaled length is `wanted` (the nearest beyond the chest), bisected; None when the ray never gets there."""
    far = 4000.0
    lengths = lambda s: scaled_length((chest[0] + direction[0] * s, chest[1] + direction[1] * s), window)
    best, previous = None, lengths(0.0)
    steps = 400
    for i in range(1, steps + 1):
        s = far * i / steps
        value = lengths(s)
        if (previous - wanted) * (value - wanted) <= 0:
            lo, hi = far * (i - 1) / steps, s
            for _ in range(40):
                mid = (lo + hi) / 2
                if (lengths(lo) - wanted) * (lengths(mid) - wanted) <= 0:
                    hi = mid
                else:
                    lo = mid
            best = (lo + hi) / 2
            break
        previous = value
    if best is None:
        return None
    return chest[0] + direction[0] * best, chest[1] + direction[1] * best


def point_from_pan_vector(vector, window, wanted):
    """The mouse place whose pan target points the way `vector` points (the target is along the mouse's offset from the window centre, only the longer axis scaled),
    at the scaled length `wanted`: used where the pan is large and the camera has moved the chest by an amount only the pan says."""
    size = math.hypot(vector[0], vector[1]) or 1.0
    scaled = (vector[0] / size * wanted, vector[1] / size * wanted)
    width, height = window
    dx = scaled[0] / (height / width) if width > height else scaled[0]
    dy = scaled[1] if width > height else scaled[1] / (width / height)
    return width / 2 + dx, height / 2 + dy


def pan_target_vectors(rows):
    """Per update the pan target the pointer asked for (units, x and y), from the pan `LOOK` updates later: target = pan + (pan ahead - pan) / fraction, with the
    fraction the camera covers over those updates (0.6875 x zoom per second of the log's own clock). The shown pan is whole numbers: a target under 20 is read as 0."""
    out = []
    for i, row in enumerate(rows):
        j = min(i + LOOK, len(rows) - 1)
        pan = row["cam"]["pan"]
        ahead = rows[j]["cam"]["pan"]
        seconds = max((rows[j]["ms"] - row["ms"]) / 1000.0, 1e-3)
        fraction = 1.0 - math.exp(-0.6875 * row["cam"]["zoom"] * seconds)
        tx = pan[0] + (ahead[0] - pan[0]) / fraction if j != i else pan[0]
        ty = pan[1] + (ahead[1] - pan[1]) / fraction if j != i else pan[1]
        out.append((tx, ty) if math.hypot(tx, ty) >= 20.0 else (0.0, 0.0))
    return out


def pan_target_estimates(rows):
    """The sizes of `pan_target_vectors`."""
    return [math.hypot(x, y) for x, y in pan_target_vectors(rows)]


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# the pointer track
def pointer_track(header, rows):
    """Per update the pointer's window place (x, y), or None before the first aim; plus the report of the fit. The pointer's direction from the chest is the
    log's aim direction; its distance is read from the pan (see the module text); the swings between steady places are straight lines."""
    window = tuple(header.get("window") or (1280, 720))
    vectors = pan_target_vectors(rows)
    targets = [math.hypot(x, y) for x, y in vectors]
    points = [None] * len(rows)
    steady = [False] * len(rows)
    last_distance = None
    for i, row in enumerate(rows):
        if not row.get("aim"):
            continue
        chest = chest_on_window(row, window)
        direction = aim_direction_on_screen(row["facing"])
        wanted = length_for_target(targets[i], window)
        point = None
        if targets[i] >= MIN_TARGET:
            candidate = point_from_pan_vector(vectors[i], window, wanted)
            if angle_between(direction_of(candidate, chest), row["facing"]) < DIRECTION_CHECK_RAD:
                point = candidate
        if point is None:
            point = point_with_scaled_length(chest, direction, wanted, window)
        if point is None:
            point = (chest[0] + direction[0] * (last_distance or 200.0), chest[1] + direction[1] * (last_distance or 200.0))
        last_distance = math.hypot(point[0] - chest[0], point[1] - chest[1])
        points[i] = point
        steady[i] = True
    swings = []
    for i in range(1, len(rows)):
        if rows[i].get("aim") and rows[i - 1].get("aim") and angle_between(rows[i]["facing"], rows[i - 1]["facing"]) > SWING_RAD:
            start, end = i - 1, i
            while start > 0 and steady[start] and angle_between(rows[start]["facing"], rows[start - 1]["facing"]) > SWING_RAD / 2 and rows[start - 1].get("aim"):
                start -= 1
            while end + 1 < len(rows) and rows[end + 1].get("aim") and angle_between(rows[end + 1]["facing"], rows[end]["facing"]) > SWING_RAD / 2:
                end += 1
            swings.append((max(start - 2, 0), min(end + 2, len(rows) - 1)))
    swings = merge(swings)
    glide(points, swings)
    for a, b in swings:
        if points[a] is None or points[b] is None:
            continue
        # the pointer moves at a steady speed along the screen's vertical between the steady places before and after; each update's place is on the ray of the log's own aim
        # direction at the height that gives (the log's directions through a swing say on which side of the chest the pointer passes, the heights say when it does)
        chest_a, chest_b = chest_on_window(rows[a], window), chest_on_window(rows[b], window)
        height_a, height_b = points[a][1] - chest_a[1], points[b][1] - chest_b[1]
        for k in range(a + 1, b):
            t = (k - a) / (b - a)
            chest = chest_on_window(rows[k], window)
            direction = aim_direction_on_screen(rows[k]["facing"])
            height = height_a + (height_b - height_a) * t
            length = max(min(height / direction[1], SWING_MAX_PX), -SWING_MAX_PX) if abs(direction[1]) > 1e-3 else 0.0
            points[k] = (chest[0] + direction[0] * length, chest[1] + direction[1] * length)
    return points, swings, window


def glide(points, swings):
    """A jump of the pointer's place of more than JUMP_PX in one update outside a swing is the change of the dead-zone choice of the track (the pan says only that the pointer
    is inside the dead zone), not a flick of a hand: the place glides to the new one over the next GLIDE_UPDATES updates."""
    inside = lambda k: any(a <= k <= b for a, b in swings)
    for i in range(1, len(points)):
        if points[i] is None or points[i - 1] is None or inside(i) or inside(i - 1):
            continue
        if math.hypot(points[i][0] - points[i - 1][0], points[i][1] - points[i - 1][1]) <= JUMP_PX:
            continue
        end = min(i + GLIDE_UPDATES, len(points) - 1)
        target = points[end]
        if target is None:
            continue
        for k in range(i, end):
            t = (k - i + 1) / (end - i + 1)
            points[k] = (points[i - 1][0] + (target[0] - points[i - 1][0]) * t, points[i - 1][1] + (target[1] - points[i - 1][1]) * t)


def merge(spans):
    out = []
    for a, b in sorted(spans):
        if out and a <= out[-1][1] + 1:
            out[-1] = (out[-1][0], max(out[-1][1], b))
        else:
            out.append((a, b))
    return out


def direction_of(point, chest):
    """The world angle of the aim for a pointer at `point` and a chest at `chest` (window pixels): the inverse of `aim_direction_on_screen`."""
    dx, dy = point[0] - chest[0], point[1] - chest[1]
    east_plus_south, east_minus_south = dy / 16.0, dx / 32.0
    return math.atan2((east_plus_south - east_minus_south) / 2, (east_plus_south + east_minus_south) / 2)


def angle_between(a, b):
    return abs((a - b + math.pi) % (2 * math.pi) - math.pi)


def fit_report(header, rows, points):
    """How well the pointer track gives the log back: the aim direction the track would give from the chest (the chest of the log's own camera) against the log's
    facing, per update, and the pan target the track asks for against the target read from the log. Returns text lines."""
    window = tuple(header.get("window") or (1280, 720))
    targets = pan_target_estimates(rows)
    dir_errors, target_errors = [], []
    for i, row in enumerate(rows):
        if points[i] is None or not row.get("aim"):
            continue
        chest = chest_on_window(row, window)
        dir_errors.append((angle_between(direction_of(points[i], chest), row["facing"]), i))
        target_errors.append((abs(pan_target_length(points[i], window) - targets[i]), i))
    lines = []
    if dir_errors:
        worst = max(dir_errors)
        lines.append(f"aim direction of the track against the log: max {worst[0]:.4f} rad at update {rows[worst[1]]['n']}, mean {sum(e for e, _ in dir_errors) / len(dir_errors):.4f} rad over {len(dir_errors)} aiming updates")
        worst = max(target_errors)
        lines.append(f"pan target of the track against the target read from the log: max {worst[0]:.0f} units at update {rows[worst[1]]['n']}, mean {sum(e for e, _ in target_errors) / len(target_errors):.0f}")
    return lines


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# the zoom: wheel steps from the ramps
def wheel_events(rows):
    """[(update, steps)]: the wheel steps (negative: in, towards 0.5) read from the zoom ramps of the log. A ramp starts at the first update whose zoom differs from the
    one before; it aims at the plateau it reaches, or, when it turns back first, at the level beyond its turning point on the side it was going."""
    zooms = [r["cam"]["zoom"] for r in rows]
    events, i = [], 1
    target_level = nearest_level(zooms[0])
    while i < len(zooms):
        if abs(zooms[i] - zooms[i - 1]) < 1e-9:
            i += 1
            continue
        direction = 1 if zooms[i] > zooms[i - 1] else -1
        j = i
        while j + 1 < len(zooms) and abs(zooms[j + 1] - zooms[j]) > 1e-9 and (zooms[j + 1] - zooms[j]) * direction > 0:
            j += 1
        end = zooms[j]
        landing = nearest_level(end) if abs(end - nearest_level(end)) < 0.004 else (next_level(end, direction))
        steps = level_index(landing) - level_index(target_level)
        if steps:
            events.append((rows[i]["n"] - 1, steps))
        target_level = landing
        i = j + 1
    return events


def nearest_level(zoom):
    return min(ZOOM_LEVELS, key=lambda level: abs(level - zoom))


def next_level(zoom, direction):
    levels = [level for level in ZOOM_LEVELS if (level - zoom) * direction > 0]
    return (min(levels) if direction > 0 else max(levels)) if levels else nearest_level(zoom)


def level_index(level):
    return ZOOM_LEVELS.index(level)


# ----------------------------------------------------------------------------------------------------------------------------------------------------
# the scripts
def stock_script(name, header, rows, points, settle, start, facing, note):
    """The script lines the stock plays: keys per change, the aim button, the pointer by window place, the zoom steps, all counted from update 0 = log update 1."""
    last_u = rows[-1]["n"] - 1
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(start), "facing": list(facing), "settle": settle, "updates": last_u + 31,
            "window": list(header.get("window") or (1280, 720)), "timed": True, "zoomed": True, "recording": True, "note": note}
    lines = [head]
    keys_before = None
    for row in rows:
        keys = key_letters(row)
        if keys != keys_before:
            lines.append({"u": row["n"] - 1, "keys": keys})
            keys_before = keys
    lines.append({"u": last_u + 1, "keys": ""})
    for u, steps in wheel_events(rows):
        lines.append({"u": u, "zoomscroll": steps})
    first_point = next((p for p in points if p is not None), None)
    if first_point:
        lines.append({"u": -settle // 2, "screen": [round(first_point[0]), round(first_point[1])]})
    placed = first_point
    aim_before = False
    for i, row in enumerate(rows):
        u = row["n"] - 1
        if row.get("aim") != aim_before:
            lead = PRESS_LEAD if row.get("aim") else RELEASE_LEAD
            lines.append({"u": u - lead, "button": "right" if row.get("aim") else "none"})
            aim_before = bool(row.get("aim"))
        point = points[i]
        if point is not None and (placed is None or math.hypot(point[0] - placed[0], point[1] - placed[1]) >= MIN_MOVE_PX):
            lines.append({"u": u - POINTER_LATENCY, "screen": [round(point[0]), round(point[1])]})
            placed = point
    lines.append({"u": last_u, "button": "none"})
    return [head] + sorted(lines[1:], key=lambda l: (l["u"], 0 if "button" in l else 1))


def headless_script(lines, header, rows, points):
    """The same recording for our headless client: no camera, so no zoom and no pan: the pointer is the aim vector from the chest (the track's, scaled to the
    world pixels of zoom 1), the aim button is down exactly while the aim flag is on (our runner has no 0.15 s gate)."""
    window = tuple(header.get("window") or (1280, 720))
    out = [{k: v for k, v in lines[0].items() if k not in ("zoomed", "recording")} | {"recording": True, "headless": True}]
    keys = [l for l in lines[1:] if "keys" in l]
    out += keys
    aim_before, mouse_before = False, None
    for i, row in enumerate(rows):
        u = row["n"] - 1
        if bool(row.get("aim")) != aim_before:
            aim_before = bool(row.get("aim"))
            out.append({"u": u, "button": "right" if aim_before else "none"})
        if points[i] is not None and aim_before:
            chest = chest_on_window(row, window)
            zoom = row["cam"]["zoom"]
            dx, dy = (points[i][0] - chest[0]) * zoom, (points[i][1] - chest[1]) * zoom
            reach = max(math.hypot(dx, dy), HEADLESS_MIN_REACH)        # the offsets are whole numbers: a short one would turn the direction (the aim's length is not played)
            direction = aim_direction_on_screen(row["facing"])
            offset = [round(direction[0] * reach), round(direction[1] * reach)]
            if offset != mouse_before:
                out.append({"u": u, "mouse": offset})
                mouse_before = offset
    first = next((l for l in out if "mouse" in l), None)
    if first:
        out.append({"u": -settle_of(lines) // 2, "mouse": first["mouse"], "button": "none"})
    return [out[0]] + sorted(out[1:], key=lambda l: (l["u"], 0 if "button" in l else 1))


def headless_from_stock(stock_lines, stock_path):
    """Our headless script with the aim of one stock run in place of the recording's: the stock's own aim flag (the animator's `Aim` variable) and aim direction per update, the
    keys of the script. The two sides then have the same pointer (the stock's real pointer reaches its player as it did, ours is given the direction it made), so a difference
    left is not the pointer's. The aim's length is not played (HEADLESS_MIN_REACH)."""
    rows = [json.loads(line) for line in Path(stock_path).read_text().splitlines() if line.strip()]
    updates = [r for r in rows if r.get("kind") == "update"]
    out = [dict(stock_lines[0]) | {"headless": True, "stock_aim": True}]
    out[0].pop("zoomed", None)
    out += [l for l in stock_lines[1:] if "keys" in l]
    aim_before, mouse_before = False, None
    for r in updates:
        u = r["su"]
        aiming = str((r.get("anim") or {}).get("debug_vars", {}).get("aim", "false")).lower() == "true"
        if aiming != aim_before:
            aim_before = aiming
            out.append({"u": u, "button": "right" if aiming else "none"})
        if aiming:
            direction = aim_direction_on_screen(r["facing"])
            offset = [round(direction[0] * HEADLESS_MIN_REACH), round(direction[1] * HEADLESS_MIN_REACH)]
            if offset != mouse_before:
                out.append({"u": u, "mouse": offset})
                mouse_before = offset
    first = next((l for l in out[1:] if "mouse" in l), None)
    if first:
        out.append({"u": -settle_of(out) // 2, "mouse": first["mouse"], "button": "none"})
    return [out[0]] + sorted(out[1:], key=lambda l: (l["u"], 0 if "button" in l else 1))


def refine_points(header, rows, points, swings, stock_path):
    """A second pass of the pointer track from a stock run of the first pass: the stock's own chest on its window (the `cam` fields of its log: the player's screen place
    `sx`, `sy` at the feet) in place of the follow model, so that the pointer is where the recording's aim direction needs it from the chest the stock really had. The distance
    stays what the stock's pointer had from that chest (at least REFINE_MIN_PX); the swings keep their first-pass places (the pointer crosses the chest there)."""
    window = tuple(header.get("window") or (1280, 720))
    stock = {}
    for line in Path(stock_path).read_text().splitlines():
        r = json.loads(line)
        if r.get("kind") == "update" and r.get("cam") and "sx" in r["cam"]:
            stock[r["su"]] = r["cam"]
    inside = lambda k: any(a <= k <= b for a, b in swings)
    refined = list(points)
    for i, row in enumerate(rows):
        u = row["n"] - 1
        cam = stock.get(u)
        if points[i] is None or cam is None or inside(i):
            continue
        zoom = cam["z"]
        chest = (cam["sx"], cam["sy"] - 93.0 / zoom)
        reach = max(math.hypot(cam["mx"] - chest[0], cam["my"] - chest[1]), REFINE_MIN_PX)
        direction = aim_direction_on_screen(row["facing"])
        x, y = chest[0] + direction[0] * reach, chest[1] + direction[1] * reach
        refined[i] = (min(max(x, 0.0), window[0] - 1.0), min(max(y, 0.0), window[1] - 1.0))
    return refined


def settle_of(lines):
    return lines[0]["settle"]


def build(path, name, settle, start, facing, refine_from=None):
    """-> (stock lines, headless lines, report lines) for a recording. `refine_from`: a stock run (position log) of the first pass, for the second pass of the pointer."""
    header, rows = read_rows(path)
    points, swings, window = pointer_track(header, rows)
    if refine_from:
        points = refine_points(header, rows, points, swings, refine_from)
    note = f"the key, aim, pointer and zoom schedule of a recorded window run ({len(rows)} updates, window {window[0]}x{window[1]})"
    stock = stock_script(name, header, rows, points, settle, start, facing, note)
    headless = headless_script(stock, header, rows, points)
    report = fit_report(header, rows, points)
    report.append(f"swings of the pointer across the chest (straight lines): {[(rows[a]['n'], rows[b]['n']) for a, b in swings]}")
    report.append(f"wheel steps: {[(u, s) for u, s in wheel_events(rows)]}")
    return stock, headless, report


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("log", type=Path)
    ap.add_argument("--name", default="owner_recording")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--settle", type=int, default=120)
    ap.add_argument("--fit", action="store_true")
    ap.add_argument("--refine-from", type=Path, help="a stock run of the first pass (a position log of the stock): the pointer is placed from the chest the stock really had (second pass)")
    ap.add_argument("--from-stock", type=Path, help="also write <name>.stockaim.jsonl: our headless script with the aim of this stock run (a position log of the stock) instead of the recording's")
    args = ap.parse_args()
    here = Path(__file__).resolve().parent
    sys.path.insert(0, str(here))
    import scripts as sc
    stock, headless, report = build(args.log, args.name, args.settle, sc.START, sc.FACING_START, args.refine_from)
    print("\n".join(report))
    if args.out and not args.fit:
        sc.write_jsonl(stock, args.out / f"{args.name}.jsonl")
        sc.write_jsonl(headless, args.out / f"{args.name}.headless.jsonl")
        print(f"{args.out}/{args.name}.jsonl ({len(stock) - 1} lines), {args.name}.headless.jsonl ({len(headless) - 1} lines)")
        if args.from_stock:
            sc.write_jsonl(headless_from_stock(stock, args.from_stock), args.out / f"{args.name}.stockaim.jsonl")
            print(f"{args.out}/{args.name}.stockaim.jsonl")


if __name__ == "__main__":
    main()
