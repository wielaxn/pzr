# Crops: what the engine owes the farming code, and what the stock server does with it

Ledger ids: sim.farming.clock.001, sim.farming.growth.001, sim.farming.seasons.001, sim.farming.care.001, sim.farming.yield.001          Tier: exact (stage counts, nominal stage hours, the
speed option, the clock cadence, fertiliser and health steps), statistical (the random offset of each stage, the sowing luck, yields)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/farming.md". Companion of [animals-farming](animals-farming.md) (same clock facts, A4), [calendar-climate](calendar-climate.md).
Data: `spec/data/crop-stage-hours.tsv` and `spec/data/crop-yields.tsv` (measured tables, 55 crops).

Written by a spec writer on Track C, research only. The oracle was the stock dedicated server (one protocol bot, silent, scratch cache, one slot behind the resource guard); the
decompiled source was not read; no number below comes from reading a shipped Lua file. Every table value was measured by planting crops on the stock server and reading
what the plant records say.

## Behaviour

Crops are not engine code in this build. Planting, growth, watering, fertilising, pests, health, harvest and the plant sprites are done by the game's own server Lua, which the
Rust engine runs unmodified on its Lua runtime. What the engine owes that Lua is (1) the **clock events** at the right moments, (2) the plant objects and their saved Lua
tables (the global object system), (3) the sandbox values, the climate and the square tests the Lua asks for (outside, weather, season, rain), (4) random numbers through the Lua
random functions (which a test can force, [oracle-capabilities](oracle-capabilities.md) O1), and (5) the player's inventory for harvest. This spec records what the Lua does on
the stock server as a differential target: if the same Lua on our runtime gives the same tables, the engine side is right. The tables below are the measured targets.

A plowed square becomes a plant record (state plowed). Seeding it with a crop makes the state "seeded", with a growth stage counter, a due hour for the next stage, a water need, a
health, and flags for bad luck ("cursed") and good luck ("bonus yield"). Each ten-minute tick the system checks every plant: if the hour counter has reached the plant's due hour the plant
grows one stage; water is lowered every few hours, health is changed every second hour, pests may appear; the last stage has a ripe vegetable (and sometimes seeds) to harvest.

## Inputs

- The crop table of the Lua (55 crops in the build), the sandbox options `FarmingSpeedNew` (0.1 to 100, default 1), `Farming`
  (1 to 5, old speed option), `PlantResilience` (1 to 5, default 3), `PlantAbundance`, `PlantGrowingSeasons` (default true), `FarmingAmountNew`, `KillInsideCrops`, `Rain`.
- The clock's ten-minute event ([animals-farming](animals-farming.md) A4), the time of day (hour of the day decides the hour counter), the month, the weather ("sunny", rain), the
  season name, whether the square is outside.

## Rules

- **F1 Clock cadence (measured, 76 of 76).** The plant system keeps an hour counter that goes up by one at the first ten-minute tick after the clock's hour changes. With the clock
  stepped by ten minutes per update for 14 days the counter equalled the whole hours passed at all 76 snapshots (every 6 hours). Consequences for the engine: (a) the ten-minute event must fire
  at each ten-minute boundary of the clock (A4); (b) a script that moves the clock by whole hours fires no ten-minute event, so crops do not grow while a script jumps hours (measured:
  jumps of 1, 3, 5 hours gave none), and moving it by 10 minutes fires one; (c) the counter counts hour changes seen by ticks, not elapsed hours: skipped ticks lose hours.
- **F2 Stage durations (measured, 55 crops x 4 months x 8 plantings; `spec/data/crop-stage-hours.tsv`).** A crop has a fixed number of timed stages (3 for 22 crops, 5 for 25, 6 for 8) and a nominal stage length
  in hours (from 145 for radishes through 289 to 436 for most vegetables and 483 for most herbs, to 960 to 1,153 for hemp, hops, garlic and wild garlic, 1,205 for leek and 1,444 for rosemary), each
  stage taking the nominal hours times a random factor within about one and a half percent (sd of the total 7.5 to 25 hours of 725 to 5,772). Totals to the ripe plant: radishes 725 h (30 days), 29 crops (most herbs and leaves, 60 days) about 1,450 h, 14 crops
  (most vegetables, 90 days) about 2,160 h, four grains 2,590 h (108 days), leek 3,616 h, rosemary and tobacco about 4,330 h (180 days), garlic, wild garlic, hemp and hops about 5,760 h (240 days). The stage
  length does not depend on the month (165 of 165 crop-month comparisons within 4 sd), not on water if the plant is watered (the probe kept it at 100), and not on the older `Farming` option
  (35 of 35 comparisons: options 1, 2, 4, 5 against 3 within 1.5 percent). **`FarmingSpeedNew` divides every stage length** (0.5 doubles, 2 halves, 4 quarters: 35 of 35 within 2 percent).
  The water need recorded at sowing is 70 for most crops and 80 for six (cabbages, greenpeas, lettuce, strawberry, tomato, watermelon). What a plant with less water than its need does to its stage
  hours was not measured (QUESTIONS sim.farming.water.001).
