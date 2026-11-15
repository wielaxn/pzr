# Weather: fronts, weather periods, the forecast, fog days, snow on the ground, wet ground and thunder

Ledger ids: sim.weather.front.001, sim.weather.period.001, sim.weather.stages.001, sim.weather.timing.001, sim.weather.precip.001, sim.weather.channels.001, sim.weather.snowflag.001,
sim.weather.events.001, sim.weather.api.001, sim.weather.forecast.001, sim.weather.fog.001, sim.weather.viewdist.001, sim.weather.colour.001, sim.weather.snow.001,
sim.weather.wetground.001, sim.weather.thunder.001, sim.weather.options.001, sim.weather.save.001, sim.weather.stats.001, sim.weather.effects.001 (`spec/ledger/weather.tsv`; it answers
`sim.climate.weather.001`, `sim.world.weather.001`, QUESTIONS `sim.climate.weather.001`).          Tier: exact for everything that is a function of the world's four noise offsets and the date
(fronts, periods, fog days, forecast), statistical for the offsets themselves and for thunder, exact for the channel formulas.
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/time/weather.md". Companions: [calendar-climate](../sim/calendar-climate.md) (the natural channels C1 to C5, which this file extends and in two places corrects),
[sandbox-effects](../sim/sandbox-effects.md) SB-W1 to SB-W9 (the options), [weather-draw](../render/weather-draw.md) (what the weather looks like), [lighting-sky](../render/lighting-sky.md) (how the climate becomes the sky light),
[live-start](../sim/live-start.md) LS12 and LS20 (what the first slice leaves out), `spec/protocol/sync-world.md` (the packets), `spec/audio/categories.md` and weather-draw part 7 (the sound parameters).
Written by a spec writer who measured first (stock runs of 2026-11-15, listed below) and then read the decompiled source (class E) to find the form of the rules. Every rule carries one of three marks:
**M** measured (an oracle run or a cited measured spec reproduces it; the run is named), **D** derived (the rule is the model that equals the oracle on every sample of the runs named, and the
rule is the mechanism, not a fit), **S** source only (read, not reproduced; extra review).

## Behaviour

The weather of a world is made in layers. A *natural climate* (calendar-climate C1 to C5) gives temperature, humidity, wind, cloud and daylight as smooth functions of the world's age. A slow noise value, the *air mass*,
changes sign every few days; each time it does, a *front* passes. The front has a strength that comes from the air mass of the last days. If the strength is at least 0.1 and no other weather is running, the front
starts a *weather period*: a list of stages (a start-up, showers, heavy rain, moderate rain, drizzle, a storm, a blizzard, a tropical storm, clearings and pauses) laid out once, at the start, from the date and the world's
offsets, and run through hour by hour. While a period runs it replaces some natural channels (precipitation, cloud, wind, temperature, desaturation, ambient, global light) by values that depend on the stage and on a slow
weather noise. Separately, a **fog day** is rolled for every date from the date and two offsets; on a fog day the fog channel rises from two hours before dawn and fades after a few hours. Snow is not a separate
weather: precipitation is snow when it is freezing; snow lands on the ground, accumulates and melts by hourly rules, and the picture and the ground follow. Rain wets the ground and fills puddles by per-update rules that
the walking speed reads. Storm stages send thunder clouds over the map that strike at random.

