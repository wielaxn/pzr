#!/usr/bin/env python3
"""Harness wear_stockpic: the played character's worn items, the stock's pictures against ours (ledger row render.worn.stockpicture.001).

    python3 tools/parity/wear_stockpic/compare.py [--stock RUN_DIR] [--ours DIR] [--out DIR] [--scene NAME ...] [--report-only] [--json FILE] [--self-test]

Both sides show the same description (tools/oracle/screen_scenes/make_wear_scenes.py), the same worn changes through the same Lua calls, the same zoom and the character at
the middle of the window. The backgrounds differ (the stock stands on the road, ours in the room where its new game starts), so the body is never compared with the world behind it:
each side has a picture of the same scene without the body (the stock's phase `nobody`, ours `nobody.png` from a second launch with the body's drawing off), and the body is the
set of pixels that differ from it by more than CHANGE_LEVEL (the soft shadow under the stock's body, a darkening of the ground that keeps its colour, is counted apart: ours draws none).
The body's picture is the frame on those pixels and one flat grey elsewhere.

Two tables per scene, stock against ours, repeat n of one against repeat n of the other:
  states    every shot of the scene: the body's picture over the body box (BODY_BOX): the pixels of both bodies and their ratio, `iou` (overlap of the masks, and after the best whole-pixel shift of
            ours, at most MAX_SHIFT: the shift and the overlap there), the centroid and bounding box of the masks (ours minus stock, pixels), the mean colour of the pixels in both masks
            (ours minus stock, 0 to 255), `rmse` and `ssim` of the two body pictures (tools/imgdiff.py's measures), `changed` (share of pixels more than 16 of 255 apart), `rmse_masks`
            (RMSE over the pixels of either mask only).
  changes   (the only table of a scene with `ours_keys`: our character was turned by a step, so the world behind it is another) every wear and take-off: the pixels that differ between the state before and the state after (the garment's) with the same measures on the garment's picture (the shot that
            shows it: after a wear, before a take-off).
The stock's own spread is the tolerance: the same measures between the repeats of one state (or of one change) in the stock's scene, the worst pair; a row is `within` when no measure is worse.
`[limits.<scene>]` of scenario.toml holds the measured ceilings (max_rmse_percent, max_changed_percent, min_ssim, min_iou) that the gate holds ours to, so it cannot get worse; they say what is
different today, not parity. Exit status 0: no scene over its ceilings; 1: one is; 3: the stock run, ours or the limits are missing. Sheets (stock | ours | difference) go under OUT
(.local/renders/wear, never committed). Python 3.11+, numpy, Pillow.
"""
import argparse
import json
import sys
import tomllib
from itertools import combinations
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
import imgdiff  # noqa: E402

SCENE_DIR = ROOT / "tools" / "oracle" / "screen_scenes"
GOLDEN = ROOT / ".local" / "golden" / "screens"
BODY_BOX = (500, 190, 780, 560)        # left, top, right, bottom of the body box in the 1280 by 720 window
CHANGE_LEVEL = 12                       # a channel difference over this makes a pixel part of the body
SHADOW_RATIO = (0.35, 0.97)             # a changed pixel that is the ground darkened evenly by this share is shadow, not body (a black jacket is darker than 0.35)
SHADOW_EVENNESS = 0.08
FLAT = 128
MAX_SHIFT = 8
SHEET_SCALE = 2
SCENES = ["r_wear_jacket", "r_wear_trousers", "r_wear_shirt", "r_wear_hat", "r_wear_stack", "r_wear_jacket_NW", "r_wear_jacket_SW", "r_wear_jacket_NE"]


def load(folder, name):
    path = Path(folder) / f"{name}.png"
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.int16) if path.exists() else None


def crop(image):
    left, top, right, bottom = BODY_BOX
    return image[top:bottom, left:right]


def shadow_like(frame, nobody):
    ratio = frame.astype(float) / np.maximum(nobody, 1)
    even = (ratio.max(axis=2) - ratio.min(axis=2)) < SHADOW_EVENNESS
    return even & (ratio.mean(axis=2) > SHADOW_RATIO[0]) & (ratio.mean(axis=2) < SHADOW_RATIO[1])


