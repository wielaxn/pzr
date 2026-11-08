# Harness data_erosion

Exact-tier harness for the erosion rules of `spec/data/erosion.md`: the draw table, the layered noise, soil classes, the
record decision for a natural square, growth by the erosion clock, the pictures of the season, the calendar and the clock
(ledger rows `data.erosion.position.001`, `.record.001`, `.growth.001`, `.pictures.001`, `.calendar.001`, `.clock.001`,
`.mode.001`). It is the executable target of the erosion implementer: the checks are the spec's "Harness" section, run square
by square against the oracle dumps.

**Status: engine probe built (2026-11-04); the harness runs in the normal selection.** The engine side is the crate
`pz-erosion` (`crates/libs/erosion`); its probe is the `erosion` command of the example binary `erosion_probe`.

```
prepare:  python3 tools/erosion_prepare.py                              (once; makes .local/cache/erosion/draw-table.bin)
inputs:   python3 tools/parity/data_erosion/compare.py --write-inputs   (the runner does this as its first probe step)
engine:   cargo run -p pz-erosion --release --example erosion_probe -- erosion --input .local/engine/data_erosion/input.jsonl \
              --out .local/engine/data_erosion/output.jsonl [--draw-table FILE] [--install DIR]
compare:  python3 tools/parity/data_erosion/compare.py [--engine FILE] [--checks 0,A,B,C,D,E,F] [--show N] [--json OUT]
check:    python3 tools/parity/data_erosion/compare.py --self-test
dry run:  python3 tools/parity/data_erosion/reference_engine.py && python3 tools/parity/data_erosion/compare.py \
              --engine .local/engine/data_erosion/reference_output.jsonl
runner:   python3 tools/parity.py run data_erosion
```

Files: `compare.py` (command line, report, self-test), `erosion_golden.py` (reads the dumps, makes the input and the expected
lines), `erosion_checks.py` (the checks), `cases.tsv` (the spec's case table with its counts), `reference_engine.py` (the
spec writer's model run as an engine), `scenario.toml`. The goldens are `.local/golden/erosion/*.jsonl` (class B, not
committed; `tests/oracle/erosion/` has the scripts that recorded them). There is no `[oracle]` section: the dumps are the
research runs. Exit status 0 only when no check has a difference or a harness problem.

## What the engine probe must do

The probe is `erosion` in an `examples/probe` binary (the shared options of `pz-probe-kit` apply: `--out`, `--install`;
`--input` and `--draw-table` are the two extra flags). It reads the input file, writes the output file and nothing else.

- **Draw table.** It loads `.local/cache/erosion/draw-table.bin` (8,100 bytes; byte `90 * (y mod 90) + (x mod 90)`, written by
  `tools/erosion_prepare.py`, SHA-256 checked there and again by check 0). If the file is missing it stops with an error that
  names `tools/erosion_prepare.py`; it never makes up a table. The input also carries the draw number `r` for the squares of
  check C, taken from the same file, so a wrong table shows up in check A and not as a mystery in C.
- **Walls.** Whether a square holds a wall-type object (R12) is not in the input: the probe decides it from the install's tile
  definitions (`--install`, default the oracle install of `.local/config.toml`).
- **Order.** Cases are processed in input order, chunks in input order, squares in the order of their chunk line. The plant
  picture cycle (R38) starts fresh at every `case` line and advances in that order, so the order is part of the result. Write
  the output in the same order (deterministic; the compare script keys lines by case and position and ignores order).
- **One line per request.** Exactly one output line for every chunk line (as a `chunk` line) and every square entry of the
  input, one `calendar` line for each temperature and year, one `clock` line per combination. A missing line is a difference,
  and so is a line for something that was not asked.

### Input lines (`.local/engine/data_erosion/input.jsonl`, written by `compare.py --write-inputs`)

