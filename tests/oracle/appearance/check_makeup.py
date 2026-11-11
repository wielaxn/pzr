#!/usr/bin/env python3
"""Reads the frames of tests/oracle/appearance/probes/makeup_face.lua (a client_motion run folder) and prints what the make-up did to the stock's face.

usage: check_makeup.py RUN_FOLDER [--json OUT]    (RUN_FOLDER = .local/motion/makeup-<run id>)

Per view (se_ front, e_ side, so_ front of the other sex) it reads mk_<view>_base (no make-up), mk_<view>_bg (player hidden: the mask of the character) and
every state, and prints for each state: the number of pixels that differ from the base inside the character, their bounding box, the mean change, and
for the single-colour pictures the blend check (the change of each pixel lies on the line from the base colour to the picture's colour at a
fraction between 0 and 1: the "source over" law of the spec rule MM23). The layer-order checks compare a combined state against the prediction of
each order from the single states. Python 3.11+, numpy and Pillow.
"""
import argparse, glob, json, os, sys
import numpy as np
from PIL import Image

INSTALL = os.path.join(os.path.dirname(__file__), '..', '..', '..', '.local', 'oracle-install', 'media', 'textures')
THRESH = 3          # a pixel counts as changed above this difference in any channel (a level of 255)


def load(folder, name):
    path = os.path.join(folder, 'shots', 'mk_%s.png' % name)
    if not os.path.exists(path):
        return None
    return np.asarray(Image.open(path).convert('RGB')).astype(np.float32)


def picture_colour(item):
    """The picture of a make-up item: (mean colour of its texels with alpha above 0.5, number of distinct colours)."""
    names = {'CamoFullFace1': 'makeup_0006_camo ', 'CamoFullFace2': 'makeup_0007_camo2', 'BraveHeart': 'makeup_0010_braveheart',
             'ClownFace1': 'makeup_0011_clown1', 'ClownFace2': 'makeup_0012_clown2', 'SkullFace1': 'makeup_0013_skull1', 'SkullFace2': 'makeup_0014_skull2',
             'Crow': 'makeup_0001_crow', 'RedStripes1': 'makeup_0003_redstripes', 'RedStripes2': 'makeup_0002_redstripes2', 'CamoEyes1': 'makeup_0005_camo3',
             'CamoEyes2': 'makeup_0004_camo4', 'CamoStripes': 'makeup_0008_stripes', 'Football': 'makeup_0009_football'}
    for colour in ('White', 'LightBlue', 'Blue', 'Red', 'Pink', 'Green', 'Yellow'):
        names['EyesShadow' + colour] = 'makeup_0015_eyeshadow' + colour.lower()
    for colour in ('Red', 'LightBlue', 'Blue', 'Black', 'Green', 'Pink'):
        names['Lips' + colour] = 'makeup_0015_lipstick' + colour.lower()
    path = os.path.join(INSTALL, 'Body', 'MakeUp', names[item] + '.png')
    pic = np.asarray(Image.open(path).convert('RGBA')).astype(np.float32)
    solid = pic[..., 3] > 127
    texels = pic[solid][:, :3]
    if len(texels) == 0:
        texels = pic[pic[..., 3] > 0][:, :3]
    spread = float(texels.std(axis=0).max())
    return texels.mean(axis=0), (1 if spread < 15 else 99)


def changed(a, b):
    return np.abs(a - b).max(axis=2) > THRESH


def bbox(mask):
    ys, xs = np.where(mask)
    return None if len(xs) == 0 else (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max()))


def blend_check(base, with_, region, colour):
    """Fraction of the change along the line base -> colour for the pixels of region; returns (n, share on the line, min, max fraction)."""
    d = (with_ - base)[region]
    line = (colour[None, :] - base[region])
    norm = (line ** 2).sum(axis=1)
    ok = norm > 900                     # the picture's colour is not close to the skin there
    d, line, norm = d[ok], line[ok], norm[ok]
    if len(d) == 0:
        return 0, None, None, None
    frac = (d * line).sum(axis=1) / norm
    resid = d - frac[:, None] * line
    on_line = np.sqrt((resid ** 2).sum(axis=1)) < 12      # 12 levels of residual in colour distance
    return len(d), float(on_line.mean()), float(frac.min()), float(frac.max())


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('run')
    ap.add_argument('--json')
    ap.add_argument('--layers', action='store_true')
    a = ap.parse_args()
    out = {}
    for view in ('se_', 'e_', 'so_'):
        base = load(a.run, view + 'base')
        bg = load(a.run, view + 'bg')
        if base is None or bg is None:
            continue
        char = changed(base, bg)
        print('== view %s: character pixels %d, bbox %s' % (view, char.sum(), bbox(char)))
        for path in sorted(glob.glob(os.path.join(a.run, 'shots', 'mk_%s*.png' % view))):
            name = os.path.basename(path)[3:-4]
            state = name[len(view):]
            if state in ('base', 'bg'):
                continue
            img = load(a.run, name)
            diff = changed(img, base) & char
            outside = changed(img, base) & ~char
            line = '%-22s changed %5d  outside-character %4d  bbox %s' % (state, diff.sum(), outside.sum(), bbox(diff))
            if diff.sum():
                line += '  mean change (r,g,b) %s' % np.round((img - base)[diff].mean(axis=0), 1).tolist()
            single = state
            try:
                colour, distinct = picture_colour(single)
            except Exception:
                colour = None
            if colour is not None and distinct <= 3 and diff.sum():
                n, share, lo, hi = blend_check(base, img, diff, colour)
                line += '  | line check n=%d on-line %.3f fraction %.2f..%.2f (colour %s, %d colours)' % (n, share or 0, lo or 0, hi or 0, np.round(colour).tolist(), distinct)
            print(line)
            out[name] = {'changed': int(diff.sum()), 'bbox': bbox(diff)}
    if a.json:
        json.dump(out, open(a.json, 'w'), indent=1)
    if a.layers:
        layers(a.run)


