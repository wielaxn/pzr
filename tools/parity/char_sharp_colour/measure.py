"""The numbers of the character-sharpness-and-colour check: a frame with the body against the same frame without it, per region of the body only.

Everything here works on a pair of pictures of one size (the camera and zoom equal): the body's mask is where the two differ, the stock's soft ground shadow is taken off it, and
the sharpness and colour numbers are read only inside that mask (the world behind it never enters). Pure numpy, no scipy.
"""
import numpy as np

MASK_THRESHOLD = 12            # of 255: a pixel differs between the frames by more than this: the body (or its shadow)
SHADOW_ROWS = 0.16            # the shadow is looked for in the lowest part of the box only (a dark garment is not a shadow)
LUMA = np.array([0.2126, 0.7152, 0.0722])


def load(path):
    from PIL import Image
    return np.asarray(Image.open(path).convert("RGB")).astype(float)


def erode(mask, steps=1):
    out = mask.copy()
    for _ in range(steps):
        inner = out.copy()
        inner[1:] &= out[:-1]
        inner[:-1] &= out[1:]
        inner[:, 1:] &= out[:, :-1]
        inner[:, :-1] &= out[:, 1:]
        out = inner
    return out


def dilate(mask, steps=1):
    return ~erode(~mask, steps)


def box_blur(image, size):
    radius = size // 2
    padded = np.pad(image, ((radius, radius), (radius, radius)) + ((0, 0),) * (image.ndim - 2), mode="edge")
    out = np.zeros_like(image)
    for dy in range(size):
        for dx in range(size):
            out += padded[dy:dy + image.shape[0], dx:dx + image.shape[1]]
    return out / (size * size)


def body_mask(visible, hidden):
    """The body's pixels: where the frames differ, without the ground shadow (a darkening that keeps the ground's colour, in the lowest rows of the box)."""
    differs = np.abs(visible - hidden).max(2) > MASK_THRESHOLD
    ys, xs = np.nonzero(differs)
    if len(ys) == 0:
        return differs
    low = ys.min() + (1.0 - SHADOW_ROWS) * (ys.max() - ys.min())
    ratio = visible / np.maximum(hidden, 1.0)
    shadow_like = (ratio.max(2) < 0.97) & (ratio.max(2) - ratio.min(2) < 0.07) & (visible.dot(LUMA) < 0.8 * hidden.dot(LUMA))
    rows = np.arange(visible.shape[0])[:, None] >= low
    return differs & ~(shadow_like & rows)


def luma(image):
    return image.dot(LUMA)


def gradient_energy(image, mask):
    """Mean gradient magnitude of the luma over the mask's interior (a texture that is sharp has a large one)."""
    y = luma(image)
    gx = np.zeros_like(y)
    gy = np.zeros_like(y)
    gx[:, 1:-1] = (y[:, 2:] - y[:, :-2]) / 2
    gy[1:-1] = (y[2:] - y[:-2]) / 2
    inside = erode(mask, 2)
    return float(np.hypot(gx, gy)[inside].mean()) if inside.any() else 0.0


def laplacian_variance(image, mask):
    y = luma(image)
    lap = np.zeros_like(y)
    lap[1:-1, 1:-1] = y[:-2, 1:-1] + y[2:, 1:-1] + y[1:-1, :-2] + y[1:-1, 2:] - 4 * y[1:-1, 1:-1]
    inside = erode(mask, 2)
    return float(lap[inside].var()) if inside.any() else 0.0


def unique_colours_per_1000(image, mask):
    inside = erode(mask, 2)
    pixels = image[inside].astype(int)
    if len(pixels) == 0:
        return 0.0
    packed = pixels[:, 0] * 65536 + pixels[:, 1] * 256 + pixels[:, 2]
    return 1000.0 * len(np.unique(packed)) / len(pixels)


def blockiness(image, mask):
    """Share of horizontal neighbour pairs in the interior that are equal to within 1 of 255 in every channel: 1.0 for a picture of square blocks, low for a smooth one."""
    inside = erode(mask, 2)
    same = np.abs(image[:, 1:] - image[:, :-1]).max(2) <= 1.0
    both = inside[:, 1:] & inside[:, :-1]
    return float(same[both].mean()) if both.any() else 0.0


