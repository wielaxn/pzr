# Harness map_basements

Exact-tier harness for basement placement, the buildings placed stamps make and the chunks they are stamped into
(ledger row `data.maps.basements.001`; spec `spec/data/map-extras.md` B6 to B9, objects `spec/data/map-files.md` O6, O8).
It reads goldens only and starts no game server.

## What is compared

The oracle scenario `map_basements` dumps the stock map with its basements placed: every cell (room and building counts),
building and room, and 2217 chunks (the chunks a basement or an access stamp can change) with every square, and keeps the
world's `map_worldgen.bin` (seed text) and `map_basements.bin` (placement file) beside the dump. The engine reads the same
install, draws the placements from the seed text (B6), makes and merges the buildings (B7), creates the chunks from the map
files and stamps the placements into them (B8), and writes the same lines. Three cases, each compared with a full dump:

| Case | Golden | World | Extra checks |
|---|---|---|---|
| `file` | the runner's golden (newest valid `map_basements` run) | built from the saved placement file (B9) | none beyond the dump |
| `e51` | `20261104T035616Z-d8d6c8` | placements drawn from the seed text `pzr` | drawn list equals the file (785 placements); buildings made equal the saved records (665); the 55 saved worlds of `.local/golden/basement_saves` drawn from their seed texts (`seeds.jsonl`) equal their files |
| `e52` | `20261104T041108Z-2a0b7c` (stored under `discarded/` because its repeat check failed, not its content) | seed text draw with 19 extra locations of the scratch mod `zzpzrbase` | same; the mod's `Events.OnLoadMapZones` body is read with the engine's `basements.lua` registration reader |

```
oracle:    python3 tools/oracle/run.py --scenario map_basements --save-file map_basements.bin --save-file map_worldgen.bin
engine:    cargo run -p pz-world --release --example world_map_probe -- map-basements --golden RUN [--placements seed|file]
                  [--saves .local/golden/basement_saves] [--locations-lua MOD_LUA_FILE] [--out FILE]
compare:   python3 tools/parity/map_basements/compare.py --case NAME --golden RUN --engine FILE
cases:     python3 tools/parity/map_basements/run_cases.py --golden RUN       (the three comparisons)
check:     python3 tools/parity/map_basements/compare.py --self-test
reference: tests/oracle/maps/check_b7.py, check_b8.py, check_e52.py and tools/oracle/pzmap_basements.py check (the spec's readers)
runner:    python3 tools/parity.py run map_basements
```

The sampled chunk list is an input of the scenario, not a game rule: the probe takes the chunks, in the golden's order
(window sprite changes carry from chunk to chunk), from the golden's chunk lines.

## Engine output format

Lines of harness `map_files` (`meta`, `cell`, `building`, `room`, `chunk`, `square`; see `tools/parity/map_files/README.md`), and
the engine's own lines: `order` (the listed building ids in list order), `placements` (`seed`, `count`, `saved_count`, `equal`,
`first_difference`, `world_from`), `buildings_made` (`created`, `saved`, `equal`, and the counts added, merged, merged across
cells, moved to the lower cell, lost, outside the map) and, with `--saves`, one `saved_world` line per world with a known seed.

## Deferrals and tolerances

None. The order of the map files' own buildings in the building list is informative (spec R6) and not compared; the added
buildings must end the list in the golden's order.

## Known weaknesses

- One map folder and one map id. Several ids (the iteration order of a hash map keyed by the id text, B6b) are source only.
- The `file` case and `e51` come from the same world; E52's test locations are 19 hand-made cases (size 1, named choices,
  unknown names, level overlap, access stamps touching one, none and two buildings). A merge target missing its cell, an
  outside area of an added building and the placements outside every cell are covered by unit tests only.
- The `seeds.jsonl` file is made from the scratch folders of the 2026-11-03 explore runs (see `.local/golden/basement_saves/README.txt`).
