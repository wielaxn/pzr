#!/usr/bin/env python3
"""Frame isolation: the picture of update N of a key script, stock beside ours, with the same zoom and window, on a flat background, plus the
numbers of both sides for that update.

    python3 tools/parity/player_motion/frames.py reversal_run_da --updates 68,69,70,71,72 [--out DIR] [--background grey]
    python3 tools/parity/player_motion/frames.py reversal_run_da --range 60:100:2 --gif
    python3 tools/parity/player_motion/frames.py reversal_run_da --updates 70 --reuse     # the captures are there: compose only

What happens: the stock replay mod (tools/oracle/player_motion_stock.py) pauses the world after each wanted update and takes the screenshot,
then hides the player through the API and takes it again; our client plays the same script in its window, one update a frame, holds after
update N and writes its picture, with and without the character (pz-client pzr script FILE --step-to). With and without give an exact mask
of the character on any scenery, so the character is cut out and laid on one flat colour (--background white|black|grey) on both sides: the
clothed stock body and our unclothed one differ in texture, the comparison is of pose, outline and place. Per update a sheet
(stock | ours | difference) is written, cropped around the character, with the lines of both logs under the pair and the overlap (IoU) of the
two silhouettes: as drawn, and after moving one onto the other (the shape alone). The shadow can be left out of the masks (--no-shadow).
Output: DIR/update_<N>.png, DIR/summary.json, with --gif DIR/movie.gif. DIR is under .local/ (never committed).
Python 3.11+, numpy and Pillow.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import capture_ours      # noqa: E402
import logs              # noqa: E402
import scripts as sc     # noqa: E402

BACKGROUNDS = {"white": (255, 255, 255), "black": (0, 0, 0), "grey": (128, 128, 128)}
MASK_THRESHOLD = 10      # a pixel is the character when any channel differs by more than this between the pair
CROP = 240
SCALE = 2
GOLDEN = ROOT / ".local" / "golden" / "player_motion" / "frames"


def parse_updates(args):
    if args.range:
        a, b, step = (int(x) for x in args.range.split(":"))
        return list(range(a, b, step))
    return [int(x) for x in args.updates.split(",")]


def shadow_pixels(with_img, without_img):
    """Pixels that are the background darkened evenly (the soft shadow under the character), not the character."""
    w, b = with_img.astype(float), without_img.astype(float)
    ratio = w / np.maximum(b, 1.0)
    even = (ratio.max(axis=2) - ratio.min(axis=2)) < 0.08
    return even & (ratio.mean(axis=2) < 0.97)


MASK_REACH = 160      # the character is looked for this far (pixels) from the anchor: the debug overlays of the stock sit at the window's edges


def character_mask(with_img, without_img, no_shadow, anchor=(640, 350)):
    diff = np.abs(with_img.astype(int) - without_img.astype(int)).max(axis=2)
    near = np.zeros(diff.shape, dtype=bool)
    x0, y0 = int(anchor[0]) - MASK_REACH, int(anchor[1]) - MASK_REACH
    near[max(y0, 0): y0 + 2 * MASK_REACH, max(x0, 0): x0 + 2 * MASK_REACH] = True
    mask = (diff > MASK_THRESHOLD) & near
    if no_shadow:
        mask &= ~shadow_pixels(with_img, without_img)
    return mask


def on_flat(with_img, mask, colour):
    out = np.empty_like(with_img)
    out[:] = colour
    out[mask] = with_img[mask]
    return out


def bbox(mask):
    ys, xs = np.nonzero(mask)
    if len(xs) == 0:
        return None
    return xs.min(), ys.min(), xs.max(), ys.max()


def centroid(mask):
    ys, xs = np.nonzero(mask)
    return (xs.mean(), ys.mean()) if len(xs) else (0.0, 0.0)


def iou(a, b):
    union = np.logical_or(a, b).sum()
    return float(np.logical_and(a, b).sum() / union) if union else None


def shifted(mask, dx, dy):
    out = np.zeros_like(mask)
    h, w = mask.shape
    ys, xs = np.nonzero(mask)
    xs, ys = xs + dx, ys + dy
    keep = (xs >= 0) & (xs < w) & (ys >= 0) & (ys < h)
    out[ys[keep], xs[keep]] = True
    return out


def heat(a, b):
    d = np.abs(a.astype(int) - b.astype(int)).max(axis=2).astype(float) / 255.0
    r = np.clip(d * 2, 0, 1)
    g = np.clip(d * 2 - 1, 0, 1)
    return (np.stack([r, g, np.zeros_like(r)], axis=2) * 255).astype(np.uint8)


def crop(img, anchor, size=CROP):
    h, w = img.shape[:2]
    x0, y0 = int(anchor[0] - size / 2), int(anchor[1] - size / 2)
    out = np.zeros((size, size, 3), dtype=img.dtype)
    sx0, sy0, sx1, sy1 = max(x0, 0), max(y0, 0), min(x0 + size, w), min(y0 + size, h)
    out[sy0 - y0: sy1 - y0, sx0 - x0: sx1 - x0] = img[sy0:sy1, sx0:sx1]
    return out


def summarize(rec):
    if rec is None:
        return "no record"
    body = "-" if rec["body"] is None else f"{rec['body']:.3f}"
    return f"su {rec['su']}  pos {rec['x']:.3f},{rec['y']:.3f}  v {rec['speed']:.2f}  body {body}  {rec['gait'] or 'stand'}  {rec['node']}"


def load_png(path):
    return np.asarray(Image.open(path).convert("RGB"))


def compose(update, stock_dir, ours_dir, stock_rec, ours_rec, args, out_dir):
    s, sb = load_png(stock_dir / f"{args.name}_{update}.png"), load_png(stock_dir / f"{args.name}_{update}_bg.png")
    o, ob = load_png(ours_dir / f"{update}.png"), load_png(ours_dir / f"{update}_bg.png")
    anchor = tuple(float(v) for v in args.anchor.split(","))
    ms, mo = character_mask(s, sb, args.no_shadow, anchor), character_mask(o, ob, args.no_shadow, anchor)
    colour = BACKGROUNDS[args.background] if args.background != "none" else None
    ps = on_flat(s, ms, colour) if colour else s
    po = on_flat(o, mo, colour) if colour else o
    cs, co = crop(ps, anchor), crop(po, anchor)
    ch = heat(cs, co)
    cs_s, co_s = (np.asarray(Image.fromarray(x).resize((CROP * SCALE, CROP * SCALE), Image.NEAREST)) for x in (cs, co))
    ch_s = np.asarray(Image.fromarray(ch).resize((CROP * SCALE, CROP * SCALE), Image.NEAREST))
    sheet = Image.new("RGB", (CROP * SCALE * 3, CROP * SCALE + 70), (30, 30, 30))
    for i, part in enumerate((cs_s, co_s, ch_s)):
        sheet.paste(Image.fromarray(part), (i * CROP * SCALE, 0))
    draw = ImageDraw.Draw(sheet)
    cx, cy = centroid(ms), centroid(mo)
    aligned = iou(shifted(mo, int(round(cx[0] - cy[0])), int(round(cx[1] - cy[1]))), ms)
    raw = iou(ms, mo)
    draw.text((6, 4), "stock", fill=(255, 255, 255))
    draw.text((CROP * SCALE + 6, 4), "ours", fill=(255, 255, 255))
    draw.text((2 * CROP * SCALE + 6, 4), "difference", fill=(255, 255, 255))
    y = CROP * SCALE + 4
    draw.text((6, y), "stock " + summarize(stock_rec), fill=(255, 255, 255))
    draw.text((6, y + 16), "ours  " + summarize(ours_rec), fill=(255, 255, 255))
    draw.text((6, y + 34), f"silhouette IoU as drawn {raw if raw is None else round(raw, 3)}   shape only (centroids matched) "
              f"{aligned if aligned is None else round(aligned, 3)}   centroid offset ours-stock ({cy[0] - cx[0]:+.1f}, {cy[1] - cx[1]:+.1f}) px   "
              f"mask px stock {int(ms.sum())} ours {int(mo.sum())}", fill=(255, 220, 120))
    path = out_dir / f"update_{update}.png"
    sheet.save(path)
    return {"update": update, "sheet": str(path), "iou_drawn": raw, "iou_shape": aligned, "centroid_offset": [cy[0] - cx[0], cy[1] - cx[1]],
            "mask_px": [int(ms.sum()), int(mo.sum())], "stock": stock_rec, "ours": ours_rec, "bbox_stock": bbox(ms) and [int(v) for v in bbox(ms)],
            "bbox_ours": bbox(mo) and [int(v) for v in bbox(mo)]}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("name", help="a scenario of the catalog (scripts.py), or the path of a key script (JSONL)")
    ap.add_argument("--updates", default="")
    ap.add_argument("--range", default="", help="a:b:step")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--background", default="grey", choices=[*BACKGROUNDS, "none"])
    ap.add_argument("--no-shadow", action="store_true", help="leave the shadow out of the masks")
    ap.add_argument("--anchor", default="640,350", help="screen pixel the crops are centred on (the camera follows the player: both sides draw it there)")
    ap.add_argument("--gif", action="store_true")
    ap.add_argument("--reuse", action="store_true", help="use the captures already in the folders; capture nothing")
    ap.add_argument("--no-stock", action="store_true", help="do not start the stock client (use its captures)")
    ap.add_argument("--no-ours", action="store_true")
    ap.add_argument("--stock-shots", type=Path, help="a folder with the stock's pictures (<name>_<update>.png and _bg) from a session that took them")
    ap.add_argument("--size", default="1280x720")
    args = ap.parse_args()
    if not (args.updates or args.range):
        ap.error("give --updates or --range")
    path = Path(args.name)
    lines = sc.read_jsonl(path) if path.exists() else sc.catalog()[args.name]
    scenario_name = lines[0]["name"].removeprefix("frames_")
    lines[0]["name"] = "frames_" + scenario_name      # the stock log and shots of a frames run are kept apart from the catalog's
    args.name = lines[0]["name"]
    updates = parse_updates(args)
    base = GOLDEN / args.name
    stock_dir, ours_dir = base / "stock", base / "ours"
    out_dir = args.out or base / "sheets"
    out_dir.mkdir(parents=True, exist_ok=True)
    script_path = base / "script.jsonl"
    sc.write_jsonl(lines, script_path)
    if args.stock_shots:
        stock_dir.mkdir(parents=True, exist_ok=True)
        for png in args.stock_shots.glob(f"*{scenario_name}_*.png"):      # a session of the catalog names its shots by the scenario, a frames run adds `frames_`
            if png.name.startswith((scenario_name, args.name)):
                (stock_dir / f"frames_{png.name.removeprefix('frames_')}").write_bytes(png.read_bytes())
    if not args.reuse and not args.no_stock:
        missing = [u for u in updates if not (stock_dir / f"{args.name}_{u}_bg.png").exists()]
        if missing:
            subprocess.run([sys.executable, str(ROOT / "tools" / "oracle" / "player_motion_stock.py"), "--script", str(script_path), "--scenarios", "",
                            "--shots", ",".join(map(str, missing)), "--out", str(base / "stock_run"), "--label", "pmframes", "--size", args.size,
                            "--debug"], cwd=ROOT, check=True)
            stock_dir.mkdir(parents=True, exist_ok=True)
            for png in (base / "stock_run" / "shots").glob("*.png"):
                png.replace(stock_dir / png.name)
    if not args.reuse and not args.no_ours:
        missing = [u for u in updates if not (ours_dir / f"{u}_bg.png").exists()]
        if missing:
            capture_ours.capture(script_path, lines[0]["settle"], missing, ours_dir, args.size)
    stock_log = base / "stock_run" / f"{args.name}.jsonl"
    stock_recs = {r["su"]: r for r in logs.load(stock_log)[1]} if stock_log.exists() else {}
    ours_log = base / "ours_logs" / f"{args.name}.jsonl"
    if not ours_log.exists():
        subprocess.run([sys.executable, str(HERE / "probe.py"), "--out", str(base / "ours_logs"), "--script", str(script_path), "--no-build"], cwd=ROOT, check=False)
    ours_recs = {r["su"]: r for r in logs.load(ours_log, lines[0]["settle"])[1]} if ours_log.exists() else {}
    results, frames = [], []
    for u in updates:
        res = compose(u, stock_dir, ours_dir, stock_recs.get(u), ours_recs.get(u), args, out_dir)
        results.append(res)
        frames.append(Image.open(res["sheet"]))
        print(f"update {u}: IoU drawn {res['iou_drawn']}, shape {res['iou_shape']}, sheet {res['sheet']}")
    (out_dir / "summary.json").write_text(json.dumps(results, indent=1, default=str))
    if args.gif and frames:
        frames[0].save(out_dir / "movie.gif", save_all=True, append_images=frames[1:], duration=120, loop=0)
        print(f"movie {out_dir / 'movie.gif'}")


if __name__ == "__main__":
    main()
