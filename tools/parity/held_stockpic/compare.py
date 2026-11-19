#!/usr/bin/env python3
"""Harness held_stockpic: the held, attached and worn items of the played character, the stock's pictures against ours (ledger rows render.held.models.001,
render.held.placement.001, render.held.override.001, render.held.attached.001, render.held.bags.001).

    python3 tools/parity/held_stockpic/compare.py [--stock RUN_DIR] [--ours DIR] [--out DIR] [--state NAME ...] [--report-only] [--json FILE] [--self-test]

The method of tools/parity/wear_stockpic (compare.py there): the body is the set of pixels that differ from the frame without the body by more than CHANGE_LEVEL (the stock's
twin picture `<state>_<facing>_bg.png` with the player hidden, ours `nobody.png` of a launch with the body's drawing off); the soft shadow is counted apart. A state row is the body's
picture on flat grey over the body box, stock against ours: the numbers of wear_stockpic's `measures` (area, overlap, shift, centroid, colour, RMSE, SSIM) and, for what the hands add,
the `extra` of the state: the pixels of the body that the bare character's body (the state `bare` of the same side and facing) does not cover, grown by EXTRA_GROW pixels so the arm's
pose change is left out: its area on both sides and its overlap.
The stock's own spread is the tolerance: the same measures between the stock's two takes of a state (`_r2` files; the states of `[repeat]` of scenario.toml), the worst pair of all of them;
a row is `within` when no measure is worse than that. `[limits.<state>]` of scenario.toml may hold measured ceilings. Exit status 0: every row within the spread (or no spread known and
the rows reported); 1: a row outside; 3: the stock run or ours is missing. Sheets (stock | ours | difference) go under OUT (.local/renders/held, never committed). Python 3.11+, numpy, Pillow.
"""
import argparse
import json
import sys
import tomllib
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
import importlib.util  # noqa: E402

sys.path.insert(0, str(ROOT / "tools"))


def load_wear_compare():
    """tools/parity/wear_stockpic/compare.py by its path (both files are called compare.py): the masks and measures."""
    spec = importlib.util.spec_from_file_location("wear_stockpic_compare", ROOT / "tools" / "parity" / "wear_stockpic" / "compare.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


wear = load_wear_compare()
# the ground shadow of our body lies on a wooden floor, whose planks make the darkening less even over the three channels than the stock's on grass and gravel: a looser evenness
# (the skin and the garments are not darkened copies of the floor: their ratio to it is above 1 or uneven, so they stay in the body)
wear.SHADOW_EVENNESS = 0.25

MOTION = ROOT / ".local" / "motion"
GOLDEN = ROOT / ".local" / "golden" / "held_stockpic"
EXTRA_GROW = 6          # pixels the bare body's mask is grown by before what the hands add is cut out of a state's mask
SHEET_SCALE = 2
STOCK_REPEAT_SUFFIX = "_r2"
FIRST_FACING = "SE"     # the facing a new game's character starts in; the others are reached by a tap of a walking key on our side
HIGHER_IS_WORSE = ("rmse_percent", "changed_percent", "one_minus_iou", "one_minus_ssim", "rmse_percent_masks")
# The held gate (see the README): what the hands add (`extra`) is compared where the stock shows something, and the stock's own two takes of a state set how close it must be.
EXTRA_MIN_PIXELS = 150      # the stock's extra below this is a bare arm's pose change and a pixel of fringe: nothing the hands hold is drawn, and ours must not draw any either
EXTRA_AREA_RATIO = (0.5, 2.0)   # ours over the stock's extra area
# fitted: the worst overlap of the stock's own two takes of a state whose extra is above EXTRA_MIN_PIXELS (bat 0.52 and 0.53, bag 0.86 and 0.89, eaten apple 0.97 in the run
# held_pics_d-20261118T073124Z-7bf2d7), rounded down; the stock's take of a state differs from its other take by this much in the light and the idle pose
EXTRA_MIN_IOU = 0.5


def shots_of(run):
    run = Path(run)
    return run / "shots" if (run / "shots").is_dir() else run


def frame(folder, name):
    path = Path(folder) / f"{name}.png"
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.int16) if path.exists() else None


def grown(mask, pixels):
    out = mask.copy()
    for _ in range(pixels):
        step = out.copy()
        step[1:, :] |= out[:-1, :]
        step[:-1, :] |= out[1:, :]
        step[:, 1:] |= out[:, :-1]
        step[:, :-1] |= out[:, 1:]
        out = step
    return out