def body_of(frame, nobody):
    """(mask, picture, shadow pixels) of the body in the frame, inside the body box."""
    f, n = crop(frame), crop(nobody)
    raw = np.abs(f - n).max(axis=2) > CHANGE_LEVEL
    shadow = raw & shadow_like(f, n)
    mask = raw & ~shadow
    picture = np.full_like(f, FLAT)
    picture[mask] = f[mask]
    return mask, picture, int(shadow.sum())


def garment_of(before, after, kind):
    """(mask, picture) of what a wear or take-off changed, inside the body box: the picture that shows the garment on the changed pixels."""
    b, a = crop(before), crop(after)
    mask = np.abs(a - b).max(axis=2) > CHANGE_LEVEL
    shown = a if kind == "wear" else b
    picture = np.full_like(shown, FLAT)
    picture[mask] = shown[mask]
    return mask, picture


def centroid(mask):
    ys, xs = np.nonzero(mask)
    return (float(xs.mean()), float(ys.mean())) if len(xs) else (0.0, 0.0)


def bbox(mask):
    ys, xs = np.nonzero(mask)
    return (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())) if len(xs) else (0, 0, 0, 0)


def overlap(a, b):
    union = np.logical_or(a, b).sum()
    return float(np.logical_and(a, b).sum() / union) if union else 1.0


def shifted(mask, dx, dy):
    out = np.zeros_like(mask)
    h, w = mask.shape
    ys, xs = np.nonzero(mask)
    xs, ys = xs + dx, ys + dy
    keep = (xs >= 0) & (xs < w) & (ys >= 0) & (ys < h)
    out[ys[keep], xs[keep]] = True
    return out


def best_shift(stock_mask, ours_mask):
    best = (0, 0, overlap(stock_mask, ours_mask))
    for dy in range(-MAX_SHIFT, MAX_SHIFT + 1):
        for dx in range(-MAX_SHIFT, MAX_SHIFT + 1):
            value = overlap(stock_mask, shifted(ours_mask, dx, dy))
            if value > best[2]:
                best = (dx, dy, value)
    return best


def mean_colour(picture, mask):
    return picture[mask].mean(axis=0) if mask.any() else np.zeros(3)


def measures(stock, ours):
    """Stock and ours as (mask, picture) pairs: every number of the pair."""
    (sm, sp), (om, op) = stock[:2], ours[:2]
    diff = np.abs(sp - op)
    ssim = imgdiff.ssim_map(sp, op)
    either, both = np.logical_or(sm, om), np.logical_and(sm, om)
    dx, dy, shifted_iou = best_shift(sm, om)
    (sx, sy), (ox, oy), sb, ob = centroid(sm), centroid(om), bbox(sm), bbox(om)
    return {
        "area_stock": int(sm.sum()), "area_ours": int(om.sum()), "area_ratio": float(om.sum() / sm.sum()) if sm.any() else None,
        "iou": overlap(sm, om), "best_shift": [dx, dy], "iou_at_best_shift": shifted_iou,
        "centroid_offset": [round(ox - sx, 2), round(oy - sy, 2)], "bbox_stock": list(sb), "bbox_ours": list(ob), "bbox_offset": [o - s for s, o in zip(sb, ob)],
        "colour_stock": [round(float(v), 1) for v in mean_colour(sp, sm)], "colour_ours": [round(float(v), 1) for v in mean_colour(op, om)],
        "colour_offset": [round(float(v), 1) for v in mean_colour(op, both) - mean_colour(sp, both)] if both.any() else None,
        "rmse_percent": imgdiff.rmse_percent(diff), "ssim": float(ssim.mean()), "changed_percent": imgdiff.changed_percent(diff, imgdiff.PIXEL_TOL_DEFAULT),
        "rmse_percent_masks": imgdiff.rmse_percent(diff[either]) if either.any() else 0.0,
    }


def worse_is_higher(numbers):
    return {"rmse_percent": numbers["rmse_percent"], "changed_percent": numbers["changed_percent"], "one_minus_iou": 1 - numbers["iou"],
            "one_minus_ssim": 1 - numbers["ssim"], "rmse_percent_masks": numbers["rmse_percent_masks"]}


def spread(repeats):
    """The worst of every measure between the stock's repeats of one state or change."""
    worst = {}
    for first, second in combinations(repeats, 2):
        for key, value in worse_is_higher(measures(first, second)).items():
            worst[key] = max(worst.get(key, 0.0), value)
    return worst


