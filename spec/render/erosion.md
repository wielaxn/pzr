# Erosion: how the stock world dresses its vegetation (the state of a freshly started world)

Ledger ids: render.erosion.start.001, render.erosion.season.001, render.erosion.growth.001
Tier: exact for the replacement mapping (every rule below reproduces all squares of the oracle surveys); statistical for the
per-square draws (plant kind, bush kind, tree kind, season split) because the original fixes them by position from tables
the oracle cannot read (open question R-erosion-table); growth after the start is measured at one point only
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)

**Update 2026-11-04 (spec writer): the per-square numbers are now exact.** The position-fixed numbers (draw table, noise, soil class), the
choice lists, the growth chances, the new-growth decision, the growth steps, the season split, the bloom windows and the plant picture
cycle are specified exactly in [spec/data/erosion.md](../data/erosion.md) and verified square by square (about 150,000 squares of
oracle dumps). Wherever this file says "statistical", "source only" or "not measured" for those items (E3 magic number, E6 kinds, E7 and
E8 kinds and steps, E10 chances, the season calendar of other years) that spec is the later and exact one; the rules below remain correct
as the description of the start state. Corrections: E6 winter and the split days give an object with an empty picture name, not "no object"
(the object exists, named after the plant, and draws nothing); seasonal leaves and flowers of bushes and trees are attached pictures
(the survey listed objects only), also given in the exact spec.

## Behaviour

The map files place plain vegetation: grass overlays (`blends_grassoverlays_01_N`), ground cover
(`vegetation_groundcover_01_N`), foliage (`vegetation_foliage_01_N`), tree stand-ins (`vegetation_trees_01_N`), and
some finished bushes and trees. The running game does not show these sprites. A system called erosion replaces each of
them, when its chunk is loaded, by an object of its own whose picture depends on the date (season), on the erosion clock
and on numbers fixed by the square's position. That is why the first renderer's frames show other grass, other bushes, no
flowers and no trees where the stock frames show them (question R-erosion of the first renderer; the open tile deferral
L4 of `spec/data/tile-definitions.md`, the 90 sprite names the start looks up that no file defines, are the snow and
roof pictures of the same system). This spec gives the visible outcome on a world that has just started, the dependence
on the date and on the erosion clock as far as the oracle shows it, and what is not known. It does not cover what erosion
does to buildings (wall cracks, vines, street cracks, flower beds appear only after the clock has run: R-erosion-walls).
Provenance: `spec/PROVENANCE.md`, entry `spec/render/erosion.md`.

## Inputs

- The square's objects as the map files place them (`spec/data/map-files.md`): the sprite names, and for grass the floor
  sprite under the overlay.
- The **erosion clock** `eTicks`, an integer 0 to 100 (more is allowed, the growth stops at 100). A default start has
  `eTicks` = 0 (sandbox `TimeSinceApo` 1, `ErosionDays` 0, `ErosionSpeed` 4). With the sandbox option `TimeSinceApo` = 7 it
  starts at 90; with `ErosionDays` = -1 it stays 0. Source: oracle (the client reports the clock: 0 in the default runs,
  90 with TimeSinceApo 7, 0 with ErosionDays -1); the formula for other values (days since the apocalypse
  `30 (TimeSinceApo - 1)`, divided by 200 days at the default speed, times 100) is source only and matches the one point.