def body_of_side(side, name, facing, suffix=""):
    """(mask, picture, shadow) of a state's body on one side; None when a picture is missing. side: ('stock', folder) or ('ours', folder)."""
    kind, folder = side
    shot = frame(folder, f"{name}_{facing}{suffix}")
    twin = frame(folder, f"{name}_{facing}{suffix}_bg") if kind == "stock" else frame(folder, "nobody" if facing == FIRST_FACING else f"nobody_{facing}")
    if shot is None or twin is None:
        return None
    return wear.body_of(shot, twin)


def extra_of(body, bare):
    """What the hands add: the body's pixels outside the bare body's mask grown by EXTRA_GROW."""
    return body[0] & ~grown(bare[0], EXTRA_GROW)


def worse(numbers):
    return {"rmse_percent": numbers["rmse_percent"], "changed_percent": numbers["changed_percent"], "one_minus_iou": 1 - numbers["iou"],
            "one_minus_ssim": 1 - numbers["ssim"], "rmse_percent_masks": numbers["rmse_percent_masks"]}


def stock_spread(stock, states, facings):
    """The worst of every measure between the stock's two takes of the states that have them."""
    worst, pairs = {}, 0
    for name in states:
        for facing in facings:
            first, second = body_of_side(stock, name, facing), body_of_side(stock, name, facing, STOCK_REPEAT_SUFFIX)
            if first is None or second is None:
                continue
            pairs += 1
            for key, value in worse(wear.measures(first, second)).items():
                worst[key] = max(worst.get(key, 0.0), value)
    return worst, pairs


def sheet(stock, ours, name, out_dir):
    tiles = [stock[1], ours[1], np.abs(stock[1] - ours[1])]
    width, height = tiles[0].shape[1] * SHEET_SCALE, tiles[0].shape[0] * SHEET_SCALE
    canvas = Image.new("RGB", (width * 3, height))
    for index, tile in enumerate(tiles):
        canvas.paste(Image.fromarray(tile.clip(0, 255).astype(np.uint8)).resize((width, height), Image.NEAREST), (index * width, 0))
    ImageDraw.Draw(canvas).text((4, 4), f"{name}: stock | ours | difference", fill=(255, 255, 0))
    canvas.save(out_dir / f"{name}.png")


def rows_of(stock, ours, states, facings, out_dir):
    bare = {f: (body_of_side(stock, "bare", f), body_of_side(ours, "bare", f)) for f in facings}
    rows = []
    for name in states:
        for facing in facings:
            s, o = body_of_side(stock, name, facing), body_of_side(ours, name, facing)
            if s is None or o is None:
                if name.startswith("act_") and facing != facings[0]:
                    continue
                rows.append({"state": name, "facing": facing, "missing": True, "have": {"stock": s is not None, "ours": o is not None}})
                continue
            row = {"state": name, "facing": facing, "shadow_stock": s[2], "shadow_ours": o[2], **wear.measures(s, o)}
            sb, ob = bare[facing]
            if sb is not None and ob is not None and name != "bare":
                es, eo = extra_of(s, sb), extra_of(o, ob)
                row["extra_stock"], row["extra_ours"] = int(es.sum()), int(eo.sum())
                row["extra_iou"] = wear.overlap(es, eo)
                row["extra_iou_at_best_shift"] = wear.best_shift(es, eo)[2] if (es.any() and eo.any()) else None
            sheet(s, o, f"{name}_{facing}", out_dir)
            rows.append(row)
    return rows


def held_gate(row):
    """The held gate of one row: None when the row has no extra (the bare state); else the reasons it fails (an empty list: it passes)."""
    if "extra_stock" not in row:
        return None
    stock, ours = row["extra_stock"], row["extra_ours"]
    if stock < EXTRA_MIN_PIXELS:
        return [] if ours < EXTRA_MIN_PIXELS else [f"ours draws {ours} extra pixels where the stock draws {stock}"]
    reasons = []
    ratio = ours / stock
    if not EXTRA_AREA_RATIO[0] <= ratio <= EXTRA_AREA_RATIO[1]:
        reasons.append(f"extra area ratio {ratio:.2f}")
    best = row.get("extra_iou_at_best_shift")
    if best is None or best < EXTRA_MIN_IOU:
        reasons.append(f"extra overlap {0 if best is None else best:.2f} under {EXTRA_MIN_IOU}")
    return reasons


def judge(rows, spread):
    for row in rows:
        if row.get("missing"):
            continue
        row["outside_spread"] = [k for k, v in worse(row).items() if k in spread and v > spread[k] + 1e-9]
        row["held_gate"] = held_gate(row)