Everything above except the per-hour thunder strikes is a function of (the four offsets, the date, the sandbox options). The same world on the same date has the same weather on any machine; a forecast of the next 30
days is the generator run ahead and equals what happens (WP14). (One quirk: the stock reads the host's time zone, WP2.)

## Inputs

The four noise offsets A, B, C, D of the world (calendar-climate C1; saved with the world), the world age in hours and the date and clock, the season values of the date (calendar-climate C3: the manager's season object,
which is a function of the date only: 0 differences in 101,568 repeated day samples of six worlds), the sandbox options `Rain`, `ClimateCycle`, `FogCycle`, `Temperature`, `DayNightCycle`, the client option `fogQuality` (0 to 2, default 0;
it changes three numbers of the climate, WP15 and WP18), the host's local time zone (one quirk, WP2), the game's speed.

## Outputs

The 13 float, 2 colour and 1 boolean channels of the climate manager and its getters (calendar-climate Part 2), the weather period object (`getClimateManager():getWeatherPeriod()`), the forecast (`getClimateForecaster()`),
the snow strength (`getSnowStrength`, `getSnowFracNow`), the ground-wetness floats of the puddle object (`IsoPuddles.getInstance()`), the thunder clouds, and the events `OnWeatherPeriodStart`, `OnWeatherPeriodStage`,
`OnWeatherPeriodStop`, `OnWeatherPeriodComplete`, `OnClimateTick`, `OnThunderEvent`, `OnInitModdedWeatherStage`, `OnUpdateModdedWeatherStage` (WP13).

## Measurements behind the rules

All runs are stock dedicated-server runs through `tools/oracle/sim.py` (scratch cachedir, no client, `silent` by construction, one bot for a loaded map; results `.local/golden/sim/<id>/`, probes
`tests/oracle/weather/`). Probe w1 steps the clock in ten-minute updates with the climate updated at every step (as probe k7) and writes one row per game hour and one row per period event. The server's own
updates also advance the clock, so each run covers 430 to 1,100 game days.

| Run id | Probe | World (offsets A, B, C, D) | `Rain` | Days | Use |
|---|---|---|---|---|---|
| `w1_year_r3a` | w1 | 4671, 13086, -1177, -13650 | 3 | 561 | 107 periods, 13,464 hourly rows |
| `w1_year_r3b` | w1 | 5316, 13315, -2392, -11432 | 3 | 1,104 | 224 periods |
| `w1_year_r3c` | w1 | 211, 8337, -3858, -9534 | 3 | 426 | 81 periods |
| `w1_year_r3d` | w1 | 3562, 11133, -4399, -14686 | 3 | 527 | 96 periods |
| `w1_year_r3e` | w1 | 2542, 14073, -1640, -8282 | 3 | 824 | 150 periods |
| `w1_year_r3f` | w1 | 4470, 10917, -4221, -10216 | 3 | 838 | 154 periods |
| `w1_year_r3g` (discarded for a timeout after 10,185 rows; the rows are valid) | w1 with channel internals | one more world | 3 | 424 | the override table WP10 |
| `w1_year_r1a`, `r2a`, `r4a`, `r5a` (light probe, no channel internals) | w1 | 7568, 10131, -5642, -14978; 5515, 10493, -6019, -12071; 5621, 15184, -5956, -8100; 5893, 9510, -7670, -14692 | 1, 2, 4, 5 | 686, 377, 386, 693 | 67, 55, 92 and 139 periods |
| `k7_climate` (earlier) | k7 | 2675, 12434, -6324, -13639 | 3 | 86 | 59 spells, calendar-climate C6 |

The other runs are named where they are used: `w2s` (thunder in the stock client's solo world), `w3_snow_a` (a winter at one-minute steps), `w4_forecast`, `w5_wet` (the puddle values), `w3s` (the snow squares, weather-draw WD10). The checker is `python3 tests/oracle/weather/check_weather.py`
(models `model_weather.py`, `model_colour.py`; the many-world statistics `sim_weather.py`, `weather_stats.py`).

## Rules

### Part 1. Fronts and the start of a period

- **WP1 The front changes with the sign of the air mass (M, `w1_year_*`: 1,058 starts in ten worlds).** The *air mass* is the noise value `noise(A, age / P)` of calendar-climate C2 (`getAirMass`, `P` by the `Rain` option: 300, 240, 166, 145, 120 hours).
  At the climate tick of every game hour (the first tick after the hour changes) the manager compares the sign of the air mass (negative: -1, otherwise +1) with the type of the *current front* (0 before the first tick of a new world).
  If they differ, a period is attempted (WP3) with the old front type, and then the current front takes the new type. So the type of a period is the sign the air mass **had**: a period of type +1 (a *warm-to-cold*
  front) starts when the air mass turns negative, one of type -1 (*cold-to-warm*) when it turns positive. In a new world no period starts at the first hour tick (the current front has type 0: strength 0); the first
  one starts at the first sign change. Not on a client of a multiplayer game (the server decides; clients receive the period's state, WP13).
- **WP2 Front strength (M, 1,058 of 1,058 starts; one quirk).** The *midday air mass* of a calendar day is `noise(A, (floor(a) + 12) / P)` with `a` the world age at that day's local midnight (so it is the air mass at
  noon of that day). Take the four days D-3, D-2, D-1 and D, where D is the date of the tick, and keep those whose midday air mass has the **old** sign (the sign the air mass had before it turned, WP1); the others are
  skipped. Going from the oldest kept day to the newest, `M` is the largest |air mass| of the kept days so far, `m` the largest |air mass| among the current day and the two kept days before it; the strength after the
  newest kept day is `0.75 m + 0.25 M`. (So a front that followed one strong day of the old air mass has that day's value; one that followed four days has 0.75 of the largest of the last three and 0.25 of the largest
  of all four. If no day of the old sign is kept the strength is 0, which is the case of a new world's first front.) A front of strength below **0.1**
  (`FRONT_STRENGTH_THRESHOLD`) starts nothing. Strengths seen: 0.10 to 0.97, median 0.56, mean 0.54 (812 periods, six worlds).
  **Quirk (host time zone, Q-candidate WP2-Q):** the stock measures the hours between "now" and each day's midnight with the host's calendar, so in the three days after a daylight-saving change of the machine's zone a day
  is 23 or 25 hours long and the midday sample moves by one hour. The stock runs were made in US/Eastern: 2 of the 107 periods of `w1_year_r3a` differ (strength 0.806 against 0.810 and 0.716 against 0.719) until the
  model measures in that zone, then 107 of 107 are equal (and 1,058 of 1,058 over ten worlds). **We use plain 24-hour days** (no zone): the difference is below 0.01 of strength in about 6 days a year. Registry row to add:
  `docs/parity/fixes.md` (text proposed in QUESTIONS `sim.weather.dst.001`).
- **WP3 A period starts only if none is running (M).** The attempt of WP1 does nothing when a period is already running (a front that passes during a period is lost; the front type is still updated), when the strength is
  below 0.1, or when the climate cycle option is not 1 (SB-W3: the generator is off). The first period of a world starts about 17 to 30 game hours in on a typical world (r3a: age 17.0, then 29.0, 91.1, 153.1).
- **WP4 Front wind angle (M, 107 of 107 within 0.014 degree).** The period's wind angle `getWindAngleDegrees()` is the *front wind* `360 (noise(a / 40, D) + 1) / 2` degrees at the previous climate tick
  (one game minute before the start in the real game, ten in the probe). It sets the thunder cloud direction (WP21) and the sign of the wind-angle push of stages 2, 3, 7, 8 (WP10: +1 when the angle is in [90, 270), else -1).
  **This is not the manager's `getWindAngleDegrees()`** (which maps the wind angle intensity, WP17a). Correction to calendar-climate C4.5, which gave the front wind as the manager's wind angle.

### Part 2. The stage list

A period is a list of stages laid out at its start. The stage kinds (ids as in `WeatherPeriod.STAGE_*`): 0 START, 1 SHOWERS, 2 HEAVY_PRECIP, 3 STORM, 4 CLEARING, 5 MODERATE, 6 DRIZZLE, 7 BLIZZARD, 8 TROPICAL_STORM,
9 INTERMEZZO, 10 MODDED (a mod's own), 11 a storm variant of the intro challenge. With `s` the front strength, `U(a, b)` a uniform draw (a float), the durations below are in game hours.

- **WP5 What a period is made of (D, 1,058 of 1,058 stage lists equal, kinds and durations to 1e-3 hour).** Let `chance_x` be the season's tropical, blizzard and storm chances of the table below.
  *Warm-to-cold (type +1)*: if `s > 0.75` the period may be a **tropical storm** (a draw under `tropical %`), or if not, a **blizzard** (a draw under `blizzard %`); if it is neither and `s > 0.5` it may be a **storm**
  (a draw under `storm %`). The *length goal* is `U(24, 48) x s` hours. A tropical storm starts with one TROPICAL stage of `8 + U(0, 16 s)` h and adds a STORM stage of `5 + U(0, 5 s)` h with probability `60 s` percent and another
  with `30 s` percent; a blizzard is one BLIZZARD stage of `24 + U(0, 24 s)` h; a storm is a STORM stage of `5 + U(0, 5 s)` h plus up to four more with probabilities `70 s`, `50 s`, `25 s`, `12.5 s` percent (durations
  `4 + U(0, 4 s)`, `4 + U(0, 4 s)`, `4 + U(0, 3 s)`, `4 + U(0, 2 s)`). Then ordinary stages are added one by one until the stages so far last at least the goal: with probability 10 percent MODERATE (`1 + U(0, 3 s)`), 30 percent SHOWERS
  (`2 + U(0, 4 s)`), 60 percent HEAVY_PRECIP (`2 + U(0, 4 s)`).
  *Cold-to-warm (type -1)*: only mild stages, goal `U(12, 24) x s`: 10 percent SHOWERS (`2 + U(0, 3 s)`), 40 percent DRIZZLE (`2 + U(0, 3 s)`), 50 percent MODERATE (`2 + U(0, 3 s)`). If the cloud tint came out reddish
  (WP-C) it is changed to blueish or purplish (half each).
  **Season table** (the season id of the manager's season object; the date's mean temperature `m` is `getSeason():getDayMeanTemperature()`):

  | Season (id) | storm % | tropical % | blizzard % | rain-time multiplier |
  |---|---|---|---|---|
  | spring (1) | 75 | 10 | 0 | 1.25 |
  | summer (2) | 60 | 55 | 0 | 1.0 |
  | summer 2 (3; never seen in play: no day of the 1,105 sampled has id 3) | 75 | 80 | 0 | 1.15 |
  | autumn (4) | 100 | 25 | 0 | 1.35 |
  | winter (5) | 10 | 0 | `min(95, min(85, 3 (5.5 - m)) + 25 + 55 if m < 2.5)` for `m < 5.5`, else 0 | 1.0 |

  The rain-time multiplier is then multiplied by the `Rain` option's factor: 0.5, 0.75, 1.0, 1.25, 1.5 for 1 to 5 (measured: `Rain` 1, 2, 4 and 5 in `w1_year_r1a`, `r2a`, `r4a`, `r5a`: 67, 55, 92 and 139 periods, every stage list and strength equal).
  In winter with the challenge mode "Winter is Coming" the season counts as 5, a blizzard is 75 or 100 percent likely and the multiplier is 1.45 above `s` 0.5 (S: a challenge game mode, not measured).
- **WP6 The order of the list (D, same 1,058).** The ordinary and special stages are shuffled. A START stage of `1 + U(0, 2 s)` h goes first. After every stage except the last, with a probability that is itself drawn
  `U(30, 60)` percent (and drawn again after each insertion), a CLEARING stage (`1 + U(0, 2 s)`) and an INTERMEZZO stage (`1 + U(0, 3 s)`) are inserted. Unless the list ends with an INTERMEZZO, a final CLEARING of
  `2 + U(0, 3 s)` h is added. Every stage's length is multiplied by the rain-time multiplier. A STORM stage has a 33 percent chance of an own *fog strength* `0.1 + U(0, 0.4)`; a BLIZZARD stage always has one,
  `0.55 + U(0, 0.2)`; a TROPICAL one `0.6 + U(0, 0.4)` (used in WP10). Statistics (812 periods of six worlds, and 24,670 in 120 simulated worlds, WP24): median length 27 h, mean 29 h, shortest 5 h, longest 113 h;
  the strongest stage is HEAVY in 32 percent, MODERATE 30, SHOWERS 17, STORM 15, DRIZZLE 3, TROPICAL 2, BLIZZARD 1.
- **WP-R Reproducibility (D).** The draws come from a generator that the game seeds with the date and two offsets: for periods `(year - 1990) x 100000 + month x day x 1234 + (year - 1990) x month x 10000 + (B - A) x day`
  (month 0 to 11, day 1 to 31, the date of the start tick, offsets as whole numbers), for the fog roll the same with `D - C` (WP15). The generator is the JDK's documented `java.util.Random` (a 48-bit linear
  congruential generator); the stage list is a function of (front type, strength, date, A, B, the season id and the date's mean temperature, `Rain`). `tests/oracle/weather/model_weather.py` reproduces the lists
  of every one of the 1,058 periods and the fog of every sampled hour of ten worlds: **an implementation that wants the forecast to equal the stock's for a loaded stock world, or the same weather for a given seed, draws in that
  model's order**; one that only wants the same *distribution* may draw in any order (owner decision proposed, QUESTIONS `sim.weather.draworder.001`).

### Part 3. Running a period

- **WP7 Stage timing (M, 3,684 of 3,684 hourly strengths within 4e-3).** The climate manager updates the period once per climate tick (one game minute). A stage is over when the world age passes its end (its start plus its
  length); the next stage then starts **at that tick's world age** (so each stage starts up to one game minute late and a period lasts, on average, half a game minute per stage longer than the sum of its stages). Every stage's
  position `t` (0 to 1) is `(age - start) / length`. The `OnWeatherPeriodStage` event (WP13) fires at each change. When the last stage ends the period ends, and the manager's overrides are reset.
- **WP8 The period's strength (M, same 3,684).** Every stage has a *target* (a share of the front strength `s`): START 0, SHOWERS 0.5, HEAVY 1, STORM 1, CLEARING 0.25, MODERATE 0.5, DRIZZLE 0.25, BLIZZARD (strength 1),
  TROPICAL (1), INTERMEZZO 0, and a *shape*: the strength rises from its **entry value** (the strength at the moment the stage began; 0 for the first stage) to the stage's middle value at `t = 0.5` and then goes to its *end value*
  at `t = 1`, each leg a cosine blend `a (1 - c) + b c`, `c = (1 - cos(pi u)) / 2` over the leg's own `u` (0 to 1; the first leg `u = 2 t`, the second leg runs from the end value back to the middle value with
  `u = 2 - 2 t`, which is the same curve read backwards). The middle value is the target for every stage except START (no middle: one blend from the entry to the end value over the whole stage). The end value is
  the target of the **next** stage for START, SHOWERS, MODERATE, DRIZZLE, INTERMEZZO; the stage's own target for HEAVY, STORM, BLIZZARD, TROPICAL; and 0 for CLEARING. (Only the last stage of the list has no next stage: its end value 0.)
  The number is `getWeatherPeriod():getCurrentStrength()`.
- **WP9 Weather noise and precipitation (M, 2,617 of 2,617 noise samples in stages without a push; 2,495 of 2,495 precipitation = the period's final precipitation).** While a period runs, each tick computes the *weather
  noise* `w = ((0.3 s + n (1 - 0.3 s)) + 1) / 2` with `n = noise(a, 24000)` (the plain noise function of calendar-climate C2, first argument the world age in hours, second 24000; `getWeatherNoise`).
  In the stages HEAVY, STORM, BLIZZARD and TROPICAL the noise is pushed up: with `k` = `0.5 s` in the middle of the stage, rising from 0 over the first tenth of the stage and falling back to 0 over its last tenth (a cosine
  blend), `w = k + w (1 - k)`. The *rain threshold* `r = 0.35 - 0.2 s` is set while stage START runs and stays for the rest of the period (`getRainThreshold`). The period's precipitation is `0` if `w <= r`, else
  `(w - r) / (1 - r) x strength` (`getPrecipitationFinal`). So a period's rain comes and goes with the slow noise: 86 percent of the hours of a period have precipitation (`w1`; 89 percent in the simulation).
- **WP10 What the period sets on the channels (M, `w1_year_r3g`, 2,454 to 2,495 samples per row of the table, all within 3e-3).** Each climate tick, while a period runs, it writes an *override* `(target, interpolation)` into the
  channels; the channel's final value is `natural + interpolation x (target - natural)`. With `c` = the period's strength (WP8), `P` its precipitation (WP9), `N` the natural night strength, `T` = the stage's `parabolicT`
  (0 to 1, the leg value `u` of WP8) and `L = min(1, 3 T)`:

  | Channel | Target | Interpolation | Check |
  |---|---|---|---|
  | precipitation | `P` | 1 | 2,495 of 2,495 |
  | cloud | `max(0.5 + 0.5 (1 - N), natural cloud)`; in a BLIZZARD stage times `1 - 0.75 T` | `c` | 2,454 of 2,454 (stage not blizzard) |
  | global light colour | the period's cloud colour (WP-C) | `P (1 - N)` | see WP-C |
  | global light intensity | 0.4 | `P (1 - N)` | 2,495 of 2,495 |
  | desaturation | 0.3 | `c` | 2,495 of 2,495 |
  | temperature | `natural - 7 min(1, 2c)` for a type +1 period, `natural + 7 min(1, 2c)` for type -1 (`getMaxTemperatureInfluence` = 7) | `c` | 2,495 of 2,495 |
  | ambient and daylight strength | `min(1 - 0.55 P, 1 - N)`; in a TROPICAL stage `0.55` becomes `0.55 + 0.35 T` (when `fogQuality` is not 2) | `P` | 2,484 of 2,495 (the 11 others are tropical hours, S for the 0.35 term) |
  | wind intensity | stage 1: `0.1 w`; 2: `0.5 w`; 3 and 11: `0.2 + 0.5 w`; 7: `0.75 + 0.25 w`; 8: `0.4 + 0.6 w` (the others leave the wind natural) | `L` | 898 of 898 |
  | wind angle intensity | stage 1: 0; 2, 3, 7, 8, 11: `0.7 w x (+1 or -1 by WP4)` | `L` | 898 of 898 |
  | fog | stages 0, 1, 2, 5, 6, 9: 0, interpolation 1 (stage 0: `t`); 4 CLEARING: 0, interpolation `1 - t`; 3 and 11: the stage's own fog strength with interpolation `L` if it has one, else 0 with 1; 7: the stage's fog strength with `L`; 8: the stage's fog strength with `L` (all three only when `fogQuality` is not 2) | see left | stage table of the run: every stage kind matched |

  A period therefore **suppresses the natural fog**, except in storms, blizzards and tropical storms. A STORM or TROPICAL stage also tints the *new fog* colour channel (WP18). The colour of the sky, the ambient and the daylight strength
  fall with `P`; they do not fall with the front strength itself.
- **WP11 Snow or rain (M, `w1_year_r3g`: 7,690 of 7,690 hours outside a period and 2,490 of 2,495 period hours equal the rule; the 5 others are at tick boundaries).** Precipitation is *snow* when the boolean channel `IS_SNOW` is true. Its natural value
  is "the natural temperature (before the period's cooling) is below 0", in any season. While a period runs, each tick looks at the **final** temperature of the previous tick: if it is below 0 and the season id is 5 (winter) the flag is forced
  true; otherwise the forced value is dropped and the natural flag stands. `isRaining()` is "precipitation above 0 and not snow", `isSnowing()` "above 0 and snow"; `getRainIntensity()` and `getSnowIntensity()` are the precipitation or 0.
  24.8 percent of all hours of the six worlds have precipitation; 6,936 of those 25,416 hours (27 percent) are snow. So in winter a period's cooling can make snow on a day whose natural temperature is above 0 (41 such hours in the run), and
  outside winter there is snow only on a natural temperature below 0.
- **WP-C The period's cloud colour (S, with the colour tables of the shipped script).** A period carries a colour chosen from its season (spring: greenish 75 percent, else blueish; summer: greenish 25, else reddish; autumn: reddish 50,
  purplish 25, blueish 25; winter: purplish 45, else blueish; a tropical storm tropical; a blizzard the blizzard colour). The colours themselves (and the season colours of WP18) are set by the game's own script at start
  (`ClimateMain.lua`) and are read through `getClimateManager():getWeatherPeriod():getCloudColorReddish()` and the others; the engine runs that script, so no table is copied here. The event row records the colour
  (`w1` `cloud` field, e.g. `Color (0.14,0.27,0.05,0.6)` for greenish).

### Part 4. Events, calls and the forecast

- **WP12 Starting by hand (M for the results; S for the arguments of the network forms).** `getClimateManager():triggerCustomWeather(strength, warmFront)` starts a period of the given front strength (0 to 1; `warmFront` true is type +1)
  and returns true; it returns false and does nothing if a period is running (or on a client). `triggerCustomWeatherStage(stage, hours)` starts the single-stage period `[START 1 h, stage for `hours`, CLEARING 1 h]` at strength
  0.95, type +1, with the same refusal (`StartStorm`: stage 3, `startstorm` command: 24 hours by default). `stopWeatherAndThunder()` stops the period and every thunder cloud (and transmits). `triggerWinterIsComingStorm()` starts a type +1
  period of strength 0.95. `getWeatherPeriod():startCreateModdedPeriod(warmFront, strength, windAngle)`, `createAndAddStage(kind, hours)`, `createAndAddModdedStage(id, hours)` and `endCreateModdedPeriod()` build a period stage by stage
  (they fail when a period runs or the strength is below 0.1; the modded stage fires `OnInitModdedWeatherStage` and then `OnUpdateModdedWeatherStage` each tick with (period, stage, front strength)). The admin and server forms are in
  `spec/protocol/admin-commands.md` (`startrain N` sets an admin value of `N / 100` on the precipitation channel, `stoprain` clears it, `stopweather`, `startstorm [hours]`, `thunder`, `lightning`): all the admin values act through
  calendar-climate C-channel semantics (an admin value replaces the final value at once). `Core:setForceSnow`/`isForceSnow` is the endless-snow ground (WP19).
- **WP13 Events (M for which fire and how often; S for the arguments of the rare ones).** `OnWeatherPeriodStart(period)` fires when a period is laid out (before it runs) **for the real period and for every forecast period** (the
  forecast works on its own dummy periods, WP14, which also fire it; the argument is then the dummy period, not `getWeatherPeriod()`; `period:equals(getWeatherPeriod())` tells them apart). `OnWeatherPeriodStage(period)` fires
  at every stage change **of the real period only**, with the period's *old* stage still the current one, and also at the end of the last stage (so the end of a period is the stage event after which `isRunning()` is false).
  `OnWeatherPeriodStop(period)` fires when a period is stopped by hand or recycled by the forecast, **not when a period ends by itself**; the forecast fires it twice a day. `OnWeatherPeriodComplete(period)` fires only in a state that does not
  occur in play (the period running without a stage); it did not fire in 1,100 game days (M). Measured: a world's first update fires about 9 starts and 40 stops (the forecast's 40 days) and from then 2 stops a day. `OnClimateTick(manager)` fires once per game minute
  (calendar-climate, live-start LS21); `OnThunderEvent(x, y, strike, lightning, rumble)` for every thunder event on the server and the local game; `OnChangeWeather` is fired only by an unused script; `OnRainStart` is never
  fired; `OnRainStop` is fired by the rain object's `stopRaining`, which nothing calls in play. The shipped Lua listens only in the foraging system, which redraws its icons on start, stage and complete.
  (`RainManager.isRaining()` is the climate manager's `isRaining()`: D257's "always false" is wrong in the stock; the rain object's splash and drop machinery is empty and never runs. S, one line, no probe needed.)
- **WP14 The forecast (M: run `w4_forecast`, which timed out at 900 s after its last row, so it is stored as discarded and its 40 forecast rows, 40 day rows and 19 period starts are complete: all 6 forecast starts of the 29 days ahead equal the 6 real starts that followed, in date and hour, strength (to 1e-4) and length (to 1e-3 hour); the rest D from source).** The forecaster keeps 40 day forecasts, 10 days back and 29 ahead (`getForecast(k)`, k from -10 to 29, `getForecasts()`),
  made when the world starts and shifted at every day change (not on a client). A day forecast runs the real generator on its own dummy period: for each of the day's 24 hours it asks whether the air mass changes
  sign (the test of WP1, on the host's calendar, WP2); if so, and no period that started in the 10 days before is still running with a strength of 0.1 or more, it lays out the period of that front at that hour with the same date seeds, so **a forecast
  period is exactly the real period that will start then**. For each of the day's 24 hours it records the temperature, humidity, wind direction, wind power and cloudiness (minimum, maximum and mean over the day hours, the night
  hours and all hours: `getDayMin/Mean/Max`, `getNightMin/Mean/Max`, `getTotalMin/Mean/Max`); while a forecast period covers the hour the stage changes them: SHOWERS, CLEARING, MODERATE, DRIZZLE (and any other kind): temperature -1.75,
  cloudiness `0.35 + 0.5 s` (SHOWERS also sets the heavy-rain flag); HEAVY: wind power `0.5 s`, temperature `- 7 x wind power`, cloudiness `0.5 + 0.5 wind power`, heavy-rain flag; STORM: wind power `0.2 + 0.5 s`, same temperature and
  cloudiness rule, storm flag; BLIZZARD: wind power `0.75 + 0.25 s`, snow flag, blizzard flag; TROPICAL: wind power `0.4 + 0.6 s`, tropical flag; and a day with a period running and a temperature below 0 has the snow flag.
  The day also keeps the fog roll (`isHasFog`, `getFogStrength`, `getFogDuration`: WP15), the period's start hour (`getWeatherStartTime`), end hour (`getWeatherEndTime`: 24, or the hour a period that began on an earlier day ends), the
  stage ids that fall on the day (`getWeatherStages`), `isWeatherStarts`, `getWeatherOverlap`, `getDawn`, `getDusk`, `getDayLightHours` (`dusk - dawn`), `getAirFrontString` ("WARM" if the air mass at the first hour is not negative, else "COLD"),
  `getAirFront`, `getWeatherPeriod` (the dummy period), `getName` (the translated "Day" word and "y - m - d") and `getDaysTillFirstWeather` (the array position, 10 plus the offset, of the first day from today on that has a start, 10 when today has one, or -1; measured 10 for a start on day 0). The forecast of the 10 past days is made the same way at world start (a start is shown on day -7 and day -5 of the measured world although the world was new). Day names: `Day: 1993 - 7 - 9` (month 1 to 12).

### Part 5. Fog

- **WP15 The day's fog roll (M, 110,761 of 110,761 hours outside a period in ten worlds within 2e-3; fog on 1,314 of 6,448 days, 20.4 percent, 19.0 to 22.0 percent by world).** For each date the game draws once, from the generator seeded by the date and `D - C`
  (WP-R), an integer `r` in 0 to 999: the day has fog if `r < 200` (20 percent). Its *fog strength* `f` is 1 if `r < 25` (2.5 percent of days; its duration then gets 2 extra hours), else a uniform number in 0 to 1. Its
  *duration* `u` in hours is `4` (6 if `r < 25`) plus a share by the day's mean temperature `m' = m + 8 x noise(A, (a + 12 - 48) / P)` (`m` the date's mean temperature, `a` the world age when the date is first polled; the same
  noise as `getAirMassTemperature`) and one more uniform number `v` in 0 to 1: `m' < 0`: `5 f + 8 v`; `m' < 10`: `2.5 f + 5 v`; `m' < 20`: `1.5 f + 2.5 v`; else `f + v`; it is cut to `23 - dawn` hours if longer than `24 - dawn`
  (`dawn` the date's dawn hour). On a fog day, at the clock hour `t` strictly between `dawn - 2` and `dawn + u` (zero outside), with `F = 0.2 + 0.8 f` (`0.5 + 0.5 f` for `fogQuality` 2): `h` is the cosine hump of calendar-climate C4
  over `[dawn - 2, dawn + u]` (rising over the first half, falling over the second), `z = clamp01(h x u / 3)`, and the **natural fog channel is `F x (1 - cos(pi z)) / 2`** (a second cosine on top). The same `z` lowers the natural cloud channel
  linearly to `cloud (1 - z)`, moves the desaturation toward `0.8 F` (`0.65 F` on a client that has the weather shader when `fogQuality` is below 2 : the stock client; the server has no shader: `0.8 F`; this blend is a cosine too:
  `desat + (target - desat) (1 - cos(pi z)) / 2`), and the humidity gets `+ 0.6 x fog` (calendar-climate C4.6, held at 1). Fog is **not** a weather period: it comes from the day, and a running period overrides it (WP10:
  a period suppresses natural fog except in storms, blizzards and tropical storms). `fogQuality` changes the strength rescale, the desaturation factor, the fog colour of the global light (WP18) and what the picture draws
  (weather-draw part 3); the quality-2 numbers and the client's 0.65 are S (the stock server cannot run a client option).
- **WP16 The view distance (M, 13,464 of 13,464 rows).** The climate's `getViewDistance()` and `getGameTime():getViewDistMin/Max` are, with `d` the daylight strength and `g` the fog intensity (final values):
  `min = 3 (19 - 8 g)`, `max = 3 (19 - 8 g + 4 + 7 d (1 - g))`, `view = min + (max - min) d`. They feed the seen-square test of the cut-away (cutout-audit CO-M2) and the vision spec. Fog therefore shortens the view from up to
  57 to 90 squares in clear weather to 33 to 45 in full fog.
- **WP17 Wind (M for (a), S for the rest).** (a) The manager's `getWindAngleDegrees()` maps the final wind angle intensity `x` (-1 to 1): `x > 0`: `lerp(x, 45, 225)`; `-0.25 < x <= 0`: `lerp(|x|, 45, 0)`; `x <= -0.25`:
  `lerp(|x| - 0.25, 360, 180)`; the result is wrapped into 0 to 360 (9,780 of 9,780 samples; `lerp(t, a, b) = a + t (b - a)`). (b) `getWindPower()` is the final wind intensity of the last climate tick; `getWindspeedKph()` is 120 x wind power
  (calendar-climate Part 2). (c) The client's gust: a slow noise `noise(0, o)` where `o` advances by `(0.0004 + 0.0006 wind) x multiplier` per update; a positive value is scaled by `0.04 + 0.1 wind`, a negative one by
  `0.04 + 0.1 wind + 0.05 wind^2`; `windTickFinal = clamp01(wind + gust)` (`ClimateManager.getWindTickFinal`); it feeds the wind sway of objects, the fire's smoke and the rain slant (weather-draw WD6); not on a dedicated
  server. (d) `getWindSpeedMovement()`: 0 below a wind of 0.15, else `(wind - 0.15) / 0.85`; `getWindForceMovement(character, angle)`: the angle between the movement and the wind as a share of pi, 0 indoors (feeds the player's
  push, player-locomotion).
- **WP18 The global light colour (D, 780 of 780 daytime hours of `w1_year_r3a` within 1.5e-3, plus the night rows; the client's own hour table of lighting-sky LS11 within 3e-3).** The exterior global light colour `(r, g, b, a)`
  is made each climate tick by this chain, all of the channels of 0 to 1 colours and by linear blends: (1) the *season colours* of the three segments: the script `ClimateMain.lua` gives for dawn, day and dusk, each
  with the three temperature kinds WARM (0), NORMAL (1), CLOUDY (2) and the four seasons SUMMER, FALL, WINTER, SPRING (0 to 3), an exterior and an interior colour (class A data, run by the game: the engine must run
  the script and keep the tables). (2) The *season span*: for the manager's season id and progress `p` (the **previous day's** values: the manager's own season object lags the date's by one day, M: with the date's own the
  first day of a season is wrong by 0.14, with yesterday's 780 of 780 are equal; `getSeasonId()`, `getSeasonProgression()` read it): summer (2): span spring to summer, blend `0.5 + 0.5 p`; summer 2 (3): summer to fall, `0.5 p`;
  autumn (4): summer to fall `0.5 + p` if `p < 0.5` else fall to winter `p - 0.5`; winter (5): fall to winter `0.5 + p` or winter to spring `p - 0.5`; spring (1): winter to spring `0.5 + p` or spring to summer `p - 0.5`. (3) The *cloud tint*
  `cl = clamp01(0.8 x (1 - clamp01((airMassTemperature + 0.8) x 0.625)) + wind)` with the natural wind. (4) Each segment's colour is the span-blend of its WARM and its CLOUDY colours blended by `cl`; for the **dusk** segment
  the NORMAL colour is used too (`cl < 0.5`: WARM to NORMAL by `2 cl`; else CLOUDY to NORMAL by `1 - 2 (cl - 0.5)`). (5) By the clock hour `t`, `dawn`, `dusk`, `noon` (the date's high-noon hour, `getDayHighNoon`): in the night (before dawn or after dusk) dusk blends to dawn over the night
  (`(t - dusk) / (24 - dusk + dawn)`, hours past midnight wrap); from dawn to `noon + 2` dawn blends to day; from `noon + 2` to dusk day blends to dusk. (6) On a fog hour the colour blends toward the fog colour by the fog
  intensity: the legacy fog colour on a client without the weather shader and on the server, the *new* fog colour on a client with it and `fogQuality` below 2, the plain fog colour for quality 2 (the three colours are
  set by the script: exterior `(0.3,0.3,0.3,0.8)`, `(0.5,0.5,0.55,0.8)`, `(0.2,0.2,0.2,0.8)` in the install's script). (7) The night colour: the no-moon night colour (`0.25` grey, alpha 0.8) blended to the moon night
  colour (`0.33` grey) by the moon float (0, 0.25, ... 1), then the day colour blended toward it by the night strength. The interior colour is made the same way from the interior entries (not read, lighting-sky LS4).
  The **global light intensity** (S, not read by the draw, WP-D) at the clock hour `t`: with `B` the day's light-strength base `(1 - night strength) x (1 - 0.15 dayShare - 0.2 wind)` (calendar-climate C4.4) and `E` = `0.25 B` on the
  server, `0.8 B` on a client with the weather shader (this is the reading of D284: server 0.35 at 09:00, client 0.70 to 0.72; M for the two readings, the form S): at night `lerp(lerpNight, E, 0.4)` (`lerpNight` the 0-to-1 hump of the night),
  from dawn to `noon + 2`: `lerp((t - dawn) / (noon + 2 - dawn), E, B)`, from `noon + 2` to dusk `lerp((t - noon - 2) / (dusk - noon - 2), B, E)`; on a fog hour it moves toward 0.8 by the fog's own `z` (WP15)
  with a cosine. A running period overrides it (WP10). The **new fog colour** channel (`COLOR_NEW_FOG`) is the constant `(0.9, 0.9, 0.95, 1)` (exterior and interior) and is the colour of the fog layer's pixels
  (weather-draw WD7); a STORM stage tints it toward `(0.5, 0.45, 0.4, 1)` and a TROPICAL stage toward `(0.8, 0.75, 0.55, 1)` with interpolation `L` (WP10), only when the stage has a fog strength. **This retires D284** (the colour and the intensity
  channels), **D320 and D153** (the table of lighting-sky LS11 is the output of this chain for the start date).

### Part 6. Snow on the ground, wet ground, thunder

- **WP19 Snow on the ground (M, run `w3_snow_a`: a winter at one-minute climate steps, 2,831 game hours from 1 December; the draw numbers are weather-draw WD10).** The manager keeps `snowStrength` (0 to 10) and `snowFracNow` (0 to 1). Every climate tick that is not the hour's first: if the precipitation is snow
  and its intensity is above the hour's *snowfall* so far, the snowfall is set to it (the hour's largest snow intensity); if the temperature is above 0, a *melt term* `m = temperature / 10`, `m (0.2 + 0.8 daylight)` is
  taken as the hour's *melt* if it is larger than the melt so far; and **every** tick with rain (precipitation above 0 and not snow) **adds** the rain intensity to the melt (so one hour of rain at 0.3 is about 18, which
  ends any snow). At the hour's first tick: `snowStrength = clamp(snowStrength + snowfall - melt, 0, 10)`, `snowFracNow = 1` above 7.5 else `snowStrength / 7.5`, the ground's *snow target* is `int(100 x snowFracNow)`, the
  erosion's winter sprites are switched on when the season is winter (or the challenge) and `snowFracNow` is above 0.2; snowfall and melt are reset. With the sandbox climate cycle 5 or 6 (endless snow, endless blizzard) or
  `Core:setForceSnow(true)` the fraction is held at 0.7 (target 70) and the strength is not changed; when the force ends the fraction is recomputed from the strength. A freshly loaded game sets the target from the saved fraction.
  *Measured:* with the hour's largest snowfall, the melt term and the summed rain of each hour read from the probe, the next hour's strength equals the rule within 2e-3 in 2,576 of 2,652 hours without rain (p95 of the error 4e-4, all within 0.0155: the probe's hour holds one tick more than the rule's window), and the hours with rain end below the rule's sum (the order of "largest melt term" and "add the rain" inside a minute is not resolved by hourly rows; 178 hours, the strength 0 in 151 of them: rain at 0.04 or more for an hour melts any snow). In the run the strength reached 10 in the first weeks of December, 1,133 of 2,831 hours had a snow fraction above 0.2, and the cell's snow target was `int(100 x fraction)` in 2,831 of 2,831 hours.
- **WP20 Wet ground and puddles (M, run `w5_wet`: admin rain of 0.25, 0.5 and 1 for 380 server updates each, then none for 1,180; the thirty-frame multiplier read 0.619 on the server at 10 updates a second).** The puddle object keeps three values in 0 to 1: *wet ground*, *puddle size* and *muddy puddles* (`getWetGroundFinalValue`, `getPuddlesSizeFinalValue`, `getMuddyPuddlesFinalValue`; the floats
  `IsoPuddles.FLOAT_WETGROUND`, `FLOAT_PUDDLESSIZE`, `FLOAT_MUDDYPUDDLES`, an admin value on each replaces it). It updates once per update of the game world on the server and on a client (a client of a multiplayer game
  interpolates the server's values over ten seconds instead), with `m` the thirty-frame multiplier (frame-time-multiplier.md) and `rain` the rain intensity (snow counts 0): `q = rain^2 x 0.05 x m`; wet ground `+= q`; muddy `+= 2 q`; puddle
  size `+= 0.01 q` up to a cap of 0.7; if `q` is 0: wet ground `-= 2e-5 m x temperature` (a **negative** temperature raises it: a quirk, Q-candidate) and muddy `-= 2e-4 m`; if the wet ground is 0: puddle size `-= 2e-5 m`. Values are held
  to 0 and 1. The wet-ground value is read by the player's speed (sim.player.loco.speed.wetground.001: base speed falls by a quarter of it outdoors on natural floor) and by the draw (weather-draw WD9); the server sends all three to every
  client about every ten seconds (`SyncPuddles`, mp.world.004). *Measured:* at rain 0.25 the wet ground rose 0.001935 an update (`0.25^2 x 0.05 x 0.619 = 0.001934`), at 0.5 the puddle size rose 7.74e-5 an update (`0.01 x q`) and at 1.0 3.09e-4 an update (0.0449 to 0.1626 in 380 updates; the cap of 0.7 was not reached),
  the muddy value, `2q` an update, went from 0.0773 to 1.0 within the rain 0.25 phase; with no rain at 26.3 degrees the wet ground fell 3.26e-4 an update (`2e-5 x 0.619 x 26.3`) and the muddy value 1.24e-4 (`2e-4 x 0.619`), the puddle size stayed (the wet ground was above 0).
- **WP21 Thunder (M, run `w2s` in the stock client's own solo world, 150 s of a strength 0.95 storm at game speed 1: 111 events from two clouds; a dedicated server only transmits the strikes, so its own events never fire: run `w2_storm`, zero events in 420 s; S for the sound).** A STORM or TROPICAL stage starts thunder clouds when it begins: 1 or 2 clouds (uniform) for a storm (3 and 11), 1 for a tropical storm; the
  first cloud aims at a random player's square when `s > 0.7` (a tropical storm always), otherwise at a random point inside the central three fifths of the map; the second cloud (if any) at a random point; the *radius* of a storm cloud is
  `8,000 x s` map units (15,000 for a tropical storm), the cloud strength `s` (1 for a tropical storm), its *thunder ratio* `0.6 s` (0.8), its direction the period's front wind angle plus a random ±10 degrees, and it crosses the map
  from a start far behind the centre to an end far beyond it during the stage's length (start and end are the centre ±`(half the map diagonal + U(1500, 7500))` along the direction). At most 3 clouds run at once. Every
  server update, for each running cloud: its position moves along the line; when its *strike timer* has run out the timer is re-drawn `U(3.5 - 3 s, 24 - 20 s)` seconds of game time at speed 1 (`x 60` ticks of the
  `AnimTimer`, which counts seconds times the game speed), the *strike radius* is drawn (60 percent: a third of half the cloud radius, 30 percent: three quarters of that, 10 percent: half the radius) and a strike
  position uniform in the square of that half-width around the cloud; with probability `thunder ratio` the event is a **strike** (`doStrike`, `doLightning` unless the client option `disableLightningDuringStorms`, `doRumble` with
  probability 0.6), otherwise a rumble only. `OnThunderEvent` fires for each. A client (every player) whose distance `d` to a strike is under 10,000 units hears it `d / 300` seconds later (a thunder and a rumble sound, only at
  game speed 1); a flash (the sky-light change of lighting-sky LS7) is shown if `d < 7,500`. A cloud ends when the world age passes its end (the stage's length). The first strike a client receives flashes nothing (lighting-sky LS-Q1).
  *Measured* (`w2s`): two clouds (the random number of clouds of a storm was 2), both radius 7,600 (`8,000 x 0.95`), strength 0.95, starting at (-90,086, 10,320) (aimed at the player: it crossed the player's row) and (-66,319, -28,737), moving 891 units a second east (the front wind angle 0 of a hand-made front: the clouds travel along the x axis); the spacing between the strikes of one cloud was 0.70 to 4.97 s
  (min 0.90 and 0.70, max 4.97 and 4.88, mean 2.83 and 2.62 against the 2.825 of `U(0.65, 5.0)`); strikes were 62 of 111 events (55.9 percent, expected `0.6 x 0.95 = 57`), every strike carried the lightning flag, 37 of the 62 (59.7 percent) the rumble flag (expected 60), 49 events were rumbles alone; the events lay within 4,800 units of their cloud's centre (median 1,239, 90th percentile 3,046; the strike square's half-width is 3,800 for the draws of 60 percent
  one third of it); 12 events came within 7,500 units and 16 within 10,000 of the player. The strikes are timed in game seconds of speed 1 (a speed of 2 doubles their rate).
- **WP22 What is saved (S).** The climate manager's save holds the four offsets, the current front (days, strength, type, wind angle and the two-day cache of WP2), `snowFracNow`, `snowStrength`, the winter-sprite flag, the day's fog flag and strength,
  the period (running flag, stage index, current strength, rain threshold, storm flags, the front, every stage with its kind, length, start, entry strength, exit strength, target, fog strength and the cloud colour), the thunder clouds
  (running flag, start and end points, radius, angle, strength, thunder ratio, start, end and duration, offset), on a server the admin values of 14 channels, the mod data table, and the humidity admin value. A
  loaded game resumes the period at its stage with the saved strengths. Not measured (the loader of the stock saves is a later task, `weather.save`).
- **WP23 Options and cycles (M in sandbox-effects SB-W1 to SB-W9; see there).** The generator reads `Rain` (air-mass period and the stage multiplier of WP5), `ClimateCycle` (1: on; 2: precipitation and wind forced to 0; 3 to 6: endless rain,
  storm, snow, blizzard: precipitation and wind redrawn each hour, snow and temperature for 5 and 6) and `FogCycle` (1: the fog roll; 2: fog 0; 3: endless fog redrawn hourly in 0.1 to 1, the blizzard cycle acts as 4); the client option `fogQuality`; the
  client's `maxFogIntensity` and `maxRainFxIntensity` only cap the **drawn** fog and rain (weather-draw WD1, WD4). A period in `ClimateCycle` 2 to 6 is not generated; an admin-triggered one runs but the cycle's overrides
  win on the channels they set (S).

### Part 7. Statistics and the effects list

- **WP24 Distributions (statistical; M: 812 periods in six worlds; D: 24,670 in 120 simulated worlds through the model `sim_weather.py`, whose starts agree with the stock's in 792 of 812 periods by hour and strength).** Per year
  (365.25 days): 69.3 periods in the stock worlds, 68.3 in the simulation, half of each front type; occupancy 23 percent of the time (a probe with ten-minute steps shows 29 percent; the stage lag of WP7 is ten times longer there), precipitation in
  20 percent of all hours; by season (simulation): winter has 6,653 periods in the 120 worlds against 9,474 in summer, mean length 26.5 h against 26.2 h, autumn the longest (35.5 h), blizzards in 293 of 6,653 winter periods (4.4 percent) and tropical storms in
  159 of 9,474 summer periods (1.7 percent); a storm in 15 percent of periods and in 30 percent of autumn periods (the rule of WP5 with the season's chance). The offsets themselves are uniform integers (calendar-climate C1).
  **By the `Rain` option** (simulation, 40 worlds of 1,100 days each except 120 at the default): periods per year 38.3, 48.1, 68.3, 74.0, 81.0 for `Rain` 1 to 5; mean length 13.3, 20.9, 29.1, 37.1, 45.6 h (the air-mass period of WP1 and the stage multiplier of WP5 act together); the share of time a period runs 5.8, 11.5, 22.7, 31.3, 42.1 percent; the share of hours with precipitation 5.1, 10.2, 20.4, 28.4, 38.3 percent. The stock worlds
  with the options 1, 2, 4, 5 (one world each, light probe) had 67, 55, 92 and 139 periods in 686, 377, 386 and 693 days, i.e. 36, 53, 87 and 73 a year (one world each: the spread between worlds is about +-25 percent).
  Because a period is a function of the offsets and the date, parity of the weather is parity of these numbers over many worlds, and equality in a single world given its offsets.
- **WP25 Gameplay that reads the weather (list only; the rows are named, no new research).** Temperature and wind chill of the character: `sim.body.temperature.001`; wet skin and clothes in rain: `sim.clothing.wet.001`,
  `sim.items.decay.wet.001`, wetness thresholds in the thermoregulator (calendar-climate T10, S); zombie hearing and sight `1 - 0.33 rain - 0.1 fog`: `sim.zombies.hearing.weather.002`; the player's walking speed on wet ground:
  `sim.player.loco.speed.wetground.001`; firearm hit chance penalty by wind, rain and fog: `sim.traits.effects.001` (Outdoorsman) and sandbox `FirearmWeatherMultiplier` (SB-R3); rain filling containers and barrels:
  `sim.fluids.rain.001`, `sim.fluids.rain.mix.001`; campfires in rain: `sim.fire.rain.001`; drying racks and crafting entities outdoors in rain: the entity drying system (S, `sim.crafting.*` later); crops watered by rain and the
  season: `sim.farming.care.001`; a sleeper outdoors woken by rain, cold or snow: the sleeping event (S); a vehicle's roof and windows in rain and its engine's air temperature: `sim.vehicles.*` (S); compost off in winter outdoors (S);
  the weather radio and TV broadcasts that read the forecast (the shipped Lua over `getClimateForecaster`; the radio's weather interference `0.35 x c` or `0.7 x c` for storms, `getWeatherInterference`, S); foraging by weather and season
  (`sim.foraging.chance.001`); the clock's temperature display; fog dims world markers (S); the drying of the ground, snow melting and tree season sprites (erosion, `render.erosion.*`).
- **WP-D The global light intensity is not drawn (S).** No draw code reads the channel; the lightning flash lerps its copy. Its value matters to Lua only (the formula of WP18 retires D284).

## Quirks

- **Q-WP2 (host time zone)** the strength of a front depends on the host's daylight-saving dates (WP2). We use plain days. To be added to `docs/parity/fixes.md`.
- **Q-WP20 (drying raises the ground when freezing)** wet ground changes by `-2e-5 m temperature` when it is not raining: below 0 degrees it **rises**. To be added to `docs/parity/fixes.md` (stock keeps it; the fix is a clamp at 0 behind a switch).
- **Q-WP5 (the first day of a season uses the last day's colour)** WP18: the colour of the first day of each season is that of the previous day's season position. Kept (it is one day).
- **Q-WP13 (events)** `OnWeatherPeriodStart` fires for the forecast's dummy periods and `OnWeatherPeriodStop` not for natural ends. Kept; documented because Lua mods see it.

## Ranges and edge cases

A strength of exactly 0.1 starts a period (the test is "below 0.1 refuses"). A front that flips while a period runs is dropped (WP3) but still moves the current front's type. A period never starts on a client of a multiplayer game. The period
lasts at least the sum of its stage lengths and ends at the first tick after the end of the last stage. Setting the clock back (admin) does not rewind a period: stages compare against the world age. `triggerCustomWeather` with strength
below 0.1 makes no period (returns true but the period does not start: the same refusal as WP3; S). Save and load: WP22.

## Randomness

The period and the fog day are functions of the date and the offsets (WP-R); the offsets are uniform (calendar-climate C1); thunder is drawn from an unseeded generator (statistical, WP21). The distributions are WP24.

## Lua-visible API

`getClimateManager()`: `getWeatherPeriod`, `getThunderStorm`, `getClimateForecaster`, `getClimateHistory`, `triggerCustomWeather(strength, warmFront)`, `triggerCustomWeatherStage(stage, hours)`, `stopWeatherAndThunder`,
`triggerWinterIsComingStorm`, `triggerKateBobIntroStorm(x, y, hours, strength, progress, angle, puddles[, colour])`, `transmitStopWeather`, `transmitTriggerStorm/Tropical/Blizzard(hours)`, `transmitGenerateWeather(strength, front)`,
`transmitServerStartRain(intensity)`, `transmitServerStopRain`, `transmitServerStopWeather`, `transmitServerTriggerStorm(hours)`, `transmitServerTriggerLightning(x, y, strike, lightning, rumble)`, `getFrontStrength`, `getIsThunderStorming`,
`getWeatherInterference`, `isRaining`, `isSnowing`, `getRainIntensity`, `getSnowIntensity`, `getSnowStrength`, `getSnowFracNow`, `getPrecipitationIsSnow`, `getSeasonId`, `getSeasonProgression`, `getSeasonStrength`, `getAirMass`,
`getAirMassDaily`, `getWindPower`, `getWindAngleRadians`, `getWindSpeedMovement`, `getWindForceMovement`, `getColFog/ColFogLegacy/ColFogNew/ColNight/ColNightMoon/ColNightNoMoon`, `getFogTintStorm`, `getFogTintTropical`,
`setSeasonColorDawn/Day/Dusk(temperature, season, r, g, b, a, exterior)`, `getSeasonColor`, `getEnabledWeatherGeneration`, `setEnabledWeatherGeneration`, `getEnabledSimulation`, `setEnabledSimulation`, `getEnabledFxUpdate`,
`CalculateWeatherFrontStrength`, `getClimateValuesCopy`, `execute_Simulation` (debug).
`WeatherPeriod`: `isRunning`, `getDuration`, `getCurrentStageID`, `getCurrentStage`, `getWeatherStages`, `getStageForWorldAge`, `getWeatherNoise`, `getCurrentStrength`, `getRainThreshold`, `getTotalStrength`, `getTotalProgress`, `getStageProgress`,
`getPrecipitationFinal`, `isThunderStorm`, `isTropicalStorm`, `isBlizzard`, `hasStorm/hasTropical/hasBlizzard/hasHeavyRain`, `getWindAngleDegrees`, `getFrontType`, `getFrontCache`, `getCloudColor`, the six `getCloudColor<Name>`, `setCloudColor`,
`stopWeatherPeriod`, `getMaxTemperatureInfluence`, the constants `STAGE_START` (0) to `STAGE_KATEBOB_STORM` (11), `STAGE_MAX`, `FRONT_STRENGTH_THRESHOLD` (0.1), `WeatherStage` (`getStageID`, `getStageStart`, `getStageEnd`, `getStageDuration`,
`getLinearT`, `getParabolicT`, `getStageCurrentStrength`, `getModID`, `getHasStartedCloud`), `StrLerpVal` (`Entry`, `Target`, `NextTarget`, `None`).
`ClimateForecaster`: `getForecast([offset])`, `getForecasts`, `getDaysTillFirstWeather`; `DayForecast` getters and `ForecastValue` (`getDayMin/Mean/Max`, `getNightMin/Mean/Max`, `getTotalMin/Mean/Max`) as in WP14.
`ThunderStorm`: `triggerThunderEvent(x, y, strike, lightning, rumble)`, `getClouds`, `HasActiveThunderClouds`, `startThunderCloud`, `stopAllClouds`, `stopCloud`, `isModifyingNight`; `ThunderCloud`: `getCurrentX/Y`, `getRadius`, `getStrength`, `isRunning`.
`IsoPuddles.getInstance()`: `getWetGroundFinalValue`, `getPuddlesSizeFinalValue`, `getMuddyPuddlesFinalValue`, `getPuddlesFloat(id)` (with `getFinalValue`, `setAdminValue`, `setEnableAdmin`), `getRainIntensity`; `RainManager.isRaining`, `getRainIntensity`;
`getGameTime():isRainingToday`, `isThunderDay`, `setThunderDay`, `getThunderStorm`.

## Harness

`python3 tests/oracle/weather/check_weather.py RUN...` over the runs of the table (strength, stage list, fog roll), `check_snow_wet_thunder.py snow|wet|thunder RUN` (WP19 to WP21 on the server runs), `check_snow_ground.py` (the snow squares of weather-draw WD10 against the solo run `w3s`), `weather_stats.py` and `sim_weather.py` (WP24), `model_colour.py` (WP18); the probes `w1_weather_year.lua` (and its light variant), `w2_storm_realtime.lua`,
`w2s_thunder_solo.lua`, `w3_snow_winter.lua`, `w3s_snow_solo.lua`, `w4_forecast.lua`, `w5_wetground.lua` (run with `tools/oracle/sim.py --script ... --bot --fast-stop`, the solo ones with `tools/oracle/client_motion.py`). Our implementation: the model's functions as unit cases (the oracle rows are the expected values), the 1,058 stage lists and
110,761 fog hours as the gate, the statistics of WP24 within 3 sigma.
