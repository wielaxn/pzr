# Gameplay constants a Lua mod can change, and when the change takes effect

Ledger ids: sim.constants.table.001, sim.constants.lookup.001, sim.constants.census.001          Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/tunable-constants.md". Answers question `sim.body.constants.001` (spec/QUESTIONS.md). Cases:
`tests/sim/cases/tunables/` (generator `tests/sim/gen_tunables.py`), runs `tests/oracle/sim/run_tunables.sh`, checker
`python3 tests/oracle/sim/check_tunables.py` (0 differences). Companion of [body-skills](body-skills.md) (rates B1 to B5),
[items-containers](items-containers.md) (W4, R7) and [oracle-capabilities](oracle-capabilities.md) (O10).

Written by a spec writer. The oracle answered every rule below; the decompiled source (class E) was read for one thing only, to learn which
table keys the engine copies and which nothing reads (rule T2 and the census), because the oracle cannot list readers. Counts of keys in
rule T2 are therefore source-and-install-search, the behaviour of the 12 measured keys is oracle-measured.

## Behaviour

The shipped Lua defines a global table, `ZomboidGlobals` (file `media/lua/shared/defines.lua`, class A), with 45 numeric keys: the seven base
body rates, the other body-stat rates, some fluid amounts and one weight factor. A mod, written in Lua, can change the table by assigning to its
keys or by replacing the whole table. Whether the change reaches the rules depends on who reads the key:

- **The engine copies 36 of the keys once, at start-up**, after every mod's shared, client and server Lua file has loaded and after the game
  boot event handlers have run. A change made up to that point is the value the rules use for the whole run. A change made later, in any event
  or in the middle of a game, changes what the Lua table shows and nothing else: the rules keep using the copied value.
- **Shipped Lua reads 8 keys itself, at the moment its code runs.** Three of those are also among the 36 copied keys; five (fluid amounts of
  actions) only Lua reads. A change to such a key reaches the Lua code at once.
- **4 keys are read by nobody** (the three loot modifiers and the distance to pick up containers): changing them has no effect that was found.

A mod that removes a copied key, or leaves a non-number there, stops the engine's start-up (rule T4).

## Inputs

The table `ZomboidGlobals` as defined by the install and as left by the mods loaded before start-up. The moment of the change (before the
start-up copy, or after it). The statistic or weight that the key drives, as in body-skills and items-containers.

## Rules

Measurements: the stock dedicated server, one protocol bot, scenario player, multiplier 4.5, 90 minutes per day, `StatsDecrease` 3, fatigue
cases with `SleepAllowed` and `SleepNeeded` true, as in body-skills. A tuning mod doubles every number in the table
(`tests/oracle/sim/tune_mods/`); a "run" below is one server start with one variant. "Follows" means the rate of the rule equals the key's value
as the Lua table showed it in the same run, to the rounding of the 32-bit statistic (checker `agrees`).

- **T1 The 12 measured keys follow the table up to start-up and ignore it afterwards.** Keys: `HungerIncrease`, `ThirstIncrease`,
  `FatigueIncrease`, `StressDecrease`, `BoredomIncrease`, `BoredomDecrease`, `IdleIncrease` (the seven rates of body-skills B1 to B5),
  `UnhappinessIncrease`, `AngerDecrease`, `PoisonLevelDecrease`, `FoodSicknessDecrease` (the rates measured in section "Other rates" below)
  and `EquippedOrWornEncumbranceMultiplier` (body weight factor W4). For all 12:
  - changed at the top level of a shared file, of a server file, by replacing the table with a copy, or inside a game boot event handler:
    the rate follows the changed value (runs `early_shared`, `early_server`, `early_replace`, `on_game_boot`; 12 of 12 keys each, the doubled
    value gave exactly the doubled rate; `early_server` repeated once: same);
  - changed inside a server started event handler (after start-up), or changed by a case in the middle of the run (scaled by 3 between two updates,
    then two more updates read; also for the weight factor): the rate stays at the shipped value for every later update, 12 of 12 keys. There is no
    update from which it changes; the Lua table shows the new value and the rules do not use it. Controls: no mod, rates equal the shipped values.