```
{"kind":"case","case":"h_a_default","etick":0,"season":2,"day":86,"days":142}
{"kind":"chunk","case":"h_a_default","cx":1332,"cy":1168,"squares":[
   {"x":10656,"y":9344},                                                        position numbers only
   {"x":10657,"y":9344,"pre":["blends_natural_01_38","blends_grassoverlays_01_26"],"ext":1,"e":38,"soil":7,"r":13}]}
{"kind":"calendar","temperature":3,"first":1970,"last":2060}
{"kind":"clock","combo":"TimeSinceApo=2 ErosionDays=50","TimeSinceApo":2,"ErosionSpeed":4,"ErosionDays":50}
```

- `case` starts a case: the erosion clock `etick` (R50), the season id `season` (R40: 1 spring, 2 summer, 4 autumn, 5 winter), the
  season day `day` and the season length `days` of the date (R44). Every chunk line until the next `case` belongs to it.
- `chunk`: the chunk numbers `cx`, `cy` (world square divided by 8) and its squares in dump order. A square with only `x`, `y` is
  a position request (check A). A square with `pre` is a step request (check C or F): the sprite names the map leaves on level
  0 in list order (`pre`), the exterior flag `ext` before erosion (0 or 1), the whole-number noise `e`, the soil class and the
  draw number `r`. The engine uses these inputs as given for the step; its own numbers are only checked in check A.
- `calendar`: the sandbox `Temperature` setting 1 to 5 and the first and last year. `clock`: the sandbox options of one
  combination (`combo` is only a key).

### Output lines (`.local/engine/data_erosion/output.jsonl`)

```
{"kind":"chunk","case":"h_a_default","cx":1332,"cy":1168,"soil":7,"moisture":0.582476616,"minerals":0.208325192}
{"kind":"square","case":"h_a_default","x":10657,"y":9344,"e":38,"noise":0.382806629,"soil":7,"magic":0.89,"r":13,
 "records":[["grass",4,2,0]],"objects":["blends_natural_01_38","e_newgrass_1_52~Grass"],"attached":[[],[]]}
{"kind":"calendar","temperature":3,"year":1970,"season":[5,5,...],"day":[62,63,...],"length":[96,96,...]}
{"kind":"clock","combo":"TimeSinceApo=2 ErosionDays=50","start":60,"after1":0,"after288":4}
```

- `chunk`: `soil` (0 to 11), `moisture` and `minerals` (R6, R7). Only the position cases need them (see below).
- `square`: `e` (R5), `noise` (the float before the cut), `soil`, `magic` (R3), `r` (R1) always; for a square that came with
  `pre` also `records`, `objects`, `attached`. A case that only checks the step (the `h_*`, `inject1`, `k*` dumps, F) may leave out
  the position fields.
  - `records`: in record order, each `[category, kind, last step, first appearance]`, category `tree`, `bush`, `plant` or
    `grass`; kind 0-based as in `spec/data/erosion-kinds.tsv`; last step 0 for a plant. The list is empty if nothing grows.
  - `objects`: the whole object list after the step, in order, as `picture` or `picture~name` (R39); a winter plant is `~name`
    with an empty picture. A square the rules leave alone gives its `pre` list unchanged.
  - `attached`: one list of attached picture names per object (empty list: none). Only the erosion objects (those with `~`)
    are compared; map objects carry blends the spec does not cover.
- `calendar`: one line per temperature and year: `season` has one season id per date of the year from 1 January (the game date of
  R41: the same dates as the dump); `day` and `length` (R44, calendar days) are compared for Temperature 3 only, against the
  run with the host clock in UTC. The other time-zone runs are the Q064 gap and are not compared.
- `clock`: the erosion clock at the first read (`start`), after 1 and after 288 ten-minute steps (R52, R53).
- Floats are JSON numbers with any number of digits; they are compared as 32-bit floats (the value is rounded to a 32-bit float
  first), so `0.382806629` and `0.38280662894248962` are the same. Integers must be JSON integers.

## Checks and expected counts

Every number below is the spec's. The compare script prints the counts and fails when a dump gives other counts than
`cases.tsv` (a harness problem: the goldens changed) or when anything differs.

