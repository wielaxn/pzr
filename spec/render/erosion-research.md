# Erosion: getting the exact per-square numbers into the engine (research and recommendation)

Ledger ids: render.erosion.start.001, render.erosion.season.001, render.erosion.growth.001 (this note changes how they are met, not their
text; the behaviour rules stay in `spec/render/erosion.md`)
Tier: exact for everything below that carries a measured count; the rest is marked
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Questions closed or changed: R-erosion-table (answered: the numbers can be extracted and reproduced), R-erosion-calendar (answered),
R-erosion-clock (answered), R-erosion-walls (scoped, not measured). New: R-erosion-solo, R-erosion-zone, R-erosion-reload.
Provenance: `spec/PROVENANCE.md`, entry `spec/render/erosion-research.md`.

**Superseded in part (2026-11-04):** the exact rules, the frozen tables and the answers to the open items of this note (table origin, soil
classes 0 and 9, the unexplained miss, the plant picture cycle, bloom, the static table decision) are in [spec/data/erosion.md](../data/erosion.md)
and `spec/data/erosion-*.tsv`. This note stays as the research record.

## Recommendation (read this first)

**Track C, from oracle-extracted tables plus an independent noise function.** Nothing needs a Track P crate for the position-fixed
numbers or for the growth rules of trees, bushes and plants. Measured on the pinned build:

- Every number that fixes a square's erosion by position is a **code constant, not an install file** (section 1), but the **oracle can
  read all of them** through the game's own debug reflection helpers (section 2). The result is class B and Track C compatible.
- The whole set the engine must carry is **under 20 KB**: a 90 by 90 table of numbers 0 to 99 (8,100 bytes), a 10 by 10 soil table,
  four noises of three layers (twelve seeds, frequencies and weights), the public 256 number permutation, and the choice lists. No
  per-square table is needed. A per-square table would be 190 MB (noise) or 70 MB (growth records) compressed for the stock map,
  would take about 290 hours of oracle time to dump (section 2), and would not cover mod maps.
- The noise is an ordinary layered value noise on a public permutation. An independent model written from the behaviour in section 3
  reproduces the oracle's 32-bit float values **bit for bit on 34,176 squares** (544 chunks, seven places up to the far corners of the
  map) and the soil class of **544 of 544 chunks**.
- The growth decision for plain natural squares (which plant, bush or tree, its first appearance and last growth step) is reproduced
  by a short rule set on **8,647 of 8,648 squares** (1,085 with a growth, 7,562 without), and the step shown at any clock by the rule
  of section 5 on every record at nine clocks (0 to 200).
- A server dump after the game's own per-square call equals the stock **client's** survey on **3,249 of 3,249** squares (box B, 361
  trees) and 3,215 of 3,249 (box A; the other 34 are the non-erosion differences of erosion.md E12). So the cheap server dump is a valid
  oracle for the exact harness.
- Exact means **the dedicated server mode** (and any mode where the static-draw switch is on). Single player draws from a per-world
  generator instead (section 6): the original's own layout there depends on the world seed and on call order. Decide whether
  engine solo should use the static table too (recommended) before the harness is written.
- A source-reading author is needed only for the spec (rules of the street, wall and flower bed categories, the sheet layouts) and for
  nothing in the engine. Order of work and risks: section 7.

## 1. Where the position-fixed inputs live (question 1)

A square's erosion depends on: its **draw number** (the one random-looking number that every choice for that square uses), its
**noise value** `e` (0 to 100), its chunk's **soil class** (0 to 11), the object list the map gives it, the date and the clock.

