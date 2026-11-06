"""Readers of the vehicle rows a physics script wrote (client motion oracle; rows `ev: v`, one per update at 60 per second).
The vehicle's forward vector is read as (x, up, world y); its linear velocity the same way; speeds are km/h, positions tiles (1 tile is 1 metre:
the velocity in metres per second equals the speed over 3.6)."""
import json, math
from collections import OrderedDict

UPDATES_PER_SECOND = 60.0
KMH_PER_MS = 3.6


def load(path):
    """{tag: [rows]} of the vehicle rows in file order, and the other events as a list."""
    tags, events = OrderedDict(), []
    for line in open(path):
        r = json.loads(line)
        if r.get("kind") != "ev":
            continue
        if r.get("ev") == "v":
            tags.setdefault(r["tag"], []).append(r)
        else:
            events.append(r)
    return tags, events


def heading(r):
    """Direction of travel in degrees from east towards south (world y grows southwards): atan2 of the forward vector's x and world-y parts."""
    return math.degrees(math.atan2(r["fz"], r["fx"]))


def start_index(rows):
    """First update with the throttle open and the car moving."""
    return next((i for i, r in enumerate(rows) if r["thr"] > 0 and r["spd"] > 0.05), 0)


def speed_series(rows, start=None):
    s = start_index(rows) if start is None else start
    return [((i - s) / UPDATES_PER_SECOND, r["spd"], r["gear"], r["rpm"]) for i, r in enumerate(rows) if i >= s]


def slope(points):
    """Least-squares slope of (t, v) points."""
    n = len(points)
    mt = sum(t for t, _ in points) / n
    mv = sum(v for _, v in points) / n
    den = sum((t - mt) ** 2 for t, _ in points)
    return sum((t - mt) * (v - mv) for t, v in points) / den if den else 0.0


def gear_segments(series):
    """[(gear, t0, t1, v0, v1, kmh_per_s)] for each run of one gear with speed rising, from the series of speed_series."""
    out, i = [], 0
    while i < len(series):
        j = i
        while j + 1 < len(series) and series[j + 1][2] == series[i][2]:
            j += 1
        seg = [(t, v) for t, v, _, _ in series[i:j + 1]]
        if len(seg) > 20:
            out.append((series[i][2], seg[0][0], seg[-1][0], seg[0][1], seg[-1][1], slope(seg)))
        i = j + 1
    return out


def stop_distance(rows, below=0.3):
    """Distance in tiles and seconds from the first row to the first row under `below` km/h; None when it never stops."""
    for i, r in enumerate(rows):
        if r["spd"] < below:
            return math.hypot(r["x"] - rows[0]["x"], r["z"] * 0 + r["y"] - rows[0]["y"]), i / UPDATES_PER_SECOND
    return None


def turn_circle(rows):
    """Radius (tiles) of the circle through the path of a steady turn: least squares circle fit of the positions (Kasa fit), and the mean yaw rate in
    degrees per second from the heading."""
    pts = [(r["x"], r["y"]) for r in rows]
    n = len(pts)
    sx = sum(p[0] for p in pts); sy = sum(p[1] for p in pts)
    mx, my = sx / n, sy / n
    suu = suv = svv = suuu = svvv = suvv = svuu = 0.0
    for x, y in pts:
        u, v = x - mx, y - my
        suu += u * u; suv += u * v; svv += v * v
        suuu += u ** 3; svvv += v ** 3; suvv += u * v * v; svuu += v * u * u
    det = suu * svv - suv * suv
    if abs(det) < 1e-9:
        return None
    uc = ((suuu + suvv) * svv - (svvv + svuu) * suv) / (2 * det)
    vc = ((svvv + svuu) * suu - (suuu + suvv) * suv) / (2 * det)
    radius = math.sqrt(uc * uc + vc * vc + (suu + svv) / n)
    h0, h1 = heading(rows[0]), heading(rows[-1])
    turned = (h1 - h0 + 540) % 360 - 180 if len(rows) < 2 else sum(((heading(b) - heading(a) + 540) % 360 - 180) for a, b in zip(rows, rows[1:]))
    return radius, turned / ((len(rows) - 1) / UPDATES_PER_SECOND)
