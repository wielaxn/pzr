# Sky light: how the climate becomes the ground light

DRAFT 2026-11-08 (spec writer, Track C output; class E read, see `spec/PROVENANCE.md`, entry `spec/render/lighting-sky.md`). Part of the whole-lighting research of
`docs/plans/to-playable.md` phase 1 item 5. Siblings: `lighting-grid.md` (the grid and the vertices), `lighting-sources.md` (every light source), `lighting-draw.md` (how the light reaches the pixels),
`vision-darkening.md` (what the player sees and what is black). The older measured laws are in `lighting.md` (Li8 to Li28); this file explains them and corrects two of them (LS-N1, LS-N2).

Ledger ids: render.lighting.sky.001 to render.lighting.sky.012 (`spec/ledger/lighting.tsv`).
Tier: exact for the laws marked exact (the oracle reproduces every sample); source only where marked.
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`).

## Behaviour

The ground light of an open square (a square outside, seen) is a colour that the client computes once a frame from the climate numbers it holds, for the local player. It is not computed per square:
every open square the engine lights from the sky gets the same colour (`lighting-grid.md` LG2), and the grid then spreads it into buildings. The colour has three steps: an *ambient* number that the
night, the moon, the sandbox option and the player's traits move; a *colour factor* made of the climate's global light colour, its alpha and its desaturation; and a doubling that is held at 1.
Lightning and flares act on the same numbers for a short time. Weather and the time of day reach the squares only through these numbers.

## Inputs

The climate numbers the client holds for the local player (`getClimateManager()`): ambient, night strength, daylight strength, desaturation, global light intensity (not used by the squares), cloud, fog,
precipitation, the global light colour (red, green, blue, alpha; exterior and interior colours); the moon float (0, 0.25, 0.5, 0.75, 1 over the eight phases, `getClimateMoon():getMoonFloat()`); the sandbox
option NightDarkness (1 to 4, default 3); the player's traits (Night Vision); the always-day cheat; a lightning strike; world flares.

## Outputs

The *sky light level*: one colour (three bytes) that the lighting engine receives as the light of every open square. `getGameTime():getSkyLightLevel(playerIndex)` returns it as one integer
`0xRRGGBB` with the red channel in the high byte. **The engine reads the low byte as red**, so the value's red byte reaches the squares as blue and its blue byte as red: this is the "red reaches
the squares as blue" of `lighting.md` Li11, now explained (LS6).

## Rules

LS1. **The ambient number.** Let A be the client's ambient value (0 to 1), N its night strength, moon the moon float and `nd` the sandbox NightDarkness option. The *ambient floor* is
     `f = base(nd) + 0.075 x moon x N`, with base 0, 0.07, 0.15 and 0.25 for nd = 1, 2, 3 and 4 (default 3). If the local player has the Night Vision trait and A is below 0.2, A is first raised to 0.2.
     The ambient used for the sky light is `A' = f + (1 - f) x A`. Source: class E read; oracle: the ground law of `lighting.md` Li10 is this rule written out (2 x A' = 0.3 + 1.7 A + 0.15 moon N (1 - A) at nd 3,
     the constants 0, 0.14, 0.30, 0.50 of Li10 are 2 x base, the "0.15 times the moon float" of Li10 is 2 x 0.075 x moon); Night Vision of Li23 is the 0.2.
     Status: verified (Li10: 87 of 87 and 66 of 66 states; Li23: 13 of 13).
LS2. **The colour factor.** The climate's exterior global light colour c = (r, g, b) with alpha a is first desaturated by the number `s = desaturation x daylight strength` (both as the client holds them):
     `gray = 0.3086 r + 0.6094 g + 0.0820 b` and each channel becomes `gray x s + channel x (1 - s)`; the colour factor is then `M = 1 - a x (1 - channel)` per channel (a blend from white toward the colour by a).
     The interior colour is not read (the local player always counts as outdoors for this): changing it changes no square (`lighting.md` Li11). The desaturation of this step is **not** the final pass's
     season tint of `lighting.md` Li13: it is a second, separate use of the same two numbers.
     Source: class E read. Oracle (runs `lg-misc`, `lg-lamp`): the climate colour red at alpha 1 with ambient 0.2 (ground without colour 163), desaturation and daylight set: desaturation 0 gives bytes (0, 0, 163);
     desaturation 0.5 with daylight 1 gives (25, 25, 106); desaturation 1 with daylight 1 gives (50, 50, 50); desaturation 1 with daylight 0.5 gives (25, 25, 106) again; desaturation 1 with daylight 0 gives (0, 0, 163).
     All five equal the rule to the byte (the red of the colour appears as blue, LS6). Before this finding Li11's "exact" colour tests had held the desaturation at 0 and so could not see it.
     Status: verified (5 of 5 phases).