def block_ratio(image, mask, block):
    """How blocky the interior is at a block size of `block` window pixels: the mean absolute horizontal step between neighbouring pixels at the block boundary
    (the step of the residue class that has the largest one) over the mean of the other steps. About 1 for a smooth picture; a picture of square blocks has all its
    steps on the boundary, so the ratio is large (the steps inside a block are 0)."""
    if block < 2:
        return 1.0
    inside = erode(mask, 2)
    step = np.abs(image[:, 1:] - image[:, :-1]).max(2)
    both = inside[:, 1:] & inside[:, :-1]
    columns = np.arange(step.shape[1])[None, :]
    means = []
    for residue in range(block):
        use = both & (columns % block == residue)
        means.append(step[use].mean() if use.any() else 0.0)
    others = [m for i, m in enumerate(means) if i != int(np.argmax(means))]
    rest = max(float(np.mean(others)), 1e-3)
    return float(max(means)) / rest


def edge_pixels(visible, hidden, mask):
    """The edge band's partly covered pixels: for each pixel within 2 pixels of the mask's boundary, how much of the body's colour it holds (alpha from the colour
    between the frame without the body and the nearest interior body colour); returns (the boundary length in pixels, the count of pixels with alpha 0.1 to 0.9)."""
    boundary = mask & ~erode(mask, 1)
    length = int(boundary.sum())
    if length == 0:
        return 0, 0
    interior = erode(mask, 3)
    weight = interior.astype(float)[..., None]
    local = box_blur(visible * weight, 9) / np.maximum(box_blur(weight[..., 0], 9)[..., None], 1e-6)
    band = dilate(mask, 2) & ~erode(mask, 2)
    direction = local - hidden
    norm = (direction ** 2).sum(2)
    usable = band & (norm > 30.0 ** 2)
    alpha = ((visible - hidden) * direction).sum(2) / np.maximum(norm, 1e-6)
    partly = usable & (alpha > 0.1) & (alpha < 0.9)
    return length, int(partly.sum())


def saturation(rgb):
    high = rgb.max(-1)
    return np.where(high > 0, (high - rgb.min(-1)) / np.maximum(high, 1e-6), 0.0)


def regions(visible, mask):
    """Colour regions of the body picked from the pixels' own colours (the same rule on both sides): skin, hair, underwear, other (a garment)."""
    inside = erode(mask, 2)
    ys = np.nonzero(inside.any(1))[0]
    top, bottom = ys.min(), ys.max()
    rows = np.arange(visible.shape[0])[:, None]
    r, g, b = visible[..., 0], visible[..., 1], visible[..., 2]
    lum = luma(visible)
    skin = inside & (r >= g - 2) & (g >= b) & (r - b > 18) & (lum > 150) & (saturation(visible) > 0.08)
    hair = inside & (rows < top + 0.22 * (bottom - top)) & (lum < 170) & (saturation(visible) < 0.25)
    underwear = inside & (lum > 215) & (np.abs(r - b) < 22) & ~skin & (rows > top + 0.35 * (bottom - top))
    other = inside & ~skin & ~hair & ~underwear
    return {"skin": skin, "hair": hair, "underwear": underwear, "other": other}


def to_linear(srgb):
    c = srgb / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def region_colours(visible, mask):
    out = {}
    for name, region in regions(visible, mask).items():
        if region.sum() < 20:
            out[name] = None
            continue
        pixels = visible[region]
        mean = pixels.mean(0)
        out[name] = {
            "n": int(region.sum()),
            "srgb": [round(float(v), 1) for v in mean],
            "linear": [round(float(v), 4) for v in to_linear(mean)],
            "luma": round(float(luma(mean)), 1),
            "saturation": round(float(saturation(mean)), 3),
        }
    return out


def measure(visible_path, hidden_path, block=1):
    visible, hidden = load(visible_path), load(hidden_path)
    mask = body_mask(visible, hidden)
    ys, xs = np.nonzero(mask)
    length, partly = edge_pixels(visible, hidden, mask)
    return {
        "pixels": int(mask.sum()),
        "box": [int(xs.min()), int(xs.max()), int(ys.min()), int(ys.max())] if len(ys) else None,
        "gradient": round(gradient_energy(visible, mask), 3),
        "laplacian_variance": round(laplacian_variance(visible, mask), 2),
        "unique_colours_per_1000": round(unique_colours_per_1000(visible, mask), 1),
        "blockiness": round(blockiness(visible, mask), 3),
        "block_ratio": round(block_ratio(visible, mask, block), 2),
        "boundary_pixels": length,
        "partly_covered_per_boundary_pixel": round(partly / max(length, 1), 3),
        "colours": region_colours(visible, mask),
    }
