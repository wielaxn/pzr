"""Shared reader for camera trace lines (kind "cam") written by tests/oracle/camera/camlib.lua through the motion client mod."""
import json
import math
import sys
from pathlib import Path

PLAYER_FOOT_UNITS = 56      # the vertical offset of rule C1 of spec/render/projection.md
SRC_ORDER = ["render", "pupd", "tick", "post"]


def load(path, tag_prefix=None):
    rows = []
    for line in Path(path).read_text().splitlines():
        if '"cam"' not in line:
            continue
        r = json.loads(line)
        if r.get("kind") != "cam":
            continue
        if tag_prefix is None or (r.get("tag") or "").startswith(tag_prefix):
            rows.append(r)
    return rows


def by_tag(rows):
    out = {}
    for r in rows:
        out.setdefault(r["tag"], []).append(r)
    return out


def trunc(v):
    return int(math.trunc(v))


def predicted_off(px, py, pz, w, h, zoom):
    """Rule C1: camera offsets in zoomed units from the position of the followed character."""
    ox = trunc(64 * (px - py) - w * zoom / 2)
    oy = trunc(32 * (px + py) - 192 * pz - h * zoom / 2 - PLAYER_FOOT_UNITS)
    return ox, oy


# ---- pan models (rules P1 to P5 of spec/render/camera.md); screen sizes are the player's viewport in pixels
def _pan_vector(mx, my, w, h):
    """Mouse offset from the viewport centre, scaled by the aspect rule; returns (dx, dy, ratio)."""
    dx, dy = mx - w / 2.0, my - h / 2.0
    if w > h:
        ratio = h / w
        dx *= ratio
    else:
        ratio = w / h
        dy *= ratio
    ratio *= w / 1366.0
    return dx, dy, ratio


def pan_key_target(mx, my, w=1280, h=720):
    dx, dy, ratio = _pan_vector(mx, my, w, h)
    length = math.hypot(dx, dy)
    limit = min(w, h) / 2.0
    if length > limit:
        dx, dy = dx * limit / length, dy * limit / length
    return dx / ratio * 2.0, dy / ratio * 2.0


def aim_pan_target(mx, my, w=1280, h=720):
    dx, dy, ratio = _pan_vector(mx, my, w, h)
    length = math.hypot(dx, dy)
    min_pan = min(w, h) / 2.0 - min(w, h) / 6.0
    if length < min_pan:
        return 0.0, 0.0
    scale = (min(length, min(w, h) / 2.0) - min_pan) / length
    return dx * scale / ratio * 7.0, dy * scale / ratio * 7.0
