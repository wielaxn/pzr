# Harness tiles_companion

Exact-tier harness for the five tile companion files (ledger row `data.tiles.companion.001`; spec
`spec/data/tile-definitions.md` C1 to C9): `seating.txt`, `seams.txt`, `tileGeometry.txt`, `spriteModels.txt` and
`tileDepthTextureAssignments.txt`. It reads a golden and the install only; it starts no game server.

## What is compared

Experiment E53 (`tests/oracle/tiles/make_companion_probe.py`, run `20261104T041945Z-e72c08`) asked the stock server's
managers for every tile of the stock files and wrote one text line per answer: 593 `SEAT` (merged position count, the
positions of the stock set with their translations to six decimals, `BlockLeft`, `BlockRight`), 811 `SEAM` (the four join
lists and `master`), 416 `MODEL` (script, texture, translate, rotate, scale, animation, animation time, runtime text), 22,080
`GEOM` (the number of kept shapes and six properties), 31,710 `DEPTH` (the depth sprite of every name, and one unknown
name) and 8 `ERR` (55,618 lines). The engine reads the same install's files with its own readers and writes the same lines;
the sets of lines and every line must be equal. The text of an `ERR` line is the original's error message and is not compared.

```
oracle:    tests/oracle/tiles/make_companion_probe.py, then an explore run of .local/scratch/companion_probe.lua (E53)
engine:    cargo run -p pz-data-tiles --release --example data_tiles_probe -- tile-companion [--install DIR] [--out FILE]
compare:   python3 tools/parity/tiles_companion/compare.py [--golden RUN_DIR] [--engine FILE] [--show N]
check:     python3 tools/parity/tiles_companion/compare.py --self-test
reference: python3 tests/oracle/tiles/check_companion.py RUN_DIR (tools/oracle/pztilecompanion.py)
runner:    python3 tools/parity.py run tiles_companion
```

The engine's `ERR` lines come from the Q069 rule: a lookup by the stock set alone finds only the first block of a tileset
name, so the eight tiles of the second `location_restaurant_pileocrepe_01` block have no stock-set answer, while the merged
view counts their positions.

## Deferrals and tolerances

None.

## Known weaknesses

- Only the stock files are measured, so versions 1 and 2 of seating and 1 of geometry (decimal numbers), the `default`
  position of old seating versions, the polygon default rotations, the shape values themselves (the game does not expose the
  shape classes), `follow master` in the seams manager, the order of several data sets and every rule for mods (C8), and the
  handling of malformed files are specified from the source or by the engine's own choice (`spec/QUESTIONS.md`), and are
  checked by unit tests on invented files only.
- The model script name of the runtime door rows is checked for all 184 stock tiles; the 12 translation rows are the
  values the game holds (spec C6).
