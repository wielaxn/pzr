# Harness nav_paths

The path finder `pz-nav` against the stock game's routes: the 22 navigation case files of `tests/sim/cases/navigation/` (about 5,560
route requests; rules N1 to N15 of [navigation](../../../spec/sim/navigation.md)) are built as small arenas, asked of the Rust finder, and
the answers compared with the oracle's goldens `.local/golden/zombies/NAV2_*`.

```
python3 tools/parity.py run nav_paths
python3 tools/regen_tables.py          # makes the generated case files first, when they are missing
python3 tools/parity/nav_paths/compare.py --show     # the engine rows are already written: lists the routes whose length differs
```

The probe is `crates/plugins/simulation/nav/examples/nav_probe` (`cargo run -p pz-nav --release --example nav_probe`); it writes the engine rows to
`{engine_out}/nav_paths/`. Two comparisons, from `tests/oracle/sim/check_paths.py` (imported, not copied):

- **A**: the checker's own sections run on the engine's rows. The Python model and the measured tables are the reference, so the
  numbers are the model's: 0 differing routes in N1 to N3, N8, N9, N10 (360 zombie routes, tolerance 0), N11 (360 player routes, equal to the model),
  N12 cost tables, N13 to N15 limits, except the named ones (the vehicle outline and the spiral of the position-dependent quirk Q3).
- **B**: the engine's rows against the oracle's rows (result, updates until the answer, length, corner list). Corner lists are reported,
  not gated: the choice among equal routes is open (sim.nav.tiebreak.001).

Stand-ins: the case files that need the real map are not built (the stairs of `map_levels`) or are built as a lone opening in open ground
(`map_openings`) or open ground (`map_distance`); their answers (result, updates) are gated, their lengths are not.

The routes over the real map itself (the same three case files, with the world `pz-world` builds) are the `nav_map_paths` harness.