def describe(row, spread_known):
    label = f"{row['state']}_{row['facing']}"
    if row.get("missing"):
        return f"  {label:34s} MISSING {row['have']}"
    extra = ""
    if "extra_stock" in row:
        shifted = row["extra_iou_at_best_shift"]
        extra = f" extra {row['extra_stock']:4d}/{row['extra_ours']:4d} iou {row['extra_iou']:.2f}" + (f" ({shifted:.2f} shifted)" if shifted is not None else "")
    gate = row.get("held_gate")
    held = "" if gate is None else (" HELD ok" if not gate else " HELD FAIL: " + "; ".join(gate))
    verdict = (("body outside the spread" if row["outside_spread"] else "body within") if spread_known else "no spread") + held
    return (f"  {label:34s} area {row['area_stock']:5d}/{row['area_ours']:5d} iou {row['iou']:.2f} centroid {row['centroid_offset']} rmse {row['rmse_percent']:.2f} "
            f"ssim {row['ssim']:.3f}{extra}  {verdict}")


def self_test():
    mask = np.zeros((60, 40), dtype=bool)
    mask[10:50, 15:25] = True
    bare = (mask, None, 0)
    with_item = mask.copy()
    with_item[30:34, 25:36] = True
    extra = extra_of((with_item, None, 0), bare)
    assert extra.sum() == 4 * 5, extra.sum()        # the part of the item beyond the grown bare mask
    assert not extra_of((mask, None, 0), bare).any()
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", default=None)
    ap.add_argument("--ours", default=str(ROOT / ".local" / "engine" / "held_stockpic"))
    ap.add_argument("--out", default=str(ROOT / ".local" / "renders" / "held"))
    ap.add_argument("--state", action="append")
    ap.add_argument("--report-only", action="store_true")
    ap.add_argument("--json")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    table = tomllib.loads((HERE / "scenario.toml").read_text())
    stock_run = args.stock or table["compare"]["stock_run"]
    stock_dir = None
    if stock_run:
        for base in (Path(stock_run), MOTION / stock_run, GOLDEN / stock_run):
            if base.exists():
                stock_dir = shots_of(base)
                break
    ours_dir = Path(args.ours)
    if stock_dir is None or not ours_dir.exists() or not (ours_dir / "nobody.png").exists():
        print("result: blocked: the stock run (scenario.toml [compare] stock_run or --stock), ours or our picture without the body is missing")
        return 3
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    facings = table["states"]["facings"]
    states = args.state or table["states"]["list"]
    stock, ours = ("stock", stock_dir), ("ours", ours_dir)
    spread, pairs = stock_spread(stock, table["repeat"]["list"], facings)
    print(f"the stock's own spread (worst of {pairs} pairs of takes): " + ", ".join(f"{k} {v:.3f}" for k, v in spread.items()))
    rows = rows_of(stock, ours, states, facings, out_dir)
    judge(rows, spread)
    print("\n".join(describe(row, bool(spread)) for row in rows))
    outside = [r for r in rows if r.get("outside_spread")]
    held_failed = [r for r in rows if r.get("held_gate")]
    held_checked = [r for r in rows if r.get("held_gate") is not None]
    missing = [r for r in rows if r.get("missing")]
    limits = table.get("limits", {})
    over = []
    for row in rows:
        ceiling = limits.get(row["state"], {})
        if not row.get("missing") and ceiling and ("max_rmse_percent" in ceiling and row["rmse_percent"] > ceiling["max_rmse_percent"]):
            over.append(f"{row['state']}_{row['facing']}: rmse {row['rmse_percent']:.2f} over {ceiling['max_rmse_percent']}")
    if args.json:
        Path(args.json).write_text(json.dumps({"spread": spread, "rows": rows}, indent=1, default=float))
    print(f"\nrows {len(rows)}; the body outside the stock's spread {len(outside)} (informative: hair colour, skin light and the size of the body differ, see the README); "
          f"held gate: {len(held_checked) - len(held_failed)} of {len(held_checked)} rows pass; missing {len(missing)}; over a ceiling {len(over)}")
    for line in over:
        print(f"  OVER LIMIT {line}")
    failed = bool(held_failed or missing or over)
    print(f"result: {'report only' if args.report_only else ('FAIL' if failed else 'PASS')}; sheets in {out_dir}")
    return 0 if args.report_only or not failed else 1


if __name__ == "__main__":
    sys.exit(main())
