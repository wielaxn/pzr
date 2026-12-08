#!/usr/bin/env python3
"""The alpha of a highlighted container's tint, per pixel (task OBJ-HIGHLIGHT-5).

    python3 tools/parity/object_highlight_tint/measure.py RUN_DIR [--json OUT] [--montage DIR] [--targets 1,2,3]

RUN_DIR is a stock run of tests/oracle/ui/probes/HL_tint_alpha.lua (or ours of tint_alpha_window.py: same shot names). Shots `ta<N>_<state>_<none|sel>_<a|b|c>.png`; states
`f000` (the object's alpha held at 0: the background alone), `f100 f075 f050 f025` (alpha held), `nat_a nat_b` (the cut-away's own fade). Per target:

  noise      pixels that move between the three repeats of one state (the character's idle motion, hair): left out of every mask
  plain fade `none_f = f * S + (1 - f) * bg` with S = none at f100 and bg = f000: the f of each pixel (least squares over the three channels), the check that the held alpha is what is drawn
  tint       `T` = sel at f100 (the tinted opaque object); the tint's own colour factor T/S
  models     for each fade f, sel_f against three readings, residuals in 255ths over the pixels where the object stands out from the background:
             opaque    sel_f = T                              (the tint pass replaces: ours today)
             layer     sel_f = none_f + g * (T - none_f)      (the tint is a second picture drawn over the plain one with alpha g)
             mix       sel_f = none_f + g * (T - S)           (the tint adds g of the tint's change to the plain picture)
             g is fitted per model by one least squares over the region (reported) and also read per pixel (spread reported).
"""
import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

NOISE_LEVEL = 8          # a pixel that moves by more than this between two repeats of one state is not used
OBJECT_LEVEL = 12        # sel against none at full alpha: the pixels the tint changes
CONTRAST_LEVEL = 24      # none at full alpha against the background: the pixels where the fade shows
STATES = ["f000", "f100", "f075", "f050", "f025", "nat"]
REPS = ("a", "b", "c")


PREFIX = "ta"            # `ta` first pass (character far from the container), `tn` second pass (beside it, group a or b)
GROUP = ""               # "" or "_a" / "_b"
LOOT_BOX = (60, 500, 0, 245)   # x0, x1, y0, y1 of the loot window in the second pass (moved to the top left)


def load(shots, n, state, kind):
    frames = []
    for rep in REPS:
        path = shots / f"{PREFIX}{n}{GROUP}_{state}_{kind}_{rep}.png"
        if not path.exists():
            return None, None
        frames.append(np.asarray(Image.open(path).convert("RGB"), dtype=np.float64))
    stack = np.stack(frames)
    return stack.mean(axis=0), (stack.max(axis=0) - stack.min(axis=0)).max(axis=2)


def lstsq_slope(x, y):
    """The g in y = g * x over all rows (x and y are (n, 3))."""
    denominator = float((x * x).sum())
    return float((x * y).sum() / denominator) if denominator > 0 else float("nan")


def percentile(values, p):
    return float(np.percentile(values, p)) if len(values) else float("nan")


def read_rows(run):
    rows = []
    path = run / "mod_output.jsonl"
    if path.exists():
        for line in path.read_text().splitlines():
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
    return rows


def state_alphas(rows):
    """{(n, state, kind): (alpha, target alpha)} the last reading of each picture set."""
    out = {}
    for row in rows:
        if row.get("tag") == "state" and "alpha" in row["d"]:
            d = row["d"]
            out.setdefault((str(d["n"]) if "n" in d else d["tag"][2:], d["state"], d["kind"]), []).append((d["alpha"], d["target_alpha"]))
    return out