| Check | What | Expected |
|---|---|---|
| 0 | Prepare step: `.local/cache/erosion/draw-table.bin` has 8,100 bytes, SHA-256 `ef2ff90d...688ab` and equals the oracle's table dump; `spec/data/erosion-*.tsv` equal the dump (100 soil cells, 15 noise layers: seeds, frequencies, weights, and the game's lookup tables against Perlin's permutation rotated by the seed; 36 choice lists against `rules.json`; calendar table against the UTC dump) | 0 problems |
| A | Position numbers, squares and chunks of the soil sample dumps `u_b*` and the first dumps (`a_default`, `b_default`, `far_*`, `mid_*`): `e`, `noise` float, `soil`, `magic`, `r`; chunk `soil`, `moisture`, `minerals` | 217,312 squares (179,040 + 38,272), 3,406 chunks (2,798 + 608), 0 differences |
| B | Soil classes 0 to 11 all occur in the `u_b*` chunks (class 0: 343 and class 9: 335 are printed, not gates) | 12 of 12 |
| C | Square step for the squares in scope of 69 dumps (the `h_*`, `u_b*`, `inject1`, `k1_*`, `k2_*` dumps): records, objects, attached pictures. `WallVines` records are dropped and counted | 244,918 squares, 44,842 out of scope (counted), 5 wall vine records, 0 differences |
| D | Calendar: season id of every date of 1970 to 2060 at Temperature 1 to 5; season day and length at Temperature 3 (UTC run); the 455 season runs per temperature; `spec/data/erosion-calendar.tsv` equals the engine's Temperature 3 season starts | 33,238 dates and 455 runs per temperature, 91 table rows, 0 differences |
| E | Clock: start, after 1 step, after 288 steps for the 8 sandbox combinations of `clock.jsonl` | 8 combinations |
| F | The unexplained miss: square 2618, 14082 (natural floor, noise 64, draw 10) with exterior flag 0 gets no record; with flag 1 it gets one tree (last step 1, first appearance 66) | 2 squares |

The case table of check C (spec "Harness") is `cases.tsv`: default start, clocks 20 to 110, start months, nine summer dates
and spring and autumn at clock 100, the three soil sample series, the injected objects and the kind runs.

Time: writing the inputs takes about 3 s (a 27 MB file), the compare script about 5 s; the engine should need well under a
minute. Memory stays small: the compare script reads the engine file once and diffs one case at a time.

## Reference as engine (dry run)

`reference_engine.py` runs the spec writer's model (`tests/oracle/erosion/erosion_model.py`, `noise_model.py`, numpy) on the
input file and writes an output file in the format above. Result of 2026-11-04: all checks pass with 0 differences and the
spec's counts (A 217,312 squares and 3,406 chunks; C 244,918 squares, 44,842 out of scope, 5 wall vines; D 166,190 season ids
and 33,238 days and lengths; E 8; F 2), in about 10 s for the model and 5 s for the compare script. A temporary harness that
used it as its probe also passed under `python3 tools/parity.py run`. The self-test shows that a changed record, object,
attached picture, float (one ulp), chunk number, season id, season day or clock value, a missing square, an unrequested
square and a damaged cache file are each found.

## Turning it on (done 2026-11-04)

1. The prepare step's file is built once: `python3 tools/erosion_prepare.py` (about 20 s; waits while another game process runs).
2. The probe is the `erosion` command of `crates/libs/erosion/examples/probe` (binary `erosion_probe`); `scenario.toml` names the crate
   `pz-erosion` and the cargo command, and the `named_only` entry of `tools/parity/runner.toml` is gone.
3. `python3 tools/parity.py run data_erosion` passes with 0 differences and the spec's counts; the ledger rows are verified.

Open points that are not in this harness: walls, street cracks, flower beds, wall vines, snow, ferns (`d_generic`), reload and
single player (spec "Ranges and edge cases"). The harness leaves those squares out and counts them.