def sheet(stock, ours, name, out_dir):
    tiles = [stock[1], ours[1], np.abs(stock[1] - ours[1])]
    width, height = tiles[0].shape[1] * SHEET_SCALE, tiles[0].shape[0] * SHEET_SCALE
    canvas = Image.new("RGB", (width * 3, height))
    for index, tile in enumerate(tiles):
        canvas.paste(Image.fromarray(tile.clip(0, 255).astype(np.uint8)).resize((width, height), Image.NEAREST), (index * width, 0))
    ImageDraw.Draw(canvas).text((4, 4), f"{name}: stock | ours | difference", fill=(255, 255, 0))
    canvas.save(out_dir / f"{name.replace('>', '_to_')}.png")


def visible_phases(scene):
    return [p for p in scene["phases"] if p.get("player") != "hidden"]


def state_rows(name, scene, stock_dir, ours_dir, nobody_ours, out_dir):
    nobody_stock = load(stock_dir, f"{name}__nobody")
    rows, groups = [], {}
    for phase in visible_phases(scene):
        stock_frame, ours_frame = load(stock_dir, f"{name}__{phase['name']}"), load(ours_dir, f"{name}__{phase['name']}")
        if stock_frame is None or ours_frame is None or nobody_stock is None or nobody_ours is None:
            rows.append({"scene": name, "name": phase["name"], "state": phase["state"], "missing": True})
            continue
        stock, ours = body_of(stock_frame, nobody_stock), body_of(ours_frame, nobody_ours)
        row = {"scene": name, "name": phase["name"], "state": phase["state"], "shadow_stock": stock[2], "shadow_ours": ours[2], **measures(stock, ours)}
        sheet(stock, ours, f"{name}_{phase['name']}", out_dir)
        rows.append(row)
        groups.setdefault(phase["state"], []).append((row, stock))
    return rows, groups


def change_rows(name, scene, stock_dir, ours_dir, out_dir):
    rows, groups = [], {}
    phases = visible_phases(scene)
    for before, after in zip(phases, phases[1:]):
        if not (after.get("wear") or after.get("takeoff")):
            continue
        kind = "wear" if after.get("wear") else "takeoff"
        item = (after.get("wear") or after.get("takeoff"))[0]
        label = f"{before['name']}>{after['name']}"
        sides = []
        for folder in (stock_dir, ours_dir):
            frames = [load(folder, f"{name}__{p['name']}") for p in (before, after)]
            sides.append(None if any(f is None for f in frames) else garment_of(frames[0], frames[1], kind))
        if None in sides:
            rows.append({"scene": name, "change": label, "kind": kind, "item": item, "missing": True})
            continue
        row = {"scene": name, "change": label, "kind": kind, "item": item, **measures(*sides)}
        sheet(sides[0], sides[1], f"{name}_{label}", out_dir)
        rows.append(row)
        groups.setdefault((kind, item), []).append((row, sides[0]))
    return rows, groups


def judge(rows, groups):
    """Marks every row with the stock's spread of its group and the measures that are worse than it."""
    limits = {key: spread([stock for _, stock in members]) for key, members in groups.items() if len(members) >= 2}
    for row in rows:
        if row.get("missing"):
            continue
        key = row.get("state") if "state" in row else (row["kind"], row["item"])
        row["stock_spread"] = limits.get(key, {})
        row["outside_spread"] = [k for k, v in worse_is_higher(row).items() if k in row["stock_spread"] and v > row["stock_spread"][k] + 1e-9]


def describe(row):
    label = row.get("change") or row["name"]
    if row.get("missing"):
        return f"  {label:26s} MISSING"
    extra = f" shadow {row['shadow_stock']}/{row['shadow_ours']}" if "shadow_stock" in row else ""
    verdict = ("OUTSIDE " + ",".join(row["outside_spread"])) if row["outside_spread"] else ("within" if row["stock_spread"] else "no spread")
    return (f"  {label:26s} area {row['area_stock']:5d}/{row['area_ours']:5d} ({row['area_ratio'] or 0:.2f}) iou {row['iou']:.2f} (shift {row['best_shift']}: {row['iou_at_best_shift']:.2f}) "
            f"centroid {row['centroid_offset']} colour {row['colour_offset']} rmse {row['rmse_percent']:.2f} ssim {row['ssim']:.3f} changed {row['changed_percent']:.2f}{extra}  {verdict}")


