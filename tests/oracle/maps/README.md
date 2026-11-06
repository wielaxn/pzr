# Map file experiments (spec/data/map-files.md, spec/data/map-extras.md)

Our own probes and generators; nothing here is copied from the game. Outputs stay under `.local/`.

| Id | What | Files | Run |
|---|---|---|---|
| E21 | Two map folders: `Map=PzrTestMap;Muldraugh, KY` with an invented folder of three cells (two of them making a legacy 300-square cell over stock buildings) | `make_map_mod.py` (writes the mod in the spec's cell file layout), `e21_probe.lua`, `check_e21.py` (predicts every line with `tools/oracle/pzmap.py`), `check_e21_engine.py` (the same lines from the engine's probe `maps`) | `20261103T154456Z-b5ff00`: 284 of 284 lines equal (reference reader and engine) |
| E22 | The stock map with its basements and access stamps placed (scenario `map_dump_basements`) | scenario mod `PzrMapDump.lua` | `20261103T154611Z-6f263d` (compared with the basement-free goldens: map-extras B7) |
| E23 | The server's zone list (bounds, geometry, points) and zone lookups at four squares | `e23_zones_probe.lua` | `20261103T154816Z-9ec50b` (5341 zones; map-extras Z4, Z6, Z7) |

| E50 | Zombie intensity noise masks (map-files Z3): all cells, noise on, three seeds | `z3_intensity_probe.lua`, `check_z3.py`, reference `tools/oracle/pzmap_noise.py` | `20261104T040314Z-a06f8a` (pzr), `20261104T040512Z-6cb4d2` (z3alpha), `20261104T040538Z-42d603` (Wq9): 0 differences |
| E51 | Basements with the saved placement file beside the dump (scenario `map_basements`): B6 to B9 | `check_b7.py`, `check_b8.py`, `tools/oracle/pzmap_basements.py check`, `pzmap_basement_world.py`, `pzmap_basement_chunk.py` | `20261104T035616Z-d8d6c8` (2217 chunks), reload `20261104T040143Z-d27917` |
| E52 | Extra basement locations from a scratch mod (size 1, choices, overlap in levels, access stamps touching none, one, two buildings) | `make_basement_mod.py`, `check_e52.py` (then `check_b7.py`, `check_b8.py`) | `20261104T041108Z-2a0b7c` (in `discarded/`: only its repeat check failed) |
| E55 | XML inheritance (anim-sets X1 to X4) through a street file | `make_xml_inherit_mod.py`, `e55_streets_probe.lua`, `check_xml_inherit.py`, reference `tools/oracle/pzxml_inherit.py` | `20261104T042833Z-9ad198` |
| E56 | Spawn point draw and the `SpawnPoint` option (map-extras S4) with `tools/protocol/bot.py` against the stock server | `e56_spawn_draw.py` (602 draws; option cases through `run.py --server-ini SpawnPoint=...`) | local scratch only |

```
python3 tests/oracle/maps/make_map_mod.py
python3 tools/oracle/run.py --scenario explore --map-setup --map "PzrTestMap;Muldraugh, KY" \
    --extra-mod .local/scratch/map_mods/zzpzrmap --probe-lua tests/oracle/maps/e21_probe.lua
python3 tests/oracle/maps/check_e21.py
python3 tests/oracle/maps/check_e21_engine.py        # runs the pz-world probe maps on the same setting
python3 tools/oracle/run.py --scenario explore --map-setup --probe-lua tests/oracle/maps/e23_zones_probe.lua
python3 tools/oracle/run.py --scenario map_dump_basements
```

`--map-setup` gives an explore run the map_dump server settings (no world generation, foraging or attachment
passes, seed `pzr`, raw zombie intensity, no placed basements, the Java pathfinder).
