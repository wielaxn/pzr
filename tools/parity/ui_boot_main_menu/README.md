# Harness ui_boot_main_menu

Interface step U0: the client role of the Lua host boots the shipped shared and client Lua of the install and enters the main menu, headless.
Spec: `spec/ui/boot-and-flow.md` (B1 to B6), `spec/ui/events.md` (E1), `spec/ui/call-census.md`. Plan: `docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_boot_main_menu
cargo run -p pz-lua-api --release --example ui_boot_probe -- --out /tmp/ui_boot.jsonl      # the engine side alone, with a summary
python3 tools/parity/ui_boot_main_menu/compare.py --engine /tmp/ui_boot.jsonl --expected .local/ui-work/expected_ui_boot_main_menu.txt
python3 tools/parity/ui_boot_main_menu/compare.py --self-test
```

## Engine file (`ui_boot_main_menu.jsonl`, written by the example `ui_boot_probe`)

One JSON object per line, by `kind`: `boot` (files run, loaded, failed, what the terms screen did), `file_error`, `missing_require` (the
requirer and the module of each `require` that found nothing), `event_sequence` (the names of the events fired, in the order their
listeners finished), `event_error` (a listener that raised), `global` (name, type, size of a table, class of a class table: the format of
the oracle's `client_globals` probe), `events_table` (how many names `Events` holds), `not_yet` (a name of a later interface step that
answered with its neutral value: calls and the first context), `placeholder` (a name nobody has written that was called: must be none),
`implemented_class` and `implemented_globals` (what is written by hand), `tree` (elements made, roots), `main_screen` (the Lua global
`MainScreen.instance` exists) and `element` (the interface tree from the root list: depth, name, class, children, visible).

## Oracle side (recorded runs under `.local/ui`, never committed)

| What | Run | Used for |
|---|---|---|
| `globals_chunk` rows of the probe `tests/oracle/ui/client_globals.lua` | newest `*-probes-*` run that has them (s5-probes-20261108T050658Z) | the Lua globals after the boot: names, types, table sizes, class tables |
| `evseq` row of the census | newest `*-census-*` run (s5-census-20261108T050335Z) | the first firings of the events before the menu is idle |
| `client.log` | the same probes run | the warnings of the Lua load (`require(...) failed`, between `Loading Lua` and `Loading models and animations`) |
| `census-full.tsv`, `census-events.tsv` | `.local/ui` | the engine names called in the boot and menu-idle phases, and the events with counts |

## What is compared

1. The events fired before the menu is idle: the oracle's first eight names in order against ours (exact).
2. The load: no file failed; the failed `require`s equal the oracle's warnings (requirer file, module) (exact).
3. The names of the `Events` table: 270 at the menu (exact).
4. The globals: names present in both, equal type, equal table size and class (the expected file lists the differences that wait for a later step).
5. The engine names of the boot and menu-idle phases of the census: answered by hand-written code, answered by a not-yet stub (listed by step),
   or neither (the table says which); a name that is called and has no answer fails the run.
6. The interface tree and `MainScreen.instance`: after the boot the probe runs 30 frames of the menu (the stock capture was taken when the menu was
   idle: raised children have moved to the end of their lists by then), then lists the root list and the tree to depth 6. The compare checks
   every element (depth, name, number of children, visibility) against the stock capture `u0-tree-*` (`tests/oracle/ui/probes/U0_menu_tree.lua`):
   863 of 863. An error of a Lua callback or event listener in the frames (`frame_error` rows) is a difference.

The expected file `.local/ui-work/expected_ui_boot_main_menu.txt` has one line per difference: `<key> | until <what closes it>`. A listed
difference that no longer differs is stale and fails the run (the list can only shrink). It is game interface data, so it stays under `.local/`.