- **T2 Which keys the engine copies.** 36 of the 45 keys: `RunningEnduranceReduce`, `SprintingEnduranceReduce`, `ImobileEnduranceIncrease`,
  `ThirstIncrease`, `ThirstSleepingIncrease`, `ThirstLevelToAutoDrink`, `ThirstLevelReductionOnAutoDrink`, `HungerIncrease`,
  `HungerIncreaseWhenWellFed`, `HungerIncreaseWhenExercise`, `HungerIncreaseWhileAsleep`, `FatigueIncrease`, `StressDecrease`, `BoredomIncrease`,
  `BoredomDecrease`, `UnhappinessIncrease`, `StressFromSoundsMultiplier`, `StressFromBiteOrScratch`, `StressFromHemophobic`,
  `StressFromDiscomfort`, `AngerDecrease`, `SleepFatigueReduction`, `WetnessIncrease`, `WetnessDecrease`, `CatchAColdIncreaseRate`,
  `CatchAColdDecreaseRate`, `PoisonLevelDecrease`, `PoisonHealthReduction`, `FoodSicknessDecrease`, `CleanBloodBleachAmount`,
  `CleanStainCleaningFluidAmount`, `IdleIncrease`, `IdleDecrease`, `VehicleDiscomfortWhenOverEncumbered`, `EquippedOrWornEncumbranceMultiplier`,
  `CorpseSicknessFilterDrainMultiplier`. The 12 of T1 are measured; the other 24 are the same start-up copy by source only (one block copies all
  36 in one go, so one timing for all), unmeasured individually because the scenario player cannot show them (sleep, movement, rain, vehicles,
  sounds, corpses). Mark them `source only` wherever used.
- **T3 Keys read by Lua at the moment it runs (live).** 8 keys: `BurnCorpsePetrolAmount`, `CleanBloodBleachAmount`, `CleanGraffitiPetrolAmount`,
  `LightFromPetrolAmount`, `CleanStainCleaningFluidAmount`, `farmingFluidContainerMillilitresPerUse`,
  `fireFightingFluidContainerMillilitresPerUse`, `EquippedOrWornEncumbranceMultiplier` (found by searching the install's `media/lua`; each
  appears in shipped Lua action or menu code). Measured: `fireFightingFluidContainerMillilitresPerUse` 100 -> 200 in the middle of the run:
  `FireFighting.getWaterUsesFloat` of an item holding 1 litre of water read 10 before and 5 after (case `tun.live.lua.firefighting_ml_per_use`);
  `LightFromPetrolAmount` 0.1 -> 0.2: `ISCampingMenu.isPetrol` of an item holding 0.15 petrol read true before and false after
  (`tun.live.lua.light_from_petrol`). The others are the same mechanism (a Lua global read when the function runs) and are not measured one by one.
  **Consequence for the three keys that are both copied and read by Lua** (`EquippedOrWornEncumbranceMultiplier`, `CleanBloodBleachAmount`,
  `CleanStainCleaningFluidAmount`): after a mid-run change the engine's rules use the old value and the shipped Lua reads the new one. Our
  engine must reproduce this split, not merge the two.
- **T4 A missing or non-number key stops start-up.** Measured: a server file that removed `HungerIncrease` from the table before start-up: the
  server logged an exception for the table copy ("GameServer.main> Exception thrown", a missing value) and went on with its initialisation cut
  short: the bot's login then failed (no spawn regions), so the scenario never started in 120 s and the run was discarded
  (`.local/golden/sim/tun_start_early_nil/discarded`). A wrong type is
  the same by source only (the copy takes a number). Whether the engine reports the broken mod before it dies is the only choice left to us;
  it must not carry on with a default.
- **T5 Replacing the whole table counts.** A mod that assigns a new table to the global name before start-up is obeyed (the copy looks the table up
  by name at start-up): run `early_replace`, 12 of 12 keys.
- **T6 Start-up copy happens once per run of the server process** (measured on the dedicated server). On a client or a single-player game the
  copy is repeated each time the Lua is loaded again after a reset (for example after a change of the mod list from the main menu): source only,
  not measured (the client lock was not taken).
