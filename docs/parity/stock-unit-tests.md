# The stock's Unit Tests

Written by `python3 tools/parity/unit_tests/inventory.py --write` (and by `compare.py`); do not edit by hand. Status columns are those of the latest stock and our runs
([unit-tests-status](unit-tests-status.md) has the counts and the failures by cause). The same rows, machine readable: `spec/ledger/unit_tests.tsv`.
Found 2026-11-16 (owner): the shipped Debug Menu has a Unit Tests button; the owner wants every test of it to pass on our engine, so the suite is a built-in conformance suite.

## How the stock defines and runs them (observed from the shipped Lua; no code copied)

- **Where.** The Debug Menu (debug mode only, the Dev tab) has a **Unit Tests** button. It opens a window titled "Unit Tests" with a column of category buttons on the left, one list on the right
  and a Close button. The window registers **one category, "Timed Actions"**, so the left column has one button. (Spec: `spec/ui/debug-mode.md` DB71 to DB79.)
- **What the list is.** The category is a table of named tests, 82 of them. At the top of the list are "Run All Tests" and "Stop" buttons; below, each test has a label (its name), a **Run** button
  and a result label that starts "Untested". The list is in the order the tests were added to the table, which is the order of the shipped file (measured: the stock's list starts with
  `apply_bandage` and ends with `fishing_spear`, as the owner's screenshot shows at its end); the window's list on ours must show the same order.
- **What a test is.** Each test has a `run` step and, for one test only, a `validate` step. `run` puts the world in a known state and queues one timed action of the player: it takes a square near the player (mostly two east and two south of it; the window, door and
  fireplace tests two east and two north; the tree test two north), strips everything but the floor from it, builds the objects the test needs (a generator, a barbecue,
  a window with a frame, a trap, a plowed field...) through the engine's own object classes or through the shipped build placement, puts the items it needs in the inventory and hands, and then queues
  walking next to the object and the shipped timed action that does the thing (light, take, place, barricade, harvest...). Before each test the harness of the window restores the player's health,
  empties the inventory, takes off all clothes, empties both hands, makes the player say the test's name, and turns the build cheat off.
- **When it passes.** The runner polls the player's action queue every update. When the queue is empty the test is over: the optional `validate` step runs (only `take_generator` has one: the
  generator must be in the inventory), the window's next test starts after a pause of one second, and the player is walked back to the start square. **A test fails when the shipped Lua reports a Lua
  error while it runs** (the window replaces the global error hook the engine calls on a Lua error, which marks the running test "Fail"), or when `validate` answers false. A test passes
  ("Success (Ns)") when the queue drained and no error was reported. Most tests check nothing about the outcome: an action that ends without a Lua error is a pass, whether or not the world changed.
  A test whose action never ends stays "Started"; the window has no time limit (the Stop button empties the pending list but not the running action).
  **In debug mode the first Lua error also opens the Lua debugger and pauses the world** until Resume is pressed (measured), so the window's Run All stops at the first failing test unless that is switched off.
- **Statuses.** The result label shows `Untested` (grey), `Started` (yellow), `Success (N.Ns)` (the good colour) or `Fail (N.Ns)` (the bad colour); the seconds are the test's own time. Error text is not
  shown in the window; it is in the game's console and log, after the line `TEST: <name>` the runner prints at the start of each test.
- **Not in the window.** The same folder holds three more test files. Two global functions of the map-object test file (`MapObjectTestCampfire`, `MapObjectTestFarming`: a sprite placed in the world must
  become the shipped campfire or farming object with the right state and global object; they raise a Lua error on a wrong value), and the recipe test file's console functions (`RecipeTestAll`, `RecipeTestOne`
  walk every recipe through the crafting action and print `ERROR` lines; `RecipeTestAvailableItems`, `RecipeTestNumberOfTimes` and `RecipeTestSelectedItem` print PASSED or FAILED). They are called by hand from
  the debug console. Our harness runs the five quick ones as "console tests" (listed after the window tests); `RecipeTestAll` is not run (one crafting action per recipe, hours).

## How we run them

`python3 tools/parity/unit_tests/run_stock.py` (the stock, through `tools/oracle/ui_oracle.py`: debug mode, silent, scratch profile, resource guard, client lock; never Steam) and
`python3 tools/parity/unit_tests/run_ours.py` (our window client on a private display, `-nosound -debug`). Both run **the same Lua body** (`tests/oracle/ui/unit_tests/unit_tests_body.lua`): it plays the creation
screens, stands the player on an open grass square, opens the Debug Menu, presses **Unit Tests** and then presses every **Run** button in turn (pass `single`) and **Run All Tests** (pass `all`), reading the
result label. A test the harness has to stop after 150 seconds is recorded as `hang`. `python3 tools/parity/unit_tests/compare.py` writes the comparison page; `check.py` is the gate.

