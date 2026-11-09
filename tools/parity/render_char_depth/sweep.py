#!/usr/bin/env python3
"""How far ours is from the stock over every place of the given scenes: the mean share difference per band and the bands more than half apart.

    python3 tools/parity/render_char_depth/sweep.py STOCK_RUN[,STOCK_RUN...] OURS_DIR [SCENE ...]

Used to fit a constant of the depth rule: render ours with each candidate and compare the two numbers.
"""
import glob
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import body_profile as P  # noqa: E402


def scenes_of(stock_dirs):
    names = set()
    for d in stock_dirs:
        for f in glob.glob(f"{d}/r_char_*__*_vis.png"):
            names.add(re.match(r".*/(r_char_\w+?)__", f).group(1))
    return sorted(names)


def main(argv):
    stock_dirs, ours = argv[1].split(","), argv[2]
    rest = P.rest_folder(stock_dirs)
    total, count, far = 0.0, 0, 0
    for scene in argv[3:] or scenes_of(stock_dirs):
        stock_dir = next((d for d in stock_dirs if any(Path(d).glob(f"{scene}__*_vis.png"))), None)
        for _label, s, o in P.compare(stock_dir, ours, scene, rest):
            for a, b in zip(s, o):
                if a is not None and b is not None:
                    total += abs(a - b)
                    count += 1
                    far += abs(a - b) > 0.5
    print(f"{count} bands: mean difference {total / count:.4f}, more than half apart {far}")


if __name__ == "__main__":
    main(sys.argv)
