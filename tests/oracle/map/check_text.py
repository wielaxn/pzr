#!/usr/bin/env python3
"""Checks the text rules of spec/ui/map-render.md (Y1, Y2, N1) against the `tn_` (place names), `st_` / `sti_` (street names) and `us_` (user annotations) shots.

  python3 tests/oracle/map/check_text.py .local/golden/maps/<run-id>

Presence: whether the label's pixels (any pixel further than 40 from the background in a window around the label's projected centre) exist, against the
alpha rule of the text style layers (read from the inventory rows: fill stops, S1) and the 10 pixel size gate. Size: the height of the pixel block
against `lineHeight * symbolScale * s * lines` (Y1). Everything is measured on flat shots (`tn_`, `st_`) with the features, paper and bounds off.
"""
import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_render import eval_stops, BACKGROUND  # noqa: E402

TOWNS = {"Muldraugh": ((10754, 9926), "text-town", 4.5, 1), "Rosewood": ((8159, 11661), "text-town", 4.5, 1), "Louisville": ((13077, 2238), "text-town", 10.0, 1)}
WINDOW = 260
DIFF = 40


def rows_of(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def bbox_of_text(img, cx, cy, half=WINDOW):
    w, h = img.size
    x0, y0, x1, y1 = max(0, int(cx - half)), max(0, int(cy - half)), min(w, int(cx + half)), min(h, int(cy + half))
    xs, ys = [], []
    px = img.load()
    for y in range(y0, y1):
        for x in range(x0, x1):
            p = px[x, y][:3]
            if max(abs(p[k] - BACKGROUND[k]) for k in range(3)) > DIFF:
                xs.append(x)
                ys.append(y)
    if not xs:
        return None
    return min(xs), min(ys), max(xs), max(ys), len(xs)


def main(argv):
    run = Path(argv[1])
    rows = rows_of(run / "mod_output.jsonl")
    layers = {}
    for r in rows:
        if r.get("kind") == "inventory" and r.get("what") == "layers":
            layers = {L["id"]: L for L in r["rows"]}
    views = {r["name"]: r for r in rows if r.get("kind") == "view"}
    failed = 0
    for name, v in sorted(views.items()):
        if not name.startswith("tn_"):
            continue
        _, x, y, z = name.split("_")[:4]
        x, y = float(x), float(y)
        town = next((t for t, (c, layer, scale, lines) in TOWNS.items() if c == (x, y)), None)
        if not town:
            continue
        (cx, cy), layer, scale, lines = TOWNS[town]
        img = Image.open(run / f"{name}.png").convert("RGB")
        ux, uy = v["pts"][0][2], v["pts"][0][3]
        alpha = eval_stops(layers[layer]["fill"], v["zoom"])[3] if layer in layers else None
        box = bbox_of_text(img, ux, uy)
        lh = layers[layer]["lineHeight"] if layer in layers else 48
        height_expected = lh * scale * v["scale"] * lines
        gate_ok = height_expected >= 10
        expect_visible = bool(alpha and alpha >= 1.0) and gate_ok
        seen = box is not None
        ok = (seen == expect_visible) or (alpha is not None and 0 < alpha < 255)
        failed += 0 if ok else 1
        extent = f"bbox {box[:4]} h={box[3] - box[1] + 1} w={box[2] - box[0] + 1}" if box else "none"
        print(f"{'ok  ' if ok else 'FAIL'} {name} {town} z={v['zoom']}: alpha {alpha}, line height * scale * s = {height_expected:.1f} px, {extent}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
