# Object highlight: the alpha of the tint (task OBJ-HIGHLIGHT-5) and the fog over the black (FOG-SHADOW-LOOK)

Answer (spec [object-highlight](../../../spec/render/object-highlight.md) OH17): the stock's tinted container is drawn once, at the object's own fade alpha: `(1 - f) * background + f * T`. It is not an opaque
layer and not a constant-alpha layer over the plain picture. Ours blends with the fade already; its tint colour is 2 to 9 of 255 darker. For the fog, see [weather-draw](../../../spec/render/weather-draw.md) WD7d.

## Run (one command each; every one waits for `.local/client.lock`, silences audio, private display, scratch profile)

```
# the stock, first pass: 8 containers near the start, the character 3 or more squares away, the object's alpha held at 0, 1, 0.75, 0.5, 0.25 by the public setters, tint on and off, 3 pictures each (20 minutes, 4 GB)
python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label ht_alpha --script tests/oracle/ui/probes/HL_tint_alpha.lua
# the stock, second pass: the character beside the container (behind: the cut-away fades it to 0.66; in front: 1), loot window open at the top left, held alphas 0, 1, 0.5, the real selection by a click (30 minutes)
python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label ht_nat --script tests/oracle/ui/probes/HL_tint_nat.lua
# numbers of the stock (per container: the plain fade, the tint's slope on T - S for the three readings, residuals; the real selection against the setters)
python3 tools/parity/object_highlight_tint/measure.py .local/ui/ht_alpha-RUN            [--json OUT] [--montage DIR]
python3 tools/parity/object_highlight_tint/measure.py .local/ui/ht_nat-RUN --prefix tn  [--json OUT]
# ours at the same stands (the squares come from the stock run's `target` rows; ours has no setter for an object's alpha, so only the cut-away's own fade is compared)
python3 tools/parity/client_window/tint_alpha_window.py --stock .local/ui/ht_nat-RUN --out .local/ui/ours_today/tint_alpha
python3 tools/parity/object_highlight_tint/compare.py .local/ui/ht_nat-RUN .local/ui/ours_today/tint_alpha [--json OUT] [--montage DIR]
# the fog over the black: the stock's start place is random and cannot be changed (a teleport beyond the loaded area does nothing), so ours is put on the stock's coordinates
python3 tools/oracle/resource_guard.py run --role ui -- python3 tools/oracle/ui_oracle.py --accept-tos --label fog_shadow --script tests/oracle/ui/probes/FOG_shadow.lua      # 3 minutes
python3 tools/parity/client_window/window_checks.py foglook --fog-stand X,Y --out .local/ui/ours_today/foglook_NAME           # X,Y: `player` of the stock run's `state` rows
```

## What `measure.py` and `compare.py` do

Camera still, so one container's pictures differ only in the container. `bg` = alpha held 0, `S` = plain and `T` = tinted at alpha 1, then the fades. Pixels that move between the three repeats (the character) are left out.
Fitted per state: the fade `f` in `none = f S + (1 - f) bg`; the slopes of `sel - none` on `T - S` (the model `(1-f) bg + f T`: slope `f`) and on `T - none` (a second layer); residuals of the opaque, second-layer and `mix` readings.
`compare.py`: over the pixels where ours' unselected picture agrees with the stock's within 14 of 255, the mean offset of the selected picture and of the tint's own part, the per-pixel rms, and `g / f` of each.

## Noise

Stock repeats: rms 0.17 to 0.52 over a container's pixels. The real selection against the setters: mean 0.00 to 0.05, rms 0.1 to 0.5 on static scenes. Fog pictures of one state: identical to 0.001 (no wind).

## What it could not give

- The stock placed at a chosen square (the start place is random per run): the kitchen of `fg_100_fog_off.png` was not taken; its two start places were.
- Ours with the object's alpha held (no setter in ours).
- A purpose-built checkered / dark / light background: the houses' own walls and floors served.
- Two containers of ours are not tinted at all and vision differs at a placed player: QUESTIONS "OBJ-HIGHLIGHT-5 and FOG-SHADOW-LOOK".