| Input | What it is | Where it lives | Class |
|---|---|---|---|
| Draw table | 8,100 whole numbers 0 to 99, indexed by `(|x| mod 90) + (|y| mod 90) * 90` | **code constant** of the game; no file in the install | read by the oracle (B) |
| Noise seeds and layers | seed, frequency, weight of 3 layers for each of 4 noises | **code defaults**; the game writes them to `Saves/.../erosion.ini` in the save folder and **reads that file back if it exists** (so a save or a server owner can change them) | the file is class B; defaults read by the oracle |
| Permutation | Ken Perlin's reference permutation of 0 to 255 (public domain), rotated by each layer's seed | code | class C (public) |
| Soil table | 10 by 10 table, row = moisture tenth, column = minerals tenth, value 1 to 12 (soil class = value - 1) | code | read by the oracle |
| Choice lists | per soil class, which plant / bush / tree the draw picks | code | extracted or fitted by the oracle |
| Spawn chances | per noise value, the chance (percent) that a plain square grows a tree / bush / plant / crack | code (formulas of a smooth curve) | confirmed by the oracle (model, section 5) |

No file under `media/` carries them. `media/tile_definitions/tiledefinitions_erosion.tiles` only defines the sprites erosion uses;
the install has no `erosion.ini` (searched the install and the jar). The installed Lua only calls the system
(`getErosion()`, its clock and season, `useStaticErosionRand(true)` in the trailer scenarios).
**So the answer to "install data or code" is code, and the inputs must come from oracle extraction** (section 2) **or** from reading
the code (Track P). The extraction route needs no source reading to run.

## 2. What the oracle can read (question 2)

**Lua-visible API.** `getErosion()` gives the main object: `getEtick()`, `getSeasons()` (with `getSeason()`, `getSeasonDay()`,
`getSeasonDays()`, `clone()`, `setDay(day, month, year)`, `getLat()`, `getTempMax()`, `getTempMin()`, `getSeasonLag()`, `getSeedA/B/C()`),
`getConfig()` (its seed fields are not readable by getters), `mainTimer()` (one ten-minute step of the erosion clock), and the static
`ErosionMain.LoadGridsquare(square)` (what the game calls on every square of a chunk it loads).
`square:getErosionData()` returns the square's erosion record, **but the record's class is not exposed to Lua**: its fields and
methods cannot be indexed (measured: "attempted index ... of non-table" for every field and method).

**What works: the game's debug reflection helpers.** With the JVM option `-Ddebug=true` (the dedicated server accepts it through
`JAVA_TOOL_OPTIONS`; there is no command line switch), the Lua globals `getNumClassFields(o)`, `getClassField(o, i)`,
`getClassFieldVal(o, field)` read **every field, public or private, static or not, of any Java object**, including the private
static arrays. Measured on a square after `ErosionMain.LoadGridsquare`: init flag, do-nothing flag, noise (float, whole number, byte),
soil class, draw number (float and byte), the list of growth records of the square (and the fields of each record), and the chunk's
moisture, minerals and soil class. The 8,100 number table, the soil table, the seeds and every noise layer's frequency, weight and
lookup (512 entries) came back in one 25 s run. Without debug mode the helpers raise "Not in debug". Debug mode does not change what
erosion produces (a control run without debug lists the same sprites; the `--no-fields` mode of the dump tool).