- **T7 The sandbox table does not feed the rules.** Assigning to `SandboxVars.StatsDecrease` during the run changes the Lua table and nothing else:
  the hunger step stayed at the `StatsDecrease` 3 value (1.44e-05), and setting the option through `getSandboxOptions():getOptionByName(...):setValue`
  changed it at once (2.88e-05 for the value 1). This settles the open point of oracle-capabilities O10 (`tun.live.sandboxvars_table`).
- **T8 Item accept functions are looked up on their first use and kept.** A container script names an accept function as a path into the Lua
  table `AcceptItemFunction` (items-containers R7). A mod that replaces the function before the first question about any container that names it is
  obeyed (`AmmoStrap_Shells` replaced by a function returning true: `isItemAllowed` of nails read true, and still true after a second replacement by
  one returning false). A replacement made after the first question about a container that names it is ignored (`AmmoStrap_Bullets`: false before,
  false after replacing by true, false for a new container too). The lookup is by function name; each name is resolved on its own first use.
  Cases `tun.live.lua.accept_function_replaced_before_first_use` and `..._after_use`. One more observation, unconfirmed (its case was dropped
  when the generator was rewritten): the wallet's function, replaced before the scenario's first question about a wallet, was not obeyed; the
  likely cause is that the world had already asked about wallets (items placed at world creation), which is the same rule.
- **T9 Experience totals cannot be changed from Lua.** The perk object shows `getTotalXpForLevel` but offers no setter, and assigning to its
  public fields fails (probe `t1_perk_fields`: setting the level-1 total of Cooking raised an error and the total stayed 75, so 100 experience read level 1).
  A mod can add new perks only. So the totals of body-skills "Experience" are engine constants, not a compatibility surface.

### Other rates measured here (same table, not in body-skills)

For the scenario player at multiplier `m` and day factor `dmpd` = 1/3, `StatsDecrease` 3; each was reproduced by the shipped value at the
control run and by the changed value in the T1 runs:

- **O-1 Anger.** `A -= AngerDecrease * m * dmpd` (0.5 -> 0.49985 at m 4.5, case `tun.start.angerdecrease`).
- **O-2 Poison.** With nothing else acting: `P -= PoisonLevelDecrease * m` (50 -> 49.9955; no day-length factor).
- **O-3 Food sickness.** `FS -= FoodSicknessDecrease * m` (0.5 -> 0.49325; no day-length factor).
- **O-4 Unhappiness.** While the Bored moodle level is `L` (level at the previous update): `U += UnhappinessIncrease * L * m`, boredom 80 gives
  `L` = 3: 10 -> 10.00675 -> 10.0135 over two updates (no day-length factor).
- **Not measured** from the same table: `HungerIncreaseWhenWellFed`, `HungerIncreaseWhenExercise`, `HungerIncreaseWhileAsleep`,
  `ThirstSleepingIncrease`, endurance rates, stress sources, wetness and cold rates, `IdleDecrease`, vehicle and corpse factors (a state the
  scenario player cannot be put into). Their consumers are in the source; open.

### Constants that are not in a Lua table

Not found in the table (so not changeable by assigning a value): the trait factors (1.5, 0.75, 0.7, 1.3, 2 and 0.5 of B1 to B3), the fatigue floor
0.3, the outdoors boredom factor 0.1, the idleness divisor 3, the moodle thresholds, the hotbar weight factor 0.7, the carrying-strength table,
the experience totals (T9) and a few engine values next to the table's reader (a blowtorch propane amount, three mask defences, a sitting
endurance multiplier). They sit in the engine, or in script data files, and no Lua assignment reached them in these probes (T9 for the totals; the
others were not tried and are source only). Script data (item scripts, trait and profession definitions, recipes) is changed by script files,
not by Lua tables, and is another question.

## Ranges and edge cases

Nothing in the table is validated: 0, negative or huge numbers are copied as they are (not measured; only 0.5x, 1x, 2x and 3x were). The doubled table
also changed non-rate keys (`ThirstLevelToAutoDrink` and others) in the T1 runs without an observable fault. A stress reading in the T1 runs
is lower than the rule in about 3 of 100 reads by 5 to 35 percent (a random stress source the oracle cannot switch off; the run is repeated
when it appears: `early_replace` was repeated and passes).

