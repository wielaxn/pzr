# Which lights are on: the state of switches, wall lamps, room lights and street lamps

DRAFT 2026-11-08 (spec writer, Track C output; class E read, see `spec/PROVENANCE.md`, entry `spec/render/lighting-switches.md`). Answers the owner's report of 2026-11-08 that "sometimes lights are on or off that shouldn't be" in our engine: what decides the initial state,
whether it is random, how it changes with time, power, the player and weather, and what ours does. Siblings: `lighting-sources.md` (the sources), `lighting.md` Li7, Li15, Li17, Li24, `spec/sim/electricity-generators.md` E1 to E4.

Ledger ids: render.lighting.switch.001 to render.lighting.switch.010 (`spec/ledger/lighting.tsv`).
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`).

## Behaviour

Four kinds of switchable lights exist, with four different rules: **room lights** (the ceiling light of a room, one state per room, controlled by one or more wall switches), **lamps** (a switch object that is itself a light: a wall lamp, a table or floor lamp, a wall light), **street and neon lights** (tiles marked `streetlight`: on at night only), and
**other powered lights** (a fridge or sign tile that glows while powered). Their on-state at the first load of a world is a *random roll for room lights* and *always on for lamps*; thereafter it is saved. Power decides whether an "on" light shines. No light is switched by zombies or by any non-player character in the stock.

## Inputs

The tile's light properties (`lightR`, `lightG`, `lightB`, `LightRadius`, `streetlight`, `IsMoveAble`), the room the switch is in, the grid power state (`ElecShutModifier`, `isHydroPowerOn`), generators, the night strength, the saved state of the room (`map_meta` flags), the player's actions (switch, bulb, battery),
shooting, the sandbox option `LightBulbLifespan`.

## Outputs

Per switch object: `isActivated()`; per room: the room's lights-on state (the same for every switch of the room); per light: whether it shines (the engine's active flag) and whether its overlay sprite shows (Li7).

## Rules

LS-S1. **Room lights are a per-room random state, rolled once per world.** Every room of the map gets, when the map's room data is first read for a new world, a lights-on flag that is true with chance **one in four** (25 percent) for the stock map files and with chance one in two for rooms read from the other (newer) binary map format (a map mod may use it). Measured: **62 of 328 distinct rooms with a switch were on (18.9 percent) in six worlds at five places** (`l7_a` 9 of 29, `l7_b` 10 of 45, `l7_d` 18 of 72, `l7_e` 13 of 105, `l7_f` 12 of 77; `l7_c` repeats the place of `l7_a`, `l7_a1` the place of `l7_f`); 82 are expected at 25 percent (2.2 standard deviations high: not explained; the switches made on a square without power force their room off, LS-S3, and a few rooms may be in that case), 164 at 50 percent (13 deviations away).
      **The roll is not a function of the world seed and not deterministic**: the two runs `l7_a` (seed `pzr`) and `l7_c` (seed `alpha`) started the bot at the same place and listed the same 29 rooms; **18 of the 29 agree**, and the second same-place pair (`l7_a1` seed `pzr` against `l7_f` seed `delta`, 77 rooms) agrees in 49: 67 of 106 (63.2 percent), which is what two independent draws with chance 0.25 give (62.5 percent); a deterministic roll would agree in all. The draw uses the game's general random generator, which the source seeds from system entropy, so a repeat with the same seed is expected to differ as well (not measured: no
      two runs of the same seed started at the same place). The flag is stored with the room in the saved world's room file (bit 2) and read back on load. The roll is made for every room of the map when its header is read, not when the player first sees the room, and does not depend on the time of day. Source: class E read; oracle: `l7_a` to `l7_e`. Status: verified (non-determinism between two worlds at one place, twice), measured (20 percent against the source's 25), source only (same-seed repeat).
LS-S2. **All switches of a room show the room's state.** When a room switch is made at chunk load it takes the room's flag. When one is switched, the room's flag changes and every switch of the room copies it at once. all 357 rooms listed (328 distinct) had all their switches in one state (the earlier "mixed" readings of the first probe were an identifier error of the probe). Status: verified.
LS-S3. **An unpowered room light is forced off when its switch is made.** At the moment a room switch object is made (when its chunk loads), if its square has neither electricity nor grid power the room's flag is set to false (and so every later switch of that room is off). So a chunk first loaded **after the shut-off day** (with no generator near) has all its rooms dark, and a world whose shut-off day is 0 or below has no room lit at all; rooms whose chunk was loaded
      before the shut-off keep their flag. Source: class E read; consistent with E1 and E4; oracle: not measured (needs a world past its shut-off day with a chunk not loaded before). Status: source only.
LS-S4. **A room light shines only with power.** The room light is active when the room's flag is true and the world has power: the grid is on (`isHydroPowerOn`), or a switch of the room has electricity (a generator in range, `electricity-generators.md` E7). When the grid is off and no generator reaches, the room light is dark and **the flag stays true**; a generator that starts brings it back without any switching; switching a switch with no power does nothing
      (E4). Lamps and room lights both check power once per lighting update. Verified by Li24 (0 squares in the room colour with the grid off, 26 with it on, 346 of 346 equal with a generator).
LS-S5. **Lamps are on at the start, always.** A switch object whose tile has the light properties starts activated, in every world, every time of day: 408 of 408 distinct lamps listed in six server runs (`l7_a1` 150, `l7_a`/`l7_c` the same 32, `l7_b` 59, `l7_d` 61, `l7_e` 106; wall lamps `lighting_outdoor_01_*`, the lamps and wall lights `lighting_indoor_01_10` to `_58`, `lighting_indoor_02_*`, `lighting_indoor_03_*` and the `walls_decoration_01_88` to `_91` lamps)
      were activated, whatever room they stood in. A lamp **shines** when it can be switched: it has a bulb (every stock lamp starts with one) and electricity around it, which before the shut-off day means: its square or one of the eight squares next to it (also one level down) is inside a building or under a building's roof edge, or it is a street lamp; after the shut-off day it means a generator reaches the square or a square next to it.
      Measured: 392 of the 408 lamps can be switched; the 16 that cannot (13 of 150, 3 of 59, none of the other 199; 15 of them outdoors) are lamps on free-standing posts or detached walls with no building square in the 3 by 3 around them: they are activated but dark and show no overlay. The wall lamps of the doorway house at the world start are on and powered (Li7).
      Source: class E read; oracle: servers `l7_a1`, `l7_a` to `l7_e`.
LS-S6. **The overlay needs the square seen.** A lamp's on-picture (`<tileset>_on_<n>`, Li7) shows only when the player has seen the lamp's square, the lamp is on and it can be switched with power (or has a battery with charge); a room light's own overlay shows the opposite way (an unactivated room switch shows its overlay while power is on). Source: class E read; Li7 (the sidecar `shows_on_overlay`). Status: verified (Li7).
LS-S7. **Street lamps and signs follow the night.** A tile with the flag `streetlight` that is a switch (a free-standing street lamp tile `lighting_outdoor_01_0`, `_12`, `_18` and relatives) shines only while the night strength is **at least 0.5** and the grid is up: it switches on when the night strength rises through 0.5 in the evening and off when it falls through 0.5 in the morning; it does not depend on the room flag, on a
      switch, on the player or on the clock hour. On the default start date (9 July 1993, the standard map) the night strength passes 0.5 at about 23:15 going up and at about 5:30 going down (the table of `lighting-sky.md` LS11: night strength 0.039 at 22.02, 0.413 at 23.02, 0.791 at 5.02, 0.484 at 5.52: the crossing is near 23:15 going up); the hour moves with the date and the season. The lamp that lit the open field north of town in `lg-probe1` was on at 0.0 to 5.0 and off at 5.5, 23.0 (LT6 of
      `lighting-sources.md`). With the grid off (after the shut-off day) street lamps never shine. Source: class E read; oracle: `lg-probe1` (one lamp). Status: verified for the rule at one lamp and four hours; the crossing hours by date are derived from the climate table.
LS-S8. **Other powered lights.** A fridge or freezer, a sign, a neon and any other tile with the light properties that is not a switch gets its light when the object is made: it shines when it is powered (grid before the shut-off day when it is in a building or its fascia attaches to one, a generator after) and, when the tile is a `streetlight`, only at night. A television that is on gives a blue light; a lit campfire and a lit fireplace give fire light (`lighting-sources.md` LT7). Source: class E read; not measured (no scene).
LS-S9. **What changes a light over time.** (a) The grid shut-off day (`electricity-generators.md` E1): all lamps, room lights and street lamps go dark within one lighting update after the world age passes `ElecShutModifier x 24` hours; the activated flags do not change, only the shining. (b) A generator starting or stopping within range of a switch lights or darkens it within one update (E4, E7: radius 20, vertical 3).
      (c) The player's switch or `IsoLightSwitch:setActivated`/`switchLight`: lamps take the new state; room switches flip the room. A switch with no bulb or no power ignores a switch attempt (the attempt does nothing). (d) A bulb in a player-modifiable lamp (a tile with the property `IsMoveAble`, a lamp the player picked up and placed or moved) **burns out by chance while it is on and powered**: after each period of 60 game minutes
      the lamp rolls: it fails when a random whole number from 0 to `1,000 x LightBulbLifespan - 1` is below `floor(burn minutes / 10,000)` (burn minutes counts the minutes the bulb has been on with power, starting at the lesser of the world's minutes and the grid's shut-off minutes; so nothing breaks before 10,000 burning minutes, about 7 game days, and then 1 chance in 2,000 an hour at the default lifespan 2); when it fails the bulb is gone, the lamp goes off and a "bulb burned out" sound plays at the square. Map lamps (not movable) never burn out. A lifespan of 0 or less turns burning off. (e) A battery lamp loses `0.00025 x` game minutes of its charge a minute while on; at zero it goes off.
      (f) **Shooting a lamp** (a bullet hitting the square of a movable or map lamp with a bulb) removes its bulb: the lamp goes dark and "lights shot" is counted; replacing the bulb restores it (`addLightBulb`). (g) Weather, the time of day (except street lamps), zombies, noises and the player's presence or distance change nothing. (h) There is **no flicker** of the stock lights: no light's colour or radius is animated by the game's code;
      flames are drawn as animated sprites, their light is steady (a fire's colour scales with its life when it dies). Source: class E read; not measured except (a) and (b) (E1, E4, Li24). Status: source only for (d) to (f).
LS-S10. **Saved state and joining.** A single-player world saves each switch (its activated flag, bulb, battery) with the chunk and each room's flag in the room file; loading restores them. On a server the room state is sent to joining clients with the rest of the map data; a client that is joining takes the room's state from the server. Not measured. Status: source only.
LS-S11. **Is a lamp's initial state deterministic?** Yes: every lamp starts on and the power around it is a function of the map. **Is a room light's?** No: it is random with chance 0.25 per room per new world, independent of the seed. The owner's "lights on or off that shouldn't be" therefore has two readings: a room light that is lit in a world and dark in another is the stock's own randomness;
      a lamp that is dark although the picture of the stock shows it lit, or a street lamp that is lit by day, is a difference of ours (the list below).

## Our engine today (read-only; `crates/plugins/simulation/world/src/logic/object_state/initial.rs`, `crates/plugins/runtime/renderer/shared/src/logic/world/lamps.rs`, `render_world.rs`)

The starting state of a light switch object is `on` when its tile's name starts with `lighting_outdoor` and the tile has no `streetlight` property, `off` otherwise; the render draws the on-sprite over every object that is a switch, on, and whose tileset has an `on_` picture; there is no power rule, no seen rule, no time rule and no room state.
Differences from the stock:

| # | stock | ours | effect |
|---|---|---|---|
| 1 | every lamp tile (any tileset: `lighting_indoor_01_10`..., `lighting_indoor_02_*`, `lighting_indoor_03_*`, `walls_decoration_01_88` to `_91`) starts on | built 2026-11-11: every switch whose tile has light data starts on | indoor lamps and wall lights are dark in ours where the stock has them on (150 of 150 on) |
| 2 | a room's lights are on in 25 percent of rooms (random per new world, same for all switches of the room), saved | every room switch starts off, no room state | no lit rooms at all; room light squares never lit (Li17) |
| 3 | a lamp shines only when it has power around it (building squares, fascia, generator, battery) | an on lamp always draws its overlay | 16 of 408 stock lamps (free posts) are dark and show no overlay; ours draws it; after the shut-off day all of them are dark in the stock |
| 4 | the overlay shows only when the lamp's square has been seen | drawn for any on lamp in the view | glow shown through walls of unseen buildings (Li7 note) |
| 5 | street lamps and `streetlight` tiles shine while the night strength is at least 0.5 and the grid is up | never on (street tiles start off, no night) | no street lamps at night; the street is dark in ours |
| 6 | power loss (shut-off day), generators switch every light | no power model in the render world | lights do not go out at the shut-off day |
| 7 | the lit flag of a lit room persists in the saved world | states are saved per object but there is no room flag | after a reload the stock keeps the roll; ours has none |
| 8 | bulbs of movable lamps burn out; shooting a lamp removes its bulb | none | no lamp ever fails |
| 9 | other tile lights (fridge, signs, neon) glow when powered / at night | none | missing light spots |

Quirk candidates (proposed `Q###` rows for `docs/parity/fixes.md`, text only): (1) lamps and detached lamps that are "on" but never shine (3 of 150: free posts) are on the stock's own list of dark lamps; a fix would give them power: copy, not a fix. (2) The 50 percent roll of the second map format against 25 percent of the first is an
inconsistency of the stock; copy (the stock map uses the 25 percent form).

