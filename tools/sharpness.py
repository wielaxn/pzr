#!/usr/bin/env python3
"""Sharpness metrics of a picture region, and the ratio of ours to stock (the "too blurred" check of the render_scene harness).

    python3 tools/sharpness.py STOCK.png OURS.png --region name=x,y,w,h [--region ...] [--json OUT]
    python3 tools/sharpness.py STOCK.png OURS.png --scenario tools/parity/render_scene/scenario.toml --scene r_doorway
    python3 tools/sharpness.py --self-test

For every region (the same rectangle in both pictures) the luma (Rec. 601, 0..255) is measured:

  laplacian_var   variance of the 4-neighbour Laplacian: the high-pass energy. A blur lowers it, pixel noise raises it.
  gradient_mean   mean of the gradient magnitude (central differences), 0..255 per pixel.
  gradient_p90    its 90th percentile (the strong edges).
  rise_x, rise_y  the 10 to 90 percent rise width, in pixels, of high-contrast steps across vertical edges (rise_x, steps along a
                  row) and across horizontal edges (rise_y, steps along a column): the median over every row (column) whose
                  profile is one clean step of at least STEP_MIN levels, each width taken by linear interpolation between pixels.
                  A pixel-exact step is 1.0 wide by this measure; each 1/6 pixel leak of the final pass adds a part of a pixel.
  band_x[i], band_y[i]  power of the 1-D spectrum along a row (x) and along a column (y) in four equal bands of the frequency range
                  0..0.5 cycles per pixel (the last band holds the highest frequencies, 0.375 to 0.5), Hann windowed, mean removed.
  equal_pairs_x, equal_pairs_y  share of neighbouring pixel pairs with identical colour (pixel doubling shows as a high share).

The ratio ours / stock of each metric is the check: 1.0 means the same sharpness. Standard library plus Pillow and numpy.
"""
import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

try:
    import numpy as np
    from PIL import Image
except ImportError as error:  # pragma: no cover
    sys.exit(f"sharpness needs Pillow and numpy: {error}")

LUMA_WEIGHTS = np.array([0.299, 0.587, 0.114])
BAND_COUNT = 4
STEP_MIN = 60.0            # levels: a step across an edge must be at least this high to count
STEP_HALF_SPAN = 4         # pixels each side of the step that the clean-step test looks at
RISE_LOW, RISE_HIGH = 0.1, 0.9
MIN_STEPS = 12             # fewer clean steps than this and the rise width is not reported
RATIO_KEYS = ("laplacian_var", "gradient_mean", "gradient_p90", "rise_x", "rise_y")


STANDING_VEGETATION_PREFIXES = ("vegetation_", "d_plants", "f_bushes", "e_", "jumbo", "tree")      # plants, bushes, trees, ground cover
GROUND_OVERLAY_PREFIXES = ("e_newgrass", "blends_grassoverlays")                                    # flat grass dressing of the ground
MASK_DILATE_PX = 4
SPRITE_LEFT, SPRITE_RIGHT, SPRITE_ABOVE, SPRITE_BELOW = 64, 64, 192, 64     # a tile sprite's frame around its north corner
SQUARE_NORTH_X = (64, -64, -83648)                                            # projection S1 (zoom 1), fitted in the sidecar
SQUARE_NORTH_Y = (32, 32, -642272)
NAME_SUFFIX = re.compile(r":[\d.]+:[\d.]+")


def sprite_names(listing):
    """The set of sprite names of one square's object listing ('a:1:1|b:1:1' or 'a+b|c')."""
    return frozenset(n for n in re.split(r"[+|]", NAME_SUFFIX.sub("", listing)) if n)


def square_corner(sidecar, x, y):
    """The north corner of a square's floor diamond in the stock picture, from the sidecar's fitted projection."""
    fit = sidecar["projection"]["fit"]
    px = fit["x"]["per_square_x"] * x + fit["x"]["per_square_y"] * y + fit["x"]["offset"]
    py = fit["y"]["per_square_x"] * x + fit["y"]["per_square_y"] * y + fit["y"]["offset"]
    zoom = sidecar.get("zoom", 1) or 1
    return px / zoom, py / zoom


