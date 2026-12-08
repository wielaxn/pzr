#!/usr/bin/env python3
"""The fog over the black of unseen squares and over lit rooms, ours against the stock (task FOG-SHADOW-LOOK, spec weather-draw.md WD7d).

    python3 tools/parity/client_window/fog_black_share.py STOCK_RUN OURS_RUN [--json OUT]

Both runs hold `shots/fs_<050|100>_<000|050|100>_<a|b|c>.png` (zoom 0.5 and 1, fog 0, 0.5, 1.0, three pictures each; stock: tests/oracle/ui/probes/FOG_shadow.lua, ours:
`window_checks.py foglook --fog-stand X,Y`). Per zoom and fog value, over the pixels black (below BLACK_LEVEL in every channel) in both pictures at fog 0:
  share_black  the share of them still black with the fog on
  mean         the mean of the three channels over them, of 255
and over the pixels lit (not black) in both at fog 0, in the rings of the distance from the picture's centre (x over the width, y over the height) from 0.15 to 0.5:
  room_alpha   1 - slope of the fogged picture on the clear one (a line with an offset) (the fog's effective alpha over what is lit there)
The gate (queue, FOG-SHADOW-LOOK): share_black within 0.03 of the stock's, mean within 3 (zoom 1) and 2 (zoom 0.5) of 255, room_alpha at most 0.02.
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

BLACK_LEVEL = 8
RING = (0.15, 0.5)
ZOOMS = ("100", "050")
FOGS = ("050", "100")


def picture(shots, zoom, fog):
    frames = [np.asarray(Image.open(shots / f"fs_{zoom}_{fog}_{rep}.png").convert("RGB"), dtype=np.float64) for rep in "abc"]
    return np.mean(frames, axis=0)


def ring_mask(shape):
    height, width = shape[:2]
    ys, xs = np.mgrid[0:height, 0:width]
    distance = np.hypot((xs + 0.5) / width - 0.5, (ys + 0.5) / height - 0.5)
    return (distance >= RING[0]) & (distance < RING[1])


def measure_state(stock, ours, zoom, fog):
    clear = {"stock": picture(stock, zoom, "000"), "ours": picture(ours, zoom, "000")}
    fogged = {"stock": picture(stock, zoom, fog), "ours": picture(ours, zoom, fog)}
    black = {k: (clear[k] < BLACK_LEVEL).all(axis=2) for k in clear}
    both_black = black["stock"] & black["ours"]
    both_lit = ~black["stock"] & ~black["ours"] & ring_mask(clear["stock"].shape)
    out = {"black_pixels": int(both_black.sum())}
    for who in ("stock", "ours"):
        still = (fogged[who] < BLACK_LEVEL).all(axis=2)[both_black]
        c, f = clear[who][both_lit].reshape(-1), fogged[who][both_lit].reshape(-1)
        slope = float(np.polyfit(c, f, 1)[0]) if c.size else float("nan")
        out[who] = {"share_black": round(float(still.mean()), 3), "mean": round(float(fogged[who][both_black].mean()), 1), "room_alpha": round(1.0 - slope, 3)}
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("stock")
    parser.add_argument("ours")
    parser.add_argument("--json")
    args = parser.parse_args()
    stock, ours = Path(args.stock) / "shots", Path(args.ours) / "shots"
    out = {f"zoom_{zoom}_fog_{fog}": measure_state(stock, ours, zoom, fog) for zoom in ZOOMS for fog in FOGS}
    print(json.dumps(out, indent=1))
    if args.json:
        Path(args.json).write_text(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
