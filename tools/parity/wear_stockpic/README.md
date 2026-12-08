# Harness wear_stockpic

A stock picture of a character whose worn list changes, against ours, by numbers (ledger row `render.worn.stockpicture.001`; queue task WEAR-STOCKPIC). Tier `free`:
the gate is a measured ceiling per scene (`scenario.toml`, `[limits.<scene>]`), **not parity**; the tolerance a difference is judged by is the stock's own spread between
its repeats of one state.

```
stock:   python3 tools/oracle/screens.py --accept-tos --run-id wear-g1 --scene r_wear_jacket --scene r_wear_trousers --scene r_wear_shirt --scene r_wear_hat \
           --scene r_wear_stack --scene r_wear_jacket_NW --scene r_wear_jacket_SW --scene r_wear_jacket_NE        # one run, about 12 minutes plus the client lock
ours:    python3 tools/parity/wear_stockpic/capture_ours.py [--out DIR] [--scene NAME ...] [--binary PATH]        # the real window on a private Xvfb, about 8 minutes under the client lock
compare: python3 tools/parity/wear_stockpic/compare.py [--report-only] [--json FILE]
check:   python3 tools/parity/wear_stockpic/compare.py --self-test;  python3 -m unittest tests/test_wear_stockpic.py
runner:  python3 tools/parity.py run wear_stockpic
```

## What both sides do

The same description (`DESCRIPTION` in `tools/oracle/screen_scenes/make_wear_scenes.py`: a man, hair `Short`, no beard, skin 0, no body hair; the starting worn list through
`setWornItem`), the same worn changes through the same Lua calls (a new item with its base texture, texture choice and tint pinned, `setWornItem` at its body location, `resetModel`;
`removeWornItem`), zoom 0.5 (the body about 250 pixels tall), the player in the middle of the 1280 by 720 window, noon, no interface.

- **Stock side**: the screens oracle (`tools/oracle/screens.py`, mod `pzr_screens`, scene keys `dress`, `worn`, `wear`, `takeoff`: `tools/oracle/README.md`, "Worn-change scenes"). A scene has a phase without the
  body (`nobody`, the player hidden) and then the phases of the changes, each shot after the model had its settle frames. Lighting off (the scene's debug option), the road at (10690, 9377).
- **Our side**: `capture_ours.py` runs the played game of `pz-client` (the menu's Play, driver `tests/oracle/ui/wear_game_driver.lua`, commands `describe`, `put`, `off`, `hideui`) in a window on a private Xvfb, zooms in with the
  `=` key twice, hides the interface, and takes a screenshot of the display after each change. A second launch with the body's drawing off (`extra-3d-character=false`, the placeholder off) gives the frame without the body. Both
  launches run one copy of the binary, pin the random seed and set the light of the sky to noon. **Our character stands where the new game puts it** (a kitchen in the pinned seed), with the world lit: the two sides have different
  backgrounds, so the body is only ever compared on a flat grey, never with the world behind it.
- **Facings**: ours starts facing the camera (the stock's `SE`). The scenes `r_wear_jacket_NW`, `_SW`, `_NE` turn ours by one tap of W, A or D (a step of walking), so their pictures have another world behind the body and only the change of each
  wear and take-off is compared there.

## What it measures (`compare.py`)

The body is the set of pixels that differ from the frame without the body (the stock's `nobody` phase, ours `nobody.png`) by more than 12 of 255; the stock's soft ground shadow (a darkening of the ground that keeps its colour) is counted
apart because ours draws none. A **state** row is the body on flat grey over the body box, stock against ours; a **change** row is the garment of one wear or take-off (the pixels that differ between the state before and after, taken
from the picture that shows the garment). Per row: the pixels of both masks and their ratio, the overlap (`iou`) and the overlap after the best whole-pixel shift of ours, the centroid and bounding box of the masks, the mean colour,
RMSE, luma SSIM and the changed-pixel share (imgdiff's measures), and the RMSE over the pixels of either mask. The **stock's spread** is the same measures between the stock's own repeats of one state or change (three of each key pair in
every scene); a row is `within` when no measure is worse than the worst pair of the stock. The description each side read back is compared too (`description ... the same on both sides`).

## Overlapping clothes: the leak (BUG-CLOTHING-OVERLAP-STOCK, 2026-11-21)

The scenes `r_wear_layers_*` (`make_wear_scenes.py`: pairs of garments worn under each other, a hat and a beard, bags, gloves, holsters, a zombie) answer what the stock draws of a garment that another covers
(`spec/render/clothing-layers.md`). Each scene is a cycle of wears and take-offs repeated three times; a `leaks` key names the states to compare: the one with the covered item and the one without it, the outer item
staying. `leaks.py` counts the pixels that differ between a shot of the one and a shot of the other (`cross`), less the pixels that differ between two shots of one state (`noise`: the stock's idle animation cannot be
paused), as the leak `net`; `ceiling` = max(2 x stock net, stock net + 150 pixels). Sheets (with | without | differing pixels, stock over ours) in `.local/renders/wear/leaks/`.

```
stock:   python3 tools/oracle/screens.py --accept-tos --run-id layers-a1 --timeout 3600 --scene r_wear_layers_shirt_jacket --scene ...     # about 17 minutes for the first batch (runs of 100 to 150 pictures)
ours:    python3 tools/parity/wear_stockpic/capture_ours.py --layers --out .local/engine/wear_layers                                         # all the scenes of ours; --scene NAME for some
leaks:   python3 tools/parity/wear_stockpic/leaks.py --stock layers-a1 --stock layers-b1 --ours .local/engine/wear_layers [--json FILE]
check:   python3 tools/parity/wear_stockpic/leaks.py --self-test;  python3 -m unittest tests/test_wear_stockpic.py
```
The zombie scene (`r_wear_layers_zombie`, stock only: our zombie place command takes no worn list yet) uses the mod's `zread` and `zdress` actions (`tools/oracle_mod/client_mods/pzr_screens`), the holster scenes `attach` and
`detach`; ours attaches through `attach SLOT=TYPE` of `tests/oracle/ui/wear_game_driver.lua`.

## Pictures

`.local/renders/wear/` (never committed): `<scene>_<phase>.png` (a state: stock | ours | difference on flat grey, twice the size) and `<scene>_<before>_to_<after>.png` (a change).

## Results and known limits

See the section "Worn changes" of `docs/parity/oracle.md` for the numbers of the run that set the ceilings, what differs and what could not be measured.
