# Calendar, climate, weather and body temperature

Ledger ids: sim.clock.calendar.001, sim.clock.nights.001, sim.clock.startoptions.001, sim.clock.step.001, sim.climate.channels.001, sim.climate.natural.001,
sim.climate.weather.001, sim.body.temperature.001, sim.body.temperature.002, sim.body.clothing.001, sim.body.moodle.hypothermia.001          Tier: exact (calendar,
air temperature, clothing, moodle levels, natural climate formulas, thermoregulator dynamics except the open wetness of T8), statistical (weather spells)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/calendar-climate.md". Cases run as in [oracle-capabilities](oracle-capabilities.md) and
[scenario-format](scenario-format.md). Written by a spec writer who measured first and then read the decompiled source (class E) to find the form of the rules;
every rule marked "measured" was reproduced by the oracle (466 calendar cases, 449 temperature cases, 2,059 hourly climate samples). A rule marked "source only" was
read and not measured. Companion of [body-skills](body-skills.md) (it answers that spec's "Temperature and clothing insulation" gap) and
[lighting](../render/lighting.md) (what the climate feeds to the light, part 4).

## Behaviour

The world clock keeps a time of day, a count of nights survived and a calendar date. The date moves at midnight, the night count at 07:00. The climate manager
turns the date, the hour and four per-world noise values into temperature, humidity, wind, cloud, fog, daylight and night strength, and a weather period
adds rain, wind and cold on top at random times. A character's thermoregulator takes the air temperature at the character's square, the wind and the clothing
worn, and moves a core temperature and per-body-part skin temperatures; the hypothermia and hyperthermia moodles are thresholds on the core temperature.

## Part 1. The calendar and the night count

### Inputs

Sandbox `StartYear` (1 to 100), `StartMonth` (1 to 12), `StartDay` (1 to 31), `StartTime` (1 to 9), `DayLength` (1 to 27); the raw update multiplier `m`
(`getGameTime():getMultiplier()`) and the day length in minutes `D` (`getMinutesPerDay()`).

### Rules

Month and day are counted from 0 on the clock (`getMonth()` 0 to 11, `getDay()` 0 to 30); `getDayPlusOne()` is the day the UI shows.

- **K1 Start options** (measured, 146 cases `time/start`, applied with `getSandboxOptions():applySettings()` and `getGameTime():init()`). Start year =
  1993 + `StartYear` - 1 (1993 to 2092); start month index = `StartMonth` - 1; start day index = `StartDay` - 1, whatever the month (day 31 of February is kept:
  index 30 in month 1, and the first midnight takes the clock to day 0 of March); start hour by `StartTime` 1 to 9: 7, 9, 12, 14, 17, 21, 0, 2, 5. The stock
  default (options 1, 7, 9, 2) is 9 July 1993, 09:00, and the world age at the start is 2.0 (a start at 09:00 is 2 hours after 07:00). The night count starts at 0 at every start time,
  including 00:00 to 05:00 (so the first night count turn is at the next 07:00). `DayLength` maps 1, 2, 3, 4 to 15, 30, 60, 90 minutes and a value v from 5 to 27 to
  (v - 3) * 60 minutes (120 to 1440): measured for all 27 values. The start options only take effect when a world begins; changing the option objects later changes nothing
  until the two calls above are made (the oracle scenario runner makes them; a real game reads them once at world creation).
- **K2 One update advances the time of day** by `1 / D / 60 * m / 2` hours, computed in 32-bit floats in that order (measured, 35 cases `time/step`: D from 15 to 1440,
  m from 0.5 to 300, ten updates, to 2e-5 hours). The date, the night count and everything else follow K3 and K4. (Frame-time and `m`: [frame-time-multiplier](../time/frame-time-multiplier.md).)
- **K3 The date moves at midnight.** When an update takes the time of day to 24 or above, 24 is subtracted and the day index goes up by one; if the day index is then at
  or past the number of days of the month (31, 28 or 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31), the day goes to 0 and the month up by one; a month past 11 goes to 0 and the year
  up by one. Leap years are the Gregorian ones (every fourth year except centuries not divisible by 400: 1992, 1996, 2000, 2096 and 2400 have 29 days in February; 1900, 2100 and
  2200 have 28). A day index at or past the end of the month (possible only from a start date such as 31 February, or a script) also rolls over at the next midnight.
  The date does not change at 07:00 or at any hour. Measured: the last day of each of the 120 months of 1992 to 2001 plus eight extra
  month ends (1900, 2096, 2100, 2200, 2400 February; 1900 and 2099 December), the middle and second-to-last days of 1993 and 1996 and out-of-range day indexes
  (212 cases `time/midnight`), the date three updates before the crossing unchanged and one update after it moved; and three runs of five years in quarter-day updates
  (1,461 per four years, `time/long`, dates after every 365 days including 29 February 1996 and the 1995 to 2000 year ends).
- **K4 The night count** (answers sim.clock.nights.001) goes up by one when an update takes the time of day from a value at or below 07:00 to a value above 07:00, and at no other time.
  It does not change at midnight (measured: 14 cases `time/nights`; 6.99 + one update crossing: 5 becomes 6; midnight: unchanged; a clock set to exactly 07:00 and updated once: +1;
  from 07:30: unchanged). Setting the time of day with `setTimeOfDay` never changes the night count. The count is not tied to the date: `setNightsSurvived` and the date are independent.
- **K5 World age in hours** (`getWorldAgeHours`) = 24 * nights + (time of day - 7) for a time of day at or after 7, and 24 * nights + time of day + 17 before 07:00 (measured, 35 cases `time/age`:
  nights 0 to 1000 times seven hours of the day around both sides of 07:00; 32-bit float arithmetic).
  The age is therefore continuous across 07:00 and jumps back by 24 hours when 07:00 is *set* downward; the update rule above never makes it jump.
- **K6 Calendar object** (`getGameTime():getCalender()`, a `PZCalendar` with `get(field)` for the Java calendar fields year 1, month 2, day of month 5, day of year 6, day of week 7 (Sunday = 1)): it
  is built from the year, the month and the *day index* used as the day of the month, with lenient overflow (index 30 of February 1993 reads 2 March). So its day of week and day of year are those of
  the day *before* the displayed date (the stock start, 9 July 1993, a Friday, reads day of week 5 = Thursday and day of year 189). The month and year it reports for index values past the month end
  follow the lenient overflow. Quirk of the original; a fix (the calendar built from `getDayPlusOne`) is a candidate for the registry (not registered here: nothing in the shipped Lua measured uses the
  weekday). Measured: 20 cases `time/calendar`. Who uses these fields: nothing measured; the climate and erosion use the 1-based `getDayPlusOne`.
- **K7 Day length changes nothing but the rate.** Months, leap years, the night count and the date are the same for every `DayLength`; only the hours per update change (K2). Measured with 15, 60, 90 and
  1440 minute days in `time/nights` and `time/step`.

### Answers to the open questions

sim.clock.calendar.001: the clock does have a month, year and day; they start from the sandbox options (K1), move at midnight (K3), and leap years are Gregorian. sim.clock.nights.001: the night count turns over
at 07:00 (K4), not at midnight; a clock set to 06:59 with nights 3 reads 3 until an update passes 07:00.

### Not covered

`getDaysSurvived`/`getHoursSurvived` (per-player counters; `getHoursSurvived` of the clock itself is 0 and unused), the display of the date in the UI, server clock synchronisation and the hour events
(`EveryHours`, `EveryDays`, `EveryTenMinutes` fire from these updates; their order is the Lua spec's).

## Part 2. Climate and weather

### Control and reading (measured)

The climate manager (`getClimateManager()`) has 13 float channels (index: DESATURATION 0, GLOBAL_LIGHT_INTENSITY 1, NIGHT_STRENGTH 2, PRECIPITATION_INTENSITY 3, TEMPERATURE 4 (-80 to 80), FOG_INTENSITY 5,
WIND_INTENSITY 6, WIND_ANGLE_INTENSITY 7 (-1 to 1), CLOUD_INTENSITY 8, AMBIENT 9, VIEW_DISTANCE 10 (0 to 100), DAYLIGHT_STRENGTH 11, HUMIDITY 12; the others 0 to 1), 2 colour channels (GLOBAL_LIGHT, COLOR_NEW_FOG) and 1 boolean (IS_SNOW). Each
channel object has `getInternalValue` (the natural value), `setEnableAdmin`/`setAdminValue` (a value that replaces it, in force at once), `setEnableOverride`/`setOverride(value, interpolation)`,
`getFinalValue`. The manager's getters (`getTemperature`, `getHumidity`, `getWindIntensity`, `getWindspeedKph` ...) return the final values. `resetOverrides`, `resetAdmin`, `resetModded` clear them.
An admin value of 33 on TEMPERATURE read 33 at once and an override of -5 read -5 (probe k5). **Some channels are only recomputed on a climate tick**: the manager works when the minute stamp of
the clock (`getMinutesStamp`) has changed since its last update; wind speed (`getWindspeedKph` = 120 * wind power) follows an admin wind intensity only after such a tick (the scenario runner steps the clock one update
and updates the manager when a case sets climate channels: `tests/oracle/sim/runner/reset_climate.lua`). The climate can be stepped from a script by alternating `getGameTime():update(false)` and `getClimateManager():update()`; with
ten-minute steps 60 game days took 24 seconds of wall time (probe k7).

### Rules

- **C1 Four noise offsets per world.** The manager draws four values when a world is created: A in [0, 8000), B in [8000, 16000), C in [-8000, 0), D in [-16000, -8000) (measured: 2675, 12434, -6324, -13639 in one
  world and 4111, 15253, -4696, -11254 in another; readable with `getSimplexOffsetA` to `D`, saved with the world). The Java random generator cannot be pinned (oracle-capabilities O2), so
  the natural climate of a new world is not reproducible across runs of the stock game; **parity is by formula given the four offsets** (the rules below), and statistical for the offsets themselves (uniform integers).
  Answer to sim.world.climate.001: given the offsets and the season values of the day, the natural climate is a deterministic function of the world age and the time of day (C2 to C4); only the offsets and the weather periods (C6) are random.
- **C2 Noise.** `noise(x, y)` is the standard 2D simplex noise of S. Gustavson (2005) with Ken Perlin's 256-value permutation (`tests/oracle/sim/simplex_perm.py`), the 12 gradient directions
  (±1, ±1, 0 pairs) and the output scale 70, range about -1 to 1. Verified: the manager's `getAirMass()` equals `noise(A, age / P)` and `getAirMassTemperature()` equals `noise(A, (age - 48) / P)` to 3e-8 in all 2,059 hourly samples
  (age = world age in hours of the climate tick, P = hours per unit of noise by the sandbox `Rain` option: 300, 240, 166, 145, 120 for 1 to 5; 166 measured at the default 3; the other values are source only).
- **C3 Season values of the day** (read from `getClimateManager():getSeason()`; the day before and after from `getCurrentDay()`/`getNextDay()` with `getSeason()`): the season object gives for each day the dawn and dusk hours, the day's mean
  temperature `mean`, its high-noon hour (12.5), and the share of daylight `pct`. Measured values at the stock start (9 July 1993): dawn 7.05, dusk 21.58, mean 24.96; on 3 October 1993 dawn 7.63, dusk 19.12. Dawn and dusk
  are therefore not constants: the day length in daylight hours follows the season (the table for 1993 is the erosion calendar, [erosion](../data/erosion.md); the form for other years is the open question R-erosion-calendar).
  This spec takes them as inputs (the manager's getters); computing them from the date is the erosion spec's job (source only: they come from a latitude of 38 degrees, a hottest day 31 days after the summer solstice
  and per-year noise).
- **C4 Natural channels** (measured: all 2,059 hourly samples over 86 game days from 9 July 1993 in one world; a sample counts as natural when no precipitation is falling, 1,510 to 1,815 of 2,059 depending on the
  channel; the rest are weather-period samples, C6). With `t` the time of day, `L = t / 24`, `cl(x, a, b)` the cosine interpolation `a (1 - c) + b c` with `c = (1 - cos(pi x)) / 2`, `tl(t, lo, hi)` the cosine hump that
  rises from 0 at `lo` to 1 at the middle of the span from `lo` to `hi` and falls back to 0 at `hi` (0 outside; the span may wrap midnight; `model_climate.time_lerp_hours`), and `s` = `getSeason()` values:
  1. Base temperature = `cl(L, mean_today, mean_tomorrow) + 8 * airMassTemperature`. Matches `getBaseTemperature()` to 3e-6.
  2. Temperature = base + 1 - 5 (1 - dayLag) - 5 nightLag, with dayLag = `tl(t, dawn + 4, dusk + 4)` and nightLag = `tl(t, dusk + 4, dawn + 4)` (the +4 hours are the lag of the air behind the sun; dusk + 4 wraps past 24 by subtraction). Matches
    `getTemperature()` to 2e-3 in 1,510 of 2,059 samples; the others fall within a weather period (the temperature is then lower by up to about 3.9 C, see C6).
  3. Night strength = clamp(2 * `tl(t, dusk, dawn)`, 0, 1). Matches `getNightStrength()` to 2e-3 in 2,059 of 2,059 samples.
  4. Daylight strength = (1 - night strength) * (1 - 0.15 * dayShare - 0.2 * wind intensity), `dayShare = (1 - L) pct_today + L pct_tomorrow`. 1,686 of 2,059 samples within 2e-3; the rest in weather periods.
  5. Wind intensity = 0.65 * (noise(age / 40, A) + 1) / 2 * (1 - (airMassTemperature + 1) / 2) * (1 - 0.4 dayShare), wind angle = 360 * (noise(age / 40, D) + 1) / 2 degrees, wind angle intensity = noise(age / 80, B). 1,815 of 2,059
    samples within 2e-3 for the wind intensity.
  6. Humidity = ((1 + noise(C, age / P)) / 2) * clamp(1 - (45 - temperature) / 90, 0, 1) + 0.6 * fog intensity (cut at 1). 1,652 of 2,059 within 2e-3.
  7. Cloud intensity = clamp(2 * wind intensity, 0, 1) times (1 - 0.5 * night strength) (source only; the samples read 0 to 1).
  8. Fog: a day has fog with probability 20 percent (one draw per day from a generator seeded by the date and the offsets C and D: reproducible given the offsets); the day's fog strength and duration depend on the
    season's mean temperature; fog intensity rises from `dawn - 2` and fades after `dawn + duration` (source only for the shape; measured: 167 hours with fog above 0 on 25 of 86 days, about 29 percent of days, in one world).
  Moon phase, colours and the snow accumulation: not measured.
- **C5 Climate cycle and options.** The sandbox `ClimateCycle` (1 natural; values 2 to 6 override the weather: 2 no weather, 3 endless rain, 5 endless snow, 6 endless blizzard, source only), `FogCycle`, `DayNightCycle`, `Temperature` (1 to 5), `Rain` (1 to 5, sets the noise period of C2
  and the weather frequency), `NightLength`, `NightDarkness`, `MaxFogIntensity`, `MaxRainFxIntensity`: the five options that fix the form of C2 are source only except `Rain` = 3 (measured); the `Temperature` option
  was not measured (it changes the season object's range, probably at world creation). Open (QUESTIONS sim.climate.options.001).
- **C6 Weather periods** (statistical): rain begins and ends as periods tied to the sign of the air mass (a front); within a period precipitation intensity ramps up and down. Measured over 86 game days in one world
  (`k7_climate`): 59 precipitation spells (precipitation above 0), lengths 1 to 37 hours (median 7.9; 39 of 59 between 5 and 13 hours), peak intensities 0.001 to 0.89 (median 0.25; 11 of 59 above 0.5; the longest spells are the strongest:
  37 h at 0.89, 35 h at 0.86, 29 h at 0.88), 558 of 2,059 hours (27 percent) with precipitation, no snow in July to early October, temperature range -2.6 to 31.3 C over the 86 days, wind intensity 0.005
  to 0.94. No front strength was read above 0 (the getter returned 0 in all samples). While precipitation falls the temperature is about 3.9 C lower and the wind and cloud are higher than
  the natural formulas (C4). The sample is one world: the exact period lengths and a Markov description need many worlds (tools: probe k7 with a different offset set per server start). Marked statistical, sample size 59 spells.
- **C7 Climate packet** (type 191) is sent about every 37.5 seconds: not re-measured here; fields and layout are in `spec/protocol/` and `tools/protocol/`.

### Weather research of 2026-11-15 (pointers and corrections; the rules are in [weather](../time/weather.md))

- **C4.5 correction.** The manager's `getWindAngleDegrees()` is not `360 (noise(age / 40, D) + 1) / 2`: it maps the wind angle intensity (weather WP17a, 9,780 of 9,780 samples). The formula above is the *front wind* (the weather period's `getWindAngleDegrees`, weather WP4).
- **C4.7 measured.** Cloud intensity = `clamp01(2 wind) (1 - 0.5 night)` outside a period and a fog day (9,032 of 9,032 hourly rows within 2e-3, `w1_year_r3a`).
- **C4.8 replaced.** The fog day is exactly reproduced (weather WP15: 20 percent of days, strength, duration, the hump and its second cosine; 110,761 of 110,761 hours in ten worlds); a fog day is 20.4 percent of days (1,314 of 6,448), not the 29 percent of the one world measured before.
- **C6 replaced.** The weather periods are generated by a model that reproduces 1,058 of 1,058 stock periods in ten worlds (weather WP1 to WP11); the measured spell statistics of this section are the precipitation hours of those periods.
- **Global light colour, intensity and view distance** (the "not reproduced" of Part 4 and D284): weather WP16 (view distance, 13,464 of 13,464 rows), WP18 (colour 780 of 780 daytime hours within 1.5e-3, intensity 1,455 of 1,455 within 3e-3).

## Part 3. Body temperature

### Rules

- **T1 Insulation and wind resistance of an item** (measured, 2 formulas x 9 values, `temperature/static`; exact): true insulation of an item whose script insulation is `x` = 2x + 0.5 x^3; true wind resistance of `y` = y + 0.5 y^2
  (`Temperature.getTrueInsulationValue/getTrueWindresistanceValue`).
- **T2 Wind chill** (air temperature `t` in degrees C and wind speed `v` in kph; 72 values): `13.12 + 0.6215 t - 11.37 v^0.16 + 0.3965 t v^0.16`, but never above `t`. Equal to `t` at wind 0. Measured to 1e-4.
- **T3 Day length fraction** (`Temperature.getFractionForRealTimeRatePerMin(r)`): `r / (1440 / D) * k`, `k = D / 90` with `k` replaced by `0.5 + 0.5 k` when below 1 and `1 + k / 16` when above 1 (D = day length in minutes by the `DayLength` option). 8 day lengths x 3 rates, exact to 1e-6.
- **T4 Wind speed** in km/h = 120 * wind intensity (nine intensities 0 to 1).
- **T5 Air temperature at a character** (`climate:getAirTemperatureForCharacter(char, windChill)`; measured, 102 cases `temperature/air`: ten degrees from -30 to 50 x three winds x outdoors/indoors; exact to 1e-4):
  outdoors: the temperature channel, and with `windChill` true the wind chill of T2 at the wind speed of T4. Indoors (inside a room, with the grid power on): 22 degrees whatever the weather. Indoors without
  power, in a vehicle, near a heat source: source only (indoors without power: the temperature moves toward 22 by 40 to 60 percent of the gap, 0.4 + 0.2 * dayLag, ground floor; vehicles add the vehicle's own temperature).
- **T6 The 17 thermal nodes** (`getThermoregulator():getNode(i)`; measured `temperature/nodes`): in index order with distance to the core and skin surface share: Left Hand 0.8, 0.01; Right Hand 0.8, 0.01; Left Forearm 0.6, 0.035; Right Forearm 0.6, 0.035;
  Left Upper Arm 0.3, 0.045; Right Upper Arm 0.3, 0.045; Upper Torso (the core) 0, 0.18; Lower Torso 0.05, 0.12; Head 0.05, 0.08; Neck 0.02, 0.02; Groin 0.3, 0.06; Left Thigh 0.45, 0.09; Right Thigh 0.45, 0.09; Left Shin 0.75, 0.07;
  Right Shin 0.75, 0.07; Left Foot 1.0, 0.02; Right Foot 1.0, 0.02 (surface shares sum to 1). A fresh character has skin 33 and node temperature 37, core 37, set point 37, metabolic rate 1.5.
- **T7 Clothing on a node** (measured, 52 cases: six items alone, three combinations, 30 ordered pairs, 12 condition x wetness): each worn item with insulation or wind resistance above 0 covers the nodes of its coverage; the node's insulation = sum over its items (not
  holed) of true insulation x (1 - 0.75 wetness) x (0.5 + 0.5 condition), plus 0.05 per item; wind resistance the same with true wind resistance x (1 - 0.45 wetness), plus 0.05 per item; the clothing wetness of the node is the mean of the items' wetness
  (0 to 1). Condition is the item's current condition as a share of its maximum (`getCurrentCondition()`, 0 to 100). Coverage measured: Jacket_Padded (insulation 0.95, wind 0.95) nodes 2 to 9 (forearms, upper arms, both torsos, head, neck: the hood), Tshirt (0.2, 0.05) nodes 4 to 7, Hat_Beany (0.6,
  0.3) node 8, leather gloves (0.75, 0.75) nodes 0 and 1, Trousers_Denim (0.7, 0.55) nodes 10 to 14, Shoes_Black (0.25, 0.25) nodes 15 and 16. A jacket and a beanie cannot be worn together (the later one wins; oracle pairs). The body wetness of the node (0 to 1) enters T8. Insulation is
  recomputed in every thermoregulator update. A sample: the padded jacket alone gives 2.4287 on its nodes (2 x 0.95 + 0.5 x 0.857 + 0.05) and wind resistance 1.45; wet 30 and condition full 1.8547.
- **T8 The thermoregulator update** (measured, exact to the last bit of a 32-bit float in every case listed under Harness; answers sim.body.temperature.002). One update of
  the script player runs the regulator first and then the body statistics (hunger, thirst, fatigue ...) with the multipliers the regulator has just worked out.
  Let `m` be the raw update multiplier and `s` the node's skin share (T6). In order:
  1. **Air.** The air `a` and the air with wind `aw` are those of T5, **except in the first update of a character, which uses the raw temperature channel for both**
     (no indoor 22, no wind chill: an indoor character on a 15 degree channel loses heat as if outdoors for one update; a character in a 0.5 wind sees the wind from the second update). Measured: the first-update cases that disagreed before
     (indoors with a channel other than 22, outdoors with wind) agree with this rule.
  2. **Set point** 37 (the model has no sickness here).
  3. **Metabolic rate.** The rate starts at 1.5 and moves toward a target by 0.001 m of the gap when the target is higher and by 0.0004 m of the gap when it is lower. The target is 1.5 x
     `(1 + 0.35 w^2)` where `w` is the carried weight divided by the character's carry limit, at most 1 (the carry limit is 8 in the first update and the Strength-based
     limit of body-skills S1 from the second: 6 at Strength 0; worn clothing is not part of the carried weight, measured with the jacket and with all six items worn; load 1, 2, 4, 6, 8 kg: 1 -> 1.0, 1.333, 2.667, 5.333, 8 -> 8
     in `w x 8`); it is raised by an exercise `e` when `e` is above 1.5 to `e` x the same ratio, never above 10.3. `e` is the larger of the tiredness exercise `3 x (1 - endurance) x energy`
     and an **activity named by a script for this update only** (not scaled by the energy; held by naming it again before every update, 80 of 80 steps; the shipped actions do this, so an action's rate is the measured rate); activities with a rate below 1.5 change nothing.
     Rates of the named activities: Default 1.5, DefaultExercise 3, SeatedResting 1, Sleeping 0.8, StandingAtRest 1.1, SedentaryActivity 1.2, LightDomestic 1.6, LightWork 3.2, Walking2kmh 1.9, Walking5kmh 3.1,
     UsingTools 2.5, MediumWork 3.9, HeavyWork 6, HeavyDomestic 2, DrivingCar 1.4, DiggingSpade 5.5, ForestryAxe 8, JumpFence 4, ClimbRope 8, Fitness 6, FitnessHeavy 9, Running10kmh 6.9, Running15kmh 9.5, MAX 10.3 (all 24 read).
     The **real heat generation** = rate x `(0.2 + 0.8 x energy x c)`, with `energy = 0.6 (1 - 0.4 H - 0.6 H^2) + 0.4 (1 - 0.4 F - 0.6 F^2)` from hunger `H` and fatigue `F`, and `c` a cold factor read from the
     Temperature statistic before the update: 1 at 35 and above, 0.66 from 30 to below 35, 0.33 from 25 to below 30, 0 below 25 (steps; measured at 20, 25, 28.5, 30, 31, 33.5, 35, 36 and more).
  4. **Heat flow of every node** (insulation and wind resistance from T7): external temperature = `a - (a - aw) / (1 + wind resistance)`; flow = `(external - skin) x 0.3 / (1 + insulation) x s`, where the part
     above zero is divided by `1 + 3 x body wetness` and the part below zero is multiplied by `1 + 0.75 x body wetness` (body wetness is 0 for a dry character; see T11). Then, with `p` the node's primary delta and `q`
     its secondary delta of the previous update (both start at 0), `fl = 1 - thirst`, `wd` the body weight term `(clamp((W/75 - 0.5) x 0.666, 0, 1) - 0.5) x 2` for a nutrition weight `W` in kg (80 by default: -0.2452; weights below 75 are
     not constant, see below) and `fit` the Fitness statistic (the Fitness level / 5 - 1, set by the body update, so -1 at level 0 from the second update on; measured at levels 0, 3, 5, 10):
     - `p > 0` (sweating): subtract `1.5 p s / (1 + insulation) x ((0.2 + 0.8 fl) x (0.1 + 0.9 hm)) x hu x (1 - 0.2 wd) x (1 + 0.2 fit)`, where `hm` is 1 unless `aw` is above 35, then `1 - (a - 35) / 4` when `a` is below 39 and 0 from 39,
       and `hu = 1 - 2 (humidity - 0.5)` for a humidity above 0.5 (else 1);
     - `p <= 0` (shivering): add `1.5 |p| s x (0.2 + 0.8 E) x (1 + 0.2 wd) x (1 + 0.2 fit)`;
     - `q > 0`: subtract `10.3 x 0.75 q s / (1 + insulation) x (0.1 + 0.9 fl) x (0.85 + 0.15 hu) x (1 - 0.2 wd) x (1 + 0.2 fit)`;
     - `q <= 0`: add `1.5 |q| s x (0.1 + 0.9 E) x (1 + 0.2 wd) x (1 + 0.2 fit)`.
     (`E` is the energy of the statistics as they are before the body update of this update; the order of the multiplications is fixed by the last bit: for the sweating term the two factors in the first bracket are multiplied together first,
     and for a worn item the condition share is multiplied in before the wetness factor and the item, T7. The arithmetic is 32-bit.)
  5. **Core.** Total heat = the sum of the node flows + the real heat generation. The core changes by `total x 2.5e-4 x m`; when that change is positive and the core is below the set point it is multiplied by `1 + gap / 4`, when it
     is negative and the core is above the set point by `1 + gap / 2`. The core is limited to 20 to 42. The Temperature statistic (held between 20 and 40) pulls the core halfway to itself when they differ by more than 0.001, and then
     takes the core's value (so a script that sets the statistic moves the core within the same update: 37 -> 28.5 for a statistic of 20).
  6. **Deltas.** Body heat delta = core - set point (times 0.8 when below, to -1 at 11 below, limited to -1 to 1); each node's primary delta = body heat delta x `(1 + distance)` when cold or x `(2 - distance)` when warm (limited to -1 to 1),
     its secondary = primary x |primary|^2; the node's skin temperature moves toward a target between the air and the core by `0.0025 m` of the gap (three times faster when crossing 33).
  7. **Multipliers for the body statistics**, from the sums `P` of primary x share and `S` of secondary x share over the nodes: energy multiplier = 1 + 0.05 P^2 (P below 0) + 0.1 S^2 (S below 0); fluid multiplier = 1 + 0.25 P^2 (P above 0) + 3.75 S^2 (S above 0);
     fatigue multiplier = 1 + 0.25 P^2 (P either sign) + 0.75 S^2 (S below 0) or 1.75 S^2 (S above 0). The **fluid multiplier multiplies the thirst increase and the fatigue multiplier the fatigue increase of the same update** (body-skills B3 is this
     multiplier; thirst: a 34 degree air gives 1.0059 after 100 updates, 48 degrees with wind and humidity 1.129); the energy multiplier changed no hunger, thirst, fatigue or endurance step in any case (open: what it feeds). The three multipliers
     are 64-bit sums and agree with ours to one unit in the last place of a 64-bit number (2e-16).
  Order inside the player update: the regulator before the body statistics (the real heat generation of an update uses the hunger and fatigue left by the previous update).
  **Agreement** (model `model_temperature.py`, 32-bit equality, no tolerance except 1e-13 relative on the three multipliers): static 27 of 27, air 102 of 102, nodes 52 of 52, core 113 of 113 (it was 16 of 113), moodle 19 of 19, trace 76 of 76 (each effect alone,
  read after updates 1, 2, 3, 4, 5, 10, 20, 50 and 100), mixed 60 of 60 (random mixes of every effect, with the exclusions below): 449 of 449. The terms the first model lacked, found with those traces: the raw air of the first update (step 1),
  the Fitness statistic of -1 (step 4: the shiver and sweat terms were 25 percent too large from the second update on, the main cause of the 0.003 degree drift), the carry limit of 8 in the first update and 6 afterwards and the exclusion of worn clothing from the carried weight (step 3: all dressed cases),
  the fluid multiplier acting on thirst and the fatigue multiplier on fatigue in the same update (step 7: the hot cases at 100 updates), the cold factor of the heat generation (step 3: statistic forced below 35, seen in the moodle cases), and three orders of multiplication that change the last bit.
  Not covered by the cases, and the first run of `mixed` (44 of 60) showed it: (a) a **nutrition weight below 75 kg is not constant**: it rises by about 3.9e-6 kg per update (35 for a script setting less; 50 reads 50.0000039 after one update) and, through the weight term `wd`, changes shiver and sweat terms in the seventh decimal (cases keep to 75 and above);
  (b) **a strongly sweating character in clothes gets wet**: with a jacket and a forced Temperature statistic of 38.5 the Wetness statistic rises (0.023 after one update with the padded jacket, 0.012 with a shirt, 0.003 with a hat, 0 with shoes, 0.026 with all six items, then levelling and falling) and every node reads
  a body wetness of 0.01 x the Wetness statistic of the previous update, which changes the flow of step 4 by the factors given there (4e-5 to 1e-4 at the start); no wetness rises for a naked character, in 40 hot updates (air 48, 34) or at a statistic of 37.5. The law of that wetness is open (QUESTIONS sim.body.wetness.sweat.001); the cases avoid it (clothing with a forced statistic above 37 or an air above 36).
- **T9 Hypothermia and hyperthermia moodle levels** (measured, 19 cases `temperature/moodle`; answers body.moodle.hypothermia.001): from the Temperature statistic `T` read after the update (the same limits 25, 30 and 35 set the cold factor of the heat generation in T8 step 3, from the statistic read before the update): hypothermia level 1 below 36.5, 2 below 35.0, 3 below 30.0, 4 below 25.0 (levels 1 and 2 also require the intoxication statistic to be at or below
  the lowest and the moderate threshold of the hypothermia stat table; source only, not varied by the cases); hyperthermia level 1 above 37.5, 2 above 39.0, 3 above 40.0, 4 above 41.0. The statistic cannot be held above 40 by a script (set values above 40 read 39.97 after the update), so hyperthermia levels 3 and 4 are not reached from the statistic alone (source only).
  The threshold table of the moodle stats (30, 70, 9, 100) is not the table used. The windchill moodle uses the wind chill amount (air - air with wind) with its own thresholds (source only), wetness comes from rain (source only below).
- **T10 Wetness** (source only here, not measured): outdoors and not under a roof, while it rains and the rain intensity is at least 0.1, the character and its clothing get wetter by the rain intensity per update (scaled by the multiplier and the sandbox day length as the clothing wetness code does); otherwise they dry by 0.1 plus (air temperature - 5) / 10 above 5 degrees; the Wet moodle thresholds are in
  body-skills M1 (15, 40, 70, 90). Measured: a worn jacket's wetness 30 reads 29.87 after one update indoors (drying).

## Part 4. Light that follows the sun and the climate

What the climate gives the light (measured in the K7 samples): night strength follows C4.3; daylight strength C4.4; the global light intensity lies between 0.21 at dawn and dusk and 0.4 in the dark of night (flat 0.4 between about 00:00 and 04:00 at the default season), rises from 0.35 at 09:00 to 0.92 at 15:00 on
clear days (a table by hour of the day in the samples `k7_climate`: noon 0.55 to 0.64, 14:00 0.68 to 0.82, 18:00 0.40 to 0.65) and is cut by weather. Its rule (source only; the global light colour interpolates the dawn, day and dusk colours of the season through the hour) is not reproduced. The ambient channel equals the daylight strength
in the samples. The per-square light of a client frame still does not follow these floats (lighting.md Li6); the open question R-night stands: the light engine reads the server's time, which a client mod cannot move. This spec adds that the *server* values above are available and verified, so the renderer's input at night
can be built from C4 and a server clock, and what is needed from the stock client is a night frame at a known server time (scene with the real clock advanced by the server).

## Quirks

K6 (calendar day-of-week of the day before). The Temperature statistic cannot exceed 40 while the core can reach 42 (the pull of the statistic undoes it). The lag constants in C4 are fixed numbers, not options. No registry rows are added here.

## Ranges and edge cases

Day index past the month end rolls over at the next midnight (K3). A start time at 00:00 to 05:00 starts with nights 0. Dusk + 4 past 24 wraps (C4.2). The temperature is clamped to the channel range (-80 to 80); core 20 to 42; Temperature statistic 20 to 40.

## Randomness

The four noise offsets (uniform integers in their ranges), the fog days (reproducible given the offsets), the weather periods: statistical, 59 spells in one world's 86 days (C6).

## Lua-visible API

`getGameTime()` (`getYear/getMonth/getDay/getDayPlusOne/getHour/getMinutes/getTimeOfDay/getNightsSurvived/getWorldAgeHours/getMinutesStamp/getCalender/daysInMonth/getStartYear/getStartMonth/getStartDay/getStartTimeOfDay/setYear/setMonth/setDay/setTimeOfDay/setNightsSurvived/init/update/setMinutesPerDay/getMinutesPerDay`),
`getSandboxOptions():applySettings()`, `getClimateManager()` (`update/getTemperature/getBaseTemperature/getAirMass/getAirMassTemperature/getHumidity/getWindIntensity/getWindspeedKph/getWindAngleDegrees/getCloudIntensity/getFogIntensity/getRainIntensity/getSnowIntensity/getPrecipitationIntensity/getNightStrength/getDayLightStrength/getGlobalLightIntensity/getAmbient/getDesaturation/isRaining/isSnowing/getSeason/getCurrentDay/getNextDay/getSimplexOffsetA..D/getClimateFloat/getClimateBool/resetOverrides/resetAdmin/getAirTemperatureForCharacter/getAirTemperatureForSquare`),
`ClimateFloat:setEnableAdmin/setAdminValue/setEnableOverride/setOverride/getInternalValue/getFinalValue/getName`, `Temperature.getTrueInsulationValue/getTrueWindresistanceValue/WindchillCelsiusKph/getFractionForRealTimeRatePerMin`,
`player:getBodyDamage():getThermoregulator()` (`getNode(i)/getNodeSize/getCoreTemperature/getMetabolicRate/getMetabolicRateReal/getBodyHeatDelta/getCoreHeatDelta/getDbg_totalHeat/getDbg_primTotal/getTemperatureAir/getTemperatureAirAndWind`), `ThermalNode:getName/getDistToCore/getSkinSurface/getSkinCelcius/getInsulation/getWindresist/getPrimaryDelta/getHeatDelta/getClothingWetness`, `CharacterStat.TEMPERATURE`, `MoodleType.HYPOTHERMIA/HYPERTHERMIA`, `InventoryItem:getInsulation/getWindresistance/setCondition/setWetness/getCurrentCondition`.

## Harness

Cases: `tests/sim/cases/time/` (466, generator `tests/sim/gen_time.py`) and `tests/sim/cases/temperature/` (449, generator `tests/sim/gen_temperature.py`: static 27, air 102, nodes 52, core 113, trace 76, mixed 60, moodle 19); checkers `python3 tests/oracle/sim/check_time.py` (0 of 466 differ) and `python3 tests/oracle/sim/check_temperature.py`
(449 of 449 equal, 32-bit equality, tolerance only 1e-13 relative on the three multipliers of the trace and mixed cases); models `model_calendar.py`, `model_temperature.py`, `model_climate.py` (C2 to C4, checker `python3 tests/oracle/sim/check_climate.py` over the k7 samples: air mass, air mass temperature, base temperature and night strength 2,059 of 2,059; temperature 1,510, daylight 1,686, wind 1,815, humidity 1,652 of 2,059, the rest in weather periods);
runner modules `tests/oracle/sim/runner/reset_calendar.lua` (setup.date) and `reset_climate.lua` (setup.climate, setup.climate_bool); probes `tests/oracle/sim/probes/k1` to `k7`. The T8 traces are the cases `trace` and `mixed` of the temperature generator. Goldens `.local/golden/sim/time_*`, `temperature_*`, `k1_cal` to `k7_climate`.

## Needs the stock client

The per-square light at night and in weather (lighting.md Li6, R-night); the client's own climate packet handling (interpolation of the final values over 37.5 s); rain and snow particle effects and puddles; the sound of wind and rain (the audio spec); the weather UI.
