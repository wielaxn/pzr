# Harness cabinet_dot_stockpic

Stock picture gate of the dot on the green upper wall cabinets (queue task BUG-CABINET-DOT, ledger `render.order.depth.002`). Tier exact at six small blocks; the rest of the picture is not compared.

```
stock:   python3 tools/oracle/screen_scenes/make_cabdot_scenes.py
         python3 tools/oracle/resource_guard.py run --role screens -- python3 tools/oracle/screens.py --accept-tos --run-id cabdot-own-N --scene r_cabdot_own_lit --scene r_cabdot_own_off
ours:    flock /tmp/pzr-heavy.lock systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0 python3 tools/parity/client_window/window_checks.py cabdot
gate:    python3 tools/parity/cabinet_dot_stockpic/compare.py [--before DIR]
```

The scene is the kitchen of the owner's screenshot of 2026-11-21 (the three green upper cabinets on 10906,10031 to 10906,10033, `fixtures_counters_01_155`), camera on 10907,10032, noon, fog 0, nothing selected, zoom 1 and 0.5, three repeats each. Stock: about 12 minutes behind the client lock (the player hidden, so the pictures are the world only; `r_cabdot_*` is a second kitchen, 10905,9998). Ours: the window client puts the character on the same square, so the picture has the interface and the body; only the six blocks are compared.

What it measures: the texels where the shared upper-cabinet depth cell holds grey 0 (2 by 2 texels, a drawn knob tip) must show the cabinet door as in the stock, not the wall behind. Today ours draws a tan block (150 to 174, 134 to 158, 108 to 130) where the stock has the door (59 to 65, 67 to 74, 47 to 52). Tolerance 16 of 255: the stock's repeat spread is 2 and ours against the stock's door colour 2 to 3; the dot is 104 to 148. Run today: FAIL (18 of 18 block repeats). `--before DIR` counts the pixels that changed outside the blocks against an earlier output of `window_checks.py cabdot` (copy `.local/ui/ours_today/cabdot` to keep one).

Not measured: the pictures at other zooms; the second kitchen in ours; sprites other than the upper cabinets (364 texels of 19 depth pictures have the same grey-0 kind, listed in the queue paragraph); the 31 depth pictures that are not palette images (grey 0 without an alpha).
