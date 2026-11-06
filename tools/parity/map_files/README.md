# Harness map_files

Exact-tier harness for the map folders and the two cell files (ledger rows `data.maps.*`; spec
`spec/data/map-files.md`).

## What is compared

The golden dump holds what a Lua script on the oracle server reads about the stock map after start-up: every meta
grid cell (room and building counts, the zombie intensity of all 1024 chunks), every building and room, and every
square of 2701 sampled chunks created from the map files (objects in square order with sprite name, object kind,
placed tile, attached sprites, container types, special flag; the square's room). The engine reads the same
install's `media/maps` (with the `Map` setting `Muldraugh, KY`) and the sprites of `media/tile_definitions`, and
must write the same lines.

```
oracle:    python3 tools/oracle/run.py --scenario map_dump           (twice; body lines must be identical)
engine:    cargo run -p pz-world --release --example world_map_probe -- maps      (writes .local/engine/map_dump.jsonl)
reference: python3 tools/oracle/pzmap.py dump                          (the spec's reader; .local/engine/map_dump_reference.jsonl)
compare:   python3 tools/parity/map_files/compare.py [--golden RUN] [--engine FILE] [--show N] [--json OUT]
check:     python3 tools/parity/map_files/compare.py --self-test
runner:    python3 tools/parity.py run map_files
```

Golden runs: `.local/golden/map_dump/20261103T153349Z-c6102e` and `20261103T153734Z-99fbfd` (identical body lines,
430,501 lines each, about 66 s per run). The reference reader gives 0 differences against both (`--engine
.local/engine/map_dump_reference.jsonl`). Exit status 0 only when there is no difference.

The oracle run uses: server options `-no-worldgen -no-foraging -no-attachment -seed=pzr`; sandbox
`ZombieVoronoiNoise = false` (spec Z3); an empty basement placement file in the new save (spec map-extras B9); and
the Java pathfinder (`debug-options.ini`), because the native one keeps a growing buffer for every chunk the dump
creates while no player is connected. The dump creates each sampled chunk with a fresh chunk object
(`IsoChunk.new(cell)`, `assignLoadID()`, `LoadChunk(wx, wy, nil)`), ten chunks per server update.

## Engine output format (what the engine probe writes)

JSON lines, UTF-8; one object per line; lines of other kinds are ignored; order does not matter. Numbers are
integers. Ids are decimal text (they exceed 2^53).

```
{"kind":"meta","lot_directories":["Muldraugh, KY"],"cell_squares":256,"chunk_squares":8,"cell_chunks":32}
{"kind":"cell","x":<cx>,"y":<cy>,"rooms":<int>,"buildings":<int>,"intensity":"<2048 hex digits>"}
{"kind":"building","id":"<id>","x":..,"y":..,"x2":..,"y2":..,"min_level":..,"max_level":..,"basement":<bool>,
 "rooms":["<room id>",...],"emptyoutside":["<room id>",...]}
{"kind":"room","id":"<id>","name":"<text>","level":<int>,"rects":[[x,y,w,h],...],"x":..,"y":..,"x2":..,"y2":..,
 "area":<int>,"emptyoutside":<bool>,"building":"<id>","objects":[[type,x,y],...]}
{"kind":"chunk","wx":..,"wy":..,"why":"S1|S2|S2tall","loaded":true,"min_level":..,"max_level":..,"empty_squares":<int>}
{"kind":"square","x":..,"y":..,"z":..,"room":"<room id or -1>",
 "objects":[{"s":"<sprite name>","t":"<object kind>","tile":"<placed tile, only when not s>","a":["<attached>",...],
             "c":["<container type>",...],"sp":true}, ...]}
```

- `cell`: one line per meta grid cell that exists (spec C4: the cells with a header); `rooms`, `buildings`: spec
  R7; `intensity`: the 1024 chunk values (spec Z2) as two lower-case hex digits each, chunk index lx + 32 ly.
- `building`: one line per entry of the meta grid's building list (spec R6; a building listed twice gives the same
  line twice, which the compare reports as a repeat); fields spec R2, R3.
- `room`: one line per room and outside area of those buildings (spec R1, R3, H4; `objects` are the meta objects
  relative to the room's lowest corner).
- `chunk`: one line per sampled chunk, sample rules S1 and S2 of the spec's Harness section; `why` is the first
  rule that picked it (S1 before S2, `S2tall` for the level rule); `min_level`, `max_level`: the lowest and highest
  level that holds a square (0 when none); `empty_squares`: squares that exist but hold no object (the neighbours of
  spec "From tiles to objects").
- `square`: one line per square of a sampled chunk that holds at least one object; `objects` in square order
  (spec O1 to O17). Keys `tile`, `a`, `c`, `sp` are left out when empty or false.
- The meta line's `lot_directories` and the three sizes must equal the golden's.

## Deferrals

None.

## Tolerances

None.

## Known weaknesses

- One map folder (the stock map). Two folders (spec D1, R1, W1 to W5, Z2 with several folders) are checked by
  experiment E21 (`tests/oracle/maps/`, run `20261103T154456Z-b5ff00`, `check_e21.py`: 284 of 284 lines equal), not
  by this harness (the engine reproduces them: `python3 tests/oracle/maps/check_e21_engine.py`).
- The sample holds 2701 of the map's 4,162,560 chunks; object kinds that no sampled square has (barbecue, jukebox,
  mannequin, countertop attachment, combination washer-dryer) are specified from the source only.
- Random values of rooms, buildings and objects (lights, alarms, key ids, locks, tints) are not dumped.
- What later passes add to a new chunk (procedural generation, foraging, attachments, basements, loot, shipped Lua
  hooks on square load) is switched off or not reached; those belong to other specs.
- The reference reader `tools/oracle/pzmap.py dump` is evidence for the spec, not the engine.