def garment_summary(report):
    """One line per garment of a scene (the wears, averaged over the repeats): size, place and colour of the garment's picture, stock and ours."""
    lines = []
    for scene in report:
        by_item = {}
        for row in scene["changes"]:
            if not row.get("missing") and row["kind"] == "wear":
                by_item.setdefault(row["item"], []).append(row)
        for item, rows in by_item.items():
            def mean(key):
                return np.mean([r[key] for r in rows], axis=0)
            lines.append(f"  {scene['scene']:18s} {item.split('#')[0]:22s} x{len(rows)}  area {mean('area_stock'):6.0f}/{mean('area_ours'):6.0f}  iou {mean('iou'):.2f}  "
                         f"bbox stock {np.round(mean('bbox_stock')).astype(int).tolist()} ours {np.round(mean('bbox_ours')).astype(int).tolist()}  "
                         f"colour stock {np.round(mean('colour_stock')).astype(int).tolist()} ours {np.round(mean('colour_ours')).astype(int).tolist()}")
    return lines


def scene_limits(limits, rows):
    """The scene's ceilings against its worst numbers: the failures as text."""
    worst = [r for r in rows if not r.get("missing")]
    if not worst:
        return ["no shot compared"]
    numbers = {"max_rmse_percent": max(r["rmse_percent"] for r in worst), "max_changed_percent": max(r["changed_percent"] for r in worst),
               "min_ssim": min(r["ssim"] for r in worst), "min_iou": min(r["iou"] for r in worst)}
    bad = [f"{k} {v:.4g} (limit {limits[k]})" for k, v in numbers.items() if k in limits and ((v > limits[k]) if k.startswith("max") else (v < limits[k]))]
    return bad + [f"{r.get('change') or r['name']} missing" for r in rows if r.get("missing")]