def content_differs_mask(stock_sidecar, ours_squares, shape):
    """Boolean picture, True where the stock shows vegetation that ours may not (standing plants, bushes, trees and ground cover as
    the whole sprite frame; grass dressing as the floor diamond's box), so the sharpness there says nothing about the final pass.
    A square counts when the stock lists such a sprite that ours lacks, or ours lists one the stock does not; squares ours does not
    list are skipped. Grown by MASK_DILATE_PX. `ours_squares` is the `squares` list of our `<shot>.squares.json`."""
    ours = {(a, b, c): sprite_names(e) for a, b, c, e in ours_squares}
    mask = np.zeros(shape, dtype=bool)
    for x, y, z, _f, _r, _g, _b, listing in stock_sidecar["visibility"]["squares"]:
        if (x, y, z) not in ours:
            continue
        differing = sprite_names(listing) ^ ours[(x, y, z)]
        standing = [n for n in differing if n.startswith(STANDING_VEGETATION_PREFIXES) and not n.startswith(GROUND_OVERLAY_PREFIXES)]
        overlay = [n for n in differing if n.startswith(GROUND_OVERLAY_PREFIXES)]
        if not standing and not overlay:
            continue
        cx, cy = square_corner(stock_sidecar, x, y)
        left, right = (cx - SPRITE_LEFT, cx + SPRITE_RIGHT) if standing else (cx - 64, cx + 64)
        top, bottom = (cy - SPRITE_ABOVE, cy + SPRITE_BELOW) if standing else (cy, cy + 64)
        x0, x1 = max(int(left) - MASK_DILATE_PX, 0), min(int(right) + MASK_DILATE_PX, shape[1])
        y0, y1 = max(int(top) - MASK_DILATE_PX, 0), min(int(bottom) + MASK_DILATE_PX, shape[0])
        if x1 > x0 and y1 > y0:
            mask[y0:y1, x0:x1] = True
    return mask


def luma_of(path):
    """The luma of a picture file as a float array (rows, columns)."""
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.float64) @ LUMA_WEIGHTS


def crop(luma, region):
    x, y, w, h = region
    return luma[y:y + h, x:x + w]


def laplacian_variance(a):
    inner = 4 * a[1:-1, 1:-1] - a[:-2, 1:-1] - a[2:, 1:-1] - a[1:-1, :-2] - a[1:-1, 2:]
    return float(inner.var())


def gradient_magnitude(a):
    gx = (a[1:-1, 2:] - a[1:-1, :-2]) / 2
    gy = (a[2:, 1:-1] - a[:-2, 1:-1]) / 2
    return np.hypot(gx, gy)


def interpolated_crossing(profile, level):
    """The fractional index where a rising profile first reaches `level` (profile normalised 0..1)."""
    above = np.nonzero(profile >= level)[0]
    if len(above) == 0 or above[0] == 0:
        return None
    i = above[0]
    return i - 1 + (level - profile[i - 1]) / (profile[i] - profile[i - 1])


def step_rise_width(line):
    """The 10 to 90 percent rise width of the one strongest step of a 1-D line, or None when it is not a clean step."""
    d = np.abs(np.diff(line))
    centre = int(np.argmax(d))
    lo, hi = centre - STEP_HALF_SPAN, centre + 1 + STEP_HALF_SPAN
    if lo < 0 or hi >= len(line):
        return None
    before, after = line[lo], line[hi]
    height = after - before
    if abs(height) < STEP_MIN:
        return None
    profile = (line[lo:hi + 1] - before) / height           # 0 before the step, 1 after it
    if profile.min() < -0.15 or profile.max() > 1.15:       # a second structure: not a clean step
        return None
    if np.any(np.diff(profile) < -0.12):                    # not monotone: texture on the step
        return None
    low, high = interpolated_crossing(profile, RISE_LOW), interpolated_crossing(profile, RISE_HIGH)
    if low is None or high is None:
        return None
    return float(high - low)


def rise_width(a, axis):
    """Median step rise width along rows (axis 1) or columns (axis 0), and the number of clean steps."""
    lines = a if axis == 1 else a.T
    widths = [w for w in (step_rise_width(line) for line in lines) if w is not None]
    if len(widths) < MIN_STEPS:
        return None, len(widths)
    return float(np.median(widths)), len(widths)


def band_powers(a, axis):
    """Power of the 1-D spectrum along `axis` (1: along rows) in BAND_COUNT equal bands of 0..0.5 cycles per pixel."""
    lines = a if axis == 1 else a.T
    n = lines.shape[1]
    window = np.hanning(n)
    centred = (lines - lines.mean(axis=1, keepdims=True)) * window
    power = (np.abs(np.fft.rfft(centred, axis=1)) ** 2).mean(axis=0) / (window ** 2).sum()
    edges = np.linspace(0, len(power), BAND_COUNT + 1).astype(int)
    return [float(power[edges[i]:edges[i + 1]].sum()) for i in range(BAND_COUNT)]


def equal_pair_share(rgb, axis):
    """Share of neighbouring pixel pairs (along rows for axis 1, columns for axis 0) with identical colour."""
    same = np.all(rgb[:, 1:] == rgb[:, :-1], axis=2) if axis == 1 else np.all(rgb[1:] == rgb[:-1], axis=2)
    return float(same.mean())


