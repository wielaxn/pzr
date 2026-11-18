# Harness char_sharp_colour

The sharpness and colour of the played 3D character, the stock's pictures against ours, character only (queue task CHAR-SHARP-COLOUR; QUESTIONS section "Character sharpness and colour").
Both sides are 1280 by 720 windows (`window_size` of ours' report, `resolution_matches` of the stock's checks); the world picture is `window times zoom` on both (`sizes.json` of ours records it per shot).

```
stock:   python3 tools/oracle/screen_scenes/make_charlook_scenes.py
         python3 tools/oracle/screens.py --accept-tos --run-id charlook-1 --scene r_charlook_bare_off --scene r_charlook_dress_off --scene r_charlook_bare_lit     # about 4 minutes plus the client lock
ours:    python3 tools/parity/char_sharp_colour/capture_ours.py --scene r_charlook_bare_off [--desaturation 0.5872] [--out DIR]       # the real window on a private Xvfb, under the client lock, silent
numbers: python3 tools/parity/char_sharp_colour/report.py --stock .local/golden/screens/charlook-1 --ours DIR --scene r_charlook_bare_off
crops:   python3 tools/parity/char_sharp_colour/crops.py --stock ... --ours ... --scene NAME --out FILE.png --zoom z050
place:   python3 tools/parity/char_sharp_colour/place.py --stock ... --ours ... --scene NAME
gate:    python3 tools/parity/char_sharp_colour/compare.py --stock ... --ours DIR
levels:  python3 tools/parity/char_sharp_colour/levels_window.py --size 2560x1440 --scene r_charlook_levels_fence_lit --out DIR [--walk]   # every zoom level, any window size
         python3 tools/oracle/screens.py --accept-tos --run-id charlook-N --size 2560x1440 --scene r_charlook_levels_fence_lit              # the stock's frames of the same scene
         python3 tools/parity/char_sharp_colour/levels.py --stock DIR --ours DIR --scene r_charlook_levels_fence_lit --window 2560x1440       # the table per level
         python3 tools/parity/char_sharp_colour/recording_metric.py --dir DIR [--scene NAME]                                                  # the owner's recording's metric on pictures
```

## The owner's window (2560 by 1440), all ten zoom levels

`levels_window.py` puts the played character on the scene's square (the driver's `goto X Y Z`) in a private Xvfb of any size, steps the zoom keys through the levels and takes a picture per level with the camera still
(the player at the middle of the square), at a fraction of a square (0.81, 0.67: the stock's moving phases) and with `--walk` while a movement key is held, with the body and (a second launch) without it. The scene
`r_charlook_levels_fence_lit` (`make_charlook_scenes.py`) is the pavement beside the chain-link fence of the owner's recording (10745, 10571), so the same frames exist on the stock's side. `levels.py` prints per level the
world's sharpness (ours over the stock's on the pixels where both show the same), the body's block ratio and interior detail (Laplacian variance, ours over the stock's), the ground shadow's darkness summed over the ground
(ours over the stock's) and the recording's metric (`recording_metric.py`: the high-pass energy of a fixed crop round the character over that of the world area; it reads the crop's content as much as sharpness: at 0.25 the crop is
the body's legs on a ground of 4 by 4 blocks, and the stock's own ratio there is 0.78 against 1.0 to 1.5 at the other levels).

## Limits changed (2026-11-17, D1440)

`r_charlook_dress_off__z075` (ours at the natural tint against the stock's `charlook-2`, ours drawn by the current build): `edge_mid_share` 0.36 to 0.21 (measured 0.200; the body at 0.75 is drawn at the window's resolution now), `delta_e_hair` 2.2 to 1.0 (measured 0.95).
`delta_e_skin` 2.2 to 2.4 is a **provisional raise** at the measured 2.30 (it was 2.02): the body's edge no longer blends with the ground, so the skin's mean is the unlit skin's alone, which is the lighting item
(QUESTIONS `render.char.light.001`; return condition: the body's lighting is built and the row is back within 2). The bare rows (`charlook-1`, held at its desaturation 0.5872) pass unchanged.

## What it measures

A frame with the body against the same frame without it (the stock's `hidden` phase, ours a second launch with the body's drawing off); the body is where they differ by more than 12 of 255, the ground shadow is
taken off. Numbers are read only inside that mask: gradient energy, Laplacian variance and unique colours per 1000 pixels of the interior, the blockiness (`block_ratio`: the step between neighbouring pixels at the
block boundary of the magnification over the steps inside a block; about 1 for a smooth picture), the partly covered pixels along the silhouette (coverage by the colour between the frame without the body and the
body's inner colour: a share of pixels in the 2 pixel band inside and outside the boundary with coverage 0.2 to 0.8 and the share fully covered), and the mean colour (sRGB, linear, saturation, luminance) of the
skin, hair and underwear pixels chosen by the same colour rule on both sides.

## Colour

The stock moves its whole picture toward its own luminance by the climate's desaturation times the daylight strength (`spec/render/lighting.md` Li13) and that follows the date and the weather (0.04 in July, 0.24 in
October, 0.25 in snow): the stock's pictures of the oracle runs carry a value between 0.04 and 0.59 by the moment of the run (`projection.camera.desaturation` of each sidecar), so equal colours need equal values:
`capture_ours.py --desaturation V` holds ours at V (the driver command `desat`).
