# Map file experiments (spec/data/map-files.md, spec/data/map-extras.md)

Our own probes and generators; nothing here is copied from the game. Outputs stay under `.local/`.

| Id | What | Files | Run |
|---|---|---|---|
| E21 | Two map folders: `Map=PzrTestMap;Muldraugh, KY` with an invented folder of three cells (two of them making a legacy 300-square cell over stock buildings) | `make_map_mod.py` (writes the mod in the spec's cell file layout), `e21_probe.lua`, `check_e21.py` (predicts every line with `tools/oracle/pzmap.py`), `check_e21_engine.py` (the same lines from the engine's probe `maps`) | `20261103T154456Z-b5ff00`: 284 of 284 lines equal (reference reader and engine) |
| E22 | The stock map with its basements and access stamps placed (scenario `map_dump_basements`) | scenario mod `PzrMapDump.lua` | `20261103T154611Z-6f263d` (compared with the basement-free goldens: map-extras B7) |
| E23 | The server's zone list (bounds, geometry, points) and zone lookups at four squares | `e23_zones_probe.lua` | `20261103T154816Z-9ec50b` (5341 zones; map-extras Z4, Z6, Z7) |

```
python3 tests/oracle/maps/make_map_mod.py
python3 tools/oracle/run.py --scenario explore --map-setup --map "PzrTestMap;Muldraugh, KY" \
    --extra-mod .local/scratch/map_mods/zzpzrmap --probe-lua tests/oracle/maps/e21_probe.lua
python3 tests/oracle/maps/check_e21.py
python3 tests/oracle/maps/check_e21_engine.py        # runs the pz-data probe maps on the same setting
python3 tools/oracle/run.py --scenario explore --map-setup --probe-lua tests/oracle/maps/e23_zones_probe.lua
python3 tools/oracle/run.py --scenario map_dump_basements
```

`--map-setup` gives an explore run the map_dump server settings (no world generation, foraging or attachment
passes, seed `pzr`, raw zombie intensity, no placed basements, the Java pathfinder).
