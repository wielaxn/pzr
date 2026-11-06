# Harness map_extras

Exact-tier harness for the extras of a map folder (ledger rows `data.maps.zones.001`, `data.maps.spawnpoints.001`,
`data.maps.streets.001`, `data.maps.basements.001`, `data.maps.worldmap.001`; spec `spec/data/map-extras.md`, and
`spec/data/server-options.md` S2, S3 for spawn regions). Basement placement is exact (a function of the seed text, harness `map_basements`); this harness keeps the legality checks, so the
placements are checked against the rules and a uniform draw, not for equal lists.

It reads goldens and the install only; it starts no game server.

```
engine:   cargo run -p pz-world --release --example world_map_probe -- map-extras \
              --spawn-regions tests/oracle/options/inputs/e47_spawnregions.lua \
              --server-file pzr_oracle_spawnpoints.lua=tests/oracle/options/inputs/e47_spawnpoints.lua
          (writes .local/engine/map_extras.jsonl)
          cargo run -p pz-world --release --example world_map_probe -- map-extras-basements --saves .local/golden/basement_saves
          (writes .local/engine/map_extras_basements.jsonl: the stamp, definition, location, catalog, save and world lines)
compare:  python3 tools/parity/map_extras/compare.py [--engine FILE ...] [--only zones,streets,spawn,stamps,definitions,saves,worlds,worldmap,chunkdata] [--show N]
check:    python3 tools/parity/map_extras/compare.py --self-test
runner:   python3 tools/parity.py run map_extras
```

## Sections

| Section | Engine lines | Compared with |
|---|---|---|
| zones | `zone` (index, name, type, bounds, level, shape, point count), `zat`, `refused`, `zone_types`, `zone_files` | experiment E23 (run `20261103T154816Z-9ec50b`): all 5341 zones of the plain list in order, the zones at four squares, the refused street zone of the server log; the spec's counts of the stock tables (Z1, Z2, Z11) |
| streets | `street` | an ElementTree reading of `streets.xml` (1098 streets); the Nav zones themselves are in `zones` |
| spawn | `spawn_line`, `spawn_problem` (one per line the oracle probe printed) | experiment E47, default run `20261103T203101Z-56b563` and custom run `20261103T203038Z-ee86bc` (every drop rule, `mergeTable`, the two missing-file log lines) |
| stamps | `stamp` (tiles, size, levels, rooms, buildings, tiled squares, mask counts) | the reference reader `tools/oracle/pzmap_pzby.py` on all 512 stamp files; the 9 older-layout files must be refused (B3) |
| definitions | `definitions`, `definition`, `location`, `catalog` | `pzmap_pzby.lua_entries` on `basements.lua` (276 + 147), the `Basement` zones read by `pzmap_zones.py` (455) |
| saves | `save` (one per file of `.local/golden/basement_saves`), `save_draws` | the 61 placement files of the original (60 with 431 basements and 354 access stamps, one empty): every file reads and writes back byte for byte; its buildings equal the stamps' rooms moved to the placements (room order inside a building aside); replayed in zone order every placed basement was among the choices (B6), every location left empty had none, access stamps are exactly the named ones, locations come in zone order; the draw rank over the choices is uniform at 5 sigma |
| worlds | `engine_world` (20 seeds) | the same rules on worlds the engine places itself: 785 placements, 431 basements, nothing illegal |
| chunkdata | `collision` (one per cell) | the reference reader `tools/oracle/pzmap_chunkdata.py` on all 4065 `chunkdata_X_Y.bin` files (version, chunks of each kind, a hash of the square bytes, trailing bytes) and the spec's kind totals (map-files K1) |
| worldmap | `worldmap`, `worldmap_cell` | the reference reader `pzmap_worldmap.py` on `worldmap.xml.bin` and `worldmap-forest.xml.bin` (every cell's feature count, point count and a hash of its features), the spec's survey counts, and the reference tool's check that the binary form equals the XML form feature for feature (V3) |

## Engine output format

JSON lines, UTF-8; lines of other kinds are ignored. Field names are those of the compare script; the E23 probe
`tests/oracle/maps/e23_zones_probe.lua` defines the `zone` and `zat` lines.

## Not covered (waits on the Lua runtime or a client)

The vehicle, animal, mannequin, water, basement, world-generation and room tone zone lists and the routing of entries
into them (shipped zone Lua), the cutting of earlier folders' zones (Z9) and repeated vehicle zones (Z10), the
merge of access stamp buildings into the meta grid and the stamping of tiles into new chunks (B7, B8: see the
roadmap), image pyramids and `worldmap-annotations.lua` (V5, client), biome images and `WorldGenOverride.lua` (G1, G2).

## Known weaknesses

- The street rules of N2 and the outline bounds of widened polylines (Z7) were fitted to E23 and are one oracle run;
  the compare is exact on all 2703 street zones, but a map with other street shapes is not checked.
- The saved worlds are one stock map; a location whose choice set differs between worlds is the only evidence for
  uniformity (24,600 draws).