## Randomness

None in the rules. One random stress source disturbs the stress reads as written above.

## Lua-visible API

`ZomboidGlobals` (global table, keys above), `AcceptItemFunction` (global table of functions), `SandboxVars`, `Events.OnGameBoot`,
`Events.OnServerStarted`, `FireFighting.getWaterUsesFloat`, `ISCampingMenu.isPetrol`, `getSandboxOptions():getOptionByName(...):getValue/setValue`,
`PerkFactory.getPerk`, `Perk:getTotalXpForLevel`.

## What the engine must do (compatibility duty)

1. At start-up, after loading all mods' shared, client and server Lua and after the game boot event, read the 36 keys of T2 from the global table
   `ZomboidGlobals` (by looking up the name at that moment) into the engine's constants, once. Rule code reads those copies, never the table.
2. Keep shipped Lua reading the table live (the Lua runtime does this by itself), including the three keys that are both copied and read by Lua.
3. Stop start-up with an error on a missing or non-number key of the 36 (T4).
4. Look an accept function up by name on its first use and keep it (T8).
5. Do not feed the `SandboxVars` table into the rules after start (T7).

## Harness

Scenario files `tests/sim/cases/tunables/start.jsonl` (12 cases, run once per variant) and `live.jsonl` (17 cases); the runner steps `set_table`,
`scale_table`, `read_table` are defined in [scenario-format](scenario-format.md). Variants (mods in `tests/oracle/sim/tune_mods/`): `control` (none),
`early_shared`, `early_server`, `early_replace`, `on_game_boot`, `on_server_started`, `early_nil`. Driver: `tests/oracle/sim/run_tunables.sh`;
checker `tests/oracle/sim/check_tunables.py`; goldens `.local/golden/sim/tun_*`. The engine's harness replaces the server by the engine's Lua binding
(step 6.3) and must pass the same checker.

## Census of the shipped Lua tables (2026-11-05, spec writer, Track C)

Question: which global Lua tables with numbers exist on the stock server after boot, and which of them does the engine read? Written
from oracle output only; the decompiled source was not opened for this section. Probe `tests/oracle/census/census_dump.lua` (own code;
runner `run_census.py`, tuning-mod generator `gen_scale_mod.py`, case runner `sweep.py`, `bisect.py`, `compare_runs.py`). Goldens
(not committed): `.local/golden/census/census_a/` (the dump, 11.7 MB, and `tables.tsv` with a digest per table),
`.local/golden/census/sweep_all.*`, `bisect_a.log`, runs `.local/golden/sim/census_all` and `census_b1` to `census_b17`.

### What the census holds

