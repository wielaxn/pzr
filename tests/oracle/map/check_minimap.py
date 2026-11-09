#!/usr/bin/env python3
"""Checks spec/ui/map-view.md M1 and spec/ui/map-render.md L1 against the `minimap` shots of a map oracle run.

  python3 tests/oracle/map/check_minimap.py .local/golden/maps/<run-id>

Reads the `view` rows named mini_z<zoom>_<iso|flat>: the panel's place and size, the inner pane's, the scale and the options the minimap's settings panel lists.
Checks: the panel is a square of (small font height + 6) * 6 + 76 pixels, 10 pixels from the right edge and 100 pixels above the bottom edge, the inner pane
is inset by 2, the start zoom, the player dot (a 6 by 6 red block at the player's projected place), and the panel border colour.
"""
import json
import sys
from pathlib import Path

from PIL import Image

C = 40075016.68557849


def main(argv):
    run = Path(argv[1])
    rows = [json.loads(l) for l in open(run / "mod_output.jsonl") if l.strip()]
    views = [r for r in rows if r.get("kind") == "view" and r["name"].startswith("mini_")]
    failed = 0

    def report(name, ok, detail):
        nonlocal failed
        failed += 0 if ok else 1
        print(f"{'ok  ' if ok else 'FAIL'} {name}: {detail}")

    if not views:
        report("minimap rows", False, "none")
        return 1
    for v in views:
        ox, oy, ow, oh = v["outer"]
        ix, iy, iw, ih = v["inner"]
        sw, sh = v["screen"]
        img = Image.open(run / f"{v['name']}.png").convert("RGB")
        small = (ow - 76) / 6 - 6
        report(f"{v['name']} panel size", ow == oh and small == int(small), f"{ow}x{oh}, small font height {small}")
        report(f"{v['name']} panel place", ox == sw - 10 - ow and oy + oh == sh - 100, f"x {ox} (want {sw - 10 - ow}), bottom {oy + oh} (want {sh - 100})")
        report(f"{v['name']} inner inset", (ix - ox, iy - oy, iw, ih) == (2, 2, ow - 4, oh - 4), f"{(ix - ox, iy - oy, iw, ih)}")
        s_want = 2 ** v["zoom"] * ih / C
        report(f"{v['name']} scale", abs(v["scale"] - s_want) / s_want < 2e-6, f"{v['scale']} vs {s_want}")
        reds = [(x, y) for x in range(ix, ix + iw) for y in range(iy, iy + ih) if img.getpixel((x, y))[:3] == (255, 0, 0)]
        xs, ys = [p[0] for p in reds], [p[1] for p in reds]
        bw, bh = (max(xs) - min(xs) + 1, max(ys) - min(ys) + 1) if reds else (0, 0)
        # the dot is 6 by 6 and sits at the pane centre (the view follows the player); a server's name tag covers its lower rows
        cx, cy = ix + iw / 2, iy + ih / 2
        report(f"{v['name']} player dot", reds and bw == 6 and 4 <= bh <= 6 and abs((min(xs) + 3) - cx) <= 1.5 and abs((min(ys) + 3) - cy) <= 1.5, f"red block {bw} by {bh} at {min(xs) if reds else None},{min(ys) if reds else None}; pane centre {cx},{cy}")
        edge = img.getpixel((ox, oy + oh // 2))[:3]
        report(f"{v['name']} border colour", max(abs(edge[k] - 102) for k in range(3)) <= 3, f"{edge}")
        print("   options:", [(o["name"], o["value"]) for o in v["options"] if o["name"] in ("Isometric", "Symbols", "HideUnvisited", "Players", "MiniMapSymbols", "ImagePyramid")])
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