def analyse_target(shots, n, alphas):
    bg, bg_noise = load(shots, n, "f000", "none")
    s_full, s_noise = load(shots, n, "f100", "none")
    t_full, t_noise = load(shots, n, "f100", "sel")
    if bg is None or s_full is None or t_full is None:
        return {"n": n, "error": "missing f000 or f100 pictures"}
    stable = (bg_noise <= NOISE_LEVEL) & (s_noise <= NOISE_LEVEL) & (t_noise <= NOISE_LEVEL)
    stable[:60] = False
    if PREFIX == "tn":
        stable[LOOT_BOX[2]:LOOT_BOX[3], LOOT_BOX[0]:LOOT_BOX[1]] = False
    tinted = (np.abs(t_full - s_full).max(axis=2) > OBJECT_LEVEL) & stable
    visible = (np.abs(s_full - bg).max(axis=2) > CONTRAST_LEVEL) & tinted
    result = {"n": n, "tinted_pixels": int(tinted.sum()), "contrast_pixels": int(visible.sum()),
              "noise_pixels_in_tint": int((tinted.sum() - (tinted & stable).sum())),
              "tint_mean_full": [round(float(v), 1) for v in t_full[tinted].mean(axis=0)] if tinted.any() else None,
              "plain_mean_full": [round(float(v), 1) for v in s_full[tinted].mean(axis=0)] if tinted.any() else None,
              "states": {}}
    # the alpha-0 state: does the tint draw at all when the object is hidden?
    sel0, _ = load(shots, n, "f000", "sel")
    if sel0 is not None:
        result["f000_sel_minus_none_pixels_over_12"] = int((np.abs(sel0 - bg).max(axis=2)[stable] > OBJECT_LEVEL).sum())
    for state in STATES[1:]:
        none_f, none_noise = load(shots, n, state, "none")
        sel_f, sel_noise = load(shots, n, state, "sel")
        if none_f is None or sel_f is None:
            continue
        ok = tinted & stable & (none_noise <= NOISE_LEVEL) & (sel_noise <= NOISE_LEVEL)
        use = ok & visible if state != "f100" else ok
        record = {"pixels": int(use.sum()),
                  "alpha_read": alphas.get((f"{n}{GROUP}", state, "none"), [None])[-1], "alpha_read_sel": alphas.get((f"{n}{GROUP}", state, "sel"), [None])[-1]}
        if use.sum() < 50:
            result["states"][state] = record
            continue
        sv, bgv, tv, nv, selv = s_full[use], bg[use], t_full[use], none_f[use], sel_f[use]
        # the plain fade: nv = f * sv + (1 - f) * bgv  ->  nv - bgv = f * (sv - bgv)
        d_plain, d_obj = nv - bgv, sv - bgv
        weight_f = (d_obj * d_obj).sum(axis=1)
        f_pixel = (d_plain * d_obj).sum(axis=1)[weight_f > 400] / weight_f[weight_f > 400] if (weight_f > 400).any() else np.array([])
        record["plain_f_median"] = round(percentile(f_pixel, 50), 4)
        record["plain_f_p10_p90"] = [round(percentile(f_pixel, 10), 4), round(percentile(f_pixel, 90), 4)]
        # the tint's reading of each model
        change = selv - nv
        record["sel_minus_none_mean"] = [round(float(v), 2) for v in change.mean(axis=0)]
        g_layer = lstsq_slope(tv - nv, change)
        g_mix = lstsq_slope(tv - sv, change)
        record["g_layer"] = round(g_layer, 4)
        record["g_mix"] = round(g_mix, 4)
        record["rms"] = {
            "opaque": round(float(np.sqrt(((selv - tv) ** 2).mean())), 2),
            "layer_fit": round(float(np.sqrt(((selv - (nv + g_layer * (tv - nv))) ** 2).mean())), 2),
            "mix_fit": round(float(np.sqrt(((selv - (nv + g_mix * (tv - sv))) ** 2).mean())), 2),
            "none_only": round(float(np.sqrt((change ** 2).mean())), 2),
            "layer_f": round(float(np.sqrt(((selv - (nv + record["plain_f_median"] * (tv - nv))) ** 2).mean())), 2),
            "mix_f": round(float(np.sqrt(((selv - (nv + record["plain_f_median"] * (tv - sv))) ** 2).mean())), 2),
        }
        # per pixel g of the layer model (spread says whether g is one number)
        dl = tv - nv
        weight = (dl * dl).sum(axis=1)
        strong = weight > 400
        if strong.any():
            g_px = (change[strong] * dl[strong]).sum(axis=1) / weight[strong]
            record["g_layer_pixel_p10_p50_p90"] = [round(percentile(g_px, p), 3) for p in (10, 50, 90)]
        dm = tv - sv
        weight_m = (dm * dm).sum(axis=1)
        strong_m = weight_m > 400
        if strong_m.any():
            g_pm = (change[strong_m] * dm[strong_m]).sum(axis=1) / weight_m[strong_m]
            record["g_mix_pixel_p10_p50_p90"] = [round(percentile(g_pm, p), 3) for p in (10, 50, 90)]
        result["states"][state] = record
    pane_none, _ = load(shots, n, "pane", "none")
    pane_sel, _ = load(shots, n, "pane", "sel")
    nat_sel, _ = load(shots, n, "nat", "sel")
    nat_none, _ = load(shots, n, "nat", "none")
    if pane_sel is not None and nat_sel is not None and pane_none is not None and nat_none is not None:
        region = tinted & stable
        if region.sum() > 50:
            result["pane_vs_setters"] = {"sel_rms": round(float(np.sqrt(((pane_sel - nat_sel)[region] ** 2).mean())), 2),
                                         "sel_mean_diff": [round(float(v), 2) for v in (pane_sel - nat_sel)[region].mean(axis=0)],
                                         "none_rms": round(float(np.sqrt(((pane_none - nat_none)[region] ** 2).mean())), 2),
                                         "pane_selected_changed": int((np.abs(pane_sel - pane_none).max(axis=2)[region] > OBJECT_LEVEL).sum())}
    return result


