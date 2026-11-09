# The player's statistics, needs and moodles: the cross-reference and what was missing

Ledger ids: sim.player.stats.*, plus the ids named in the table (`spec/ledger/player.tsv`)          Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-stats.md". This file is an audit. The rules themselves live in [body-skills](body-skills.md) (B0 to B9, M1, X1 to X4, S1), [eating](eating.md) (E1 to E11), [injury-medicine](injury-medicine.md), [clothing](clothing.md), [calendar-climate](calendar-climate.md) (body temperature), [skills-traits](skills-traits.md), [movement-combat](movement-combat.md) (E1 to E4, V1 to V12), [client-rates](client-rates.md) (E1 to E4 measured while moving), [tunable-constants](tunable-constants.md) (the rates a mod may change). It adds the statistics that no spec had (PQ1 to PQ5).

Written by a spec writer who read the decompiled source (class E) for the missing statistics and for the list of statistics and moodles, and compared them with the specs. Rule status: **measured**, **data**, **source only**.

## Behaviour

A character has 24 statistics (`CharacterStat`, each with a minimum, maximum and start value, class A through the Lua-visible constants), 26 moodle types (the Lua-visible `MoodleType` table: Angry, Bleeding, Bored, Cant sprint, Dead, Drunk, Endurance, Food eaten, Has a cold, Heavy load, Hungry, Hyperthermia, Hypothermia, Injured, Noxious smell, Pain, Panic, Sick, Stress, Thirst, Tired, Uncomfortable, Unhappy, Wet, Windchill, Zombie) derived from them by thresholds, of which 20 have threshold numbers in the engine, 42 skills, a nutrition record (weight, calories, proteins, lipids, carbohydrates), body temperature with skin temperatures, and 17 body parts with health. All of them change once per update of the character (and a few by events). The engine owns the changes; the Lua shows moodles and reads statistics.

## Rules: the table of statistics (start value and range from the data, rate rules cited)

| Statistic (range, start) | What moves it | Where specified |
|---|---|---|
| Hunger (0 to 1, 0) | time, activity, sandbox decrease; eating | body-skills B1; eating E2 |
| Thirst (0 to 1, 0) | time, activity; drinking | B2; eating E2; fluids-water |
| Fatigue (0 to 1, 0) | time awake, sleep, pills, traits | B3; eating E4; skills-traits (Fitness K1) |
| Endurance (0 to 1, 1) | moving, resting, weight, traits, swings | B6; movement-combat E1 to E4; client-rates E1 to E4; player-combat PA20 |
| Stress (0 to 1, 0) | time, blood, kills (-0.02), smoking, nicotine | B4; eating E9; player-combat PA16 |
| Boredom (0 to 100, 0), Idleness (0 to 1, 0) | idleness, outdoors | B5 |
| Unhappiness (0 to 100, 0) | food, boredom, events (Lua) | eating E2; B5 |
| Panic (0 to 100, 0) | zombies, bleeding blood (0.2 per bleeding-fraction update, 0.4 Hemophobic), beta blockers | skills-traits T8b; body-skills; player-combat; source only: bleeding term |
| Pain (0 to 100, 0) | wounds, falls; falls 0.25 per 30th of a second when unchanged | injury-medicine W1 to W6; injury.moodles |
| Temperature (20 to 40, 37) | thermoregulator | calendar-climate sim.body.temperature.001 |
| Wetness (0 to 100, 0) | rain, water | clothing sim.clothing.wet.001 |
| Discomfort (0 to 100, 0) | worn items' discomfort | clothing sim.clothing.weight.001 |
| Sickness (0 to 1, 0), Food sickness (0 to 100, 0), Poison (0 to 100, 0) | infection, corpses nearby (body-level), food | eating E5, E6, E8; injury-medicine; source only: corpse sickness (PQ6) |
| Intoxication (0 to 100, 0) | alcohol; falls by a drunk reduction value per update | eating; body-skills; fluids-water |
| Nicotine withdrawal (0 to 0.51, 0) | time since the last smoke | eating E9; skills-traits (Smoker) |
| Zombie infection (0 to 100, 0) | bites/scratches/saliva | body-skills sim.body.infection.001, sim.body.infection.cure.001 |
| Zombie fever (0 to 100, 0) | the fake-infection state | **PQ3** |
| Fitness (-1 to 1, 0) | set to `Fitness level / 5 - 1` | **PQ4** |
| Anger (0 to 1, 0) | decreases at the global rate; no increase in the engine | **PQ5** |
| Morale (0 to 1, 1) | refills; nothing lowers it | **PQ2** |
| Sanity (0 to 1, 1) | panic and tiredness | **PQ1** |

