# Harness world_doors

The Rust rules for doors, windows and barricades against the stock game's own answers for the same states ([doors-windows](../../../spec/sim/doors-windows.md) D1, D1b, D2, W1, B1 to B4).
The golden is the case run `dc_cases` (the 2,152 case lines of `tests/sim/cases/doors_containers/`, run on the stock server); the harness uses the 694 of them that the engine can answer:

- `dc.edge.*` (50): a door (11 states) or a window (14 states) on the north or the west edge. The probe builds the object from the install's real sprites (`fixtures_doors_01_0/1`, `fixtures_windows_01_0/1`) in a hand-built world,
  brings it to its state with the world's own changes (`StateChange` through `WorldEditor::change_object`), and asks the rules: can a character walk across the edge either way (`pz_sim::collision::can_step`),
  what a line of sight across it sees either way and with doors ignored (`pz_vision::line_clear`), whether it is open, barricaded, smashed, whether a character can climb through (`can_climb_through`), and which piece the path finder sees.
- `dc.bar.*` (190): a barricade built plank by plank, with a metal sheet or bars, mixed, or with planks taken off: health, most health, planks, sheet, bars, whether it stops sight, the light it lets through, whether another plank fits, whether it is there.
- `dc.doorsprite.*` (454): whether a door sprite of the install is a garage door and whether it takes a barricade.

```
python3 tools/parity.py run world_doors
python3 tools/parity/world_doors/compare.py --prepare      # writes .local/engine/world_doors/scenarios.jsonl from the case ids
cargo run -p pz-sim --release --example world_doors_probe -- --scenarios .local/engine/world_doors/scenarios.jsonl --out .local/engine/world_doors/rows.jsonl
python3 tools/parity/world_doors/compare.py --show 20      # the engine rows are written: the comparison
```

Three comparisons, one report (`compare.py`): **A** the engine's answer against the golden's, field by field; **B** the research checker's own sections for the same cases (`check_doors_containers.py`: `case_edges`, `case_barricades`, imported, not copied) run on the
engine's answers in place of the oracle's; **C** the path finder sees a door in every state (D5, N12). The fields the engine does not keep yet (a window's health, a door's health and force-locked flag) are listed in `NOT_MODELLED` and filled from the model's constants.
The state-to-changes table and the id grammar of the barricade cases are the compare script's input side (`DOOR_STATES`, `WINDOW_STATES`, `barricade_ops`).

Result 2026-11-06: 956 of 956 agree, 0 differ (A 694, B 240, C 22).