## Measured

Runs `l7_a1`, `l7_a` to `l7_e` (server probe `tests/oracle/render/lighting/l7_light_init.lua`; the bot's spawn place differs between runs, twice the same: `l7_a` and `l7_c`; scan radius 60 squares round it, level 0): see LS-S1 and LS-S5 for the numbers. The grid was on in every run (`isHydroPowerOn` true, modifier 14 days) and the world age about 2 hours. The teleport of the bot by script does not take effect on the server (`l7_t`: the player stayed), so the place could not be chosen.
See "Measured (continued)" at the end for the seed series (if it exists).

## Edge cases

- A room with two switches in different rooms of one building: each room has its own state; a switch in a doorway square belongs to the room of the square it stands on.
- The first world start has the clock at 9:00 on 9 July 1993: the street lamps are off at the start (night strength 0), which is why the doorway scenes show them dark.

## Randomness

Room lights: one yes-or-no draw with chance 0.25 per room per new world, unseeded. Bulb burn-out: per hour a draw with probability `burn minutes / 10,000 / (1,000 x lifespan)` per movable lit lamp. Everything else is deterministic.

## Lua-visible API

`IsoLightSwitch:isActivated()`, `setActivated(bool)`, `toggle()`, `switchLight(bool)`, `canSwitchLight()`, `hasLightBulb()`, `getBulbItem()`, `addLightBulb(char, item)`, `removeLightBulb(char)`, `getPower()`, `setPower`, `getUseBattery()`, `setUseBattery`, `getHasBattery()`, `addBattery`, `hasGridPower()`; `IsoGridSquare:switchLight(bool)`, `haveElectricity()`, `hasGridPower()`, `isNoPower()`; `IsoRoom:getLightSwitches()`, `hasLightSwitches()`,
`createLights(bool)`; `IsoWorld:isHydroPowerOn()`, `setHydroPowerOn(bool)`; sandbox `ElecShut`, `ElecShutModifier`, `LightBulbLifespan`; event hooks in the shipped Lua call these from the context menu.

## Harness

`python3 tests/oracle/render/lighting/read_l7.py l7_a l7_b ...` (per run: switches, rooms, rooms on). Our version: the state of every light switch of the same map region (the doorway house, the shop block of `r_lt_*` scenes) read from our world, compared with these rules: lamps on; room lights 25 percent over many worlds; street lamps by night strength.


## As built, 2026-11-11 (round 3)

Rows 1 to 5 of the difference list are built (lamps on at start by their tile's light data, the room roll of one in four per room, the seen rule, the street lights by night strength, grid power by the building squares round a lamp); rows 6 (shut-off day, generators), 7 (the roll kept in the save),
8 (bulbs) and 9 are not. The room roll is made from the world seed and the room (deviation D210), not unseeded, and is not saved (it is the same on every start of one seed). A picture of a scene that lists switch states (`--stock-lights`) takes them as given and counts a room switch it does not list as off.
See `lighting-sources.md`, "As built, 2026-11-11 (round 3)", for the numbers.

## As built, 2026-11-11 (round 4)

LS-S6's opposite picture of a room switch is built (`render.lighting.switch.010`): a switch whose tile has no light data draws its on-picture while its room's light is off and power reaches it (a building square within one square of it), a lamp while it is on, both only on a seen square. Against the `lights` listing of every stock sidecar (4,482 switches; `shows_on_overlay` equals the rule in every row: lamps 989 shown, room switches 446 shown, none shown against it). The stock's indoor lamps that showed on 17 to 27 percent
of the sidecars were the room switches of the unlit rooms. Origin: ported (class E read: yes), oracle-confirmed.