def montage(shots, n, out):
    """One picture per target: the background, none and sel at each held alpha, cropped round the tinted region, 3 times magnified."""
    s_full, _ = load(shots, n, "f100", "none")
    t_full, _ = load(shots, n, "f100", "sel")
    if s_full is None or t_full is None:
        return
    ys, xs = np.where(np.abs(t_full - s_full).max(axis=2) > OBJECT_LEVEL)
    keep = ys > 60
    if not keep.any():
        return
    y0, y1, x0, x1 = max(0, ys[keep].min() - 12), ys[keep].max() + 12, max(0, xs[keep].min() - 12), xs[keep].max() + 12
    tiles = []
    for state in STATES:
        row = []
        for kind in ("none", "sel"):
            image, _ = load(shots, n, state, kind)
            if image is None:
                image = np.zeros_like(s_full)
            row.append(image[y0:y1, x0:x1].astype(np.uint8))
        tiles.append(np.concatenate(row, axis=1))
    sheet = np.concatenate(tiles, axis=0)
    picture = Image.fromarray(sheet)
    picture = picture.resize((picture.width * 3, picture.height * 3), Image.NEAREST)
    Path(out).mkdir(parents=True, exist_ok=True)
    picture.save(Path(out) / f"target{n}_states.png")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run")
    parser.add_argument("--json")
    parser.add_argument("--montage")
    parser.add_argument("--targets", default="")
    parser.add_argument("--prefix", default="ta", choices=["ta", "tn"], help="ta: the first pass (far); tn: the second pass (beside the container; groups a and b)")
    args = parser.parse_args()
    global PREFIX, GROUP
    run = Path(args.run)
    shots = run / "shots"
    rows = read_rows(run)
    alphas = state_alphas(rows)
    wanted = [int(v) for v in args.targets.split(",") if v]
    PREFIX = args.prefix
    groups = [""] if PREFIX == "ta" else ["_a", "_b"]
    numbers = sorted({int(p.name.split("_")[0][2:]) for p in shots.glob(f"{PREFIX}*_f000_none_a.png")})
    if PREFIX == "tn":
        numbers = sorted({int(p.name.split("_")[0][2:]) for p in shots.glob("tn*_f000_none_a.png")})
    out = []
    for n in numbers:
        if wanted and n not in wanted:
            continue
        info = next((r["d"] for r in rows if r.get("tag") == "target" and r["d"].get("n") == n and "ctype" in r["d"]), {})
        for GROUP in groups:
            if not (shots / f"{PREFIX}{n}{GROUP}_f000_none_a.png").exists():
                continue
            result = analyse_target(shots, n, alphas)
            result["target"] = info
            result["group"] = GROUP
            out.append(result)
            if args.montage:
                montage(shots, n, args.montage)
    print(json.dumps(out, indent=1))
    if args.json:
        Path(args.json).write_text(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
