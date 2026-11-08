# Harness spawn_draw

Statistical-tier harness with exact option cases for a new player's spawn point (ledger row
`data.maps.spawnpoints.draw.001`; spec `spec/data/map-extras.md` S4; quirk Q067, switch `quirk-spawn-last-point`). It reads
goldens and the install only; it starts no game server.

## What is compared

Experiment E56 (`tests/oracle/maps/e56_spawn_draw.py`, bots from `tools/protocol/bot.py` against the stock server) made 602
logins to the region `Muldraugh, KY` with the profession `base:unemployed` (10 points in stock) and four logins each for three
values of the server option `SpawnPoint`. The goldens are kept in `.local/golden/spawn_draw/` (`README.txt` there).

- **draw**: the set of points drawn is equal in the oracle and the engine (the first 9 points of the list; the 10th, the last,
  never), the oracle's and the engine's 602 shares are each even (chi-square at p = 0.001), the two samples agree (same
  test), and the engine's 20,000 draws are within 5 sigma of even shares on each point.
- **clean**: with `quirk-spawn-last-point` off, 20,000 draws reach all 10 points, each within 5 sigma.
- **option A** (`" 10701 , 9401 , 2"`): the four squares are equal, exactly, and nothing is logged.
- **option C** (`"10700,9400"`, not three numbers): the logged line equals the server's (`SpawnPoint must be x,y,z, got
  "10700,9400"`), the squares of the oracle and the engine are points of the list of all points, and 20,000 fallback draws are
  within 5 sigma of even shares over all points but the last.
- **option D** (the default `0,0,0`): the squares are among the drawable points of the region, no line is logged.

```
engine:    cargo run -p pz-world --release --example world_map_probe -- spawn-draw
compare:   python3 tools/parity/spawn_draw/compare.py [--engine FILE]
check:     python3 tools/parity/spawn_draw/compare.py --self-test
runner:    python3 tools/parity.py run spawn_draw
```

## Engine output format

JSON lines: `list` (the region's profession list, squares), `all_points` (every distinct point of every region, in region order),
`draw` (`case`, `i`, `spawn` x, y, level with the .5 centre, `problems`: logged lines), `shares` (`case`, `draws`, `counts` by
square). Draws use fixed seeds.

## Deferrals and tolerances

None. The tolerance of the statistical parts is the chi-square limit at p = 0.001 and 5 sigma; the generator is fixed-seeded, so
a pass is repeatable.

## Known weaknesses

- Only the default region and profession are measured (602 draws), and four draws per option case. The rules for lists of one or
  two points, `WithPlayer` regions, the safehouse respawn, `center` points and the exact index range of the fallback list are
  source only (spec S4); they are unit-tested in `crates/plugins/simulation/world/src/logic/spawn_draw.rs`, not compared.
- The order of the list of all points (which point counts as the last, never drawn) follows the order of the regions and, within
  a region, the profession names sorted; the original's order of professions within a region is not measured, so the
  identity of the one point left out of the fallback draw is not compared (the oracle's four fallback squares only show the
  list holds the points of several towns).
