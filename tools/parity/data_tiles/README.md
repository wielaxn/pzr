# Harness data_tiles

Exact-tier harness for the tile definition files and the sprites they make (ledger rows `data.tiles.*`; spec
`spec/data/tile-definitions.md`).

## What is compared

The golden dump holds every sprite in the oracle server's sprite name table after start-up: its id, the sprite
getters of spec G1 to G6, the property container's names and values (in the order the game returns them) and its
flags (in flag index order), and the sprite grid it belongs to. The engine reads the same install's
`media/tile_definitions/*.tiles` (and the entity scripts, spec E1) and must write the same lines.

```
oracle:  python3 tools/oracle/run.py --scenario tiles_dump        (twice; sprite lines must be identical)
engine:  cargo run -p pz-data-tiles --release --example data_tiles_probe -- tiles  (writes .local/engine/tiles_dump.jsonl)
compare: python3 tools/parity/data_tiles/compare.py [--golden RUN] [--engine FILE] [--show N] [--json OUT]
check:   python3 tools/parity/data_tiles/compare.py --self-test
runner:  python3 tools/parity.py run data_tiles
```

Golden runs: `.local/golden/tiles_dump/20261103T142501Z-3cfcf1` and `20261103T142537Z-8eceee` (identical sprite
lines; 60871 sprites). Exit status 0 only when there is no difference.

## Engine output format (what the engine probe writes)

JSON lines, UTF-8, one per sprite; other kinds of line are ignored; order does not matter.

```
{"kind":"sprite","name":"<name in the table>","id":<int>,
 "values":{"<getter>":"<encoded>", ...},
 "props":[["<property name>","<value>"], ...],
 "flags":["<flag name>", ...],
 "grid":{"w":<int>,"h":<int>,"levels":<int>,"x":<int>,"y":<int>,"z":<int>,"index":<int>,"count":<int>,
         "anchor":"<sprite name>"}}
```

- `values`: the getters `getName`, `getID`, `getTileType`, `getType`, `getParentObjectName`, `isMoveWithWind`,
  `getSheetGridIdFromName`, `getFacing`, `getFasciaEdge`, `shouldHaveCollision`, `isWallSE`, `getSurface`,
  `getItemHeight`, `isTable`, `isTableTop`, `isSurfaceOffset`, `getStackReplaceTileOffset`,
  `getSlopedSurfaceDirection`, `hasNoTextures`, `getFrameCount`, `hasAnimation`, and the container's
  `props:getSlopedSurfaceHeightMin`, `props:getSlopedSurfaceHeightMax`. A getter whose value is nil is left out
  (`getName` of a lookup sprite, `getFacing` without a facing, ...). Encodings: `"b:true"`/`"b:false"`, `"n:<number>"`
  (compared as 64-bit floats), `"s:<text>"`, `"o:<name>"` for enumeration values (object types `o:wall`, `o:MAX`;
  directions `o:N`; fascia edges `o:West`), `"e:<message>"` for a getter that raises an error (the oracle never does
  here). The set of keys must be the same as the golden's for each sprite.
- `props`: sorted by character code (spec G2); values are the stored text (spec V5).
- `flags`: flag names in the order of the golden `meta` line's `flag_types`.
- `grid`: only for sprites in a sprite grid (spec M7, M8); left out otherwise.
- `name` is the key in the name table; it differs from `getName` only for the sprites of spec L4, L5.

## Deferrals (proposed by the spec writer, accepted by the owner 2026-11-03)

Printed with counts in every run (`scenario.toml`):

- L3: the 47 sprites the shipped start-up Lua edits (names read from the shipped file at compare time). Closes when
  the engine runs the shipped Lua (phase 6). The engine may write them in either state; they are not compared.
- L4: the 90 golden sprites added by erosion's start-up lookups (id 20000000, no name, no properties, no flags).
  Closes with the erosion spec. The engine may leave them out.

Everything else is compared, including the empty-name sprite and `media/ui/missing-tile.png` (spec L5) and the
stand-in tree `jumbo_tree_01_0` (F9).

## Tolerances

None.

## Known weaknesses

- One build and the stock files only. Mod tile files (F10, F11), the value registry for values outside the files
  (V5), and the Lua-side `set`/`unset` are checked by experiment E20 (`tests/oracle/tiles/`, run
  `20261103T143459Z-974af6`), not by this harness.
- Server values only: textures are not loaded on the dedicated server, so `HasLightOnSprite` (L2) and the texture
  getters (G6) have their server values.
- Sprite fields Lua cannot read (fire requirement, burnt tile, bush and render layer markers) are not compared.
- The rule checker `tests/oracle/tiles/check_rules.py` reproduces both goldens with 0 differences; it is evidence for
  the spec, not the engine.