LS3. **The sky light.** For each channel `level = floor(255 x min(1, 2 x M x A'))`, where M is that channel of LS2's factor. The doubling is why the ambient reaches the cap at 0.5: with A' of 0.5 and a white colour the ground is 255.
     With LS1 and LS2 this is `lighting.md` Li10 exactly. When the sky light level changes, the lighting engine relights every open square; the squares follow after up to about 100 frames (Li10).
     Status: verified (as LS1).
LS4. **Interiors do not have their own ambient.** The interior colour and the "in a room" variants of the ambient floor exist in the code but are not used by the client (it treats the player as outdoors in every case);
     a square inside a building is lit only by the daylight flow of `lighting-grid.md` LG7 and by lamps. Status: verified (Li11: interior colour changes no square).
LS5. **The always-day cheat.** For a local player with the always-day cheat on (`IsoPlayer:setAlwaysDayCheat(bool)`, `isAlwaysDayCheat()`; the Cheat panel of the debug UI), the ambient the client reads is 1, the daylight strength 1 and the night strength 0, whatever the climate says (the moon term of LS1 is therefore 0 as well). **The setter works only for a player whose role has the climate-manager capability** (an admin, or a debug-mode solo player); for any other player it clears the cheat
     (`lgprobe3`, normal solo player: `isAlwaysDayCheat()` stayed false). **The climate colour and its alpha still apply**: with the cheat on at night (grey 0.31, alpha 0.8, `lgprobe4` with the debug flag) the sky light is 0xe4e4e4 (228 on every channel = `255 x 2 x (1 - 0.8 x 0.69)`) and every seen open square read 228, not 255; the squares that the player had not seen stay black (272 of 841 at 0, the others fractions or lamps); the player's view cone, which the night had narrowed, widened (can-see squares 309 to 386 in the 29 by 29 box;
     the darkness term of `vision-darkening.md` VD6 reads the daylight 1). So it is a full-light *ambient*, not a full-bright picture: the colour factor of the night's colour remains. Source: class E read. Oracle: runs `lgprobe3`, `lgprobe4`. Status: verified. Answers R-fullbright: no Lua call makes unseen squares lit; the cheat plus lamps is the closest.
LS6. **The byte order.** The sky light is packed as blue in the low byte, green in the next and red in the high byte; the lighting engine unpacks it as red in the low byte. Result: the channel pair red and blue of the
     climate colour is swapped between the climate and the squares (the squares' red is the climate's blue after LS2, LS3). Green is not swapped. Verified (Li11, LS2).