def layer_order(folder, view, base_name, upper_alone, lower_alone, both, label, colour_name=None):
    """Which of two layers is on top, from four frames: the base state, `upper_alone` and `lower_alone` (one layer each over the base state) and `both`.
    The upper layer has one colour c (the picture's mean colour) and a fraction a per pixel that its own frame gives:  a = (upper - base).(c - base) / |c - base|^2.
    Hypothesis A (the upper layer is drawn over the lower): both = lower + a (c - lower).  Hypothesis B (it is drawn under): both = lower (the lower
    layer is nearly opaque there).  Printed: the mean absolute error of each over the pixels the upper layer changed by more than 20 levels."""
    def get(n):
        return load(folder, view + n)
    base, up, low, bo = get(base_name), get(upper_alone), get(lower_alone), get(both)
    if any(x is None for x in (base, up, low, bo)):
        print('%-28s missing frames' % label)
        return None
    colour, _ = picture_colour(colour_name or upper_alone)
    foot = (np.abs(up - base).max(axis=2) > 20)
    if foot.sum() == 0:
        print('%-28s empty footprint' % label)
        return None
    line = colour[None, :] - base[foot]
    norm = np.maximum((line ** 2).sum(axis=1), 1.0)
    a = np.clip(((up - base)[foot] * line).sum(axis=1) / norm, 0, 1)
    pred_a = low[foot] + a[:, None] * (colour[None, :] - low[foot])
    err_a = np.abs(bo[foot] - pred_a).mean()
    err_b = np.abs(bo[foot] - low[foot]).mean()
    print('%-28s footprint %5d  mean |both - A (upper over lower)| %5.1f   mean |both - B (lower alone)| %5.1f' % (label, foot.sum(), err_a, err_b))
    return err_a, err_b


def layers(folder):
    print('== layer order (view se_)')
    # fullface under lips and under eye shadow and eyes
    layer_order(folder, 'se_', 'base', 'LipsBlack', 'ClownFace1', 'face_lips', 'lips over clown')
    layer_order(folder, 'se_', 'base', 'EyesShadowYellow', 'BraveHeart', 'face_shadow', 'shadow over fullface')
    layer_order(folder, 'se_', 'base', 'CamoStripes', 'ClownFace2', 'face_eyes', 'eyes over fullface')
    layer_order(folder, 'se_', 'base', 'EyesShadowRed', 'Crow', 'eyes_shadow', 'shadow over eyes')
    # make-up over dirt, blood, body visuals
    for tag, only, both, mk in (('blood', 'blood_only', 'blood_clown', 'ClownFace1'), ('dirt', 'dirt_only', 'dirt_clown', 'ClownFace1'),
                                ('wound', 'wound_only', 'wound_clown', 'ClownFace1'),
                                ('bvmouth lips', 'bvmouth_only', 'bvmouth_lips', 'LipsRed'), ('bvmouth clown', 'bvmouth_only', 'bvmouth_clown', 'ClownFace1'),
                                ('bvskull clown', 'bvskull_only', 'bvskull_clown', 'ClownFace1'),
                                ('worn mouth lips', 'wornmouth_only', 'wornmouth_lips', 'LipsRed'), ('worn mouth clown', 'wornmouth_only', 'wornmouth_clown', 'ClownFace1')):
        plain = load(folder, 'se_' + mk)
        base = load(folder, 'se_base')
        st = load(folder, 'se_' + only)
        bo = load(folder, 'se_' + both)
        if any(x is None for x in (plain, base, st, bo)):
            print('%-28s missing frames' % tag)
            continue
        foot = np.abs(plain - base).max(axis=2) > 60           # where the make-up alone is strong
        eff = np.abs(st - base).max(axis=2) > 20               # where the other layer (blood, dirt, wound) alone is visible
        both_zone = foot & eff
        if both_zone.sum() == 0:
            print('%-28s the two do not overlap (strong make-up pixels %d, other layer pixels %d)' % (tag, foot.sum(), eff.sum()))
            continue
        d_makeup = np.abs(bo - plain)[both_zone].mean()
        d_other = np.abs(bo - st)[both_zone].mean()
        print('%-28s overlap %4d px: both against make-up alone %.1f, against the other layer alone %.1f  (the nearer one is on top)' % (tag, both_zone.sum(), d_makeup, d_other))


if __name__ == '__main__':
    main()
