#!/usr/bin/env python3
"""Picture comparison of the fence vault and the vault stumble: stock beside ours at the same update of the same key script, with a heat map of
the difference and one montage image per scenario.

    python3 tools/parity/player_motion/vault_fall_diff.py --stock --ours --compose [--out DIR] [--only vault_run,vault_sprint,stumble]
    python3 tools/parity/player_motion/vault_fall_diff.py --compose            # the captures are there: compose only

The scenarios start where the motion scenarios start and go north-east into the fence (the stock climbs it): `vault_run` (run key, success),
`vault_sprint` (sprint key, success), `stumble` (sprint key; the stock's character is set up by the replay mod for a high stumble chance, clumsy,
obese and Fitness 0, and a trial that does not stumble is played again; ours stumbles at this script's settle length: the draw of our vault stumble
is a fixed function of the world seed and the update, so the settle length was searched until the draw fell; the script is the same text on both
sides). Pictures: the stock replay mod pauses the world after each wanted update and takes the screenshot, then hides the player and takes it
again; our client plays the same script one update a frame, holds the world after update N and writes its picture with and without the
character (tools/parity/player_motion/capture_ours.py). Both pairs give an exact mask of the character.
Output under DIR: `<scenario>/stock|ours/<update>.png` (+ `_bg`), `<scenario>/sheets/update_<N>.png` (stock | ours | heat map | silhouettes
for one update, larger), `<scenario>/montage.png` (all updates in a grid), `<scenario>/metrics.json` and `metrics.md` (RMSE, SSIM, changed pixel
share over the character box, silhouette overlap and extents). DIR is under .local/ (never committed). Python 3.11+, numpy and Pillow.
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools"))
import capture_ours      # noqa: E402
import imgdiff           # noqa: E402
import scripts as sc     # noqa: E402

DEFAULT_OUT = ROOT / ".local" / "engine" / "vault_fall_diff"
SIZE = "1280x720"
ANCHOR = (640, 350)      # where both sides draw the player (the camera follows it)
BOX = 300                # the character box: pixels around the anchor
SCALE = 2
MASK_THRESHOLD = 10      # a pixel is the character when any channel differs by more than this between the with and without pictures
MASK_REACH = 200
PIXEL_TOLERANCE = 16
FLAT_GREY = 128
BODY_GAP_ROWS = 10      # empty rows that end the character and start what is left of the shadow
SHADOW_COSINE = 0.985    # a shadow darkens the ground and keeps its colour
HEAT_FULL_SCALE = 0.5

# The stumble's settle length: ours stumbles at this one (searched; see the docstring).
STUMBLE_SETTLE = 131
OURS_ARGUMENTS = ["--female"]      # the stock's character is a woman: the body shapes are then comparable


# The stock's world runs one extra update after each picture it takes (the pause and resume of the screenshot: the position jumps two steps
# at the next update; `tf` stays 0.5), so a picture asked for at script update su shows real update su + (pictures taken before it). The
# stock's pictures are asked for at su = real - (index), which makes picture j the one of real update `real[j]`; every file of a scenario folder
# is named by the real update. The key lines are therefore never changed between the first update and the last picture: the keys stay held.
REAL_UPDATES = {
    "vault_run": list(range(92, 149, 4)),
    "vault_sprint": list(range(82, 125, 3)),
    "stumble": [86, 94, 102, 110, 118, 126, 134, 150, 166, 182, 198, 214, 230, 246, 262],
    "wood_run": list(range(92, 135, 3)),
    "wood_sprint": list(range(76, 119, 3)),
}
WOODEN_FENCE_START = (10691.5, 9383.5, 0)      # south of it the wooden fence stands on the edge y = 9390; the key set SA runs south


def stock_script_updates(real):
    """The script updates at which the stock is asked for its pictures so that they show the real updates `real` (increasing, 2 apart at least)."""
    return [r - index for index, r in enumerate(real)]


def keyed(name, settle, keys, updates, real, start=sc.START, **head_extra):
    head = {"kind": "scenario", "name": name, "actor": "player", "start": list(start), "facing": list(sc.FACING_START), "settle": settle,
            "updates": updates, "note": "fence vault picture comparison", "shots": stock_script_updates(real), **head_extra}
    return [head, {"u": 0, "keys": keys}]


def scenarios():
    return {
        "vault_run": keyed("vfd_vault_run", 120, "RD", 170, REAL_UPDATES["vault_run"]),
        "vault_sprint": keyed("vfd_vault_sprint", 120, "PD", 150, REAL_UPDATES["vault_sprint"]),
        "stumble": keyed("vfd_stumble", STUMBLE_SETTLE, "PD", 290, REAL_UPDATES["stumble"], stumble=True),
        "wood_run": keyed("vfd_wood_run", 120, "RSA", 170, REAL_UPDATES["wood_run"], start=WOODEN_FENCE_START),
        "wood_sprint": keyed("vfd_wood_sprint", 120, "PSA", 150, REAL_UPDATES["wood_sprint"], start=WOODEN_FENCE_START),
    }


def paths_of(out, key):
    base = out / key
    return base, base / "stock", base / "ours", base / "script.jsonl"


def latest_stock_run():
    return sorted((ROOT / ".local" / "motion").glob("vfd-*"), key=lambda p: p.stat().st_mtime)[-1]


def stock_runs_of(out, keys):
    return {key: (out / f"stock_run_dir_{key}").resolve() for key in keys}


def run_stock(out, keys, collect_only=False):
    """One stock session for all the scenarios (a start costs minutes and 4 GB): the pictures go to <scenario>/stock."""
    all_scripts = scenarios()
    args = []
    for key in keys:
        base, _, _, script = paths_of(out, key)
        base.mkdir(parents=True, exist_ok=True)
        sc.write_jsonl(all_scripts[key], script)
        args += ["--script", str(script)]
    stock_run = out / "stock_run"
    cmd = [sys.executable, str(ROOT / "tools" / "oracle" / "player_motion_stock.py"), *args, "--scenarios", "", "--out", str(stock_run),
           "--label", "vfd", "--size", SIZE, "--debug"]
    if not collect_only:
        shutil.rmtree(stock_run, ignore_errors=True)
        subprocess.run(cmd, cwd=ROOT)      # exit status 2 is expected: the stumbles that were played again are incomplete runs
    for key in keys:
        (out / f"stock_run_dir_{key}").unlink(missing_ok=True)
        (out / f"stock_run_dir_{key}").symlink_to(latest_stock_run(), target_is_directory=True)
    for key in keys:
        name = all_scripts[key][0]["name"]
        _, stock_dir, _, _ = paths_of(out, key)
        stock_dir.mkdir(parents=True, exist_ok=True)
        su_to_real = dict(zip(stock_script_updates(REAL_UPDATES[key]), REAL_UPDATES[key]))
        for png in (stock_run / "shots").glob(f"{name}_*.png"):
            su, _, background = png.stem.removeprefix(f"{name}_").partition("_")
            if int(su) not in su_to_real:
                continue
            shutil.copyfile(png, stock_dir / f"{su_to_real[int(su)]}{'_bg' if background else ''}.png")
        log = stock_run / f"{name}.jsonl"
        if log.exists():
            shutil.copyfile(log, stock_dir / "log.jsonl")


FULL_WEIGHT = 0.99      # a vault clip that plays alone
CLIP_NAMES = ("Bob_ValultOver", "Bob_VaultOver")


def stock_vault_clip_point(run_dir, name):
    """(real update, clip time) of the first update of the stock's last played trial of `name` at which the vault clip plays alone. The real
    update is counted from the first update after the settle; an update that the stock's pause doubled is not logged, so the state's own entry
    update is not read, the clip time at a logged update is."""
    first_n, point = None, None
    for line in (run_dir / "mod_output.jsonl").read_text().splitlines():
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("kind") == "pmh" and row.get("scn") == name:
            first_n, point = None, None      # a trial played again starts here
        elif row.get("kind") == "pm" and row.get("scn") == name:
            first_n = row["n"] if first_n is None else first_n
            for layer, _, clip, clip_time, weight in row.get("tr", []):
                if point is None and clip.startswith(CLIP_NAMES) and weight is not None and weight >= FULL_WEIGHT:
                    point = (row["n"] - first_n, clip_time)
    return point


def ours_update_at_clip_time(script, clip_time):
    """The update of our client at which the vault clip plays alone and has the clip time `clip_time` (a window-less run with the position log)."""
    log = script.with_suffix(".position.jsonl")
    env = dict(os.environ, PZR_AUDIO="nosound")
    subprocess.run([str(capture_ours.CLIENT), "-nosound", "pzr", "--position-log", str(log), "script", str(script), "--then-exit"], cwd=ROOT, env=env,
                   check=True, capture_output=True, timeout=600)
    rows = [json.loads(line) for line in log.read_text().splitlines()]
    updates = [row for row in rows if row["kind"] == "update"][sc.read_jsonl(script)[0]["settle"]:]
    best = None
    for index, row in enumerate(updates):
        for node in row["anim"]["layers"][0]["nodes"]:
            for track in node["tracks"]:
                if track["clip"].startswith(CLIP_NAMES) and node["weight"] >= FULL_WEIGHT and track["share"] >= FULL_WEIGHT:
                    gap = abs(track["time"] - clip_time)
                    best = (gap, index) if best is None or gap < best[0] else best
    return best[1] if best else None


def run_ours(out, keys, stock_runs):
    """Our pictures at the same moment of the vault as the stock's: the stock's real update + (our update at the same vault clip time - the stock's).
    stock_runs: {scenario key: the stock run folder}."""
    all_scripts = scenarios()
    plan_file = out / "plan.json"
    plan = json.loads(plan_file.read_text()) if plan_file.exists() else {}
    for key in keys:
        lines = all_scripts[key]
        _, _, ours_dir, script = paths_of(out, key)
        script.parent.mkdir(parents=True, exist_ok=True)
        sc.write_jsonl(lines, script)
        stock_real, clip_time = stock_vault_clip_point(stock_runs[key], lines[0]["name"])
        ours_update = ours_update_at_clip_time(script, clip_time)
        shift = ours_update - stock_real
        plan[key] = {"stock_real_update": stock_real, "vault_clip_time": clip_time, "ours_update": ours_update, "shift": shift}
        raw = ours_dir / "raw"
        wanted = [r + shift for r in REAL_UPDATES[key]]
        capture_ours.capture(script, lines[0]["settle"], [u for u in wanted if not (raw / f"{u}_bg.png").exists()], raw, SIZE, extra=OURS_ARGUMENTS)
        for real, u in zip(REAL_UPDATES[key], wanted):
            for suffix in (".png", "_bg.png"):
                shutil.copyfile(raw / f"{u}{suffix}", ours_dir / f"{real}{suffix}")
        print(key, plan[key])
    plan_file.write_text(json.dumps(plan, indent=1))


def load(path):
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.int16)


def shadow_pixels(with_img, without_img):
    """Pixels that are the background darkened with its colour kept (the soft shadow under the character), not the character."""
    w, b = with_img.astype(float), without_img.astype(float)
    cosine = (w * b).sum(axis=2) / np.maximum(np.linalg.norm(w, axis=2) * np.linalg.norm(b, axis=2), 1.0)
    darker = (w <= b + 3).all(axis=2) & (w.sum(axis=2) < 0.99 * b.sum(axis=2))
    return darker & (cosine > SHADOW_COSINE)


def near_main_body(mask):
    """The band of rows with the most mask pixels, bands being parted by gaps of empty rows: specks far from the body and what is left of the
    shadow far below it (seen between the links of a fence) are left out."""
    rows = np.nonzero(mask.any(axis=1))[0]
    if len(rows) == 0:
        return mask
    parts = np.split(rows, np.nonzero(np.diff(rows) > BODY_GAP_ROWS)[0] + 1)
    best = max(parts, key=lambda part: int(mask[part[0]: part[-1] + 1].sum()))
    out = np.zeros_like(mask)
    out[best[0]: best[-1] + 1] = mask[best[0]: best[-1] + 1]
    return out


def character_mask(with_img, without_img):
    diff = np.abs(with_img - without_img).max(axis=2)
    near = np.zeros(diff.shape, dtype=bool)
    x0, y0 = ANCHOR[0] - MASK_REACH, ANCHOR[1] - MASK_REACH
    near[max(y0, 0): y0 + 2 * MASK_REACH, max(x0, 0): x0 + 2 * MASK_REACH] = True
    return near_main_body((diff > MASK_THRESHOLD) & near & ~shadow_pixels(with_img, without_img))


def on_grey(img, mask):
    out = np.full(img.shape, FLAT_GREY, dtype=img.dtype)
    out[mask] = img[mask]
    return out


def crop(img, size=BOX):
    x0, y0 = ANCHOR[0] - size // 2, ANCHOR[1] - size // 2
    return img[y0: y0 + size, x0: x0 + size]


def bbox(mask):
    ys, xs = np.nonzero(mask)
    return None if len(xs) == 0 else [int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())]


def centroid(mask):
    ys, xs = np.nonzero(mask)
    return [float(xs.mean()), float(ys.mean())] if len(xs) else [0.0, 0.0]


def overlap(a, b):
    union = np.logical_or(a, b).sum()
    return float(np.logical_and(a, b).sum() / union) if union else None


def silhouettes(stock_mask, ours_mask):
    """Stock only red, ours only blue, both grey."""
    img = np.full(stock_mask.shape + (3,), 24, dtype=np.uint8)
    both = stock_mask & ours_mask
    img[both] = (170, 170, 170)
    img[stock_mask & ~ours_mask] = (230, 50, 50)
    img[ours_mask & ~stock_mask] = (60, 110, 255)
    return img


def scores(stock_crop, ours_crop):
    diff = np.abs(stock_crop - ours_crop)
    ssim = imgdiff.ssim_map(stock_crop, ours_crop)
    block = imgdiff.score_block(diff, ssim, PIXEL_TOLERANCE)
    return {"rmse_percent": round(block["rmse_percent"], 2), "ssim": round(block["ssim"], 3), "changed_percent": round(block["changed_percent"], 1)}


def upscale(arr, scale=SCALE):
    img = Image.fromarray(np.asarray(arr, dtype=np.uint8))
    return img.resize((img.width * scale, img.height * scale), Image.NEAREST)


def frame_metrics(stock_dir, ours_dir, update):
    s, sb = load(stock_dir / f"{update}.png"), load(stock_dir / f"{update}_bg.png")
    o, ob = load(ours_dir / f"{update}.png"), load(ours_dir / f"{update}_bg.png")
    ms, mo = character_mask(s, sb), character_mask(o, ob)
    sc_, oc_ = crop(on_grey(s, ms)), crop(on_grey(o, mo))
    result = {"update": update, **scores(sc_, oc_), "iou": overlap(ms, mo), "mask_px": [int(ms.sum()), int(mo.sum())],
              "bbox_stock": bbox(ms), "bbox_ours": bbox(mo), "centroid_stock": centroid(ms), "centroid_ours": centroid(mo)}
    if result["bbox_stock"] and result["bbox_ours"]:
        a, b = result["bbox_stock"], result["bbox_ours"]
        result["bbox_delta_ours_minus_stock"] = [b[i] - a[i] for i in range(4)]
    return result, (crop(s), crop(o), crop(ms), crop(mo), sc_, oc_)


def cell(stock_crop, ours_crop, mask_stock, mask_ours, flat_stock, flat_ours, label, metrics):
    heat = np.asarray(imgdiff.heatmap_image(flat_stock, flat_ours, HEAT_FULL_SCALE))
    panels = [upscale(stock_crop), upscale(ours_crop), upscale(heat), upscale(silhouettes(mask_stock, mask_ours))]
    width = panels[0].width
    sheet = Image.new("RGB", (width * 4, panels[0].height + 34), (20, 20, 20))
    for i, panel in enumerate(panels):
        sheet.paste(panel, (i * width, 0))
    draw = ImageDraw.Draw(sheet)
    text = f"{label}   RMSE {metrics['rmse_percent']}%  SSIM {metrics['ssim']}  changed {metrics['changed_percent']}%  silhouette IoU " \
           f"{'-' if metrics['iou'] is None else round(metrics['iou'], 2)}"
    draw.text((6, panels[0].height + 4), text, fill=(255, 255, 255))
    delta = metrics.get("bbox_delta_ours_minus_stock")
    if delta:
        draw.text((6, panels[0].height + 18), f"box ours-stock left/top/right/bottom {delta} px   mask px stock/ours {metrics['mask_px']}", fill=(255, 220, 120))
    for i, name in enumerate(("stock", "ours", "difference of the cut-out characters (heat)", "silhouette: red stock only, blue ours only")):
        draw.text((i * width + 6, 4), name, fill=(255, 255, 255))
    return sheet


def compose(out, key):
    base, stock_dir, ours_dir, _ = paths_of(out, key)
    lines = scenarios()[key]
    sheets_dir = base / "sheets"
    sheets_dir.mkdir(parents=True, exist_ok=True)
    updates = [u for u in REAL_UPDATES[key] if (stock_dir / f"{u}_bg.png").exists() and (ours_dir / f"{u}_bg.png").exists()]
    rows, sheets = [], []
    for u in updates:
        metrics, (s, o, ms, mo, fs, fo) = frame_metrics(stock_dir, ours_dir, u)
        rows.append(metrics)
        sheet = cell(s, o, ms, mo, fs, fo, f"{key} real update {u}", metrics)
        sheet.save(sheets_dir / f"update_{u}.png")
        sheets.append(sheet)
    if not sheets:
        print(f"{key}: no update has both sides")
        return
    columns = 2
    w, h = sheets[0].size
    grid_rows = (len(sheets) + columns - 1) // columns
    montage = Image.new("RGB", (w * columns, h * grid_rows), (0, 0, 0))
    for i, sheet in enumerate(sheets):
        montage.paste(sheet, ((i % columns) * w, (i // columns) * h))
    montage.save(base / "montage.png")
    (base / "metrics.json").write_text(json.dumps(rows, indent=1))
    table = ["| update | RMSE % | SSIM | changed % | IoU | mask px stock/ours | box delta L,T,R,B (ours-stock) |", "|---|---|---|---|---|---|---|"]
    for r in rows:
        table.append(f"| {r['update']} | {r['rmse_percent']} | {r['ssim']} | {r['changed_percent']} | {'-' if r['iou'] is None else round(r['iou'], 2)} | "
                     f"{r['mask_px'][0]}/{r['mask_px'][1]} | {r.get('bbox_delta_ours_minus_stock')} |")
    (base / "metrics.md").write_text("\n".join(table) + "\n")
    print(f"{key}: {len(rows)} updates, montage {base / 'montage.png'}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--only", default="vault_run,vault_sprint,stumble")
    ap.add_argument("--stock", action="store_true")
    ap.add_argument("--collect-stock", action="store_true", help="copy the pictures of an earlier stock run (DIR/stock_run) into the scenario folders")
    ap.add_argument("--ours", action="store_true")
    ap.add_argument("--compose", action="store_true")
    args = ap.parse_args()
    keys = args.only.split(",")
    args.out.mkdir(parents=True, exist_ok=True)
    if args.stock:
        run_stock(args.out, keys)
    if args.collect_stock:
        run_stock(args.out, keys, collect_only=True)
    if args.ours:
        run_ours(args.out, keys, stock_runs_of(args.out, keys))
    if args.compose:
        for key in keys:
            compose(args.out, key)


if __name__ == "__main__":
    main()