- **C1 Counts (one stock server run, shared and server Lua only, 2026-11-05, run 20261105T094306Z-0c356b).** The Lua state holds 1,464
  global tables with a string name (without the oracle mod's own `Pzr*` tables and `_G`): 1,449 distinct tables and 15 names that are the
  same table as another global or as a nested one (`SuburbsDistributions` is `Distributions[1]`, `ItemPickerJava` is `ItemPicker`,
  `PZCalendar` is `Calendar`, `forageServer` is `forageClient`, `WeatherChannel` is an entry of `DynamicRadio`, seven names are base
  classes that other Lua classes reach as their `SuperType`, and `array`, `coroutine` and `string` are library tables). Of the 1,449, **995 are Java
  class tables** (they hold the key `class`; their members are made on access, so nothing below them was walked) and **454 are
  tables the Lua code defines**. **65 of the 454 hold numbers** (174,495 numeric leaves in all, nested tables to depth 10 followed, shared
  tables counted once). Ten Java class tables also hold numbers directly (1,867 in all: `AnimalDefinitions` 1,294,
  `AnimalPartsDefinitions` 341, `Keyboard` 131, `Calendar` 50, `AnimalGenomeDefinitions` 18, `Mouse` 12, `IsoFireManager` 11, `Double` 6,
  `Math` 3, `BaseVehicle` 1); the three Animal ones are the data tables the shipped Lua fills (see C5). Values were not listed for Java
  class tables.
- **C2 The 65 Lua tables with numeric leaves, by leaf count:** `forageSystem` 76,327, `ProceduralDistributions` 36,537, `RecMedia` 18,028,
  `Distributions` 17,317, `VehicleDistributions` 8,774, `Fishing` 3,470, `StashDescriptions` 3,333, `BagsAndContainers` 2,528,
  `ClutterTables` 2,515, `farming_vegetableconf` 1,196, `VehicleZoneDistribution` 567, `PrintMediaDefinitions` 548, `worldgen` 522,
  `ZombiesZoneDefinition` 365, `AnimalAvatarDefinition` 280, `AttachedWeaponDefinitions` 241, `SandboxVars` 223, `TrapAnimals` 192,
  `OtherPainting` 180, `seasonProps` 133, `campingFuelType` 121, `SkillBook` 120, `RanchZoneDefinitions` 115, `campingLightFireType`
  107, `keyBinding` 83, `MOHutch` 80, `AnimalTracksDefinitions` 61, `ClothingSelectionDefinitions` 58, `HutchDefinitions` 56,
  `MigrationGroupDefinitions` 49, `ISPaintMenu` 45, `ZomboidGlobals` 45, `UnderwearDefinition` 34, `FeedingTroughDef` 25, `forageZones` 24,
  `animals_path_config` 18, `biome_map_config` 18, `TraitClothingSelectionDefinitions` 16, `season` 14, `voiceTable` 14,
  `SmashedCarDefinitions` 13, `MakeUpDefinitions` 11, `Professions` 11, `ISMoveableCursor` 9, `forageClient` 8, `FitnessExercises` 7,
  `SadisticMusicDirector` 7, `MetaObjectEnum` 6, `Traps` 6, `zombie_voronoi` 6, `SFarmingSystem` 4, `HairOutfitDefinitions` 3,
  `RainCollectorBarrel` 3, `campingFuelCategory` 3, `campingLightFireCategory` 3, `DynamicRadio` 2, `ISFluidUtil` 2, `ISForceOpen` 2,
  `Vehicles` 2, `math` 2, `xpUpdate` 2, `AIAttachLureAction` 1, `ISLightActions` 1, `ISMoveableSpriteProps` 1, `ISWashVehicle` 1.
  `ZomboidGlobals` shows its 45 leaves (agrees with the rule above), so the census sees the table the earlier sections measured.
  `SandboxVars` (223 leaves) is the sandbox table of T7 and `math` is the Lua library.
- **C3 Only the server's tables are listed.** The dedicated server loads the shared and server Lua only. Tables that only client Lua
  defines (the screens, the timed-action classes of the client folder, the context-menu helpers) are not in this list; the 65 include a
  few `IS*` helper tables that sit in shared files. A client census needs the client lock and is open (QUESTIONS `sim.constants.census.002`).

### Which tables the engine reads

Method: change and observe. A tuning mod (generated, `gen_scale_mod.py`) multiplies by 2 every numeric leaf of the named tables in a game
boot event handler (after all Lua has loaded and before the engine's start-up copy, so a start-up reader sees the change; T1). The
3,201 cases of the 38 case files of `tests/sim/cases` that have a golden control (body, combat, items, move, skills, temperature, time;
not motion, navigation, zombies, tunables) run in one server session per variant (23 s). Two runs with no mod give the noise: 2,943 of
the 3,201 cases are identical in both, the 258 that differ are random cases of four families (`body.rate` 99, `temp.core` 102, `combat.jam`
48, `temp.moodle` 9; stress and jam draws). A first sweep with the 62 tables doubled (run `census_all`, compared with the older golden runs) differed only in the same families. 15 variants followed: all 62 tables of C2 except `ZomboidGlobals`, `SandboxVars` and `math`
plus the three Animal data tables (65 names) doubled together, then the halves, quarters and singles of a bisection that went down to
`AIAttachLureAction`, `AnimalAvatarDefinition`, `AnimalDefinitions`, `AnimalGenomeDefinitions` and `AnimalPartsDefinitions` (the bisection was
stopped when it showed the noise below, so the other tables were tested in groups, not alone).

- **C4 No table of C2 other than `ZomboidGlobals` changes a deterministic case of the specified areas.** Outside the four noisy families
  there are 2,834 cases. Over the 17 runs (two controls, 15 variants, all 65 tables doubled in the largest) not one of them changed with the
  tables, in any group size. The single exception is `time.long.hourly.100days`, whose hour read flips between 9 and 8 in 4 of 17 runs
  with unrelated tables, so it is clock jitter of the case, not a table. The four noisy families (367 cases) differ from run to run with or
  without the mod, so a table that feeds only them is **not excluded**: they carry the body-stat, core-temperature and gun-jam reads.
  Consequence: for body stats, items, weights, containers, fluids, food, the calendar and start options, moodles, strength, experience,
  movement loads, and combat configuration and critical hits, **the rule constants are not in a Lua table**, except the 36 keys of
  `ZomboidGlobals` (T2), and a mod cannot change them through the tables of C2.
- **C5 Tables the cases cannot show (unknown, not "unread").** No case file exercises: loot and container filling
  (`Distributions`, `ProceduralDistributions`, `SuburbsDistributions`, `VehicleDistributions`, `VehicleZoneDistribution`, `BagsAndContainers`,
  `ClutterTables`, `StashDescriptions`, `RecMedia`, `PrintMediaDefinitions`, `OtherPainting`), zombie outfits and spawn zones
  (`ZombiesZoneDefinition`, `AttachedWeaponDefinitions`, `ClothingSelectionDefinitions`, `HairOutfitDefinitions`, `MakeUpDefinitions`,
  `UnderwearDefinition`, `TraitClothingSelectionDefinitions`, `SmashedCarDefinitions`, `zombie_voronoi`), foraging, fishing and traps
  (`forageSystem`, `forageZones`, `forageClient`, `Fishing`, `Traps`, `TrapAnimals`), farming (`farming_vegetableconf`, `SFarmingSystem`,
  `RainCollectorBarrel`), animals (`AnimalAvatarDefinition`, `AnimalTracksDefinitions`, `RanchZoneDefinitions`, `MigrationGroupDefinitions`,
  `HutchDefinitions`, `MOHutch`, `FeedingTroughDef`, `animals_path_config`, `biome_map_config`, and the three Animal data tables), world
  generation (`worldgen`), camping (`campingFuelType`, `campingLightFireType`, the two category tables), vehicles (`Vehicles`), radio
  (`DynamicRadio`, `voiceTable`, `SadisticMusicDirector`), the season tables (`season`, `seasonProps`), `SkillBook`, `Professions`,
  `FitnessExercises`, `MetaObjectEnum`, key bindings (`keyBinding`) and the `IS*` helper tables. They are **unknown**: the next probes need a
  world with those systems running (population, container filling, foraging), not the scenario player. Each table is only "read by Lua"
  where a shipped Lua file is seen reading it; that was not searched here.
- **C6 Tables read by the engine, in the whole list.** Measured: `ZomboidGlobals` (T1, T2). Measured by name lookup, a function table with no
  numbers: `AcceptItemFunction` (T8). Everything else in C2 is "no engine read found in the specified areas" (C4) or "unknown" (C5);
  none is proven to be read only by Lua.

### What the engine must do (census duty)

1. Keep every table of C2 as ordinary Lua data in the Lua runtime, loaded from the install's Lua unmodified, so a mod's change reaches
   whatever reads it. The census list (counts of C1, tables of C2) is the check that the runtime defines the same tables: a harness may
   compare table names, leaf counts and the per-table digest of `tables.tsv` after boot.
2. Treat the rule constants of the specified areas as engine constants (settings, not Lua tables) except the 36 keys of T2 (C4).
3. For each table of C5, the system that reads it decides when it is read; until measured, read it from the table at the moment the
   system runs (the safe choice for compatibility), never copy it earlier.

### Quirks and limits

- The probe skipped the values of Java class tables (the formatter of the game's Lua stalled for ever on the limits of `Double`; the
  limits are named, not printed). Class tables hold their members lazily, so the 995 of C1 may hold Lua data under them that this walk
  did not see; the three Animal tables show that Lua data can sit inside a class table.
- One run of the dump; a second identical run was not made (the first two attempts were discarded after a stall, the third produced the file).