def measure(luma, rgb, region):
    """All sharpness numbers of one region."""
    a = crop(luma, region)
    grad = gradient_magnitude(a)
    rise_x, steps_x = rise_width(a, 1)
    rise_y, steps_y = rise_width(a, 0)
    x, y, w, h = region
    return {"laplacian_var": laplacian_variance(a), "gradient_mean": float(grad.mean()),
            "gradient_p90": float(np.percentile(grad, 90)), "rise_x": rise_x, "rise_y": rise_y,
            "steps_x": steps_x, "steps_y": steps_y,
            "band_x": band_powers(a, 1), "band_y": band_powers(a, 0),
            "equal_pairs_x": equal_pair_share(rgb[y:y + h, x:x + w], 1),
            "equal_pairs_y": equal_pair_share(rgb[y:y + h, x:x + w], 0)}


def ratio(ours, stock):
    return None if ours is None or not stock else ours / stock


def compare_regions(stock_path, ours_path, regions):
    """{region: {"stock": measure, "ours": measure, "ratio": {...}, "mean_abs_diff": n}} for the same rectangles of two pictures."""
    stock_rgb = np.asarray(Image.open(stock_path).convert("RGB"))
    ours_rgb = np.asarray(Image.open(ours_path).convert("RGB"))
    stock_luma, ours_luma = stock_rgb @ LUMA_WEIGHTS, ours_rgb @ LUMA_WEIGHTS
    out = {}
    for name, region in regions.items():
        s, o = measure(stock_luma, stock_rgb, region), measure(ours_luma, ours_rgb, region)
        ratios = {k: ratio(o[k], s[k]) for k in RATIO_KEYS}
        ratios["band_x"] = [ratio(a, b) for a, b in zip(o["band_x"], s["band_x"])]
        ratios["band_y"] = [ratio(a, b) for a, b in zip(o["band_y"], s["band_y"])]
        diff = float(np.abs(crop(stock_luma, region) - crop(ours_luma, region)).mean())
        out[name] = {"stock": s, "ours": o, "ratio": ratios, "mean_abs_diff": diff}
    return out


SAME_CONTENT_BOX = 7            # pixels: the box over which the two pictures' mean colours are compared
SAME_CONTENT_TOL = 5.0          # levels: mean colours closer than this count as the same content
BLOCK = 16                      # pixels: the blocks of the same-content survey


def box_mean(a, size):
    """Mean over a size by size box around every pixel (edges clamp), by cumulative sums."""
    pad = size // 2
    padded = np.pad(a, pad, mode="edge")
    c = padded.cumsum(0).cumsum(1)
    c = np.pad(c, ((1, 0), (1, 0)))
    return (c[size:, size:] - c[:-size, size:] - c[size:, :-size] + c[:-size, :-size]) / (size * size)


def laplacian_image(a):
    out = np.zeros_like(a)
    out[1:-1, 1:-1] = 4 * a[1:-1, 1:-1] - a[:-2, 1:-1] - a[2:, 1:-1] - a[1:-1, :-2] - a[1:-1, 2:]
    return out


def grown(mask, pixels):
    """The mask grown by `pixels` in every direction."""
    out = mask.copy()
    for _ in range(pixels):
        grow = out.copy()
        grow[1:] |= out[:-1]
        grow[:-1] |= out[1:]
        grow[:, 1:] |= out[:, :-1]
        grow[:, :-1] |= out[:, 1:]
        out = grow
    return out


def frame_ratios(stock_luma, ours_luma, excluded):
    """Frame-wide ratios ours / stock over the pixels not in `excluded` (laplacian_var: mean squared Laplacian; gradient_mean), for
    all of those pixels and for those where the two pictures also show the same content (their 7 by 7 mean colours within
    SAME_CONTENT_TOL). Also the share of pixels each set holds."""
    keep = ~grown(excluded, 1)
    keep[0, :] = keep[-1, :] = keep[:, 0] = keep[:, -1] = False
    same = np.abs(box_mean(stock_luma, SAME_CONTENT_BOX) - box_mean(ours_luma, SAME_CONTENT_BOX)) < SAME_CONTENT_TOL
    lap_s, lap_o = laplacian_image(stock_luma) ** 2, laplacian_image(ours_luma) ** 2
    grad_s = np.zeros_like(stock_luma)
    grad_o = np.zeros_like(ours_luma)
    grad_s[1:-1, 1:-1], grad_o[1:-1, 1:-1] = gradient_magnitude(stock_luma), gradient_magnitude(ours_luma)
    out = {}
    for label, selected in (("outside_mask", keep), ("outside_mask_same_content", keep & same)):
        n = int(selected.sum())
        out[label] = {"pixels_share": n / selected.size, "laplacian_var": ratio(lap_o[selected].mean(), lap_s[selected].mean()) if n else None,
                      "gradient_mean": ratio(grad_o[selected].mean(), grad_s[selected].mean()) if n else None}
    return out


