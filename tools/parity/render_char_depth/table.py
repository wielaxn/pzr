#!/usr/bin/env python3
"""The table of the character's depth against placed objects: for each class and place, the rows of the body the stock shows and ours shows.

    python3 tools/parity/render_char_depth/table.py STOCK_RUN_DIR[,STOCK_RUN_DIR...] OURS_DIR [CLASS ...]

One line per place: the object's offset from the player (dx, dy: the object stands at the player's square plus this; the player is then at the
opposite compass side of the object), then the profile of the stock and of ours, one digit per band of ten rows from the soles to the head
(0 covered, 9 whole), and the number of bands that differ by more than half.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import body_profile as P  # noqa: E402

CLASSES = (Path(__file__).resolve().parent / "classes.txt").read_text().split()


def main(argv):
    stock_dirs, ours_dir = argv[1].split(","), argv[2]
    names = argv[3:] or CLASSES
    rest_dir = P.rest_folder(stock_dirs)
    for name in names:
        scene = f"r_char_{name}"
        stock_dir = next((d for d in stock_dirs if any(Path(d).glob(f"{scene}__*_vis.png"))), None)
        if stock_dir is None:
            continue
        rows = P.compare(stock_dir, ours_dir, scene, rest_dir)
        if not rows:
            continue
        print(f"== {name}")
        total = 0
        for label, s, o in rows:
            bad = P.disagreeing_bands(s, o)
            total += bad
            print(f"  {label:10}  stock {P.text(s)}  ours {P.text(o)}  {'' if bad == 0 else f'{bad} bands differ'}")
        print(f"  bands that differ: {total}")


if __name__ == "__main__":
    main(sys.argv)