**Dump tool.** `tests/oracle/erosion/dump_region.py NAME X0 X1 Y0 Y1 [--date D,M,Y] [--sandbox K=V] [--clock-steps N]` loads the
chunks of the box fresh (like the `world_region` scenario), calls the game's per-square erosion step on every level 0 square that has
objects, and writes one line per chunk to `.local/golden/erosion/NAME.jsonl`: the chunk's numbers, and per square `x, y, noise
whole number, noise float, soil class, draw number, do-nothing flag, init flag, growth records, sprite list`. `dump_calendar.py` writes
the season calendar of a year range; `run_probe.py` runs any Lua probe in the `explore` scenario in debug mode.

**Cost.** A run is about 14 s of server start plus about 10 s for 64 chunks (4,096 squares); at most about 100 chunks per run (the
server's memory, as for `world_region`). Stock map: 4,065 cells of 1,024 chunks = 4,162,560 chunks and 266,403,840 squares. A whole
map dump would be 41,600 runs of 25 s, about **290 hours** on one server. This is why the route is "read the small tables, reproduce the
functions, verify on samples", not "dump the map".

**Size of a per-square form (not recommended).** On the 34,176 sampled squares that hold objects, zlib level 9 of the noise value alone
(1 byte) gives 0.73 bytes per square; the growth record per square (category, kind, first appearance, last step; 16.3 percent of the
squares have one) gives 0.26 bytes per square. Extrapolated to the whole stock map (an upper bound, as empty squares are missing from
the sample): **about 190 MB** and **about 70 MB**. A "few bytes per square" form therefore works, but only as a cache, never as a
repository file, and it is useless for mod maps. The function plus the small tables is the right unit.

**What the engine carries (all measured):**

| Item | Size | Source |
|---|---|---|
| Draw table 90 by 90, numbers 0 to 99 (each value occurs 61 to 102 times) | 8,100 bytes | oracle, `.local/golden/erosion/draw-table-90x90.tsv` |
| Soil table 10 by 10 | 100 bytes | oracle (below) |
| Noise layers: 4 noises x 3 layers (seed, frequency, weight) and the season noise (3 layers) | 15 numbers | oracle (below) |
| Permutation 0 to 255 | 256 bytes | public (Perlin) |
| Choice lists per soil class for trees, bushes, plants; chance formulas | under 1 KB | oracle fit and model (section 5) |
| Calendar rule (section 4) | a few numbers | oracle |

**Draw number rule (measured, 34,176 of 34,176 squares).** The draw number of a square is the table entry `r` at its position. Every
random choice for the square is a pick from `n` options: `min(floor(r / 100 * n), n - 1)` computed in 32-bit floating point. Because the same
`r` serves all picks, a square's whole erosion fate follows from (`r`, `e`, soil). The square's "magic number" used for the season
split is `floor(r / 100 * 100) / 100` in 32-bit float, which is `r / 100` or one hundredth less: 33,454 of 34,176 squares equal `r / 100`
exactly, and the other 722 (2.1 percent) are one hundredth lower, all 34,176 equal the float rule.

Measured tables (soil table; value minus one is the soil class, rows moisture tenth 0 to 9, columns minerals tenth 0 to 9):

```
1 1 1 1 1 4 4 4 4 4
1 1 1 1 2 5 4 4 4 4
1 1 1 2 2 5 5 4 4 4
1 1 2 2 3 6 5 5 4 4
1 2 2 3 3 6 6 5 5 4
7 8 8 9 9 12 12 11 11 10
7 7 8 8 9 12 11 11 10 10
7 7 7 8 8 11 11 10 10 10
7 7 7 7 8 11 10 10 10 10
7 7 7 7 7 10 10 10 10 10
```

| Noise | Layer 0 (seed, frequency, weight) | Layer 1 | Layer 2 | Position argument |
|---|---|---|---|---|
| square noise | 16, 0.5, 3 | 32, 2, 5 | 64, 5, 8 | `x / 10`, `y / 10` of the square |
| chunk moisture | 96, 2, 3 | 128, 1.6, 5 | 144, 0.6, 8 | chunk number `/ 5` in both axes |
| chunk minerals | 196, 2, 3 | 255, 1.6, 5 | 0, 0.6, 8 | chunk number `/ 5` |
| season | 64, 8, 2 | 128, 6, 4 | 255, 4, 6 | see section 4 |
| (a fourth noise with seeds 200, 125, 50 and frequencies 6, 3, 0.5 exists; nothing in the surveys uses it) | | | | |

The chunk's soil class is the table entry at (moisture bin, minerals bin) minus one, where a bin is `floor(10 v)` and 9 for `v` of 1 or more.
Census of the stock map from the model, one chunk in sixteen of every cell (260,160 chunks): classes 0, 3, 6, 9 are about 1.3 percent
each (3,306 / 3,334 / 3,344 / 3,316), classes 1, 4, 7, 10 about 9.2 to 9.3 percent, classes 2, 5, 8, 11 about 14.4 to 14.5 percent.
All twelve classes occur, so every list must be right.

## 3. The noise in behaviour terms (question 3)

The square noise `v` (0 to 1) and the two chunk noises are **layered lattice value noises**. For one layer with frequency `f`, weight `w` and
seed `s`, the sample at position `(X, Y)` (floats) is: scale to `(fX, fY)`; take the lattice cell `(i, j)` = the integer parts reduced
modulo 255; blend the four corner values with the **quintic smooth step** `t^3 (t (6t - 15) + 10)` of the fractional parts, linearly in
x then in y. The value at a lattice node `(a, b)` is `P[ L[ L[a] + b ] ]`, where `P` is the 256 number permutation and `L` is the same
permutation **rotated by the seed** (`L[(s + k) mod 256] = P[k]`, repeated twice to 512 entries); the node to the right and above use
`a + 1`, `b + 1`. The layers add up weighted and divide by the sum of weights and by 255. The whole-number noise used by the rules is
`floor(100 v)` of the 32-bit float; the value a saved square keeps is a byte (section 7, R-erosion-reload).

Test by oracle against an independent implementation (`tests/oracle/erosion/noise_model.py`, `check_noise.py`; 32-bit float
emulated; the seeds, frequencies and weights are the oracle's table values, never typed):

| Place (cell, squares) | Squares | Noise float equal | Whole number equal | Chunks | Soil, moisture, minerals equal |
|---|---|---|---|---|---|
| all seven boxes (survey box, cells 77/62, 0/62, 77/0, 40/30, 60/50, 10/55) | 34,176 | **34,176** (worst difference 5e-10) | **34,176** | 544 | **544** |

Seven places include coordinates up to x = 19,791 and y = 15,951, so the reduction modulo 255 is exercised. No match failed, so no
parameter is left open for the stock map. A fourth noise (not used by anything seen) was not tested.

## 4. Season calendar and the client's clock (question 4)

**Calendar for any year (R-erosion-calendar, answered).** The date on which each season starts is **noise of the year**: from the
season noise (section 2), at the points `(64 + year, 64)` and `(64, 64 + year)` for the start and the end of winter and
`(128 + year, 128)` and `(128, 128 + year)` for summer. With `m_w` = `0.02 * -tempMin` (`0.05 * -tempMin` if `tempMin` < 0) and
`m_s` = `0.02 * tempMax` (`0.05 * tempMax` if `tempMax` < 0):
winter runs from 22 December minus `floor(40 + 40 m_w + 20 n_1)` days to 22 December plus `floor(40 + 40 m_w + 20 n_2)` days (the end
falls in the next year), summer from 22 June minus `floor(40 + 40 m_s + 20 n_3)` to 22 June plus `floor(40 + 40 m_s + 20 n_4)`;
before summer and after winter is spring, between summer and winter autumn (ids 1 spring, 2 summer, 4 autumn, 5 winter). `tempMin` /
`tempMax` are 0 / 25 at the default sandbox `Temperature` (3) and 7 / 29, 15 / 33, -5 / 20, -10 / 15 at 4, 5, 2, 1 (measured in the
dump header). Test: every date of 1970 to 2060 at all five `Temperature` settings (166,190 dates, 2,275 season starts): **all equal**
(`check_calendar.py`). The default table is `spec/data/erosion-calendar.tsv` (start date of spring, summer, autumn, winter per year, as the
season object is called with the game's day number, which is the date's day of month minus one for dates inside the month).

**Host time zone changes the day counts, not the dates (new, Q064).** The season day and the season length are computed from a
millisecond difference divided by a day with truncation, in the **machine's local time zone**. Across the local spring-forward change
the interval is one hour short and the count loses a day. Same dates, different counts:
Eastern (the oracle host): 1993 spring length 56, 57 dates in the run; UTC: 57; Central Europe: as Eastern; Sydney: autumn 63 and not 64.
Measured over 1970 to 2060 at `Temperature` 3: UTC differs from the host in all 91 years, Central Europe in 17, Sydney in all 91; the
boundary **dates** differ in none. Effect on pictures: the season day `s` and length `L` in erosion.md E3 move by one day for a few
months, which changes the block of the few squares whose number is within a day's share of the threshold. The default start (9 July 1993)
is 86 of 142 in all four zones, so the default survey is unaffected. Decision for the owner: keep the host zone (faithful) or count
calendar days (clean), a switch.

**The client's season clock (R-erosion-clock, answered).** The client's own season object keeps the date the client had **before the
server's time arrived** (the game clock default, 22 August of 2012): the oracle's calendar for 2012 gives summer starting 16 April
with length 139, and 22 August is day 128 of it, exactly the "128 of 139" the client reported in the `fresh-*` runs. In the runs that
read "86 of 142" the object had been updated. The pictures come from the **server's** season object (86 of 142 on 9 July 1993 on the
dedicated server, measured), so the client's reading is a display quirk and has no effect on what is drawn. Nothing for the engine to
reproduce, except that a single-process engine has one clock.

## 5. Growth after the start (question 5)

**Everything a square will ever grow is already in its record at the start.** The record of a natural square holds the category, the
kind, the first clock at which the plant shows (spawn time) and the last growth step (trees, bushes). The clock then selects the picture.
Measured rules (all tied to counts):

G1. A plain natural square (floor is its only object) draws, **in this order, stopping at the first success**, a tree, then a bush, then a
    plant. For a draw `r` and noise `e`: tree if `chance_tree(e) > 0` and `floor(r / 100 * 101) < chance_tree(e)`; else bush if
    `floor(r / 100 * 101) < chance_bush(e)`; else plant if `... < chance_plant(e)`. Chances are percent, from a smooth (cosine) ramp:
    trees 0 below `e` = 50 up to 90 at `e` = 99; bushes 0 below 45, rising to 20 at 60, falling to 0 at 90; plants 0 below 20, rising to 8 at
    50, falling to 0 at 80. Kind: the entry `floor(r / 100 * n)` of the soil class's list (lists in `.local/golden/erosion/rules.json`, to be
    frozen as `spec/data` after more samples); last step of a tree `1 + (e - 50) div 17` (e from 50), of a bush `e div 60`; spawn time of a
    tree `130 - e`, of a bush or plant `100 - e`. Result: **8,647 of 8,648** plain natural squares predicted exactly in 34,176 sampled
    squares (`check_spawn_model.py`); the one other square (2618, 14082) predicted a tree and the record is absent (not explained; check
    whether the square is inside a building).
G2. At clock `c` a growth with spawn time `s` and last step `M` is absent for `c < s`, and then shows the step
    `min(M, floor((c - s) / (60 / (M + 1))))`. Test: every tree and bush growth record at clocks 20, 45, 70, 100, 105, 110, 200 (box A) and
    110 and 160 (cell 40/30): **every record agrees**; cycles of 50 or 70 fail (15 to 43 wrong), so the 60 is identified
    (`check_growth_model.py`).
G3. **Growth ends at clock 105 in box A and at 110 everywhere sampled**: the dumps at 110, 125, 150, 160, 200 are identical (0 squares
    differ), and between clock 0 and 110 1,292 of 6,400 squares of the second box differ. By rule G1 and G2 the last possible change is at
    clock 106: the smallest tree chance above zero is at `e` = 54 (spawn 76, last step 1, step 1 at 76 + 30). The clock is not capped at 100
    in the game; it keeps counting, and the step of a growth is capped by its last step. At the default speed one clock unit is two days,
    so the growth is over 212 days after the erosion clock starts.
G4. Grass (generic category) steps at clock thirds (`floor(c / 20)`, capped at 2) as in erosion.md E5; street cracks have their own
    first appearance (116 records in box A, 1 crack on a square by clock 100). Plants have one step. Bush and tree pictures are the base
    picture of the kind and step in every season (the seasonal leaves are not objects of the square).
G5. **Not position-fixed (new, Q065):** the picture of a plant in spring or autumn is the next one of the kind's 8 pictures in a
    **running cycle** (round robin in the order the game places them), not a function of the position. Compare the April and October
    surveys with the dump: 38 and 28 squares differ, all of them plant pictures, and nothing else differs. In summer (one picture per
    kind) there is no such difference. A faithful engine can reproduce the cycle; exact squares are not defined there.

**Walls and the rest (R-erosion-walls, scoped, not measured).** Wall cracks, wall vines, flower beds and street cracks that live as
overlays on another object are **not visible in the sprite lists** of the client survey (they are attached pictures), and the
fresh-chunk dump cannot grow them: a square of a freshly loaded chunk has no neighbours (measured: the tile north and west of a square
are nil, the cell does not know the square), and the rules look at the neighbouring wall. Scope for the harness:

1. Extend the survey (or the world snapshot) to list each object's attached picture names. The `world_region` scenario already does for
   the map (`a` field); the client survey does not.
2. Run the stock client or a server with a connected player through the surveys at clocks 0, 50, 90, 105, 140 (sandbox `ErosionDays=1` and
   mod calls to the erosion timer, as the dump tool does) and count, per building wall, the cracks and vines by clock.
3. The spawn rules to confirm: both categories use the noise value as a gate (cracks below `e` 50, vines from `e` 50 on, percent 100), the
   draw picks the picture, vines have four growth steps and need the top square's vines to reach the last one. Source only.
This is a half day for a spec writer plus one client lock slot; it is independent of the rest and can follow the engine's first slice.

## 6. What is not position-fixed, and the solo question

- Static draw: the table is used on a dedicated server, on a connected client, and whenever Lua has called `useStaticErosionRand(true)`
  (the shipped trailer scenarios do). **Single player uses a per-square generator seeded from the world seed instead**, and each pick
  advances it, so the original's solo layout depends on the seed and on call order. Source only; no solo oracle run was made. Not
  chased: the project's rule is statistical parity where the original is random by draw order. **Recommendation:** the engine uses the
  static table in every mode (deterministic, testable, equal to the dedicated server). Record it as Q066 (candidate).
- Spring and autumn plant pictures: G5.
- Everything E12 of erosion.md lists (doors, loot, farm plants) is not erosion.

## 7. Recommendation, order of work, risks (question 6)

**Option 1, Track C by oracle-extracted tables and an independent noise (recommended).** Cost: small. All pieces measured above.

| Step | Who | What | Size |
|---|---|---|---|
| 1 | spec writer (this note is the start) | Freeze the tables: add `spec/data/erosion-*.tsv` (soil table, noise layers; the 90 by 90 table as an owner decision, section below), run ~30 more dumps (3,000 chunks, 15 minutes of server time) to confirm every soil list and every chance by measurement, write the rule text into `erosion.md` (rules of section 5) | 1 session |
| 2 | harness author | Harness `data_erosion` that compares the engine's per-square record (category, kind, spawn time, last step) and the sprite list at clocks 0, 45, 70, 105 against `.local/golden/erosion/*.jsonl`, plus the calendar test. Reuses `compare_client.py` for the client surveys | 1 session |
| 3 | implementer (Track C, spec only) | `pz-world` erosion module: draw table, noise, soil, lists, rules, calendar, growth | 2 to 3 sessions |
| 4 | spec writer, then implementer | Walls, flower beds and overlays (R-erosion-walls) after the first slice | 1 + 1 sessions |

**Who needs source access.** Only the spec writer, and only for the rules the oracle cannot show yet: the street, wall and flower bed
categories, the sheet layout of each kind's pictures by stage and season, bloom windows. Each is then confirmed by dump (as everything
here was). The implementer reads specs, the tables and the goldens. No Track P crate is needed. If the owner prefers speed over
cleanliness, **Option 3 (Track P `pz-erosion`, origin ported)** is a translation of about 2,500 lines of categories plus the 8,100 line
table; its risk is that the table and the lists are the original's expression and the crate must be replaced or cleared before any
release. Option 2 (Track C by an independent noise but without extracted tables) does not exist: the table has no formula.

**Decision for the owner (data policy).** The 90 by 90 table is 8,100 numbers read from the original's code. It is the same kind of
fact as `spec/data/perks.tsv`, but ten times larger and with no generating rule. Options: keep it in `.local` and generate `spec/data`
from it on demand (the implementer reads class B outputs from `.local/golden/`, which is allowed), or commit it like the other measured
tables. It is not committed by this note.

**Risks.**
1. **Solo mode** differs in the original (section 6); the exact target is the server mode. Low cost to decide now.
2. **Time zone** (section 4) changes the day counts by up to one; a switch or a fixed zone.
3. **Save and load** (R-erosion-reload, source only): a saved square keeps its noise and draw number as bytes; after loading, the whole
   number noise can be one lower (68 becomes 67 for a noise of 0.68) and the magic number moves by up to 0.004, so a square near a threshold
   can show another season picture or step after a reload. The growth records (kind, spawn time, last step) are saved as numbers and
   do not change. Needs an oracle run with a save and load of a server; not done.
4. **Spring and autumn plant pictures** are cyclic (G5).
5. **Rare combinations**: the lists were fitted from 34,176 squares and agree with the model on 8,647 of 8,648; soil classes 0, 3, 6 and 9
   are 1.3 percent of chunks each and have few samples (none of 0 and 9 in the dumps, so their lists are not oracle-confirmed yet).
   Step 1 closes this by sampling chunks of those classes (the model finds them without the oracle).
6. **Mod maps and changed `erosion.ini`**: the engine must read the file when present (seeds, tick unit, season settings); the tables
   then still apply, the noise follows the seeds.

## 8. Evidence index

Tools (new): `tests/oracle/erosion/run_probe.py`, `dump_region.py`, `dump_calendar.py`, `compare_client.py`, `noise_model.py`,
`check_noise.py`, `check_calendar.py`, `check_spawn_model.py`, `check_growth_model.py`, `analyze_growth.py`, `fit_lists.py`,
`soil_census.py`, probes under `tests/oracle/erosion/probes/`. Goldens under `.local/golden/erosion/` (not committed): `tables.jsonl`,
`a_default`, `b_default`, `a_m1/m4/m7/m10`, `far_*`, `mid_*`, `g_c*`, `m_c*`, `cal_t1` to `cal_t5`, `cal_t3_UTC`, `cal_t3_Europe_Berlin`,
`cal_t3_Australia_Sydney`, `soil_census.json`, `rules.json`, `draw-table-90x90.tsv`.

| Claim | Evidence |
|---|---|
| Server dump equals the client survey | `compare_client.py a_default ero-e0 r_ero_a`: 3,215 of 3,249; `b_default ero-e0 r_ero_b`: 3,249 of 3,249; January 3,211, April 3,176, July 3,210, October 3,187 (differences: E12 and spring and autumn plant pictures) |
| Draw rule and table | 34,176 of 34,176 squares |
| Noise, soil | 34,176 and 544 of 544 |
| Calendar | 166,190 dates, 2,275 season starts, 91 years x 5 settings |
| New-growth decision | 8,647 of 8,648 |
| Growth step by clock | all records at 9 clocks; cycle 60 identified |
| Growth end | clocks 110 to 200 identical in two boxes |
| Time zone | `cal_t3` against `cal_t3_UTC`, `_Europe_Berlin`, `_Australia_Sydney` |

## Lua-visible API

`getErosion()`; on it `getEtick()`, `getSeasons()`, `getConfig()`, `mainTimer()`; on the seasons `getSeason()`, `getSeasonDay()`,
`getSeasonDays()`, `getSeasonStrength()`, `clone()`, `setDay(day, month, year)`, `getLat()`, `getTempMax()`, `getTempMin()`,
`getSeasonLag()`, `getSeedA()`, `getSeedB()`, `getSeedC()`; `ErosionMain.LoadGridsquare(square)`; `square:getErosionData()` (class not
exposed); `useStaticErosionRand(boolean)`; `getNumClassFields(o)`, `getClassField(o, i)`, `getClassFieldVal(o, field)` (debug mode only);
`IsoChunk.new(cell)`, `chunk:LoadChunk(wx, wy, nil)`, `square:RecalcProperties()`. Sandbox options `ErosionDays`, `ErosionSpeed`,
`TimeSinceApo`, `Temperature`, `StartMonth`, `StartDay`.

## Harness

Scenarios above; harness name for the engine side: `data_erosion` (to be written, step 2). Oracle side:
`python3 tests/oracle/erosion/dump_region.py NAME X0 X1 Y0 Y1`, then the `check_*` scripts. Machine: client lock not needed (server only).