LS7. **Lightning.** A strike enters through the thunder event of the climate manager (`getClimateManager():getThunderStorm():triggerThunderEvent(x, y, strike, lightning, rumble)` with three booleans; the stock server's storm clouds call it at random times, a cloud of strength `s` every 3.5 - 3 s to 24 - 20 s of its own timer and over a radius of a third, three quarters or all of the cloud radius). On the client, when the lightning flag is set and the strike is within
     7,500 map units of the player (the same x and y as the squares), the player gets a flash of strength `k = 1 - distance / 7500` that lasts `20 + 80 k` ticks, a tick being one update (1/60 s at game speed 1): 0.33 s far away, 1.67 s on the player. A strike replaces a running flash only when it is stronger. With `m` rising linearly from 0 at the strike to 1 at the end, the numbers the sky light reads are:
     ambient `1 + (A - 1) m`, daylight strength `1 + (D - 1) m`, desaturation `desat x m`, each colour channel `(c + k (1 - c)) (1 - m) + c m` (alpha unchanged); then LS1 to LS3 as usual. The squares follow the sky light with a delay of about 9 updates (Li10's engine delay, here shorter because the change is large). The option `disableLightningDuringStorms` (client option, default false) keeps the strikes of storms from flashing (the sound stays).
     **The first strike a client receives after it starts flashes nothing** (LS-Q1, quirk Q291). Source: class E read. Oracle (run `lgprobe3`, scene: the player on the open field at night, the strike on the player, k = 1, two flashes): the sky light integer read at each of updates 1 to 99 after the strike equals this law with `m = t / 100` **exactly (99 of 99 and 99 of 99 updates, worst difference 0 bytes)**: it is 0xffffff while the law's value is above 1 (until about update 45), 0xdedede at 50, 0xb2b2b2 at 60, 0x8b8b8b at 70, 0x676767 at 80, 0x494949 at 90, 0x3b3b3b at 95, back to the night's 0x2f2f2f at 100; the
     climate's daylight strength rose to 0.99 and fell linearly (0.0100 a update); the colour of an open square followed the sky light about 9 updates later: white from update 10 to about 55, then (204) at 60, down to the night value by update 108. Status: verified.
LS8. **Flares.** A world flare (the helicopter event's and the flare item's; `getClimateManager():launchFlare` and the flare list of the world) lights the player when the player is within the flare's range: with `d` = 1 - distance / range, a darkness measure
     `k = min(1, 2 x max(night strength, 1 - daylight))`, and `lerp = d x intensity` (the flare's flicker intensity 0.8 to 1, re-targeted every 5 to 30 ticks) fading out over the last quarter of its life: the green channel of the climate colour is
     reduced by `k x lerp x 0.5` and the blue by `k x lerp x 0.8`, then each channel is held up to the flare colour times k (the default flare colour is pure red). The daylight strength rises by `(1 - daylight) x lerp`. Source: class E read; not measured (no flare item
     could be thrown from the oracle scripts yet). Status: source only.
LS9. **Night goggles.** A player marked as wearing night-vision goggles (`IsoPlayer:setWearingNightVisionGoggles(bool)`; only a debug panel sets it in the shipped Lua) gets ambient 0.8, a white colour factor and night 0 whatever the climate says, so the sky light is 255 on
     every channel (2 x 0.8 held at 1) and a green full-screen overlay darkened by `1 - 0.9 x (1 - daylight)` replaces the normal final pass colour (`lighting-draw.md` LD14). Status: source only (no item in the stock scripts sets it).
LS10. **What does not reach the squares.** Cloud, fog, precipitation, wind, the global light intensity, the night strength and the daylight strength do not move the square colours by themselves (`lighting.md` Li6, Li14): they act through the ambient (the climate's own
      ambient follows them, `spec/sim/calendar-climate.md` C2 to C4), through the colour and its alpha, through the desaturation (LS2 and the final pass), and through the picture effects of `lighting-draw.md` LD13. The night strength moves the sky light only through
      the moon term of LS1. Verified (Li14: 32 of 32 pictures).
LS11. **The day, by hour.** For the default start (9 July 1993) the numbers the client held in a solo world with the clock set by script (table below, run `lg-probe1`): the ambient and the daylight strength are equal (they follow the same curve), the night strength is its
      complement over the dusk and dawn, the global light intensity follows a slow curve of its own that the squares do not read. The table is `lighting.md` Li21's whole-day trace made at known hours.

| client hour | ambient = daylight | night strength | global intensity | exterior colour (r, g, b, alpha) | sky light (hex, red high) |
|---|---|---|---|---|---|
| 0.0 to 4.0 | 0 | 1 | 0.400 | 0.310, 0.310, 0.310, 0.800 | 2f2f2f |
| 5.02 | 0.178 | 0.791 | 0.346 | 0.352, 0.369, 0.381, 0.786 | 545658 |
| 5.52 | 0.440 | 0.484 | 0.375 | 0.411, 0.455, 0.486, 0.762 | 97a0a6 |
| 6.02 | 0.654 | 0.233 | 0.494 | 0.458, 0.526, 0.572, 0.741 | d8eaf6 |
| 6.52 | 0.800 | 0.062 | 0.625 | 0.487, 0.574, 0.633, 0.724 | ffffff |
| 7.02 to 21.02 | 0.852 to 0.857 | 0 | 0.68 to 0.85 | 0.495, 0.591, 0.656 (7:00); 0.604, 0.637, 0.647 (12:00); 0.691, 0.672, 0.639 (16:00); 0.587, 0.603, 0.616 (21:00); alpha 0.72 to 0.79 | ffffff |
| 22.02 | 0.821 | 0.039 | 0.647 | 0.559, 0.584, 0.606, 0.790 | ffffff |
| 23.02 | 0.502 | 0.413 | 0.401 | 0.457, 0.478, 0.494, 0.789 | abb0b4 |

      The ambient curve is a ramp of about an hour and a half at each end: it passes 0.5 at about 5.6 and at about 23.1 on this date (Li21's "5.6 to 5.8 and 19.7 to 22.9" is the ramp's start and end over the three sandbox night lengths). The table is the *shape*; the whole-day numbers by
      date, season and weather are in `spec/sim/calendar-climate.md` (C2 to C4 strengths) and the colour table of `lighting.md` Li21 and "Open" (colour by month). The sky light column equals LS3 on each row to the byte (checker `check_lighting_new.py`, section `sky`).
      Status: measured (solo world; the hour set by `getGameTime():setTimeOfDay`, then 600 updates, then the numbers read).
LS12. **Setting the hour for the oracle (the cutout audit's open question).** In a solo world (the motion oracle, `tools/oracle/client_motion.py`) `getGameTime():setTimeOfDay(h)` followed by about 600 updates (10 s) moves the climate to the numbers of that hour (LS11): the client's climate
      is the world's own there. In the screen oracle's scratch server the climate is the *server's*: a held clock freezes it, so the hour key of a scene does nothing (`lighting.md` Li6); there the scene key `clock: free` with `DayLength=1` or the client-side override of the ambient and the colour (Li10, Li11) is the way. Status: verified.

## Corrections to `lighting.md` (notes, not edits)

LS-N1. Li8's remark "a plain source takes its colour as whole numbers per channel (0.5 and 0.78 read as 1)" is a misreading: the colour of every source passed to the lighting engine is doubled and held at 1 (`lighting-sources.md` LT2). The constructor does not round.
       Fractions below one half show it: a source `IsoLightSource.new(x, y, z, 0.25, 0.1, 0.4, 5)` gives at its own square the bytes 127, 51, 204 (run `lg-misc`, scene `r_lg_lampcol`). All whole-number and 0.5 cases of Li8 are unchanged.
LS-N2. Li11's colour tests were made with the desaturation at 0; LS2 adds the desaturation step. At the game's own numbers (desaturation 0.04 in July, daylight near 0.85) the step moves a saturated colour by 3 percent of its distance to grey; the natural traces of Li21 already include it
       (the law fitted them within 3 bytes with the colour as the client prints it).

## Measured (this pass)

Probe `tests/oracle/render/lighting/light_probe.lua` (run `lgprobe-20261108T084741Z-e7b6f5` under `.local/motion/`, solo world, 17 hours, 8 samples each): the table of LS11; `read_probe.py` prints the numbers; `check_lighting_new.py` section `sky` compares the sky light integer of each of the 138 climate rows with LS1 to LS3 applied to the same row's ambient, night strength, moon, desaturation,
daylight and exterior colour with alpha: **138 of 138 within one byte**.

Probe 2 (`light_probe2.lua`, run `lgprobe2-20261108T085402Z-e897c0`): **lightning.** A strike made on the player with `triggerThunderEvent(x, y, true, true, false)`: at noon the climate's daylight strength jumped from 0.857 to 0.999 in the next update and fell back to 0.857 **linearly over 100 updates** (1.67 s at 60 updates a second: the length `20 + 80 x strength` ticks for strength 1, LS7; the
per-update step 0.0014); the ambient the climate prints is unchanged (the flash acts on the copy the lighting reads, LS7) and the sky light stayed ffffff (capped by day). **The first strike at night did nothing at all** (150 updates, the climate numbers, the sky light 2f2f2f and the square's colour stayed the same): the strike that comes first after the game starts is lost, see LS-Q1. The night flash is in probe 3 (LS7).
Night values: the ground at night is (47, 47, 47) at every open square away from lamps (the game's night: grey 0.31, alpha 0.8, ambient 0, night 1, moon 0.75: `255 x 2 x 0.448 x 0.20625` with the colour factor 0.448 = 1 - 0.8 x (1 - 0.31) and the ambient 0.15 + 0.075 x 0.75 = 0.20625 gives 47.1, 47 after the floor). Street lamps light the field: peak (216, 136, 47) at a square next to a lamp (the colour (255, 160, 40) at 85 percent), many squares at (204, 128, 47), (149, 94, 47): the source colour of LT6.

LS-Q1 (quirk, proposed Q-row below). The lightning of a strike is never shown for the first strike a client receives after it starts (and for the first strike after each time the flash state is reset by a finished flash, none): the flash's strength starts at 1 and a strike only replaces it when it is stronger, which a strike never is (`1 - distance / 7500` is at most 1). The first strike therefore starts no flash timer; it clears the strength to 0, so every later strike works. In a session with storms the first bolt is silent (the sound still plays). Status: verified once (probe 2: first strike at night shows nothing; the strike at noon, the second, shows the full 100-update decay).
Proposed row text for `docs/parity/fixes.md`: "Q### | render | The first lightning strike after the client starts lights nothing (the flash strength starts at its maximum, and a strike must exceed it); every later strike flashes | candidate fix: start the flash strength at 0, switch `lightning.first_flash` | spec/render/lighting-sky.md LS7, LS-Q1".

## Edge cases

- A colour channel above 1 or alpha above 1 acts as 1 (Li11). A negative ambient is not produced by the climate.
- With two local players (split screen) each has its own sky light; the oracle has one.
- The lightning flash lifts the climate daylight strength for the frame only through the flash's own timer; a second strike during the first only matters if stronger (LS7).

## Randomness

None in the sky light. The strikes' timing and place are random (LS7: distribution given); the weather of the day that moves the colour is random (`calendar-climate.md` C6).

## Lua-visible API

`getGameTime():getSkyLightLevel(playerIndex)`, `getGameTime():getNight()`, `getAmbient()`, `setTimeOfDay(h)`, `getTimeOfDay()`, `getClimateManager():getClimateFloat(id)` (ids `ClimateManager.FLOAT_AMBIENT`, `FLOAT_NIGHT_STRENGTH`, `FLOAT_DAYLIGHT_STRENGTH`,
`FLOAT_GLOBAL_LIGHT_INTENSITY`, `FLOAT_DESATURATION`, `FLOAT_CLOUD_INTENSITY`, `FLOAT_FOG_INTENSITY`, `FLOAT_PRECIPITATION_INTENSITY`, `FLOAT_WIND_INTENSITY`, `FLOAT_TEMPERATURE`) with `setEnableOverride`, `setOverride`, `getFinalValue`;
`getClimateManager():getGlobalLight():getExterior()` / `getInterior()` (a colour that prints as `Color (r,g,b,a)`), `getClimateColor(ClimateManager.COLOR_GLOBAL_LIGHT)`, `ClimateColorInfo.new()`, `setExterior`, `setInterior`; `getClimateManager():getThunderStorm():triggerThunderEvent(x, y, strike, lightning, rumble)`,
`getClimateManager():launchFlare`, `getClimateMoon():getMoonFloat()`, `getCurrentMoonPhase()`, `IsoPlayer:setAlwaysDayCheat`, `isAlwaysDayCheat`, `setWearingNightVisionGoggles`, `Core:setOptionDisableLightningDuringStorms`; sandbox variable `NightDarkness`.

## Harness

`python3 tests/oracle/render/lighting/check_lighting_new.py` (sections `sky`, `desat`, `lampcol`, `probe`); the older `tests/oracle/render/check_lighting.py` stays the check of Li8 to Li28. Our implementation: the sky light computed from the climate numbers by LS1 to LS3 for every hour of the table of LS11 and the five desaturation phases,
compared to the golden bytes.