## Rules: the statistics that were missing

- **PQ1 Sanity (measured, run `player_stats_inv` (20261108T042405Z-ab0959, `.local/golden/sim/player_stats_inv/`): a script-made player, one update after the moodle level was set: Panic level 2 -2.98e-7, level 3 -4.77e-7, level 4 -7.75e-7, Tired level 4 -1.91e-6, levels 0 and 1 no change; the values are the source's 3.2e-7, 4.8e-7, 8.0e-7 and 2.0e-6 rounded to the single-precision step of 1.19e-7 near 1).** Once per update the statistic moves by a fixed amount (not multiplied by the update multiplier) from the moodle levels of the previous update: Panic level 2 removes 3.2e-7, level 3 removes 4.8e-7, level 4 removes 8.0e-7, level 0 adds 1.0e-7; Tired level 4 removes a further 2.0e-6. Panic level 1 changes nothing. The statistic is displayed in the debug menus; nothing in the engine or in the shipped Lua reads it for gameplay (searched `media/lua` and the character code). It starts at 1 and stays in 0 to 1.
- **PQ2 Morale (measured, same run: from 0.2 with Stress 0 the first update gave 0.70005 and the second 1; with Stress 0.3 0.70002 then 1; with Stress 0.6 (nicotine stress 0.5998) no change in 6 updates).** Each update the engine adds `clamp(m, 0, 1)` to Morale where `m = (0.5 - nicotine stress) x 0.0001`, and 0.5 more when that is positive; the nicotine stress is Stress plus Nicotine withdrawal, clamped (from the character's statistics). So while nicotine stress is below 0.5 Morale jumps to its maximum 1 in one update, and when nicotine stress is 0.5 or more nothing is added; nothing in the engine lowers it. The statistic has no moodle.
- **PQ3 Zombie fever and fake infection (measured, same run: with one part flagged fake infected the fever rose 0.004880 per update at multiplier 4.8796, i.e. 0.001 x multiplier, `getInfectionGrowthRate` read 0.001; from 100 the reduce state started and the fever fell 0.009758 per update, twice the rate; the Sick moodle stayed 0 at fever 0.24).** A body part can carry a "fake infected" flag (set by the shipped Lua; the flag is saved with the body parts and synchronised in multiplayer). While any part is fake infected and the character is not really infected, the character is in the fake-infection state: every update Zombie fever grows by the infection growth rate times the update multiplier (the same growth rate as a real infection: [body-skills](body-skills.md) sim.body.infection.001 holds its value); when the fever reaches 100 the "reduce" state starts: the fever then falls by twice the growth rate per update. A character who is given an infection-reducing power (a character field set by the shipped Lua) has the fever reduced by the growth rate per update and the power reduced by the same, while overall health is above 0. When the fever reaches 0 every part's flag is cleared and the state ends. If the character becomes really infected while fake infected, the real infection takes the fever's value as its starting statistic and the fever is reset. A fake-infected or infected character shows the Sick moodle from a different source (Moodle code: the moodle uses the infection or fever). Zombification after death (player-death PE7) needs a real infection (not a fake one).
- **PQ4 Fitness statistic (measured, same run: levels 0, 3, 5, 7, 10 gave -1, -0.4, 0, 0.4, 1).** `Fitness = Fitness level / 5 - 1` (so -1 at level 0, 0 at level 5, +1 at level 10), set whenever the Fitness level changes and each update; read by the thermoregulator (fitness delta) and by the experience commands. It is not the carried-weight or endurance factor of the skill (those are the skills-traits K1 tables).
- **PQ5 Anger (measured, same run: from 0.5 it fell 0.00016266 per update at multiplier 4.8796 and day-length factor 1/3, i.e. `AngerDecrease` = 0.0001).** Each update Anger falls by `AngerDecrease x multiplier x day-length factor` (the global rate in the tunable table); the engine never raises it (only Lua or a debug menu does); the Angry moodle thresholds are in body-skills M1.
- **PQ6 Corpse sickness (source only).** A character near dead bodies gains Food sickness each update: the base rate comes from the number of corpses seen near the character (more than 5 corpses, capped at `maxCorpseCount - 5` of the flies' sound limit, each adding the food-sickness decrease constant), reduced by the corpse sickness defense of worn masks (a percentage, `1 - defense/100`), times 0.75 for Resilient and 1.25 for Prone to illness, unless the sandbox `DecayingCorpseHealthImpact` is 1 (none). With no such rate, Food sickness falls by the food-sickness decrease constant per update when Poison is 0. Constants: [tunable-constants](tunable-constants.md) `FoodSicknessDecrease`.

## Rules: moodles

- **PQM1 The 26 moodle types and the thresholds of 20** are in the engine as five numbers per moodle (0, low, moderate, high, maximum threshold). Measured for 12 of them (body-skills M1: Hungry, Thirst, Tired, Bored, Unhappy, Stress, Panic, Wet, Drunk, Sick, Angry, Endurance) with 110 cases; source only for the rest: Endurance (inverse: levels at or below 0.75, 0.5, 0.25, 0.1), Pain (10, 20, 50, 75), Has a cold (20, 40, 60, 75), Injured (20, 40, 60, 75; counts overall health below 80, 60, 40, 25 per injury-medicine, the two lists agree), Uncomfortable (20, 40, 60, 80), Noxious smell (0.001, 0.001, 0.002, 0.002), Hypothermia and hyperthermia (calendar-climate), Windchill (5, 10, 15, 20), Heavy load (1, 1.25, 1.5, 1.75 times the carry limit: movement-combat V1 measured), Bleeding (count of bleeding parts, up to 4), Dead and Zombie (flags), Cant sprint (set while the sprint key is refused: client-rates G9 measured the refusal, not the moodle level) and Food eaten (a timed moodle after eating: source and Lua only, not specified).
- **PQM2 Moodle effects on the player (index).** Endurance and Heavy load: speed variables (movement-combat V1) and swing speed (combat-hit S1); Panic: adrenaline junkie gain (V8), critical chance (movement-combat C3), firearm hit terms; Stress, Tired, Drunk: firearm terms (movement-combat F2) and action times (Unhappy and Drunk lengthen timed actions by `1 + level/4` each: the shipped Lua, [player-interaction](player-interaction.md) PJ2); Pain and Injured: arm pain slows the swing (S2), leg pain slows walking (V1, V6); Tired and Drunk: the remote visibility test ([player-stealth](player-stealth.md) PH12) and vision effects (render/vision V16); Hypothermia/Hyperthermia: health loss and endurance (calendar-climate); Wet: temperature and clothing; Hungry/Thirst/Sick at level 2 to 4: health regeneration (injury-medicine sim.injury.regen.001); Sick, Hungry, Thirst at level 2 or 3: slower healing from food; Drunk: movement sway (animation).

## Corrections to earlier specs

None. body-skills S1 and the speed rules keep their values.

## Quirks

- Morale cannot fall in the engine (PQ2); Sanity and Anger have no gameplay effect in the engine (PQ1, PQ5): they exist for mods and the debug menus.

## Ranges and edge cases

Statistics are clamped to their range at every `set` and `add` (`CharacterStat` minimum and maximum). A character who has not yet updated has the start values.

## Randomness

None in this file.

## Lua-visible API

`Stats:get/set/add/remove/reset/isAtMinimum/isAtMaximum/isAboveMinimum/getNicotineStress`, `CharacterStat.ANGER/BOREDOM/DISCOMFORT/ENDURANCE/FATIGUE/FITNESS/FOOD_SICKNESS/HUNGER/IDLENESS/INTOXICATION/MORALE/NICOTINE_WITHDRAWAL/PAIN/PANIC/POISON/SANITY/SICKNESS/STRESS/TEMPERATURE/THIRST/UNHAPPINESS/WETNESS/ZOMBIE_FEVER/ZOMBIE_INFECTION`, `Moodles:getMoodleLevel`, `MoodleType.*`, `BodyDamage:IsFakeInfected/setIsFakeInfected/isReduceFakeInfection/getInfectionGrowthRate`, `IsoGameCharacter:getReduceInfectionPower/setReduceInfectionPower`.

## Harness

Server probe `tests/oracle/player/stats_missing.lua`, run `player_stats_inv` (PQ1 to PQ5; all agree). The existing cases of body-skills and eating cover the rest.

## Coverage ledger

Examined: the full list of statistics and moodles against the specs; the statistics with no earlier rule (PQ1 to PQ6). Not examined: the rates of each older statistic (done by the earlier specs, cited), the moodle display (Lua UI), moodle sounds and the halo text, the infection-reducing power sources (items of the shipped Lua), body-part-level pain and the "pain from sleeping wrong" events (Lua/engine rare events), the nicotine withdrawal curve (eating E9).