- **F3 Sowing luck and seasons (measured; 4 months x 55 crops x 8; `PlantGrowingSeasons` true).** Each crop has bad months, risky months and best months. Sown in a bad month the plant is
  cursed (health 37 to 43 instead of 47 to 53, losing health, dead within 14 days when dry). Counts of crops by what 8 sowings in the month gave: January (month 0) 55 always cursed;
  April 36 never cursed, 8 sometimes, 11 always; July 8 never, 13 sometimes, 34 always; October 0 never, 7 sometimes, 48 always. In a risky month the chance of a curse is a fraction
  (0.12 to 0.88 of 8); in the best month a bonus-yield chance (0.12 to 0.88 of 8) raises the starting health to 57 to 63. A healthy plain plant starts at health 47 to 63 (Radishes, lettuce and kale up to 62/63). **With `PlantGrowingSeasons` off no plant is cursed**
  (0 of 80). The per-crop month table is the Lua's data; the measured fractions are in the data file for four months (0, 3, 6, 9); the other eight months are open (QUESTIONS sim.farming.months.001).
- **F4 Health and care (measured; sunny, outdoors, July, seasons off, 48 hours, carrots and tomato; kale differs and is crop-specific).** Health is changed every second hour: a watered
  plant gains 0.9 per two hours (0.45 an hour: 50 to 71.6 in 48 hours); a plant left dry (water 0) gains nothing (50 to 50). One fertiliser adds 10 health; a second takes away 25; a third
  takes away another 25 and curses the plant, which then loses 0.15 an hour (10 to 2.8 in 48 hours). A cursed plant that is dry loses 0.75 an hour (41 to 32 in 12 hours in the 14-day run), a cursed plant
  that is watered 0.15. Kale: +0.70 an hour watered, +0.25 dry, +0.35 cursed. Mildew, aphids, flies and slugs set to 50 changed no health within 48 hours (they rose by about 4.5 to 9 points on their own);
  weeds were absent. Health 0 turns the plant dead; a dead plant becomes "destroyed" later at random (3 dead and 1 destroyed among 55 in 14 days). Water: a plant's water level
  falls with the hours and rain adds; the probe held it at 100.
- **F5 Harvest (measured, 55 crops x 3 health levels x 6; `spec/data/crop-yields.tsv`).** The harvest gives the crop's vegetable item, a count that rises with health: health 30 gives about
  1 to 4, 60 gives 3 to 7, 100 gives 6 to 12 (barley 9 to 12). Annual crops become "harvested" (a destroyed-style plot) afterwards; 17 crops (basil, chamomile, chives, cilantro, kale, lavender, lemon grass, marigold, mint, oregano, parsley, poppies,
  rosemary, roses, sage, strawberry plant, thyme) go back to an earlier stage and stay seeded. 55 of 55 crops give a larger mean count at 100 than at 60 and than at 30; no harvest failed in 990. Seeds come with the harvest only when the plant made seeds.
- **F6 Skill.** The sowing call takes the player's farming level; its effect on starting health and on the luck rolls was not measured (level 0 only; open: sim.farming.skill.001).
- **F7 Rain and inside (partly seen).** Water 0 stayed 0 for 48 hours in the care run (farm3), but in the water run (farm4, some hours later) the water of plants set to 0 rose to 100 within 12 clock hours
  with no help from the script, and watered plants dropped 1 to 2 points in 5 to 10 hours (resilience option 1: 100 to 99 at hour 5 and 98 at hour 10) before being topped up to 100 by 24 hours, so the
  server's weather had rained between the runs while the weather word read "sunny" at the sample; the effect of the `PlantResilience` option on water loss was therefore not isolated (options 2 to 5 read 100
  throughout) and rain-watering is a seen fact, not a measured rule (open: sim.farming.rain.001, needs a forced weather). Inside plants and the `KillInsideCrops` option: not measured.

## Ranges and edge cases

Water 0 to 100; health 0 to 100; stage counter 1 to the number of stages; a clock jump of a whole number of hours fires no growth; the crop list and all numbers are for this build only.

## Randomness

The stage lengths have a small random factor; luck at sowing, pests and harvest counts are random, all through the Lua random functions (forceable). The checkers compare means and ranges.

## Harness

Probes `tests/oracle/animals/probes/an13_farming.lua` (14 days, 55 crops), `an23_crop_stages.lua` (stages, options, seasons, yields), `an24_care.lua` (care); runs farm1, farm2, farm3; table maker
`tests/sim/gen_crops.py`; checker `python3 tests/oracle/sim/check_farming.py`; case list `tests/sim/cases/animals/farming.jsonl`. Harness definition: the same shipped Lua on our runtime against these tables (not wired).

## Answered and open

Answered: clock cadence, stage counts and hours of all 55 crops, the speed option, month independence, seasons off, sowing health and curse, fertiliser steps, health per hour for two crops,
harvest count ranges. Open (spec/QUESTIONS.md): months table beyond four months, water need and rain, pests as they grow, skill, composting, greenhouses and inside plants, weeds, the ripe-plant
time-out (rot), and the engine-side object system (saving plants) which belongs to the save spec.
