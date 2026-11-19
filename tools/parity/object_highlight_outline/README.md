# Object highlight: the outline round the loot window's container (stock pictures and ours)

Task OBJ-HIGHLIGHT-3 (harness author, 2026-11-17). Question: does the stock draw an outline round the container the loot window selects, as the owner believed, and what is it like?
Answer (spec [object-highlight](../../../spec/render/object-highlight.md) OH15): yes. Tint **and** outline for the selected container, outline only for a hovered container button, tint only with the
container-outline option off. Ours draws the tint and no outline (D545).

## Run

One command each; every one waits for `.local/client.lock`, silences audio and uses a private display and a scratch profile.

```
# the stock: the loot window beside a container in the character's room, real pointer, 4 cases x 2 pictures x 10 zooms ... (about 8 minutes, 4 GB)
python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label hl_pane \
    --script tests/oracle/ui/probes/HL_pane.lua --script tests/oracle/ui/probes/HL_outline_colours.lua
# the stock: outlines under fog and over the unseen black
python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label hl_fog --script tests/oracle/ui/probes/HL_outline_fog.lua
# ours, the same scene (the numbers are the probe's `scene` row: container square, free square beside it, free square in front of it)
python3 tools/parity/client_window/loot_highlight_window.py --scene TX,TY,AX,AY,BX,BY [--zooms 100,50,25,200,250] [--zoom-from-b] [--hide]
# the numbers, for either
python3 tools/parity/object_highlight_outline/measure.py .local/ui/hl_pane-RUN  [--montage DIR] [--json OUT]
python3 tools/parity/object_highlight_outline/colours.py .local/ui/hl_pane-RUN
```

The stock start place is random per run, so a stock scene is the one the probe's first `scene` row names (container square TX,TY, free square A beside it and B in front); give those to the window run of ours.
`HL_pane.lua` looks for a room whose container has a free square on both sides.

## What it measures

Pictures `hp_<round>_<case>_<a|b>.png`, case `none` (floor selected, no hover), `sel` (container selected by a real click), `sel_no` (the option off, selected again), `hover` (pointer on the
container's button), each twice (`a`, `b` = the noise floor). Rounds: `A_z100` (character behind the container: x + y smaller), `B_z100` (in front), `A2_z100` / `B2_z100` (three quarters of the way to
the free square: the body over the outline's straight side), `A_fog`, and `A_zNNN` for the zoom levels 0.25 to 2.5.

`measure.py`: outline = `sel` against `sel_no` (the tint is in both), hover outline = `hover` against `none`; the outline's alpha per pixel is the projection of the change on (outline colour minus base);
width = the sum of the alpha along a row where the line runs straight up and down; colour = the mean of the pixels of alpha over 0.9 and the solid colour (`colours.py` takes the most common colour).
`colours.py` reads the sweep `oc_*` of `HL_outline_colours.lua` (an outline set by hand on a door, 23 colours and alphas) and the attached-flag pairs `oa_*`.

## Noise

The same state twice (`a`, `b`) differs in 0 to 150 pixels (the character's idle motion; the hair, the hand to the face); an outline is 1,000 to 3,500 pixels, so the existence of an outline is
not a noise question; the width is the same in two scenes (3.1 and 3.1 at zoom 1) and in two runs of one scene.

## What it could not give

- Rounds `A_z100` of the counter scene in both the stock and ours: the floor button did not deselect the container after the first selection (the loot window's own behaviour in that room), so those pictures are not used; `B`, `A2`, `B2` and the zoom rounds are.
- Ours at the zoom rounds and in `A`: the click chose the first container button, not the scene's, in the first run of the window harness (fixed: the buttons now carry their object's square); ours has no outline to measure there anyway.
- The gradient sprite for the tint mechanism (probe H4), the attached flag on a second sprite, an outline on a floor item, several outlines overlapping, windows other than 1280 by 720.

`--zoom-from-b` takes the zoom rounds at the square B (named `B_zNNN`; at A the container can stay selected, as in the stock), `--hide` adds the two cases `hide_before` and `hide_after` (the loot window hidden with `setVisible(false)`: the container stays highlighted in the stock and in ours; the flags are in `flags.jsonl`). Ours draws the outline since 2026-11-17 (OBJ-HIGHLIGHT-3, D1553); its numbers next to the stock's are in the roadmap log of that day.

## Caller probes H2, H4(b), H6, H8 (2026-11-18)

```
python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --lock-wait 21600 --label hl_callers --script tests/oracle/ui/probes/HL_callers.lua   # 10 minutes
python3 tools/parity/object_highlight_outline/callers.py .local/ui/hl_callers-RUN [--part h2|h4|h6|h8]
```
`callers.py` prints the H2 flag series (four players per frame), the corpse menu scan (H4 b), and for H6 and H8 the changed pixels of each off/on picture pair (a channel moved by more than 12 of 255) in the whole picture and the bounding box. Results: spec `render/object-highlight.md` OH14 and OH16, goldens `.local/golden/ui_hl/`. Not run: H3(b), the gradient sprite of H4(a), H5, H7 (one picture per frame: the screenshot path cannot step one frame).
