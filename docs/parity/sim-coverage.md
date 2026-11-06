# Simulation parity: how many cases and how they are checked

Owner decision, 2026-11-03: everything under `pz-sim` and the domain crates it drives must be spot on, not only the
renderer. PZ is more random than most games, so the bar is a large case catalogue, at least 1,000 cases and probably
several thousand, run against the oracle. Bugs follow the [parity policy](../design/parity-policy.md): keep what
players or mods rely on, fix the rest behind one switch each ([fixes](fixes.md)).

## What "spot on" means for random behaviour

- **Exact where it is a rule:** given the same state and inputs, formulas, state machines, limits, thresholds and
  ordering must match exactly. Rules that look random but take their random value from a stated range are exact once
  the value is fixed (check bounds, and check every outcome the oracle can produce is produced by ours).
- **Distribution where it rolls dice:** N runs per side, tests at 5 sigma (the same as the dressing and radio
  harnesses), with N chosen so a one-percent shift in a probability is detected. The draw order is never matched
  ([workflow](workflow.md)).
- **To confirm with the oracle:** whether a scenario can pin the random seed or force a roll (a Lua call on the
  server). If it can, exact comparison covers more rules; the first spec writer for sim checks this and records it.

## Case catalogue (targets, by area; a case is one scenario with one measured outcome set)

| Area | Examples | Target cases |
|---|---|---|
| Combat | hit chance, damage per weapon and skill, criticals, knockdown, stagger, fall, shove, stomp, firearms (aim, recoil, jam), bleeding | 200 |
| Zombie behaviour | hearing and sight ranges by state and light, noise propagation, targeting, lunge, attack, wander, crawlers, sprinter and speed settings, door and window attacks, climbing | 250 |
| Population | spawn per chunk, density by zone, respawn and migration, outfits on spawn, horde events, helicopter | 120 |
| Player body | stats (hunger, thirst, fatigue, boredom, stress), moodles, temperature and clothing, wounds, infection, healing, sickness, traits | 200 |
| Skills and XP | gain per action, multipliers, level effects, recipes unlocked | 80 |
| Items and containers | weight, condition and wear, spoilage and cooking, fluid transfer, stacking, drop and pickup | 150 |
| Crafting and timed actions | durations, results, failures, tool wear, evolved recipes, fixing | 150 |
| Farming, foraging, fishing, trapping | growth stages, yields, weather effects, search chances | 100 |
| Vehicles | engine and fuel, damage by collision, parts and repair, physics at fixed inputs, theft and keys | 120 |
| Animals | needs, breeding, production, behaviour | 60 |
| World systems | time and seasons, weather and climate, lighting values, fire spread, electricity and generators, water | 150 |
| Navigation | path results, door and window rules, climbing and crawling through | 80 |
| Sandbox options | each option's effect, presets | 100 |
| **Total** | | **about 1,760** |

Cases are written as data (scenario files), not as one Rust test each, so adding a case costs a few lines.

## How the catalogue grows without writing 1,760 by hand

- **Scenario generator:** random scenarios from a seeded generator (state, items, skills, weather, positions), the same
  scenario run on the oracle and on our engine, outputs compared by the case's tier. Failures are minimised and saved as
  fixed cases. The generator is what makes thousands of comparisons cheap.
- **Per-rule spec cases:** each sim spec lists its rules, and each rule has at least one case that would fail if the rule
  were wrong, plus a boundary case (limits, zero, negative, empty).
- **Quirk cases:** every bug or odd behaviour found becomes a case first, faithful setting, then a documented fix case
  if we offer a fix.
- **Mod interaction cases:** the common wrapper patterns for Lua hooks in the sim (step 6.4 data).

## Order

Cases are written when the area's spec is written, never later in bulk. Start with the rule-based areas (items,
containers, crafting, body stats, skills), which are mostly exact and need no live zombie, then climate and time,
then combat and zombies, then population and vehicles. Each area's first spec writer also records the oracle's
limits for that area (what the dedicated server can and cannot observe).

## Cost control

One area per spec-writer run, with at most the agent count the owner allows ([usage](../plans/roadmap.md)). The
generator and the harness runner are shared tools, built once.

## Counts found from the data (2026-11-05, spec writer; full backlog in [harness-backlog](harness-backlog.md))

The case counts below come from the pinned install's scripts and shipped Lua, the golden dumps and three oracle counting probes (runs 20261105T001059Z-a0ef46,
20261105T001140Z-6ff1e0, 20261105T001821Z-1c1cc5), not from memory. Section 4 of the backlog has the sources. "First wave" = what a first campaign should record.

