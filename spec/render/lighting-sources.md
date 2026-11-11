# Light sources

DRAFT 2026-11-08 (spec writer, Track C output; class E read, see `spec/PROVENANCE.md`, entry `spec/render/lighting-sources.md`). Siblings: `lighting-grid.md`, `lighting-sky.md`, `lighting-draw.md`, `vision-darkening.md`, `lighting-switches.md` (which lights are on).
The per-source numbers measured earlier stay in `lighting.md` (Li8 plain source, Li15 wall lamp, Li16 fire, Li17 room light, Li18 held light, Li24 generator, Li25 vehicle, Li28 fireplace); this file lists every source the game has, what makes the colour and the
radius, and fills the gaps.

Ledger ids: render.lighting.source.002 to render.lighting.source.014 (`spec/ledger/lighting.tsv`).
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`).

## Behaviour

A *source* is a colour, a radius in whole squares, a square (and level), an on-state, and optionally a limited life and a building it is local to. The engine lights the squares around it by a linear fall-off in the octagon distance (Li8) and
combines it with the ground light by the larger value per channel (Li9). Everything below is "what makes a source and with which colour and radius". Held lights, vehicle lights and the room light are not plain sources: the engine has separate
forms for them (cone lights and room lights).

## Rules

LT1. **The plain source.** `IsoLightSource.new(x, y, z, r, g, b, radius)` (and the lamppost list `getCell():addLamppost(source)`, `removeLamppost`) makes a source on square (x, y, z) with colour channels r, g, b as fractions and an integer radius. A source can have a
     life in lighting frames (the temporary form: the muzzle flash, LT10) and can be local to a building. Source: class E read, oracle: Li8.
LT2. **The colour is doubled and held at 1; the radius is held at 20.** The engine receives `min(1, 2 x channel)` for each channel of every source and `min(radius, 20)`. A tile light of the data (LT3) with the channel byte 128 is therefore full strength, and a source made by the Lua
     constructor with channel 0.25 gives the byte 127. Oracle (run `lg-misc`, scene `r_lg_lampcol`, a plain source of radius 5 on a black ground): the colour (0.25, 0.1, 0.4) gives at the source square the bytes (127, 51, 204) and one square away (101, 40, 163), the fall
     off of Li8; (0.5, 0.3, 0.9) gives (255, 153, 255); (0.05, 0.2, 0.0) gives (25, 102, 0). All three phases equal `floor(255 x min(1, 2 c) x (1 - d/5))` in every one of the 11 squares read per phase. The wall lamp's (255, 200, 160) of Li15 is the tile's (255, 100, 80) doubled; the fire's (255, 89, 0) of Li16 is the
     fire's own (0.61, 0.175, 0) doubled. Status: verified (3 of 3 phases, 33 squares); corrects Li8's "whole numbers" remark (`lighting-sky.md` LS-N1).
LT3. **Lights defined by tiles (data).** A tile that has the properties `lightR`, `lightG`, `lightB` (0 to 255) and `LightRadius` (1 to 60) is a light: 1,352 of the stock's 60,871 tiles. The colour is the three bytes divided by 255; the engine doubles it (LT2). The 3,682 tiles with the flag `streetlight`
     (neon signs, shop and street signs, street lamps; 1,352 of them have colours) are on only at night and with grid power (LT6). The colour table is by tile family: wall lamp `lighting_outdoor_01_34` to `_41` and relatives (255, 100, 80), radius 5 or 6; indoor lamps `lighting_indoor_01_10` and others (181, 45, 70) or (240, 240, 200), radius 6;
     street lamps `lighting_outdoor_01_0`, `_18`, `_12` (255, 80, 20) radius 13, 50 (held to 20) or unset; neon theatre signs (115, 30, 30), (115, 75, 30), (30, 50, 115), (30, 115, 55), (115, 30, 100), (105, 105, 105), radius 3; sign tiles (20 to 150 per channel), radius 1 to 4; fridges (100, 100, 100) radius 2;
     large radius 60: `appliances_com_01_136` to `_145` (255, 80, 20). The complete list is the tile dump (`.local/golden/tiles_dump`, rows with `lightR`); an implementation reads the tile data at load, it does not copy a table. Source: data (class A) read from the tile dump; oracle: the wall lamp's (255, 200, 160) (Li15)
     and the street lamp measured below (LT6).
LT4. **Which tiles make a light switch object.** A tile of the tile type `lightswitch` becomes a light switch object. A switch whose tile has the light properties is a *lamp*: a plain source of its own on its own square with radius from `LightRadius` (default 10 when the tile has none for a map object, 8 for
     one made at run time); a switch whose tile has none is a *room switch*: it controls the room light of its room (LT5). Any other tile with the light properties (a sign, a fridge, a neon) gets a plain source when the object is made, on when the object is powered (LT6) and, for `streetlight` tiles, at night. Source: class E read; oracle: the l7 runs (`lighting-switches.md`).
LT5. **Room lights.** A room that has a light switch gets one light per rectangle of the room, built when its chunk loads: a *room light* that lights every square of the rectangle with one colour (Li17: 229, 216, 209 of 255 whatever the distance) and shines into the squares just outside its windows and doors, local to the building. The light is on when the room's
     state is on and there is power (`lighting-switches.md` LS-S1 to LS-S4). Source: class E read; oracle: Li17.
LT6. **Power for a light.** A light that is switched on shines when (a) a world switch is on and the grid is up, or (b) a generator reaches it (`electricity-generators.md` E7: radius 20, vertical 3), or (c) it is a battery lamp with charge. Before the shut-off day a lamp or switch counts as having grid power only when it is
     inside a building, on a building's roof edge (a fascia attached to a building square), or a street lamp; after the shut-off only a generator gives it power (the squares around it, one step in every direction, count). A street lamp (`streetlight`) shines only while the night strength is at least 0.5 and the grid is up.
     Oracle (run `lg-probe1`, the open field north of town at x 10630, y 9278 on the default date): a source colour of about (255, 160, 40) at 58 percent of its strength lights the square 2 east of the player at the hours 0 to 5.0, when the night strength is 0.77 to 1; at 5.5 (night 0.48) the square reads the plain ground; at 23.0 (night 0.41) it reads the plain
     ground. (255, 160, 40) is the street lamp's tile colour (255, 80, 20) doubled, 58 percent is one minus the distance over the radius. Status: verified (the colour and the night rule; the exact lamp position is in the probe rows).
LT7. **Fires.** A burning fire object (a campfire, a burning tile, a fire a player lit) is a plain source of colour (0.61, 0.175, 0) (bytes 255, 89, 0 after LT2) and radius 5, or the fire's own radius when it is a permanent fire; while it dies (life stage 5) the colour is scaled by the fire's alpha. Li16 (exact on 225 squares). A fireplace or stove-fire that is lit is a
     plain source of the fire colour (255, 136, 90) with radius `floor(1 + 7 x min(fuel, 60) / 60)`: 1 for fuel 0 to 5, 2 at 10, 3 at 20, 4 at 30, 5 at 40, 8 at 60 and above: Li28 reproduces this table exactly (0 to 100 fuel measured). A television that is on has a plain source (0, 0, 1) (blue 255 after LT2) with the radius the television's
     script gives (source only: no television was made in the oracle). Source: class E read; oracle for the fire and the fireplace.
LT8. **Held lights.** The items in the primary hand, the secondary hand and the attached slots (belt, back and hotbar slots) that are emitting light are lit up to four per player (hands first, secondary before primary). The colour is always (1.0, 0.8235294, 0.7058824) = (255, 210, 180) of 255; the item gives the strength, the range, the angle term (the item's torch dot, `getTorchDot()`) and whether it is a cone
     (`isTorchCone`); the cone law is Li18. The lights exist for the local player when alive and either not in a vehicle or aiming; in multiplayer for every other visible player too (an invisible admin's light is shown to the admin and to admins who see invisible players). Source: class E read; oracle: Li18 (the colour, the K, 12,154 squares).
LT9. **Vehicle lights.** Each lit headlight, tail light and light-bar part of a vehicle is one cone light; the colour, intensity, range and cone angle come from the vehicle script and the part; a tail light shines to the rear. Only headlights light squares in the oracle (Li25). A vehicle with a light bar and the bar on has two plain sources of radius 8 (the left one blue, the right one red) that
     follow the vehicle's squares (one per side, replaced when the vehicle moves to another square). Source: class E read; Li25 for the headlights; the light-bar sources are source only.
LT10. **The muzzle flash.** Firing a gun (when the flash happens: the weapon's flash chance) adds a temporary source on the shooter's square: radius 18, life 6 lighting frames (6 x frame rate / 30 real frames, 0.2 s), colour `(0.8 k, 0.8 k, 0.6 k)` before the doubling with `k = max(0.2, night strength x 0.8)`; indoors `k` is at least `1 - ground light of the square`. So by day (k = 0.2) the flash is a small
      (0.32, 0.32, 0.24) after doubling, and at night full white-yellow. Source: class E read; not measured (needs a firearm). Status: source only.
LT11. **A burning character.** A character on fire carries a plain source (0.61, 0.175, 0), radius 8, that follows its square (created when it starts to burn, removed when it stops). Source: class E read; not measured.
LT12. **A player-made light (a thumpable lamp, a lantern on a post).** A player-built lamp with fuel has a plain white source of the radius its script gives and a life from the fuel left; it follows the object's square. Source: class E read; not measured.
LT13. **Lightning and flares** are not sources; they change the sky light (`lighting-sky.md` LS7, LS8). **The moon** adds no source; it raises the ambient floor by 0.075 x moon x night strength (LS1).
LT14. **Source lights on squares the player has not seen.** The engine lights squares near a source whether or not the player has seen them (Li9); a *light switch's overlay* (Li7) and a light *switch's own* contribution need the square seen (`lighting-switches.md` LS-S6). Status: verified (Li9, Li15).

## Edge cases

- A radius of 0 or below: no squares but the source's own are lit; a radius above 20 is held to 20 (street lamps with LightRadius 50 light 20 squares).
- A source on a level above or below the player's level lights only its own level (Li27).
- Two sources on one square: the larger channel wins (Li9), they do not add.

## Randomness

None in the light of a source. The muzzle flash happens by the weapon's chance; the flame colour is not randomised.

## Lua-visible API

`IsoLightSource.new(x, y, z, r, g, b, radius)`, fields `x, y, z, r, g, b, radius, active` and `setActive`, `setRadius`, `setR`, `setG`, `setB`, `getRadius`, `isActive`, `getSwitches`, `isHydroPowered`, `clearInfluence`; `getCell():addLamppost(light)` or `addLamppost(x, y, z, r, g, b, radius)`, `getCell():removeLamppost(light)`, `getLamppostPositions()`,
`getLightSourceAt(x, y, z)`; `IsoLightSwitch:setActivated(bool)` / `isActivated()` / `switchLight(bool)` / `toggle()` / `canSwitchLight()` / `hasLightBulb()` / `addLightBulb` / `removeLightBulb` / `getLights()` / `createLightSource(r, g, b)` / `setPower`, `getPower`, `getUseBattery`, `getHasBattery`;
`IsoGridSquare:switchLight(bool)`, `hasLitCampfire()`, `getCampfire()`; `InventoryItem:isEmittingLight()`, `canEmitLight()`, `getLightStrength()`, `setLightStrength`, `getLightDistance()`, `setLightDistance`, `getTorchDot()`, `isTorchCone()`, `setTorchCone`; `IsoPlayer:getActiveLightItems()`, `getTorchStrength()`;
`IsoFire:getLightRadius()`, `setLightRadius(n)`, `getLightSource()`; `BaseVehicle:getHeadlightsOn()`, `setHeadlightsOn`, `getLightCount()`, `getLightByIndex(i)`, `setStoplightsOn`, `setLightbarLightsMode`, `getHeadlightCanEmmitLight()`; `IsoWorld:isHydroPowerOn()`, `setHydroPowerOn(bool)`; `IsoGridSquare:haveElectricity()`, `hasGridPower()`, `isNoPower()`.

## Harness

`tests/oracle/render/lighting/check_lighting_new.py` sections `lampcol` (LT2: 33 squares), `streetlamp` (LT6, reads `lg-probe1`), `tiles` (LT3: counts of tiles with `lightR`, 1,352; with `streetlight`, 3,682, against the tile dump). The older checker covers Li8 to Li28.


## As built, 2026-11-11 (round 3, Track P, origin: ported; class E read: yes, paths in `.local/class-e-reads/lighting-2026-11-11b.txt`)

Measured against the stock's own per-square light (the `squares` list of a stock sidecar holds each listed square's red, green and blue; 20 states of `r_lt_switch` in the run `lt-e8`, 346 squares each, the switch states of the sidecar's `lights` list taken as inputs):

- **A lamp** (a switch whose tile has light data) is a source on its own square: colour the tile bytes doubled and held at 255, then made whole bytes, then each square the floor of the byte times `1 - d / R` with `d` the octagon distance (LT2, Li8; the quantisation order is measured:
  127 at the source reads 101 one square away, not 102). It shines when it is activated, has grid power (a building square lies within one square of it, also one level down) and its own square is seen; a street light only at night strength 0.5 and above. The wall lamp
  of the doorway house reads exactly in every square round it (all squares of its radius that are seen). A lamp's light reads as the ground does at the edge of what was seen: an unseen square beside a seen one gets `k / (k + 1)` of it (the squares of `r_co_night_a1` beside the lamp that are unseen read 0 in the stock);
  a plain source (a fixture: sign, fridge, neon; a script-made source) lights unseen squares as before (LT14).
- **A room light** is on when its switch's room state is on (the sidecar lists the state of every room switch in the picture's radius; a switch not listed counts as off). A lit room's squares read (229, 216, 209), the squares at the edge of what was seen the fractions of it (114, 152), and outside the room
  the colour falls off linearly over 7 squares from the room's edge squares along a clear line (windows and open doors; exact on 14 of 15 squares of the east side of the doorway house's room, 7 squares in 18 elsewhere do not fit the octagon distance: a spill from a window square to a square one off the straight line reads
  two squares of fall-off, not 1.41; not fitted yet). Result: the mean absolute square error of `r_lt_switch` `asis` fell from (40.2, 36.5, 34.6) levels to (6.4, 6.3, 6.4); the squares in the rows beside it that remain wrong are lit by rooms the sidecar does not list (switches beyond its radius).
- **Not built**: the grid power-off state (in `power_off` the stock's room lights go dark and the outdoor lamp stays on; our grid is always on), generators, the television's light (a random flicker in the stock), vehicle lights, fire and fireplace sources, the shut-off day, street lamps' overlay at night, the room switch's own overlay (shown while its room is off).