def stock_descriptions(stock_dir):
    """The description the stock's mod read back for each scene (`description` rows of the run's mod_output.jsonl)."""
    found = {}
    for line in (Path(stock_dir) / "mod_output.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row.get("kind") == "description":
            found[row["scene"]] = row
    return found


def our_descriptions(ours_dir):
    """The description our game read back for each scene (`description` notes of the driver's log, the first launch's: game_1.log)."""
    found = {}
    log = Path(ours_dir) / "game_1.log"
    for line in log.read_text().splitlines() if log.exists() else []:
        if line.startswith("description "):
            fields = dict(part.split("=", 1) for part in line.split(" ")[1:] if "=" in part)
            found[fields["scene"]] = fields
    return found


def description_differences(name, stock, ours):
    """What the two sides read back differently for the scene's description (hair colour channels within 0.01)."""
    if name not in stock or name not in ours:
        return [f"{name}: a description is missing (stock {name in stock}, ours {name in ours})"]
    a, b, bad = stock[name], ours[name], []
    for key in ("hair", "beard", "skin", "bodyhair"):
        if str(a[key]) != str(b[key]):
            bad.append(f"{key} stock {a[key]!r} ours {b[key]!r}")
    if str(a["female"]).lower() != str(b["female"]).lower():
        bad.append(f"female stock {a['female']} ours {b['female']}")
    stock_colour, our_colour = [float(v) for v in a["haircolor"].split(",")], [float(v) for v in b["haircolor"].split(",")]
    if max(abs(x - y) for x, y in zip(stock_colour, our_colour)) > 0.01:
        bad.append(f"haircolor stock {a['haircolor']} ours {b['haircolor']}")
    return [f"{name}: {text}" for text in bad]


def our_run_to_run(first_dir, second_dir, scenes):
    """The same state in two launches of ours (state rows of the scenes without keys): the worst of every measure, and the same for the repeats inside one launch. Both are the noise of our side."""
    nobody = [load(first_dir, "nobody"), load(second_dir, "nobody")]
    across, within = {}, {}
    for name in scenes:
        scene = json.loads((SCENE_DIR / f"{name}.json").read_text())
        if scene.get("ours_keys"):
            continue
        by_state = {}
        for phase in visible_phases(scene):
            frames = [load(first_dir, f"{name}__{phase['name']}"), load(second_dir, f"{name}__{phase['name']}")]
            if any(f is None for f in frames):
                continue
            bodies = [body_of(f, n) for f, n in zip(frames, nobody)]
            for key, value in worse_is_higher(measures(bodies[0], bodies[1])).items():
                across[key] = max(across.get(key, 0.0), value)
            by_state.setdefault(phase["state"], []).append(bodies[0])
        for repeats in by_state.values():
            for key, value in (spread(repeats) if len(repeats) >= 2 else {}).items():
                within[key] = max(within.get(key, 0.0), value)
    return across, within


def self_test():
    """The measures on made-up masks: equal bodies are identical, a body moved by three pixels is found at its shift."""
    mask = np.zeros((60, 40), dtype=bool)
    mask[10:50, 15:25] = True
    picture = np.full((60, 40, 3), FLAT, dtype=np.int16)
    picture[mask] = (200, 50, 50)
    same = measures((mask, picture), (mask, picture))
    assert same["iou"] == 1.0 and same["rmse_percent"] == 0.0 and same["best_shift"] == [0, 0], same
    moved = shifted(mask, 3, 2)
    other = np.full_like(picture, FLAT)
    other[moved] = (200, 50, 50)
    found = measures((mask, picture), (moved, other))
    assert found["best_shift"] == [-3, -2] and found["iou_at_best_shift"] == 1.0 and found["centroid_offset"] == [3.0, 2.0], found
    print("self-test ok")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stock", default=None)
    ap.add_argument("--ours", default=str(ROOT / ".local" / "engine" / "wear_stockpic"))
    ap.add_argument("--out", default=str(ROOT / ".local" / "renders" / "wear"))
    ap.add_argument("--scene", action="append")
    ap.add_argument("--report-only", action="store_true")
    ap.add_argument("--ours-repeat", help="a second launch of ours (capture_ours.py --out DIR): prints the noise of our side, launch against launch and between repeats of one state")
    ap.add_argument("--json")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    table = tomllib.loads((HERE / "scenario.toml").read_text())
    stock_dir = Path(args.stock) if args.stock else GOLDEN / table["compare"]["stock_run"]
    ours_dir, out_dir = Path(args.ours), Path(args.out)
    if not stock_dir.exists() or not ours_dir.exists() or not (ours_dir / "nobody.png").exists():
        print("result: blocked: the stock run, ours or our picture without the body is missing")
        return 3
    out_dir.mkdir(parents=True, exist_ok=True)
    nobody_ours = load(ours_dir, "nobody")
    report, failures = [], []
    stock_said, ours_said = stock_descriptions(stock_dir), our_descriptions(ours_dir)
    for name in args.scene or SCENES:
        scene = json.loads((SCENE_DIR / f"{name}.json").read_text())
        # a scene with `ours_keys` has another world behind the body on our side: only its changes can be compared
        states, state_groups = ([], {}) if scene.get("ours_keys") else state_rows(name, scene, stock_dir, ours_dir, nobody_ours, out_dir)
        changes, change_groups = change_rows(name, scene, stock_dir, ours_dir, out_dir)
        judge(states, state_groups)
        judge(changes, change_groups)
        print(f"\n{name}: states")
        print("\n".join(describe(r) for r in states))
        print(f"{name}: changes")
        print("\n".join(describe(r) for r in changes))
        different = description_differences(name, stock_said, ours_said)
        print(f"{name}: description {'the same on both sides' if not different else 'DIFFERS: ' + '; '.join(different)}")
        bad = scene_limits(table.get("limits", {}).get(name, {}), states + changes) + different
        failures += [f"{name}: {b}" for b in bad]
        report.append({"scene": name, "states": states, "changes": changes, "limit_failures": bad})
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=1, default=float))
    print("\ngarments (wears, mean over the repeats; bounding boxes in the body box's pixels):")
    print("\n".join(garment_summary(report)))
    if args.ours_repeat:
        across, within = our_run_to_run(ours_dir, Path(args.ours_repeat), args.scene or SCENES)
        print(f"\nour own noise, worst over the scenes without keys: launch against launch {({k: round(v, 3) for k, v in across.items()})}")
        print(f"  between repeats of one state in one launch {({k: round(v, 3) for k, v in within.items()})}")
    outside = sum(1 for s in report for r in s["states"] + s["changes"] if r.get("outside_spread"))
    print(f"\nrows outside the stock's own spread: {outside}")
    for f in failures:
        print(f"  OVER LIMIT {f}")
    print(f"result: {'report only' if args.report_only else ('FAIL' if failures else 'PASS')}; sheets in {out_dir}")
    return 0 if args.report_only or not failures else 1


if __name__ == "__main__":
    sys.exit(main())