- The **date**: the game's year, month and day, from which a season is taken (E3).
- A per-square number m in 0 to 1 ("magic"), a per-chunk soil class and a per-square noise value e in 0 to 100. All three
  are fixed by position (and by fixed seeds of the game's own data), **not by the world seed**: two worlds started with
  seeds `pzr` and `other` have the same erosion survey (29 squares differ among 3,249, all of them doors, curtains, farm plants
  and loot, none vegetation; rend ero-e0 against ero-e4). The numbers themselves are not read by the oracle; only their effect.

## Outputs

For each square on level 0, its object list after erosion: the replaced sprite names in the same list place as the map's.

## Rules

**Which squares**

E1. Only squares on level 0 with an exterior floor are changed (the replaced objects are always on natural ground,
    `blends_natural_01_N`, or on the stone and street floors the map gives them). Objects on levels above 0 and interior
    objects are left alone. A square's replaced object keeps its place in the list (the list lengths of all 3,249 squares
    of each survey are equal to the map's, except for squares where the stock world holds other content, E12). Source:
    oracle (ero-e0, `check_erosion.py ero-e0 r_ero_a` and `r_ero_b`).

**Grass overlays (`blends_grassoverlays_01_N`)**

E2. A grass overlay number N takes a column c and a growth step k from its number, then becomes the picture
    `e_newgrass_1_K` with `K = 24 b + 8 j + c`:
    - O = N for N from 0 to 21, `N - 22` for N from 22 to 45, `N - 48` for N from 48 to 69; c = O mod 8, k = O div 8
      (k = 0 grown, 1 half grown, 2 young: the picture's growth step);
    - the overlay has an erosion picture only if c is at most 5 (columns 6 and 7 do not exist); an overlay without one
      keeps its sprite name (82 of 566 overlays in the survey around 10690, 9377; 41 of 955 around 10657, 9300);
    - at `eTicks` 0 a grown overlay (k = 0) stays grown, j = 0; a half grown or young one (k = 1 or 2) becomes the young
      picture, j = 2. With the clock higher the growth step follows E5;
    - the block b is the season picture set of E3 (0 spring, 1 early summer, 2 late summer, 3 autumn, 4 winter).
    Source: oracle. All 484 overlays with a picture around 10690, 9377 and all 914 around 10657, 9300 follow this (the
    column and the growth step `K mod 24` equal the rule in 484 of 484 and 914 of 914; the block is E3). The overlay
    numbers 22 to 45 and 48 to 69 are only found on the darker natural floors (E3 lower limit: 177 of 177 on row 4 floors
    are block 2 in July, 41 of 41 on row 6 floors block 3; around 10657, 9300 100 of 100 and 36 of 36).
E3. **Season picture set of a grass square.** The block b of E2 is the season of the day, 0 spring, 1 early summer, 2 late
    summer, 3 autumn, 4 winter, adjusted per square. Let `s` be the day number inside the season and `L` the season's
    length in days (calendar below) and m the square's number:
    - winter (id 5): always block 4;
    - spring (1): block 0 if `s >= L m`, else block 4 (the winter picture of the days before);
    - early summer (2): block 2 if `s >= (L / 2)(1 + m)`; block 0 if `s < (L / 2) m`; else block 1;
    - autumn (4): block 4 if `s >= (L / 2)(1 + m)`; block 2 if `s < (L / 2) m`; else block 3.
    Then the floor under the overlay sets a lower limit: a floor `blends_natural_01_N` whose number has row N div 8 equal 4 and
    column N mod 8 equal 0 or at least 5 gives at least block 2, row 6 (same columns) gives at least block 3.
    The shares are the oracle's (grass squares of the survey around 10690, 9377, "floor type 1/2/3" = no limit, row 4, row 6):

    | Start date (game month, day) | Season, s of L | Floor type 1 | Floor type 2 | Floor type 3 |
    |---|---|---|---|---|
    | January 9 | winter 64 of 102 | b4 266 | b4 177 | b4 41 |
    | April 9 | spring 51 of 56 | b0 247, b4 19 | b2 167, b4 10 | b3 38, b4 3 |
    | July 9 (default) | early summer 86 of 142 | b1 208, b2 58 | b2 177 | b3 41 |
    | October 9 | autumn 36 of 64 | b3 231, b4 35 | b3 150, b4 27 | b3 39, b4 2 |

    In July the late-summer share of floor type 1 is 58 of 266 = 21.8 percent against 21 percent expected for m uniform
    (the rule gives m <= 0.21); in April 19 of 266 = 7.1 percent against 9 percent (m > 0.91); in October 35 of 266 =
    13.2 percent against 12.5 percent (m <= 0.125). Source: oracle (runs ero-m1, ero-m4, ero-m7, ero-m10, ero-e1 to ero-e3);
    the form of the rule is from class E and is confirmed by these shares and by the exact block of every floor-type 2 and 3
    square (177 of 177 and 41 of 41 in July). m is not observable per square (R-erosion-table).
    **Season calendar of year 1993** (game month 0 to 11 and the game's day number, which is the date's day minus one; the
    start of a default world is month 6, day 8; read from the game's own season object for every day of the year, runs
    ero-m*, the same table from a copy of the object and from the live one): winter (id 5) from day 1 of January (102 days long,
    started in the year before) to month 1 day 14; spring (1) from month 1 day 15, 56 days; early summer (2) from month 3 day 13,
    142 days (ending the day before month 8 day 2; the calendar reports one id, 2, for the whole period; late summer is the second half of
    the split of E3); autumn (4) from month 8 day 2, 64 days; winter (5) from month 10 day 5, 95 days. Other years have other
    boundaries (the lengths are noise of the year): not specified, question R-erosion-calendar.
E4. In January (winter) every grass square is block 4, whatever its floor (484 of 484, run ero-m1).
E5. **Growth of grass with the clock.** The growth step j follows `floor(eTicks / 20)` (0 young, 1 half grown, 2 grown)
    capped at 2, and a square whose picture was already grown stays grown. At `eTicks` 90 all 484 overlays of the survey are
    grown (j = 0 in the sheet layout: 484 of 484), at 0 only the grown ones. Source: oracle at 0 and 90; the step 20 is
    source only.

**Ground cover (`vegetation_groundcover_01_N`)**

E6. A ground cover sprite (the survey has numbers 18 to 23: 55 squares around 10690, 9377 and 48 around 10657, 9300) is
    removed and a plant of one of 24 kinds is shown in its place: for 18 to 23 a kind drawn from all 24 (uniform
    within what 103 squares show: the three summer sheets 16 to 31, 32 to 47 and 48 to 63, that is kinds 0 to 7, 8 to 15 and
    16 to 23, occur 35, 35 and 33 times; the number 16 or 17 would always give the kind 21 "Wild Blue Phlox", source only,
    no such square in the surveys). Its picture `d_plants_1_P`
    depends on the season of E3 (the rule for the block is the same, with the pictures of the plant table):
    - spring (E3 block 0 or, in October, autumn): one of the pictures 0 to 7 (spring) or 8 to 15 (autumn);
    - early summer: the plant's own summer picture, 16 + k for kinds 0 to 7, 24 + k for kinds 8 to 15, 32 + k for kinds 16 to 23
      (k the kind number); with a flower the picture is 8 higher; **no square showed a flower on July 9** (0 of 103);
    - winter, and the split days of the season before spring and after autumn: **an object with an empty picture name** (nothing is drawn; the
      survey listed objects with pictures only): all 55 in January, 8 of 55 in October, 3 of 55 in April.
    Existing plant sprites of the map (`d_plants_1_N`, none in the surveys) keep their kind, N mod 8 (+8 from 32, +16 from 48).
    Source: oracle (runs ero-m1, ero-m4, ero-m7, ero-m10); kinds and the 24-plant table are source only.
    At July 9 around 10690, 9377: 21, 20 and 14 squares of the three sheets.

**Bushes**

E7. A `vegetation_foliage_01_N` sprite (the survey has N from 8 to 14) becomes a bush `f_bushes_1_M`: one of 16 kinds
    chosen from a short list that depends on the chunk's soil class; its growth step is 1 where the square's noise value
    is 60 or more (source only) and 0 otherwise (192 of 236 squares step 0 = 81 percent, 44 step 1), and `M` is the kind's number
    (0 to 7) plus 8 for step 1. The 236 squares of the two surveys: kind numbers 0 to 7 and 8 to 15 occur with the
    counts M = 0:3, 1:28, 2:7, 4:68, 5:8, 6:28, 7:50, 8:1, 9:5, 10:1, 12:16, 13:4, 14:9, 15:8, none with M = 3 or 11.
    A finished bush of the map (`f_bushes_1_N`, 8 and 37 squares) is re-dressed by its own number: kind `N mod 16`, growth
    step 1: the picture is `f_bushes_1_(8 + (N mod 16) mod 8)`: 65 becomes 9, 66 becomes 10, 67 becomes 11, 70 becomes 14, 98
    becomes 10, 100 becomes 12, 103 becomes 15, 109 becomes 13 (45 of 45). In every season and in January the picture
    is the base one (sheet 0 to 15, 198 of 198): the seasonal leaves are not objects of the square's list.
    Source: oracle (ero-e0, ero-m7). The soil lists and the noise are source only (R-erosion-table).

**Trees**

E8. A `vegetation_trees_01_N` sprite (N 8 to 11: 361 squares in the 3,249 around 10657, 9300, none around 10690, 9377) is
    replaced by a tree of a kind chosen from the chunk's soil class: American Holly 105 (29 percent), Canadian Hemlock 101 (28),
    Virginia Pine 60 (17), Yellowwood 57 (16), Dogwood 19 (5), Redmaple 16 (4), American Linden 3 (1); the picture is
    `e_<kind>_1_2` or `e_<kind>_1_3` (the growth step: 3 where the square's noise value is 51 or more: 196 of 361 (54 percent),
    else 2: 165). The number N of the map sprite does not matter (the split between 2 and 3 is 44:48, 43:43, 51:50, 27:55 for N = 8
    to 11). The picture does not change with the month (all 361 are step 2 or 3 in January, April, July and October).
    Finished trees of the map (`e_<kind>_1_N`, ordinary) and the plain jumbo trees (`e_<kind>JUMBO_1_1`, 4 squares) keep their
    picture; the large jumbo pictures `e_<kind>JUMBOXXL_1_3` and `e_<kind>JUMBOXL_1_3` are changed to `..._0` and keep their
    kind (all 9 XXL and 2 XL squares of the surveys around 10690, 9377 and 10657, 9300). Source: oracle (ero-e0
    to ero-e3, ero-e5). The kinds are drawn from lists by soil class (source only).

**Not changed at the start, and growth**

E9. At `eTicks` 0 no new vegetation appears: only the objects of the map are replaced (E2 to E8). The count of squares and the
    object families are those of the map.
E10. With a later clock (`eTicks` 90, sandbox `TimeSinceApo` 7, ero-e5) new objects appear on 133 of 913 squares (14.6 percent) whose
    only object is a natural floor, and on 5 of 841 street squares: 50 bushes, 45 American Holly, 9 Canadian Hemlock, 6 Virginia
    Pine, 2 Redmaple, 29 plants and 1 street crack (the other new objects of that run, loot, trash, broken glass, are not erosion). The chance per square depends on
    its noise value e (bushes for e between 45 and 90, plants between 20 and 80, trees: not measured), a position number and the
    soil (source only). A new plant or bush appears when the clock reaches `100 - e`. Not measured otherwise.
E11. Season and clock are independent of the weather and of the world seed (E: Inputs).

**The 90 undefined sprite names of `spec/data/tile-definitions.md` L4**

E13. At start the erosion system's snow layer looks up the roof snow pictures `e_roof_snow_30_1_n` for the 89 numbers n = 8 r + c with
    r from 0 to 14, c from 0 to 5, except n = 100, and one name with its digits swapped, `e_roof_snow_1_30_100`, which stands where
    n = 100 would be: 90 names. No texture pack holds them; each lookup adds an empty sprite (id 20000000, no properties). They draw
    nothing at the start (no snow on the default world: the oracle surveys show no `e_roof_snow` object anywhere). The deferral L4 is
    closed by this list. Source: golden tiles dump (20261103T155103Z-66f669, the 90 names with id 20000000 other than the missing-tile
    name); that the lookups come from the snow layer is source only.

**Other differences between the stock client and the map that are not erosion (listed so they are not chased)**

E12. Around 10690, 9377: the doors of some houses show their open or closed picture (`fixtures_doors_01_N` plus 2), curtains
    other pictures, some farm plants and one `vegetation_indoor` another picture; some squares hold `WorldInventoryItem` objects
    (loot) the map dump does not; a wooden structure (floors, `walls_exterior_wooden_01_25`, a door) stands at 10693 to 10698, 9351
    and 10694 to 10698, 9378 where the map has street (R-extrabuilding, unexplained); four garden plants are the dead picture.
    These vary a little between runs (29 squares differ between two default runs). Source: oracle.

## Quirks

None registered. One oddity to know: the clock the client's season object reports at the time of the screenshot differs between
runs of the same default world (season day 128 of 139 in three runs, 86 of 142 in two); the pictures match 86 of 142 in every
run (question R-erosion-clock).

## Ranges and edge cases

- Chunks loaded later in a running world are dressed with the clock and date of that moment.
- A square with no floor object is skipped.
- A square whose list holds more than one grass overlay: every overlay is replaced (not measured; none in the surveys).
- Upper levels: no erosion (E1), roof and wall vegetation are not covered.
- Saving and loading: the erosion state of a square is saved with it; a saved world is not re-dressed at load except by the
  clock (not measured).

## Randomness

Per square, fixed by position, not by the world seed. The distributions the oracle shows are in E2 to E8; reproducing the
exact squares needs the original's position tables (R-erosion-table); statistical parity compares the shares per
survey with 5 sigma limits.

## Lua-visible API

`getErosion()` (returns the erosion main object), its `getEtick()` (the clock), `getSeasons()` and on that `getSeason()`,
`getSeasonDay()`, `getSeasonDays()`, `getSeasonStrength()`, `getDayMeanTemperature()`, `setDay(day, month, year)`, `clone()`;
`useStaticErosionRand(boolean)`; `getGameTime():getYear()`, `getMonth()`, `getDay()`; sandbox options `TimeSinceApo`,
`ErosionSpeed`, `ErosionDays`, `StartMonth`, `StartDay`.

## Harness

Our renderer's version (or the world loader): produce, for the surveys around 10690, 9377 and 10657, 9300 (box of 57 by 57
squares on level 0), the object lists of the default world and compare with `tests/oracle/render/check_erosion.py`:
1. the replacement mapping E2, E6, E7, E8 exactly for every square (grass column and step 484 of 484 and 914 of 914, finished bushes
   45 of 45, trees: family and step in {2, 3}, ground cover: sheet and none);
2. the shares of E3 (grass block per floor type), E7 (step 0 or 1), E8 (kinds and step) and E6 within 5 sigma of the oracle's counts
   (binomial);
3. the months of the table in E3 with the start month set;
4. the sandbox `TimeSinceApo` 7 survey for E5 and E10 (new objects on 16 percent of plain natural squares, within 5 sigma).
