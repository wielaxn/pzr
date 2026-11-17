# Object collision study (spec/sim/object-collision.md)

What stops a walking player at a pole, a bin, a sign, a bench, a tree, a fence. Nothing here is game data: the target lists are made on the machine into `.local/object_collision/`.

```
python3 tests/oracle/object_collision/find_squares.py --per-kind 3                 # batch a (kinds.KINDS) -> .local/object_collision/targets.json
python3 tests/oracle/object_collision/find_squares.py --batch b --per-kind 3       # trees, the see-through-solid exception -> targets_b.json
python3 tools/oracle/player_motion_stock.py --scenarios objcol --label objcol --out .local/golden/player_motion/objcol-a     # the stock (client lock; ~25 min)
python3 tools/oracle/player_motion_stock.py --scenarios objcolb --label objcolb --out .local/golden/player_motion/objcol-b   # (~5 min)
python3 tools/parity/player_motion/probe.py --no-build --scenarios objcol --out .local/golden/player_motion/objcol-ours-a     # ours, headless, -nosound
python3 tests/oracle/object_collision/check_object_collision.py --stock .local/motion/objcol-<run> --ours .local/golden/player_motion/objcol-ours-a --json OUT.json
python3 tests/oracle/object_collision/kind_table.py --check-stock OUT.json         # the table of kinds
```

`kinds.py` lists the kinds and tile names, `find_squares.py` the squares and lanes, `check_object_collision.py` the verdicts (BLOCK, PASS, HOP, PART). The gate for the task OB-IMPL-1 is: every walking scenario of both groups has the stock's verdict
in ours except the ones the spec lists under "Differences"; after the task, none.

## Furniture (task FU1, 2026-11-12)

```
python3 tests/oracle/object_collision/furniture_families.py [--items] [--json OUT]       # the furniture items of the tile data: which pieces and facings the rule says stop a walk
python3 tests/oracle/object_collision/furniture_squares.py --lane 2 --per-kind 1          # furn_*: one walk per kind, per cooler/shelf tile, offsets, OB2 cases -> targets_furn.json
python3 tests/oracle/object_collision/furniture_squares.py --lane 2 --inconsistent --cells 38:46:33:42   # furn2_*: items whose pieces or facings differ -> targets_furn2.json
python3 tests/oracle/object_collision/furniture_squares.py --lane 1 --cells 38:46:33:42 --region 10669,10613,10677,10631   # furn3_*: every furniture square of a room -> targets_furn3.json
python3 tools/oracle/player_motion_stock.py --scenarios furn,furn2 --label furn --lock-wait 14400 --out .local/golden/player_motion/furn-stock       # the stock (client lock; ~40 min)
python3 tools/parity/player_motion/probe.py --no-build --scenarios furn,furn2,furn3 --out .local/golden/player_motion/furn-ours                       # ours, headless, -nosound
python3 tests/oracle/object_collision/check_object_collision.py --stock .local/motion/furn-RUN --ours .local/golden/player_motion/furn-ours --prefix furn_,furn2_,furn3_ --json OUT.json
python3 tests/oracle/object_collision/furniture_table.py OUT.json [--differences]
```

`expect` of a target is the data rule (block, free, or pass for a `solidtrans` square with the OB2 exception), so the checker prints the stock, ours and the data side by side. Pictures of a stop or of a state:
`player_motion_stock.py --script PIC.jsonl ... --shots 20,50,80,100 --debug` (stock) and `tools/parity/player_motion/capture_ours.py` (ours at the same updates); the live moving picture of ours:
`tests/oracle/render/fence_body_ours.py --scene SCENE.json` (scene of the rack: a copy of the fence scene with the shop's x, y). The gate for FU1-IMPL is in `docs/plans/agent-queue.md`, "Furniture hitboxes".

## Window shutters and porch posts (2026-11-15)

```
python3 tests/oracle/object_collision/porch_squares.py --cells 36:46:32:44 --site 10760:10769:9490     # porch_*: windows, shuttered walls, posts, the house row -> targets_porch.json
python3 tools/oracle/player_motion_stock.py --scenarios porch --label porch --lock-wait 3600 --out .local/golden/player_motion/porch-stock   # run in two halves under a 6 GB cap (one OOM at 12 minutes); then concatenate the two mod_output.jsonl into .local/motion/porch-merged/
python3 tools/parity/player_motion/probe.py --no-build --scenarios porch --out .local/golden/player_motion/porch-ours
python3 tests/oracle/object_collision/check_object_collision.py --stock .local/motion/porch-merged --ours .local/golden/player_motion/porch-ours --prefix porch_   # 63 of 63 equal
python3 tools/oracle/player_motion_stock.py --scenarios porchwin ...      # the same walks with the window opened, smashed, glass out (replay.lua `windows`, rows `pmw`)
python3 tools/oracle/player_motion_stock.py --scenarios shutdiag ...      # sliding, running, sprinting at the front; compare the final places with ours (probe.py)
python3 tests/oracle/render/shutter_body_ours.py --out DIR                # our window client against the wall: stand, move (keys W and D held), rest
cargo test -p pz-collision --test window_shutters_and_porch_posts; cargo test -p pz-player --test open_window_front     # ours, the real front and a hand-made one
```
