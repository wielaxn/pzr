# Zombie testbed pictures

Scenes of the offscreen tool that draw the testbed zombie (queue task ZOMBIE-TESTBED; registry D1506): a zombie at the middle of the square of the stock's `r_order_zombie`, as a body in the idle pose, at zoom 1 and 0.5.

```
# 1. dress the zombie (writes look_zombie_Generic01.txt and .rgba)
cd crates && PZR_LOOK_DUMP=../.local/renders/looks cargo test -p pz-client --test zombie_look
# 2. draw the scenes (no window; a GPU adapter is needed)
cargo run -p pz-render-vanilla --example vanilla_offscreen -- --scene ../tools/parity/zombie_testbed/zombie_zoom1.json --scene ../tools/parity/zombie_testbed/zombie_zoom_half.json --out ../.local/renders/zombie --run-id zombie_testbed --profile faithful --seed pzr
# 3. the 3D pass alone at two magnifications (writes zombie_body_x1.png and zombie_body_x2.png)
cargo test -p pz-render-vanilla --test zombie_shots
# 4. a heat map against the stock golden (the stock zombie is random in look, place and pose: only size, depth order and shadow compare)
python3 tools/imgdiff.py .local/golden/screens/fresh-order/r_order_zombie__empty.png .local/renders/zombie/zombie_zoom1.png --id zombie_testbed_vs_stock_order_empty --no-sidecar --region zombie=590,290,140,160
```

The look folder is `PZR_LOOK_DIR` or `.local/renders/looks`. Nothing here starts the stock game.
