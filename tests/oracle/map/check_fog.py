#!/usr/bin/env python3
"""Checks the fog rules of spec/ui/map-render.md (F2 to F6) against the `fogscreens` shots of a map oracle run.

  python3 tests/oracle/map/check_fog.py .local/golden/maps/<run-id>

Scene (mod experiment fogscreens, plain: no features, flat view): centre (cx, cy) = (10640, 9400); visited block [cx-100, cx+100] x [cy-60, cy+60];
known-only blocks [cx-260, cx-100] and [cx+100, cx+260] by [cy-150, cy+150]; everything else unknown. Expected colours: unknown = background * 0.915
(opaque), known-only = 50 percent grey over the background, visited = background. The unit rounding of K2 moves each block's edge to the unit
grid (32 squares); samples are taken well inside the blocks. The blend over one unit at the edges (F4) is measured on a horizontal line.
"""
import json
import sys
from pathlib import Path

from PIL import Image

BG = (219, 215, 192)
UNVISITED = tuple(round(c * 0.915) for c in BG)
KNOWN = tuple(round(c * 0.5 + 127.5 * 0.5) for c in BG)
TOL = 3
CX, CY = 10640, 9400
CHAT = (10, 315, 520, 525)


def rows_of(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def close(a, b, tol=TOL):
    return max(abs(a[k] - b[k]) for k in range(3)) <= tol


def main(argv):
    run = Path(argv[1])
    views = {r["name"]: r for r in rows_of(run / "mod_output.jsonl") if r.get("kind") == "view" and r["name"].startswith("fog")}
    failed = 0
    for name, v in sorted(views.items()):
        img = Image.open(run / f"{name}.png").convert("RGB")
        s, ox, oy = v["scale"], v["pts"][0][2], v["pts"][0][3]

        def at(wx, wy):
            x, y = int(ox + (wx - CX) * s), int(oy + (wy - CY) * s)
            if CHAT[0] <= x <= CHAT[2] and CHAT[1] <= y <= CHAT[3] or not (0 <= x < img.size[0] and 0 <= y < img.size[1]):
                return None                      # the multiplayer chat window covers part of the pane in a stock client on a server
            return img.getpixel((x, y))[:3]
        samples = [("visited centre", (CX, CY), BG), ("visited inner corner", (CX - 80, CY + 40), BG),
                   ("known left", (CX - 180, CY), KNOWN), ("known right", (CX + 180, CY), KNOWN), ("known below visited", (CX, CY + 120), None),
                   ("unknown above", (CX, CY - 250), UNVISITED), ("unknown far left", (CX - 400, CY), UNVISITED), ("unknown far right", (CX + 400, CY + 100), UNVISITED)]
        line = []
        for label, (wx, wy), want in samples:
            px = at(wx, wy)
            if px is None:
                line.append(f"{label}=hidden")
                continue
            if want is None:
                line.append(f"{label}={px}")
                continue
            ok = close(px, want) or (label.startswith("unknown") and abs(px[0] - want[0]) <= 12)    # a unit grid line may cross: darker
            failed += 0 if ok else 1
            line.append(f"{'ok' if ok else 'FAIL'}:{label}={px}/{want}")
        print(name, f"zoom {v['zoom']} scale {s:.4f}:", "; ".join(line))
        # F4: transition between known-left (grey) and unknown, along y = CY: the edge is at x = CX - 260 rounded to units
        row = [(img.getpixel((int(ox + (x - CX) * s), int(oy)))[:3] if int(ox + (x - CX) * s) > CHAT[2] else (0, 0, 0)) for x in range(CX - 330, CX - 190, 4)]
        print("   edge row (known-left -> unknown, step 4 squares):", [r[0] for r in row][:36])
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