## Category and counts

One category in the window: **Timed Actions**, 82 tests in 20 groups (our grouping; the window shows no groups): Health 1, Battery charger 3, Generators 6, Barbecue 10, Corpses 2, Explosives 2, Water 1, Windows and curtains 5, Doors 4, Barricades 4, Cleaning 2, Vegetation 8, Graves 3, Destroying 4, Compost 2, Campfire 6, Fireplace 5, Traps 5, Farming 7, Fishing 2. Plus 5 console tests.

## Tests by first cause

| Cause (first area) | Tests | What it is | Milestone | Task that builds it |
|---|---|---|---|---|
| health | 1 | the body's wounds and dressings | H2 | H2 (health, injuries, wounds, healing) |
| power | 6 | generators and the electric grid | F7 | F7 (electricity and water) |
| objects | 10 | the world object kinds with their own behaviour (battery charger, barbecue) | F4 | F4 (stoves, washers, jukebox, battery charger) |
| fire | 11 | lighting, burning and putting out fires | F6 | F6 (fire: spread, burning, extinguishing) |
| corpses | 2 | the dead body object and its items | E5 | E5 (the corpse body is not built) |
| doors | 13 | doors, windows, curtains and barricades in the world | F2 | F2 (open, close, break in, barricade; curtains and barricades are not built) |
| building | 6 | the build placement system and the buildable objects (graves, crates, compost, campfire kit) | I2 | I2 (building and carpentry) |
| destroy | 4 | destroying and dismantling world objects with tools | I2 | I2 (building and carpentry) |
| erosion | 7 | the vegetation layer: bushes, vines, grass | J3 | J3 (seasons and the erosion effects on the world) |
| trees | 1 | trees as objects that can be chopped | J3 | J3 (tree and ground effects) with I2 |
| globalobjects | 2 | the global object systems (campfire, farming, trap, rain barrel) over world objects | I3 | checklist farming.impl.engine (the systems' Lua names exist; save, load, ticks are not built) |
| farming | 7 | plowing, planting, growing and harvesting crops | I3 | I3 (farming) |
| traps | 5 | animal traps, bait and catches | I4 | I4 (foraging, fishing, trapping) |
| fishing | 2 | fishing with a rod or a spear | I4 | I4 (foraging, fishing, trapping) |
| fluids | 1 | containers of water and the rain barrel | F7 | F7 (electricity and water) and the fluid containers |
| blood | 2 | blood splats on the ground and their cleaning | E5 | world floor decals; no task yet |
| explosives | 2 | placed and picked up pipe bombs | F6 | F6 with I4 (traps); no task yet |

## The window's tests

| Group | Test | What it exercises | Engine areas (first = cause) | Stock | Ours |
|---|---|---|---|---|---|
| Health | `apply_bandage` | bandage the player's left forearm | health, queue | pass | hang |
| Battery charger | `activate_car_battery_charger` | switch on a charger holding a car battery, two squares away | objects, power, queue | pass | hang |
| Generators | `activate_generator` | start a connected generator that has fuel | power, queue | pass | hang |
| Generators | `fix_generator` | repair a half-broken generator with electronics scrap at electrical skill 4 | power, queue | pass | hang |
| Barbecue | `bbq_remove_propane_tank` | take the propane tank out of a gas barbecue | objects, queue | pass | hang |
| Barbecue | `bbq_insert_propane_tank_ground` | put a tank lying on the ground into a gas barbecue | objects, queue | pass | hang |
| Barbecue | `bbq_insert_propane_tank_inventory` | put a tank from the inventory into a gas barbecue | objects, queue | pass | hang |
| Barbecue | `bbq_turn_on` | switch a gas barbecue on | objects, fire, queue | pass | hang |
| Barbecue | `bbq_turn_off` | switch a lit gas barbecue off | objects, fire, queue | pass | hang |
| Barbecue | `bbq_add_charcoal` | add charcoal as fuel to a charcoal barbecue | objects, queue | pass | hang |
| Barbecue | `bbq_add_book` | add a book as fuel to a charcoal barbecue | objects, queue | pass | hang |
| Barbecue | `bbq_light_book_lighter` | light a charcoal barbecue from a book with a lighter | fire, objects, queue | pass | hang |
| Barbecue | `bbq_light_kindle_lighter` | light a charcoal barbecue by drilling a notched plank with sticks | fire, objects, queue | fail | hang |
| Barbecue | `bbq_light_gas_lighter` | light a charcoal barbecue with petrol and a lighter | fire, objects, queue | pass | hang |
| Corpses | `grab_corpse` | pick a dead body up from the floor | corpses, queue | pass | hang |
| Corpses | `burn_corpse` | burn a dead body with a lighter and petrol | corpses, fire, queue | pass | hang |
| Explosives | `place_pipebomb` | place a remote pipe bomb on the floor | explosives, queue | pass | hang |
| Explosives | `take_pipebomb` | pick a placed pipe bomb up | explosives, queue | pass | hang |
| Generators | `connect_generator` | plug a generator into the grid | power, queue | pass | hang |
| Generators | `disconnect_generator` | unplug a connected generator | power, queue | pass | hang |
| Generators | `add_fuel_to_generator` | pour petrol from a can into a generator | power, fluids, queue | pass | hang |
| Generators | `take_generator` | pick a generator up into the inventory (checks the item arrived) | power, queue | fail | hang |
| Water | `add_water_to_rainbarrel` | empty a full water bottle into a small rain barrel built from its map sprite | fluids, globalobjects, queue | fail | hang |
| Windows and curtains | `add_sheet_to_window` | hang a sheet on a window | doors, queue | pass | hang |
| Windows and curtains | `remove_sheet_from_window` | take a sheet off a window | doors, queue | pass | hang |
| Windows and curtains | `remove_broken_glass` | clear the glass of a smashed window | doors, queue | pass | hang |
| Doors | `close_door` | close an open door | doors, queue | pass | hang |
| Doors | `open_door` | open a closed door | doors, queue | pass | hang |
| Doors | `close_curtain_on_closed_door` | open or close the curtain on a closed door | doors, queue | fail | hang |
| Doors | `close_curtain_on_open_door` | open or close the curtain on an open door | doors, queue | fail | hang |
| Windows and curtains | `close_window` | close an open window | doors, queue | pass | hang |
| Windows and curtains | `open_window` | open a closed window | doors, queue | pass | hang |
| Barricades | `barricade_window_plank` | nail a plank over a window with a hammer and nails | doors, queue | pass | hang |
| Barricades | `barricade_window_metal` | weld a metal sheet over a window with a blowtorch | doors, queue | pass | hang |
| Barricades | `unbarricade_window_plank` | pull a plank barricade off a window with a hammer | doors, queue | pass | hang |
| Barricades | `unbarricade_window_metal` | cut a metal barricade off a window with a blowtorch | doors, queue | pass | hang |
| Battery charger | `connect_battery_to_charger` | put a car battery into a charger | objects, queue | pass | hang |
| Battery charger | `place_battery_charger` | place a car battery charger on the player's own square | objects, queue | pass | hang |
| Cleaning | `clean_blood_dishcloth` | clean a square with a dish cloth and bleach | blood, fluids, queue | pass | hang |
| Cleaning | `clean_blood_mop` | clean a square with a mop and bleach | blood, fluids, queue | pass | hang |
| Vegetation | `clear_ashes` | shovel burnt ground (ashes) away | erosion, queue | pass | hang |
| Vegetation | `remove_bush_axe` | cut a bush down with an axe | erosion, queue | pass | hang |
| Vegetation | `remove_bush_knife` | cut a bush down with a hunting knife | erosion, queue | pass | hang |
| Vegetation | `remove_bush_hands` | pull a bush out bare handed | erosion, queue | pass | hang |
| Vegetation | `remove_vine_axe` | cut wall vines away with an axe | erosion, queue | pass | hang |
| Vegetation | `remove_vine_knife` | cut wall vines away with a hunting knife | erosion, queue | pass | hang |
| Vegetation | `remove_grass` | pull a grass tile up | erosion, queue | pass | hang |
| Vegetation | `chop_tree` | chop a tree down with an axe | trees, queue | pass | hang |
| Graves | `dig_grave` | dig an empty grave with a shovel through the build placement | building, queue | pass | hang |
| Graves | `bury_corpse` | bury a dead body in an empty grave | building, corpses, queue | fail | hang |
| Graves | `fill_grave` | fill an empty grave in | building, queue | fail | hang |
| Destroying | `destroy_crate` | smash a wooden crate with a sledgehammer (its contents must not be destroyed) | destroy, building, queue | pass | hang |
| Destroying | `destroy_curtain` | smash a curtain on a window with a sledgehammer (the curtain item must drop) | destroy, doors, queue | pass | hang |
| Destroying | `destroy_window_frame` | smash a window frame with a sledgehammer (its curtain drops, its barricade goes) | destroy, doors, queue | pass | hang |
| Destroying | `dismantle_crate` | dismantle a wooden crate with a saw and a screwdriver (its contents must not be destroyed) | destroy, building, queue | pass | hang |
| Compost | `place_compost` | place a compost bin through the build placement | building, queue | pass | hang |
| Compost | `get_compost` | fill an empty sandbag from a compost bin | building, queue | pass | hang |
| Campfire | `place_campfire` | place a campfire from a kit through the build placement | building, globalobjects, fire, queue | fail | hang |
| Campfire | `remove_campfire` | take a campfire away | globalobjects, fire, queue | pass | hang |
| Campfire | `campfire_add_book` | add a book as fuel to a campfire | globalobjects, fire, queue | pass | hang |
| Campfire | `campfire_light_book_lighter` | light a campfire from a book with a lighter | fire, globalobjects, queue | pass | hang |
| Campfire | `campfire_light_gas_lighter` | light a campfire with petrol and a lighter | fire, globalobjects, queue | pass | hang |
| Campfire | `campfire_light_notched` | light a campfire by drilling a notched plank with sticks | fire, globalobjects, queue | fail | hang |
| Fireplace | `fireplace_add_book` | add a book as fuel to a fireplace | fire, objects, queue | fail | hang |
| Fireplace | `fireplace_light_book_lighter` | light a fireplace from a book with a lighter | fire, objects, queue | fail | hang |
| Fireplace | `fireplace_light_gas_lighter` | light a fireplace with petrol and a lighter | fire, objects, queue | fail | hang |
| Fireplace | `fireplace_light_notched` | light a fireplace by drilling a notched plank with sticks | fire, objects, queue | fail | hang |
| Fireplace | `fireplace_extinguish` | put a lit fireplace out | fire, objects, queue | fail | hang |
| Traps | `place_trap` | place a cage trap through the build placement | traps, building, globalobjects, queue | pass | hang |
| Traps | `remove_trap` | take a placed trap away | traps, globalobjects, queue | pass | hang |
| Traps | `add_bait_to_trap` | put bait into a trap | traps, globalobjects, queue | pass | hang |
| Traps | `remove_animal_from_trap` | take a caught animal out of a trap | traps, globalobjects, queue | fail | hang |
| Traps | `remove_bait_from_trap` | take the bait out of a trap | traps, globalobjects, queue | fail | hang |
| Farming | `farming_plow` | plow a plot with a hand shovel through the build placement | farming, building, globalobjects, queue | pass | hang |
| Farming | `farming_seed` | sow tomato seeds on a plowed plot | farming, globalobjects, queue | fail | hang |
| Farming | `farming_fertilize` | fertilize a seeded plot | farming, globalobjects, queue | pass | hang |
| Farming | `farming_water` | water a seeded plot from a watering can | farming, fluids, globalobjects, queue | fail | hang |
| Farming | `farming_harvest` | harvest a plot grown six steps by the farming system | farming, globalobjects, queue | pass | hang |
| Farming | `farming_cure_flies` | spray a plot that has flies | farming, globalobjects, queue | fail | hang |
| Farming | `farming_remove` | dig a plant out with a shovel | farming, globalobjects, queue | pass | hang |
| Fishing | `fishing_rod` | fish with a rod and tackle on open ground | fishing, queue | fail | hang |
| Fishing | `fishing_spear` | fish with a crafted spear on open ground | fishing, queue | fail | hang |

## The console tests (not in the window)

| Group | Test | What it exercises | Engine areas | Stock | Ours |
|---|---|---|---|---|---|
| Map objects | `MapObjectTestCampfire` | a campfire sprite placed in the world becomes the shipped campfire object with its container, state and a global object | globalobjects, fire | fail | fail |
| Map objects | `MapObjectTestFarming` | the farming sprites (plowed, destroyed, seeded, seedling, seed-bearing) become farming objects with the right state and a global object | farming, globalobjects | fail | fail |
| Recipes | `RecipeTestAvailableItems` | a recipe's lists of available and needed items count the items that are too few | queue | fail | fail |
| Recipes | `RecipeTestNumberOfTimes` | water in two mugs counts as two uses of a recipe | fluids, queue | fail | fail |
| Recipes | `RecipeTestSelectedItem` | crafting uses the item the player selected among equal ingredients | queue | fail | fail |
