# Harness nav_map_paths

The path finder `pz-nav` over the real map: the three navigation case files that need the stock map (`map_openings`: 22 doors and windows of real buildings in three states,
`map_levels`: the stairs of two buildings and a solid object before the foot of one, `map_distance`: routes from 5 to 126,000 squares; rules N12, N13 and N15 of
[navigation](../../../spec/sim/navigation.md)) are asked of the Rust finder through a `WorldNavView` of the world `pz-world` builds from the install, and the answers are compared with the
oracle's goldens `.local/golden/zombies/NAV2_map_*`, row by row (result and updates, length, corner list).

```
python3 tools/parity.py run nav_map_paths
python3 tools/parity/nav_map_paths/compare.py --show     # the engine rows are already written: lists the routes whose length differs
cargo run -p pz-nav --release --example nav_map_probe -- --erosion off --out /tmp/rows    # a world without erosion; --erosion-clock DAYS
```

The probe is `crates/plugins/simulation/nav/examples/nav_map_probe`: it loads the squares round each request, puts the case `things` into the world with the world editor and takes them out again, so the one `NavCache`
of the run must follow the chunk revisions. The case `mods` (open or lock a door, open or smash a window) are applied with the world editor before the case and undone after it (world.md deviation 20); the open garage doors carry no crossing flag, as the oracle's routes show.
The row comparison is the one of the `nav_paths` harness (imported, not copied). The gates and the named misses are in the compare script (`GATES`, `KNOWN_MISSES`).

Result 2026-11-06: 168 rows, result and updates 168; lengths 154 (`map_openings` 132 of 132, `map_levels` 8 of 9, `map_distance` 14 of 27); corner lists 154 (142 before the case `mods` were applied: the 12 misses were the six open garage doors).
