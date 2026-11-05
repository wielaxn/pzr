# Tile definition experiments (oracle)

Probes, an invented mod and a rule checker; evidence behind `spec/data/tile-definitions.md`.

```
python3 tools/oracle/run.py --scenario tiles_dump                     # golden (twice)
python3 tests/oracle/tiles/check_rules.py [--golden RUN]              # stock rules against a golden: 0 differences
python3 tests/oracle/tiles/make_tile_mod.py                           # writes .local/scratch/tile_mods/T40, T41
python3 tools/oracle/run.py --scenario explore --probe-lua tests/oracle/tiles/e20_probe.lua \
    --extra-mod .local/scratch/tile_mods/T40 --extra-mod .local/scratch/tile_mods/T41 --timeout 400
python3 tests/oracle/tiles/check_rules.py --explore .local/golden/explore/<run> --mods T40,T41
```

| Experiment | Input | Covers | Run |
|---|---|---|---|
| sprite API | `explore_sprite_api.lua` | what the sprite manager, a sprite and a property container expose; name table size; flag enumeration | `20261103T142343Z-94af10` |
| golden | scenario `tiles_dump` | every sprite after start-up | `20261103T142501Z-3cfcf1`, `20261103T142537Z-8eceee` (identical) |
| E20 | `make_tile_mod.py` (T40: files 100 and 101.patch; T41: file 100 again), `e20_probe.lua` | mod tiledef lines and file numbers, ids of mod files, replacing a stock tileset, patch files, keys with no stock use (UnbreakableWindow*, windowN, interior, name, Container, FloorHeight), HoppableW removed by WindowW, door then wall, tree sizes, StopCar, damaged names, offsets beyond 96, multi-level sprite grids, an invalid group, Lua set/unset with unregistered values and keys, lookups of missing names | `20261103T143459Z-974af6` |

The checker reproduces both goldens and E20 with 0 differences.

## E53 companion files (2026-11-04)

`make_companion_probe.py` writes `.local/scratch/companion_probe.lua` (keys from the stock `seams.txt`, `seating.txt`,
`spriteModels.txt`, `tileGeometry.txt`, `tileDepthTextureAssignments.txt`; values asked of the game's managers after
initialising the four the server does not initialise). Run it with `python3 tools/oracle/run.py --scenario explore --map-setup
--probe-lua .local/scratch/companion_probe.lua`, then `python3 tests/oracle/tiles/check_companion.py RUN_DIR`
(reference `tools/oracle/pztilecompanion.py`). Run `20261104T041945Z-e72c08`: 55,618 lines, 0 differences.
`companion_probe0.lua` and `companion_probe1.lua` are the first probes (what the server has loaded, which classes are visible).
