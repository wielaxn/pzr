# Zombie population: how many, where, which, and when they appear

Ledger ids: sim.population.spawn.001, sim.population.outfits.001 (`spec/ledger/backlog.tsv`); sim.population.respawn.001, sim.population.virtual.001, sim.population.events.001 (`spec/ledger/gameplay.tsv`, moved 2026-11-05)          Tier: statistical
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/zombie-population.md". Companions: [oracle-capabilities](oracle-capabilities.md), [scenario-format](scenario-format.md), [data/map-files](../data/map-files.md) (the stored
intensity of a chunk and the noise mask, Z1 to Z3), [simulation-ownership](../protocol/simulation-ownership.md) (zombies are created by the server and simulated by the owner's client),
`docs/design/native-subsystems.md` (the population manager is a closed native library; its calls run on the server's main thread).

## Behaviour

A world is full of zombies before anyone looks at it. The server's population manager keeps them as records (a position, an outfit, a few flags) for places nobody can see, and turns the
records of a chunk into real zombies when a player's loaded area covers that chunk, and back into records when it stops covering it. This spec says how many real zombies appear in a loaded
area, in which chunks, of what kind, and how the sandbox options move those numbers. The library's inner rules are not readable (rule: never disassemble it), so everything here is measured
from the real zombies the server lists (the cell's zombie list, read in a server script) next to the stored intensity of every loaded chunk, over many places and settings. Indoor zombies are
created by the Java side (rooms of buildings); the numbers below include them and give them their own row.

The second pass (rules P12 to P22, 2026-11-05) adds time: what a record keeps when its area is left and loaded again (position, outfit, not health), what redistribution and respawn do to areas nobody sees, how the population of a new place depends on the world day, and how many players matter. Zombies of an area nobody sees can only be observed by going back: every statement about records is a comparison of two censuses of the same area.

## Inputs

World seed text (decides the noise mask, so which chunks have intensity: [map-files](../data/map-files.md) Z3), the stored intensity (0 to 10) of each chunk, the sandbox options `Zombies`,
`Distribution`, `ZombieVoronoiNoise`, `ZombieConfig.PopulationMultiplier` (default 0.65), `PopulationStartMultiplier` (1), `PopulationPeakMultiplier` (1.5), `PopulationPeakDay` (28),
`RespawnHours` (0), `RespawnUnseenHours` (0), `RespawnMultiplier` (0), `RedistributeHours` (12), `FollowSoundDistance` (100), `RallyGroupSize` (20) and the rally options, the
`ZombieLore` options (what a zombie is like, see [zombie-behaviour](zombie-behaviour.md)), the places loaded by connected players, and the world clock.
The oracle server used a world seed `pzr` for all runs unless said otherwise, the Muldraugh map, and one protocol bot as the player (the bot asks for 169 chunks; the server loaded 256 to 576
chunks around it, 384 in the town, growing in the first seconds).

### Time in the oracle (how P12 to P22 were measured)

The server clock can run fast: setting the day length of the running clock to 1 minute (a script call) makes 1 game hour pass in 2.5 s of wall time (measured: 3.6 game hours in 9 s at 10 server updates a second; `PC_clock`), and setting it back to 90 minutes makes the bot's walk of 300 tiles at 8 tiles
per second cost 0.2 game hours. A trip is therefore: census, walk away (300 tiles east or more, which unloads the old area completely: the loaded area is up to 192 by 128 tiles), run the clock fast for the wanted hours, walk back at the normal day length, census 1 to 3 s after arrival and again 7 s later (no change in the second one in
any run). "Unseen hours" are the hours between the last census of the area and the arrival (the 0.2-hour walks included). The world clock can also be set before the first player joins (nights survived), which fixes the world day at which the first area is created (P19). The server listing (the cell's zombie list) names every zombie of every loaded area of every player.

## Outputs

The real zombies of the loaded area: position, outfit name, sex, flags (sitting against a wall, crawler, fake dead, skeleton), speed type, health, whether the square is in a room.

## Rules

Counts below come from 72 census-type runs of the stock server (`.local/golden/zombies/`, labels `A_`, `B_`, `H_`, `R_`, `M_`, `T_`), each a fresh world started at a chosen spawn square, a census
10 s after the bot's chunks arrived. A census lists every loaded chunk and every zombie. Tables: `python3 tests/oracle/zombies/pop_table.py 'B_*'`; checker
`python3 tests/oracle/sim/check_population.py`.

- **P1 Outdoor zombies live in chunks with a stored intensity above zero.** With `Distribution` 1 (the default, "Urban focused"), 7 of 368 outdoor zombies in the six stock runs in the
  town stood in a chunk with intensity 0 (3 of them in one tight group at one spot, 1 sitting by a wall at the chunk's edge). Intensity zero chunks, which are 70 percent of the loaded area in the town and 90 to 100 percent in the country, hold indoor zombies only.
  Places with no non-zero chunk had no zombie at all (8 runs with 256 to 576 loaded chunks and intensity sum 0: 0 zombies, except 3 in one run).
- **P2 A chunk with intensity above zero holds 0, 1 or rarely 2 outdoor zombies at the stock options.** Over 1,134 such chunks in 12 stock-option runs (5 places; `A_6600_5400`, `A_6600_9000`, `B_base_1..3`, `H_10500_9700`, `H_10880_9600`, `H_14576_4960`, `R_base_1..3`, `T_cell`) the counts per chunk were 0: 536, 1: 586, 2: 12 (mean
  0.54), not a Poisson spread (which would give 660, 355, 96, 17 ...): the counts are nearly "one zombie with probability about one half". The chance of at least one depends on the stored value:
  value 1: 0.67 (326 chunks), value 2: 0.47 (700 chunks), value 3: 0.44 (108 chunks). Per run the mean over the run's non-zero chunks was 0.52, 0.69, 0.43, 0.50, 0.60, 0.54, 0.60, 0.61, 0.58, 0.52, 0.50, 0.57 (mean 0.555, standard deviation 0.068, runs with
  23 to 170 non-zero chunks), which is what independent chunks with that chance would give (about 0.05 to 0.1 by run size). So the expected number of outdoor zombies in a loaded area is
  **about 0.55 times the number of its non-zero chunks** at the stock options, with a spread of about the square root of that number; the totals of one place (the town, 115 non-zero chunks) seen in 6 fresh worlds were 51, 69, 81, 75, 63, 57 (mean 66, sd 11),
  about the 8 that independent chunks give plus a little (the extra width is **measured, its cause is not**). Intensity values above 3 never occurred in the loaded places (the stock map has them up to 10; the noise mask and the map's content kept them out of the runs).
- **P3 The option `Zombies` is an on/off switch for the outdoor population in this build; its levels 1 to 5 did not move the count.** `Zombies` 6 ("None"): 0 zombies in 384 loaded chunks with
  intensity sum 211 (outdoor and indoor). `Zombies` 1, 2, 3, 5 in the same place gave 82, 68, 56, 71 in the first run each; with replicates the totals were: stock 66 (sd 11, n 6: 51, 69, 81, 75, 63, 57), option 1: 72 (sd 9, n 4: 82, 77, 67, 63), option 5: 69 (sd 4, n 4: 71, 63, 73, 69): the differences (+6 and +3, standard error 6 and 5) are inside 3 standard errors, so
  **no effect** is measured for the levels 1 to 5 (`check_population.py` P3). The Java side still reads the option for rooms (how many zombies a room gets) and corpses, so indoor numbers may move: 9, 6, 1, 12 indoor zombies for options 1, 2, 3, 5 against 1, 8, 11 for the stock (no trend).
- **P4 `Distribution` 2 ("Uniform") puts zombies in every chunk, intensity or not.** 72 and 73 zombies in 384 loaded chunks in the town, of which 46 and 47 in the 269 chunks of intensity 0: 0.17 and 0.18 per chunk
  everywhere (counts per chunk 0: 318, 1: 65, 2: 1 and 0: 319, 1: 62, 2: 3). The total in the loaded area is about the same as with Distribution 1 in this place (72 against 70).
- **P5 The multipliers change the outdoor count, not linearly.** Outdoor zombies per non-zero chunk in the town (115 non-zero chunks, three fresh worlds per setting unless noted; stock 0.555 above):

  | Option and value | Totals | Outdoor per non-zero chunk | Against stock |
  |---|---|---|---|
  | `PopulationMultiplier` 0 | 8 (n 1; all indoors) | 0.00 | none |
  | 0.3 | 82, 65, 64 | 0.60, 0.54, 0.55 | same as stock |
  | 0.65 (stock) | 51 to 81 (6 runs) | 0.555 | 1 |
  | 1.3 | 204, 212, 206 | 1.71, 1.74, 1.71 | 3.1 times |
  | `PopulationStartMultiplier` 0 | 10 (n 1; all but 2 indoors) | 0.00 | none |
  | 0.5 | 53, 38, 39 | 0.36, 0.29, 0.27 | 0.55 times |
  | 1 (stock) | | 0.555 | 1 |
  | 2 | 150, 120, 143 | 1.23, 1.02, 1.11 | 2.0 times |
  | `PopulationPeakMultiplier` 0 | 58, 76 | 0.48, 0.63 | same |
  | 3 | 79, 61 | 0.57, 0.51 | same |

  So at day 0 the peak multiplier has no effect (the peak day is 28), the start multiplier acts roughly in proportion from 0.5 to 2, and the population multiplier does nothing between 0.3 and 0.65 and then rises steeply (3.1 times at twice the stock). A 0 in either multiplier removes the outdoor population (the way the sim runner removes zombies, oracle-capabilities L8)
  but not the indoor one. At high settings the counts per chunk rise to 2 to 4 (1.3: 0:13 1:22 2:66 3:13 4:1) and at low start values become clumped (0.5: 86 empty chunks, 18 with 1, 10 with 2, 1 with 3). **The formula that joins the three multipliers is not identified** (QUESTIONS sim.pop.totals.001); the table is the specification for these values.
- **P6 About 8 percent of the zombies are indoors, whatever the outdoor multipliers.** 70 of 887 zombies (23 stock-option runs) stood on a room square (0 to 17 per run: 1, 8, 11, 5, 0, 12, 9, 6 ...); with both population multipliers 0 there were still 5 and 8, mostly with outfits that
  belong to the place (Evacuee 15, Naked 8, InmateEscaped 6, Bandit_Early 6, Police 4, SportsFan 3 among the 70) and not the generic ones (13 Generic of 70). Indoor zombies are
  independent of the intensity of the chunk they are in (they stood in intensity-0 chunks).
- **P7 What an outdoor zombie is like at the stock options** (887 zombies): 52 percent female (465); 10.3 percent sit against a wall (91; no other zombie does); 0 crawlers, 0 fake-dead, 0 skeletons;
  all on level 0 but two (2 on level 1); speed type 2 (fast shambler) 439 and 3 (shambler) 448, never 1 (sprinter): `ZombieLore.Speed` stock is 4 = "Random", and "random" is an even split of the
  two shambler kinds, sprinters only by `SprinterPercentage` (0). Health 0.6 to 3.7, uniform-looking (the toughness option, [zombie-behaviour](zombie-behaviour.md) B3). Outfit: Generic01 to Generic05 125 to 148
  each (together 670, 76 percent), Generic_Skirt 44 (5 percent), then Evacuee 17, Young 15, DressLong 13, DressNormal 11, DressShort 11, Student 8, OfficeWorker 8, Retiree 8, Naked 8, InmateEscaped 6, Police 5, Varsity 5, Swimmer 5,
  Farmer 5, Cyclist 4 ... The zone under the zombie was the town zone for 370 of the first 400. The outfit mix per zone definition (75 entries in the shipped `ZombiesZoneDefinition` data) is the input of the
  outfit choice; the generic outfits are the default entry's share. Only the "TownZone" mix was exercised; other zone types are open (QUESTIONS sim.pop.zonemix.001).
- **P8 Records become real zombies when their chunk is loaded, and become records again when it is unloaded; a standing zombie comes back where it was.** Run `W_walk`: the bot stood, walked 120 tiles east at 8 tiles per second (no speed-check count), waited, and
  walked back; a census every 6 s. The loaded area changed between 384 and 256 chunks as the bot moved; the number of real zombies followed it (66, 61, 80, 52, 52 going out and far; 80, 66, 66, 66, 66 coming back). Of the 66 zombies at the start, the 33 in chunks that stayed
  loaded at the far point were all still there (33 of 33, same positions to 0.1 tiles); of the 33 in chunks that were unloaded, 30 were back at the same position (to 0.1) after the return, 3 were not (3 other positions appeared) — so a standing zombie is saved as a record
  and restored in place, with a small share (3 of 33) moved or replaced. One run at the start: 64 real zombies 0.3 s after the bot was in the world, then 64 again 8.5 s and 17.3 s later (no further spawning while the area stays loaded). Where the server
  loaded further chunks in the meantime (169 asked, 384 present at 10 s) the count of the larger area is what the tables show.
- **P9 Source facts that the census matches (class E read; the native part is not readable).** The Java side hands the library the options, the loaded areas, the chunk loads and the
  real zombies every few seconds; the library answers with records to turn real. A real zombie in a chunk that stops being loaded is made a record again (a zombie that is walking toward a place
  keeps its destination), a zombie in a room or on another level is made a record standing still. Both are source only and not exercised here, except by W_walk below.

- **P10 A horde called with `createHordeFromTo` appears whole at the edge of the loaded area and then stands.** Run `HORDE_30` (population multipliers 0, so only the horde exists): the call asked for 30 zombies from 150 tiles east of the bot to the bot's square. A census 11.3 s later saw none; the census at 21.8 s saw all 30
  (30 of 30), at x = 10750.8 to 10751.0 and y within 1.8 tiles of the row of the call (the east edge of the loaded area was 110 tiles from the bot), eleven outfits, both shambler kinds, none with an owner (they were 110 tiles from the bot: simulation-ownership Z3). They did not move in the next 230 s (24 censuses, largest displacement 0.000). So the
  count of a horde is exact (30 asked, 30 real), the entry is at the border of the loaded area on the horde's line, and it takes between 11 and 22 s for a spawn 40 tiles outside the border (speed of the record-only zombies: between 1.8 and 3.6 tiles per second, **unconfirmed**; a finer interval is needed). After that the owner's client would move them; the server does not.
- **P11 Respawn did not show in 65 s (superseded by P18, which shows it with the right set-up).** Runs `RESP_default` and `RESP_on` removed all real zombies of the loaded area (69 and 73, removal from the world and the square), moved the world clock on by 3 nights (world age 2.06 h to 74.06 h) and censused every 10.5 s for 65 s: 0 zombies at every census in both runs, with the stock options and with `ZombieRespawn` 1, `RespawnHours` 1, `RespawnUnseenHours` 0.1, `RespawnMultiplier` 1. So a removed zombie does not come back at once, and the
  stock server does not refill a loaded, watched area after a clock jump. The reason is in P18 (respawn fills places that were unseen for the unseen hours, not a watched area; and a clock jump gives the hourly steps no time to run) and P20 (a watched area does not change). Rally groups are not measured (QUESTIONS sim.pop.rally.001).
- **P12 A reloaded area gets its outdoor zombies back where they were, with a few moved to sit by a wall.** Runs `PM_red0`, `PM_resp`, `PM_stock`, `PQ_stock` (the bot leaves a loaded area, stays away for game hours, returns; section "Time in the oracle"): in 6 reloads (areas of 51 to 67 zombies, absences of 13, 37 and 57 game hours, redistribution off or the town area) 326 of the 362 zombies stood within 0.2 tiles of their old square
  (90 percent; 84 to 95 percent per reload). The other 36 stood 1 to 3 tiles from their old square; of the 47 zombies without a partner after those reloads (36 moved and 11 new), 34 were outdoor zombies sitting against a wall, 11 were in rooms (P14b) and 2 were other. The outdoor count was kept to within one zombie in all 6 reloads (60 to 60, 53 to 53, 58 to 59, 51 to 50, 62 to 62, 56 to 55). Zombies that a script moved 2.5 tiles east before the area was left (19 of 57) came back at the moved place (16 of 19): the record is made when the area unloads.
- **P13 Health is not kept; a reloaded zombie is a new draw of the toughness range.** 0 of the 326 position-paired zombies had the same health (to 0.002) after a reload, and the 19 zombies set to health 0.1 before the area was left came back (17 of them on their old square) with health 0.85 to 3.59 and none of the area's zombies had health under 0.5 (run `PQ_stock`). The health of the new draw follows the toughness option (zombie-behaviour B3).
  So a wounded zombie that is left alone and seen again later is whole again; a zombie killed (removed) is gone (P15).
- **P14 The outfit and sex are kept over a reload (326 of 326), and indoor zombies stay where they were (22 of 22).** Zombies in rooms were all found on their old square. **P14b New indoor zombies appear when the home area is loaded again**: +1, +1, +6 and +4 on the four reloads of the town area (4 to 5, 5 to 6, 5 to 11, 1 to 5), none on the two reloads of the east area with redistribution off (7 to 7, 0 to 0). The cause is not identified (the room fill of a chunk is made again at every load?) and the rate is not a rule yet (QUESTIONS sim.pop.indoor.001).
- **P15 A zombie removed from a loaded area is gone for good while nothing refills it.** Run `PM_red0` (redistribution off, respawn off): 65 zombies removed, the bot away for 49 game hours and back: 0 zombies in the same 384 chunks (0 at the second census 7 s later). The record of a zombie that was real is made only when its area unloads, so a removed or killed zombie leaves no record behind.
- **P16 Redistribution (`RedistributeHours`, stock 12) rearranges the zombies of an area that nobody sees; with 0 it does not.** Area east of the town (300 tiles from the start, 84 non-zero chunks, bot away 37 game hours after 12.6 h there): default option: 12 of 65 zombies on their old square, then 12 of 53 in a second stock run (`PM_stock`, `PQ_stock`);
  option 0: 57 of 60 (`PM_red0`) and, with respawn on but redistribution off, 48 of 51 (`PM_resp`). The rearranged zombies were spread: outdoor zombies standing in a chunk of stored intensity 0 went from 3 of 64 to 21 of 50 (the densest 20-tile columns of 17 and 15 zombies fell to 2 and 11), and the count of the same loaded area fell from 65 to 51 (the second run rose from 53 to 58). The effect is "move zombies from crowded chunks to empty parts"; the target pattern is not identified.
  **Not seen in the town area:** its reloads after 13 game hours (61 of 67 in place) and 57 hours (51 of 57) kept the zombies in place (P12), so the rearrangement is not simply "after RedistributeHours unseen"; what decides is **open** (QUESTIONS sim.pop.redistribute.001: a cell border at x = 10752 lies between the two places; the town cell is the one the bot starts in).
- **P17 An emptied area is refilled from outside while redistribution or respawn is on, along the edge of the loaded area and in intensity-0 chunks too.** Runs after emptying the town area (all real zombies removed) and staying 49 game hours away: default options 24 (`PM_stock`) and 5 after 57 hours in another run (`PQ_stock`); redistribution off 0 (`PM_red0`, `PR_unseen60`); with respawn on and redistribution off 36, 10 and 8 (P18). The zombies that came back stood in
  a row at the loaded area's outer border (zombies at y = 9345 to 9353, the north edge, were 11 of the 24 stock arrivals and 14 of 36 respawn arrivals; all 5 of `PQ_stock`) and in the interior, with 11 of 24 (stock) and 19 of 36 (respawn) in intensity-0 chunks, so they are not placed by the intensity map. The border position is the same as that of a called horde (P10); the likely picture, **an inference and not measured**, is that a zombie that is only a record walks toward the loaded area and becomes real when it enters it.
  In the same stock run the unmodified town area, which was never empty, did not gain zombies (P12).
- **P18 Respawn (`RespawnHours`, `RespawnUnseenHours`, `RespawnMultiplier`) adds zombies to an area that has been unseen for the unseen hours, in proportion to the multiplier.** Same run shape as P17 but with redistribution off in every row (`PM_red0`, `PM_resp`, `PR_mult03`, `PR_h24`, `PR_unseen60`; town area emptied, 49 game hours away, world age 4.7 to 53.7 h or 56 to 105 h), returns:

  | `RespawnHours` | `RespawnUnseenHours` | `RespawnMultiplier` | Zombies back | Zombies in the area before it was emptied |
  |---|---|---|---|---|
  | 0 (stock) | 0 | 0 | 0 | 65 |
  | 12 | 6 | 1 | 36 | 65 |
  | 12 | 6 | 0.3 | 10 | 75 |
  | 24 | 6 | 1 | 8 | 79 |
  | 12 | 60 | 1 | 0 | 69 |

  So (a) respawn works while the player is in the world and the area is only unseen (the earlier test with a clock jump and a watched area, P11, could not show it), (b) the multiplier acts in proportion (10 against 36 is 0.28 for 0.3), (c) an unseen requirement longer than the absence (60 h against 49 h away) stops it completely, (d) a longer interval gives fewer (8 against 36 for 24 h against 12 h: 4.5 times fewer, not the twice that the number of intervals in 49 hours would give; **the schedule is not identified**, QUESTIONS sim.pop.respawn.rate.001).
  Respawned zombies stood 9 of 10, 6 of 8 and 19 of 36 in intensity-0 chunks (the area is 70 percent such chunks) and none in rooms, with a row at the border (P17). The reference quantity "a cell's desired population" is not readable from a loaded part of a cell (the loaded area is about 37 percent of a 256 by 256 cell), so the return is given as a count for this area and place.
- **P19 The population of a place that is first loaded late is scaled by the world day, in a straight line from the start multiplier to the peak multiplier at the peak day, then flat.** The clock was set to N nights before the bot joined, so the first load of the town took place on world day N (+9 hours); counts are outdoor zombies per non-zero chunk (115 non-zero chunks; day 0 stock 0.555):

  | World day | Peak multiplier | Peak day | Outdoor zombies | Per non-zero chunk | Line "0.555 x (1 + (peak - 1) x day / peak day)" |
  |---|---|---|---|---|---|
  | 28 | 0 | 28 | 0 | 0.00 | 0.00 |
  | 28 | 1.5 (stock) | 28 | 90 and 94 (two runs) | 0.78 and 0.82 | 0.83 |
  | 14 | 1.5 | 28 | 86 | 0.75 | 0.70 |
  | 7 | 3 | 28 | 104 | 0.90 | 0.85 |
  | 14 | 3 | 28 | 144 | 1.25 | 1.12 |
  | 28 | 3 | 28 | 194 | 1.69 | 1.67 |
  | 56 | 3 | 28 | 204 | 1.77 | 1.67 |
  | 14 | 3 | 14 | 209 | 1.82 | 1.67 |

  All 8 runs are between 1 percent below and 12 percent above the line (a single run's own spread is about 12 percent), the 0 is exact, and the value stays at the peak after the peak day (56 against 28). The count looks fixed when a place is first loaded (all 8 runs set the clock before the first load): the loaded town did not change in 18 game hours (P20) and a reloaded town kept its outdoor count (P12); a place loaded on day 0 and visited again on day 28 was not tried (**open**, QUESTIONS sim.pop.ramp.001).
  In the same run the zombies per chunk clump with the multiplier (peak 3 at day 28: 0 in 43, 1 in 9, 2 in 5, 3 in 57, 4 in 1 of the 115 non-zero chunks; stock peak 1.5: 0 in 54 and 56, 1 in 38 and 36, 2 in 17 and 15, 3 in 6 and 7). The sandbox text calls the multipliers desired-population factors; the day count in it is the world age in days.
- **P20 A loaded, watched area does not change over game time.** Run `PC_clock`: the world clock at 1 minute per day (a game day in 60 s) for 18 game hours (world age 2.05 to 20.02 h) with the bot standing in the town: 61 zombies, the same 61 positions, health and outfits at each of 5 later censuses (61 of 61) (and no new zombie, no redistribution, no respawn although the options were stock). Redistribution and respawn work on records of places nobody has loaded (P16, P18) and on the border of the loaded area (P17).
- **P21 Population follows the loaded area, not the number of players; one first run with two players was an outlier.** `PT_same`: a second bot joined on the same square, then moved 2 tiles: 74 zombies before, with both present and after, the same 74 on the same squares (74 of 74): a second player in the same place adds nothing.
  `PT_two2`: the second bot walked 300 tiles east: the two loaded areas were 384 and 432 chunks (768 in all), 153 zombies, 122 outdoor over 199 non-zero chunks: 0.61 per chunk against 0.555 for one player (one sd is 0.07); the east part had 53 outdoor zombies over 84 non-zero chunks (0.63) and 0 in intensity-0 chunks, and when the second player left (the connection closed) the list fell back to the first player's 84 zombies on the same squares (84 of 84).
  `PT_two` (same shape) gave 193 zombies, 170 outdoor, 0.85 per non-zero chunk (east part 1.06 with 39 of 89 in intensity-0 chunks) and 10 more zombies at the north border of the first player's area within the first minute (86 to 98); it was **not reproduced** in the replicate and in 4 single-player arrivals at the same east place (51, 53, 60, 65 zombies), so treat it as unexplained (QUESTIONS sim.pop.players.001). Population per player is therefore the population of the union of the loaded areas.
- **P22 World events from the server console pull zombies to the border; the helicopter itself changes none.** `chopper` (a helicopter event on a random player), `gunshot` (a shot on a random player) and `alarm` (a building alarm; needs a room) are admin commands of the server (its help lists them). Three runs (`PT_two`, `PT_two2`, `PT_same`; 98, 84 and 74 zombies loaded):
  right after `chopper` 0 new zombies (3 of 3) and all earlier zombies on their squares; the helicopter event ran 34 s of server time ("launched", "arriving" to "leaving", "deactivated" in the log); after `gunshot` and `alarm`, within about 22 s, 9, 3 and 10 new zombies stood in the north border row of the loaded area (y 9344.1 to 9351.5; 22 of 22), none of the earlier ones moved (98 of 98, 84 of 84, 74 of 74 in place). In `PT_two` the alarm was logged at 10851, 9399. Which command did it was not separated, and the 10 arrivals in the first minute of `PT_two` (P21) happened without a command.
  The scheduled helicopter (`Helicopter`, stock 2 "Once") and meta events (`MetaEvent`, stock 2 "Sometimes") never started in 105 game hours (4.4 days) of stock runs (0 log lines in `PM_stock`, `PQ_stock`, `PM_resp`); the sim runner turns both off for that reason. Their schedule is not measured (QUESTIONS sim.pop.events.001).

## Quirks

None registered.

## Ranges and edge cases

Peak multiplier 0 at world day 28: no outdoor zombie at all (0 of 115 non-zero chunks). RespawnUnseenHours longer than the absence: no respawn. Absences measured: 13, 37, 49, 57 game hours; a first-time load at world day 7 to 56. Not measured: absences under 13 hours (the 3.8-hour census pairs are one continuous stay), days above 56, redistribution in cells other than the two tried, respawn at other multipliers than 0.3 and 1, more than two players.

Rows with zero intensity everywhere: no zombie outdoors. `Zombies` 6: none. Highest stored value seen in a loaded area: 3. Not measured: values 4 to 10 (needs a world position where they survive the
noise mask), a second seed (the seed `pzr` decides which chunks are non-zero; another seed changes the places, not the per-chunk rule), several players (a second bot doubles the loaded area),
mods that add zones, the effect of the Voronoi noise being off (`B_voronoi_off`: 206 non-zero chunks instead of 115, 115 zombies, 0.54 per non-zero chunk: the same per-chunk rule).

## Randomness

P12 to P22 are single runs or pairs of runs with the agreement counts given in each rule (the checker has 18 verdicts, 13 of them for P12 to P22, all passing); the spread of a fresh census is the P2 spread (sd 11 on 66, about 12 percent), so a count compared with a table row needs that tolerance. Zombie by zombie, positions are exact (0.2 tiles) for the kept share and random for the moved share.

Statistical: the numbers above are means and spreads of fresh worlds. A test of an engine run takes its census at the same places and compares (a) the per-chunk counts with the counts given in P2 (0/1/2 shares) and
(b) the per-run total with the mean and the spread of the place (5 sigma). The seed of the oracle's random generators cannot be set (oracle-capabilities O2).

## Lua-visible API

`getCell():getZombieList()`, `IsoZombie:getX/getY/getZ/getOutfitName/getPersistentOutfitID/dressInPersistentOutfitID/isFemale/isSitAgainstWall/isCrawling/isFakeDead/isSkeleton/getSpeedType/getWalkType/getHealth/getCurrentSquare/getOnlineID`,
`IsoGridSquare:getRoom/isOutside`, `getWorld():getMetaGrid():getChunkDataFromTile(x, y):getUnadjustedZombieIntensity()`, `getCellData(ax, ay):getChunk(i)`, `getZonesAt(x, y, z)`,
`createHordeFromTo`, `createHordeInAreaTo`, `addZombiesInOutfit`, `getGameTime():setNightsSurvived`, and, for the second pass, in words: set the day length of the running clock, read the world age in hours, remove a zombie from the world, set a zombie's health, read or set a sandbox option by name, and the server console commands `chopper`, `gunshot` and `alarm` (exact call names are in the probe scripts under `tests/oracle/population/`). Server-side only: the outfit name of a server zombie is empty until
`dressInPersistentOutfitID(getPersistentOutfitID())` is called on it (the census does that first); the outfit index is bits 16 to 30 of that number, the top bit is the female flag.

## Harness

`tests/oracle/zombies/zrun.py census` (one server, one bot, census after a warm-up) with `PzrZed.lua`; case lines `tests/sim/cases/zombies/population.jsonl` (23) and `dynamic.jsonl` (walk, horde, respawn, thump: 6; generator `tests/sim/gen_zombies.py`; the replicate runs M_ and R_ are read by the checker by label);
checker `tests/oracle/sim/check_population.py` (P1 to P22), model and readers `tests/oracle/sim/model_population.py`; second pass: driver `tests/oracle/population/prun.py` (phases `clock`, `seq`, `matrix`, `peak`, `two`, `events`; run behind `tools/oracle/resource_guard.py run`, labels `PC_`, `PQ_`, `PM_`, `PP_`, `PR_`, `PT_` in `.local/golden/zombies/`), `matrix_report.py` and `cmp.py` (printouts), `opts.lua` (the option table: names, defaults, ranges), cases `tests/sim/cases/population/dynamic.jsonl` (16, generator `tests/sim/gen_population.py`). Case extension of the scenario line: `setup.spawn [x, y]`, `setup.seed`, `setup.sandbox {dotted option: value}`, `setup.debug`, step `{"op":"census","warm_s":10}`, `golden` = the label of the run.