| Area | Target above | Entity cases in the data (full) | First wave | Verdict |
|---|---|---|---|---|
| Combat | 200 | 409 weapons (387 melee, 22 firearms) | 250 | right; feasibility without a client unknown |
| Zombie behaviour | 250 | 29 ZombieLore options (about 120 values), 79 state classes (source count) | 200 | right in size; needs the stock client in solo mode (bot-world zombies do not move) |
| Population | 120 | 75 zone definitions, about 137 story classes (source count), option mixes | 220 | too low |
| Player body | 200 | 29 stats, 26 moodles, 17 body parts, 97 traits, 25 professions | 450 | too low |
| Skills and XP | 80 | 42 perks, 97 traits, 25 professions, 144 skill books, 199 recipe-teaching items | 400 | too low (5x) |
| Items and containers | 150 | 722 foods, 497 perishable, 256 cookable, 1,395 clothing, 308 containers, 150 drainables, 61 fluids, 144 fluid containers | 2,950 | far too low if entity cases count; keep 150 for hand rules, track entity cases separately |
| Crafting and timed actions | 150 | 965 + 202 recipes, 6,881 evolved entries, 68 fixers, 118 timed-action scripts | 681 | too low; durations are shipped client Lua, not an engine case |
| Farming, foraging, fishing, trapping | 100 | 55 plants, 1,678 forage definitions, 41 lures, 6 traps | 200 | about right; shipped Lua, checked by differential runs |
| Vehicles | 120 | 241 scripts, 69 part ids | 340 | right for static rules; driving physics 20, not 100, until a driver exists |
| Animals | 60 | 10 species, 21 breeds, 30 stages | 120 | slightly low |
| World systems | 150 | 16 climate channels, 5 time options, 63 container types | 230 | about right |
| Navigation | 80 | not enumerable from data | 40 | too high until feasibility is known |
| Sandbox options | 100 | 269 options (87 enums, 601 enum values) | 400 | too low (4x) |
| Sum | 1,760 | | 6,481 | 3.7 times the target |

Areas missing from the catalogue: loot (2,241 room/container pairs, 325 vehicle distributions, 1,420 lists), the Lua API surface (1,044 classes, 850 global functions, 267 events),
mods (233 Workshop items), server console commands (76 names, source count), save files (30 kinds), movement speeds (client). With them the first wave is about 9,700.
Reading: 1,760 is a sound budget for hand-designed rule cases and far too small if every item, recipe and trait is a case. Entity cases are one table line each once the
area's generator exists, so budget them by oracle run time and report them as their own counter next to the hand-designed ones.

"To confirm with the oracle" at the top of this file: answered by `spec/sim/oracle-capabilities.md` (the Lua random functions can be forced; the Java generators cannot be pinned).

## Status of the sim specs (2026-11-05, spec writer)

Written and checked against the oracle (spec model versus golden runs, 0 differences): [oracle-capabilities](../../spec/sim/oracle-capabilities.md),
[scenario-format](../../spec/sim/scenario-format.md), [items-containers](../../spec/sim/items-containers.md) (1,199 cases), [body-skills](../../spec/sim/body-skills.md)
(670 cases), [skills-traits](../../spec/sim/skills-traits.md) (2026-11-05: skill levels and events, perk-level figures, trait effects, server-side creation; about 3,400 case lines and 31 creation sets, 0 differences), [scenario-generator](../../spec/sim/scenario-generator.md) (prototype, 1,500 random scenarios over the three areas). Case files are
`tests/sim/cases/<area>/*.jsonl`, one scenario per line, run by `tools/oracle/sim.py`. Not started: temperature and clothing, sleep, cooking, and all areas from
climate and combat onward. Engine side: the same case files run on the engine once the Lua binding exists (roadmap 6.1).

Engine side, 2026-11-05 (harness author): the item and body case files now run through the parity runner on the Rust rules, without Lua.
`python3 tools/parity.py run sim_items sim_body` passes with 1,199 of 1,199 item cases (capacity 145, weights 46, room 95, transfer 47, food 540, fluids 194,
drainables 80, condition 52) and 670 of 670 body cases (rates 186, moodles 110, xp 324, strength 50) agreeing with the golden runs; the ledger rows `sim.items.*`,
`sim.body.*` and `sim.skills.*` that these cover are `verified`. Missing goldens or install make the harness BLOCKED, never a pass. The run through the Lua binding
(the same case files on the engine's Lua API) is still to come with roadmap 6.1; the random scenarios and `b3`/temperature areas are not part of these harnesses.