def survey_blocks(stock_luma, ours_luma, excluded):
    """The same-content blocks (BLOCK by BLOCK, nothing excluded, mean colours within tolerance) as a list of
    (stock Laplacian energy, ours Laplacian energy, stock mean luma, mean absolute difference)."""
    keep = ~grown(excluded, 1)
    lap_s, lap_o = laplacian_image(stock_luma) ** 2, laplacian_image(ours_luma) ** 2
    blocks = []
    for y in range(1, stock_luma.shape[0] - BLOCK, BLOCK):
        for x in range(1, stock_luma.shape[1] - BLOCK, BLOCK):
            window = (slice(y, y + BLOCK), slice(x, x + BLOCK))
            if not keep[window].all():
                continue
            diff = float(np.abs(stock_luma[window] - ours_luma[window]).mean())
            if diff < SAME_CONTENT_TOL:
                blocks.append((float(lap_s[window].mean()), float(lap_o[window].mean()), float(stock_luma[window].mean()), diff))
    return blocks


def fmt(value, spec=".3f"):
    return "  -  " if value is None else format(value, spec)


def print_table(result, title=""):
    if title:
        print(title)
    print(f"{'region':16s} {'diff':>5s} | {'lap':>6s} {'grad':>6s} {'g90':>6s} {'riseX':>6s} {'riseY':>6s} | "
          f"{'bandX ratio (low..high)':>30s} | {'bandY ratio':>30s}")
    for name, r in result.items():
        q = r["ratio"]
        bx = " ".join(fmt(v, "5.2f") for v in q["band_x"])
        by = " ".join(fmt(v, "5.2f") for v in q["band_y"])
        print(f"{name:16s} {r['mean_abs_diff']:5.1f} | {fmt(q['laplacian_var'], '6.3f')} {fmt(q['gradient_mean'], '6.3f')} "
              f"{fmt(q['gradient_p90'], '6.3f')} {fmt(q['rise_x'], '6.3f')} {fmt(q['rise_y'], '6.3f')} | {bx:>30s} | {by:>30s}")


def regions_from_scenario(path, scene):
    table = tomllib.loads(Path(path).read_text())
    return {name: tuple(box) for name, box in table["sharpness"][scene]["regions"].items()}


def parse_region(text):
    name, box = text.split("=", 1)
    x, y, w, h = (int(v) for v in box.split(","))
    return name, (x, y, w, h)


def self_test():
    rng = np.random.default_rng(1)
    sharp = rng.integers(0, 256, (80, 80, 3)).astype(np.uint8)
    blurred = sharp.astype(np.float64)
    blurred[:, 1:] = (blurred[:, 1:] + blurred[:, :-1]) / 2
    luma_s, luma_b = sharp @ LUMA_WEIGHTS, blurred @ LUMA_WEIGHTS
    assert laplacian_variance(luma_b) < laplacian_variance(luma_s)
    assert band_powers(luma_b, 1)[-1] < band_powers(luma_s, 1)[-1]
    step = np.zeros((40, 40))
    step[:, 20:] = 200
    assert abs(rise_width(step, 1)[0] - 0.8) < 0.01, rise_width(step, 1)
    soft = step.copy()
    soft[:, 19] = 33.3          # the final pass leak of 1/6
    assert rise_width(soft, 1)[0] > rise_width(step, 1)[0] + 0.2
    ramp = np.tile(np.clip((np.arange(40) - 18) * 40.0, 0, 200), (40, 1))   # a 5 pixel ramp
    assert abs(rise_width(ramp, 1)[0] - 4.0) < 0.1, rise_width(ramp, 1)
    pairs = np.repeat(sharp, 2, axis=1)
    assert equal_pair_share(pairs, 1) > 0.49 and equal_pair_share(sharp, 1) < 0.01
    print("sharpness self-test passed")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("stock", nargs="?")
    p.add_argument("ours", nargs="?")
    p.add_argument("--region", action="append", default=[], help="name=x,y,w,h")
    p.add_argument("--scenario")
    p.add_argument("--scene")
    p.add_argument("--json")
    p.add_argument("--self-test", action="store_true")
    args = p.parse_args()
    if args.self_test:
        return self_test()
    if not (args.stock and args.ours):
        p.error("give STOCK.png and OURS.png")
    regions = dict(parse_region(r) for r in args.region)
    if args.scenario and args.scene:
        regions.update(regions_from_scenario(args.scenario, args.scene))
    if not regions:
        p.error("no regions")
    result = compare_regions(args.stock, args.ours, regions)
    print_table(result, f"{args.ours} against {args.stock} (ratio ours / stock; 1.0 = same sharpness)")
    if args.json:
        Path(args.json).write_text(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
