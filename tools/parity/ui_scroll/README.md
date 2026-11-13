# Harness ui_scroll

The scroll bars of the Lua list boxes, panels and rich text panels (`ISScrollBar`, `ISScrollingListBox`, the screens' panels), run unmodified from the install, over our input, element tree and
drawing: the wheel over a list, a drag of the thumb, the arrow areas, the track, and where the thumb is drawn. Added 2026-11-12 after the owner saw scroll bars drawn wrong and dead on the
spawn selection screen (task UI-SCROLL, `docs/plans/agent-queue.md`). Spec: `spec/ui/element-tree.md` (scroll bars and list scrolling are shipped Lua, T34), `spec/ui/input.md`.

```
python3 tools/parity.py run ui_scroll
cargo run -p pz-lua-api --release --example ui_input_probe -- --scripts C_scrollbars.lua --out /tmp/ui_scroll/rows
cargo run -p pz-client --release --example menu_input_probe -- --script tools/parity/ui_scroll/scroll_flow.jsonl --cache /tmp/ui_scroll/cache --out /tmp/ui_scroll/pictures --frames 700
python3 tools/parity/ui_scroll/compare.py --engine /tmp/ui_scroll
python3 tools/parity/ui_scroll/compare.py --self-test
```

## Engine side

`ui_input_probe` plays `tests/oracle/ui/probes/C_scrollbars.lua` (the same file the stock runs) on the client role of the Lua host with the host's input devices: after each step the probe writes the state of
every visible scroll bar (its own table, its list's table, the scroll offset the list holds, its place on the screen). A host without input devices (`ui_draw_probe`) drops the wheel and the
button presses, so the bars stay still there: use `ui_input_probe` for anything that scrolls. `menu_input_probe` plays `scroll_flow.jsonl` (the same steps with fixed pointer places, taken from the stock run) for the pictures.

## Oracle side

`.local/ui/scrollbars-*`: the probe on the stock client (`tools/oracle/ui_oracle.py`, real pointer and wheel through the hidden display). Needs `shots/` and rows with `scroll_y` (an older run without them is skipped).

## What is compared

Rows SB1 to SB7 of `compare.py` (see its header). 18 steps agree to the pixel row and to 0.001 of the bar position with the stock on the day the harness was made. SB7 (the spawn selection screen's own scroll
bars) differs and is excused in `expected.txt`: the screen's layout waits on the spawn map pane (`UIWorldMapV3`, the map view workstream); with the pane missing the Lua lays the list and the info panel out across the full width and gives the info panel
a height of -776 pixels, so its bar is drawn as an 8-pixel stub under the list. That is the "drawn wrong" the owner saw; the bars themselves scroll as the stock's.
