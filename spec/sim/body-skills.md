# Body statistics, moodle levels, experience and carrying strength

Ledger ids: sim.body.rates.001, sim.body.moodles.001, sim.skills.xp.001, sim.skills.xp.002, sim.skills.strength.001          Tier: exact
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/body-skills.md". Cases are run as in [oracle-capabilities](oracle-capabilities.md) and
[scenario-format](scenario-format.md). Related data: [character-definitions](../data/character-definitions.md), `spec/data/perks.tsv`.

Written by a spec writer who read the decompiled source (class E) to find the rules; each rule was then reproduced by the oracle through
670 cases and a model written from the rules (`tests/oracle/sim/model_body.py`, `model_skills.py`, checker `check_body.py`: 0 of 670
differ; fatigue reads are compared to a relative 1e-4, see B3). A rule marked "source only" was read and not measured. The pinned build is a
prerelease; the statistics moved into a stat object (`getStats():get(CharacterStat.X)`) in this build line, and the moodle list has
Bad Smell (noxious smell) and sleep changes from the patch notes (versioning.md): neither is covered here (see "Not covered").

## Behaviour

A character's statistics change every update by amounts that depend on the elapsed game time, sandbox settings, traits, and the character's
situation. Moodle levels are thresholds on the statistics. Experience is added to skills with multipliers and raises skill levels at fixed
totals. The Strength skill sets how much a character can carry before the heavy-load moodle.

## Inputs

Per update: the raw multiplier `m` (`getGameTime():getMultiplier()`), `dmpd = 30 / minutes per day` (`getDeltaMinutesPerDay`, 1/3 at 90
minutes), sandbox `StatsDecrease` option (SD), the character's traits, whether it stands in a room, and the server options `SleepAllowed`
and `SleepNeeded`. Constants (media/lua/shared/defines.lua, class A): `HungerIncrease` 0.0000096 (written `0.0000032 * 3`), `ThirstIncrease`
0.000008 (`0.0000040 * 2`), `FatigueIncrease` 0.0000345, `StressDecrease` 0.00003, `BoredomIncrease` 0.001, `BoredomDecrease` 0.0385,
`IdleIncrease` 0.0005.

## Rules

Scope of B: an idle awake character that is not moving, not sitting, in no vehicle, with no wounds, infection or sounds around it, which is what
the scenario player is (oracle-capabilities O6). One update means one call of the character's update; the clock is not advanced by it.

### Rates

- **B0 From updates to game minutes.** The game clock advances `m / (2 * minutes per day)` game minutes per update. A rate written as
  `coefficient * m * dmpd` per update is therefore `60 * coefficient` per game minute, whatever the day length (hunger 5.76e-4 per game
  minute at the default `StatsDecrease`). Rates without `dmpd` (boredom, B5) are per update and so depend on the day length (quirk Q089).
- **B1 Hunger.** Awake and not well fed: `H += 0.0000096 * SD * a * m * dmpd`, `a = (1 - H) * t`, `t` = 1.5 for Hearty Appetite, 0.75 for Light
  Eater, their product with both, 1 otherwise; H stays within 0..1. (Moving at a run uses the exercise rate; being well fed uses
  `HungerIncreaseWhenWellFed` = 0: both source only.) `SD` by the option value 1..5: 2.0, 1.6, 1.0 (default Normal), 0.8, 0.65. Cases:
  body.rate.hunger.* (58), body.rate.accumulate.* (4). Example: m 4.5, dmpd 1/3, H = 0: +1.44e-5.
- **B2 Thirst.** `T += 0.000008 * SD * m * dmpd * u`, `u` = 2 for High Thirst, 0.5 for Low Thirst, their product with both (1.0 measured
  for the thermoregulator's fluids multiplier). Asleep (a smaller rate, 0.000001) and running (a reduction factor): source only. Cases:
  body.rate.thirst.* (24).
- **B3 Fatigue.** On a server with `SleepAllowed` and `SleepNeeded` both true: `F += 0.0000345 * SD * g * m * dmpd * s * f`, `g = max(1 - E, 0.3)`
  with `E` endurance, `s` = 0.7 Needs Less Sleep, 1.3 Needs More Sleep (product with both), and `f` the thermoregulator's fatigue multiplier. On a
  server where either option is false (**the stock default is false for both**) fatigue is set to 0 before each update's increase, so it never
  rises above one update's step. `f` is exactly 1 for a new character's first update and then drifts up by about 2e-6 per update (1.0000018 after
  one update, 1.0000137 after five; body-temperature state, probe b3), so fatigue reads are compared with a relative tolerance of 1e-4 until the
  temperature spec exists. Sitting or resting divides by 1.5 (source only). Cases: body.rate.fatigue.* (40).
- **B4 Stress.** `S -= 0.00003 * m * dmpd` per update, not below 0. Sources of stress not covered (loud sounds in range, bites and scratches
  0.00005 per unit, infection, hemophobia, discomfort, nicotine withdrawal) are source only. The oracle server runs with random meta events off
  (`MetaEvent` and `Helicopter` sandbox options at their never value, oracle-capabilities L8), because ambient and gunfire sounds add stress. Cases:
  body.rate.stress.* (12).
- **B5 Idleness and boredom.** A character in a room, standing still: `I += 0.0005 / 3 * m * dmpd` (to 1) and `B += 0.001 * I * m` with `I` the value
  before the update; a character outside any room: idleness unchanged and `B -= 0.0385 * 0.1 * m` (to 0). In both cases boredom is limited to 0..100.
  After 1800 ticks standing on one square, with sound, with company, reading, in a vehicle, drunk or panicked: source only. Cases:
  body.rate.boredom.* (48).
- **B6 Endurance** does not change for the scenario player over updates (measured at 0.5, indoors and outdoors; the recovery rule of the
  source is not reached by it). Not specified.
- **B7 Order within one update** (needed for multi-update cases): boredom first (with the idleness of the previous update), then thirst, then the
  server's fatigue reset, stress, fatigue, hunger, idleness. Cases with 10 and 100 updates equal the model update by update.

- **B8 Nutrition per update (2026-11-06, combat wave; cases `combat.nutrition.*`, 20 weights and multipliers, `tests/oracle/sim/check_wave_body.py`, 0 differ).** For the standing script-made character (server sleep options on), per update and per unit of the raw multiplier `m` (the day length changes nothing):
  the weight rises by **8.667e-7 kg while it is below 75 kg** (the state "increasing weight" is true; at 75 kg and above it stays and neither state is set); the calories fall by **weight / 15,000** (a 100 kg character: 0.00667 from 800; read to single precision, so a one-update step is only good to two digits); proteins fall by 2.867e-4, carbohydrates by
  1.1667e-3, lipids by 3.767e-4. The rise below 75 kg is independent of the weight and of the calories read (35 to 74.9 kg: the same). Answers QUESTIONS sim.body.nutrition.weight.001 (which rule moves it: the threshold is 75 kg exactly, tried at 74.9 and 75.1). What the nutrients do to the weight over days was not run.

- **B9 A new character, and one asleep (2026-11-06, probe `tests/oracle/combat_wave/probes/b4.lua`, run combatw_b4; raw multiplier 5.047, 90 minute day, server sleep options on; one character per row, ten updates).** A character made by a script starts with **endurance 1** (the 0.5 of B6 was a value the earlier probe set), Fitness statistic -1, 0, 1 at Fitness level 0, 5, 10, and endurance stays 1 after updates.
  With the asleep flag set by a script (`setAsleep(true)`): **endurance rises by 2.19e-4 per update** (from 0.5; awake: 0); **fatigue falls by 2.0e-5 per update at 0.2 and by 6.5e-5 at 0.5 and at 0.9** (awake it rises by 2.9e-5 per update at all three); **hunger rises by 1.0e-6 and thirst by 2.0e-6 per update** (awake 1.1e-5 and 1.3e-5, about a tenth to a sixth).
  The Tired moodle read 3 at fatigue 0.9 asleep and 3 then 4 awake. The "no sleeping with a bad-smell moodle" rule and the bad-smell moodle (NOXIOUS_SMELL: read 0 for a fresh character indoors) were not reached (no corpse near); the fatigue law against the level (why 0.2 falls slower) is not fitted from three points. Partly answers QUESTIONS sim.skills.sleep.001 and sim.body.details.001 item 1.

### Moodle levels

- **M1 A moodle level is the number of thresholds the driving statistic is strictly above**, for the four thresholds low, moderate, high, maximum
  (levels 0 to 4). Measured (110 cases: each side of each threshold by 0.002 on 0..1 scales and by 0.2 on 0..100 scales, plus zero and above the
  maximum):

  | Moodle | Statistic | Thresholds |
  |---|---|---|
  | Hungry | Hunger | 0.15, 0.25, 0.45, 0.7 |
  | Thirst | Thirst | 0.12, 0.25, 0.7, 0.84 |
  | Tired | Fatigue | 0.6, 0.7, 0.8, 0.9 |
  | Bored | Boredom | 25, 50, 75, 90 |
  | Unhappy | Unhappiness | 20, 45, 60, 80 |
  | Stress | Stress | 0.25, 0.5, 0.75, 0.9 |
  | Panic | Panic | 6, 30, 65, 80 |
  | Wet | Wetness | 15, 40, 70, 90 |
  | Drunk | Intoxication | 10, 30, 50, 70 |
  | Sick | Sickness (plus the infection level over 100, source only) | 0.25, 0.5, 0.75, 0.9 |
  | Angry | Anger | 0.1, 0.25, 0.5, 0.75 |

  The level is read after one update; the update itself moves some statistics (panic and wetness fall quickly: panic 5.8 became 5.7625, wetness
  14.8 became 1.48), so a case reads the level only. The Pain moodle did not follow the pain statistic (level 0 for statistic values up to 78; the
  first moodle run `20261105T005207Z-0dd224` holds those cases), it follows the body parts' pain (source only). Endurance (inverted thresholds
  0.75, 0.5, 0.25, 0.1), Hypothermia (see question body.moodle.hypothermia.001), Heavy Load (ratio of carried to maximum weight at 1, 1.25, 1.5, 1.75),
  Windchill, Uncomfortable, Has A Cold, Injured and Bleeding: thresholds read in the source, not measured. Cases: body.moodle.* (110).

### Experience

Perk totals: 40 of the 42 skills reach level L at the total experience `0, 75, 225, 525, 1275, 2775, 5775, 10275, 16275, 23775, 32775` for L = 0..10;
Strength and Fitness use `0, 1500, 4500, 10500, 19500, 37500, 67500, 127500, 217500, 337500, 487500` (probe x3, all 42 skills). A skill's level is the
number of totals (from level 1) at or below its experience.

- **X1 Adding without boosts.** `getXp():AddXP(skill, amount, false, false, false)` adds `amount` (float) to the skill's experience, limited to 0
  and the level-10 total (an addition of 1,000,000 to Cooking reads 32775 and level 10; a subtraction below 0 reads 0 and level 0; adding to a skill that
  is at the top total does nothing). Crossing a total upward raises the level (every level crossed), downward lowers it. The short form
  `AddXP(skill, amount)` and its relatives do nothing for a player that is not a local player (the scenario player is not): use the five-argument form.
  Cases: skills.xp.plain.* (92: four skills, 18 amounts, five rise-and-fall pairs).
- **X2 Boosts.** With the boost flag set (`doXPBoost` true) the amount is multiplied by `mod`: the product of the profession boost for the skill
  (boost map from the profession: level 0 gives 0.25, 1 gives 1 (1.25 for Sprinting), 2 gives 1.33, 3 or more gives 1.66; a skill not in the map gives
  0.25, replacing the product so far), times 1.3 with Fast Learner, 0.7 with Slow Learner, 0.75 with Pacifist for Small Blade, Long Blade, Small Blunt,
  Spear, Blunt, Axe and Aiming, 1.3 with Crafty for a skill whose parent category is Crafting; Fitness and Strength ignore the 0.25 (no map entry, or level
  0) and the increases (levels 2 and above, Fast Learner), Sprinting ignores the 0.25 and Slow Learner (the cases agree). Then times the sandbox multiplier: `MultiplierConfig.Global` when `MultiplierConfig.GlobalToggle` is true
  (the stock default: true, 1), else `MultiplierConfig.<Skill>`. The experience-multiplier map entries (a character-specific boost with level
  bounds) multiply too when above 1 (source only; none set in the cases). Cases: skills.xp.boost.* (216: four professions x nine skills x six trait
  sets; unemployed, burglar, chef, fitness instructor), skills.xp.sandbox.* (16).
- **X3 Fitness and Strength special cases.** Strength experience is multiplied by 1.5 with protein stock between 50 and 300, 0.7 below -300, and
  Fitness experience is only added while the nutrition state allows it (a new character may, probes x1/x2: Fitness 75 is added); both are source only
  beyond the default nutrition.
- **X4 Not covered here (2026-11-05: the levels and events, the boost levels and the multiplier map, the skill-level effects and the trait effects are now in [skills-traits](skills-traits.md)):** what raises experience in play (each action's amount; those are in shipped Lua and the action specs), the experience gained by
  reading skill books and the multiplier it sets, level-up hooks and sounds.

### Strength and carrying

- **S1 Maximum carried weight** (`getMaxWeight`, updated by the character's update): `max(0, int(8 * w(L)) - r)` then times the player's carry factor
  (1 unless set) as an integer, with `L` the Strength level and `w` = 0.8 at 0, 0.9, 1.07, 1.24, 1.41, 1.58, 1.75, 1.92, 2.09, 2.26 for 1..9 and 2.5 at 10,
  and `r` the sum of reductions from moodle levels: Hungry level 2: 1, level 3: 2, level 4: 2; Thirst the same; Sick 1, 2, 3 for levels 2, 3, 4,
  Bleeding 1 for levels 2 to 4, Injured 1, 2, 3 for levels 2, 3, 4 (Sick, Bleeding, Injured source only). The moodle levels used are those of the
  previous update. Examples (measured): level 0: 6; level 5: 12; level 8: 16; level 10: 20; hunger 0.5 (level 3) at level 5: 10. Cases:
  skills.strength.* (50: eleven levels x four hunger values, three thirst values x two levels).

## Ranges and edge cases

Stats clamp to their ranges (hunger 0..1, boredom 0..100); XP clamps to 0 and the level-10 total; zero amount does nothing; negative amounts lower
levels; the five-argument call with a sleeping character does nothing (source only). Save and load of these values is the save spec's.

## Randomness

None in these rules (no draw happens in the stat updates measured). Sounds and meta events, which add random stress, are switched off in the oracle's
server settings.

## Lua-visible API

`IsoPlayer:update/getStats/getMoodles/getXp/getPerkLevel/setPerkLevelDebug/getMaxWeight/getWeightMod/getCharacterTraits/getDescriptor`,
`Stats:get/set/add/remove/resetStats` with `CharacterStat.X`, `Moodles:getMoodleLevel` with `MoodleType.X`, `XP:AddXP/getXP/getMultiplier`,
`SurvivorDesc:setProfessionSkills`, `CharacterProfessionDefinition.getProfessions`, `PerkFactory.getPerk(...):getTotalXpForLevel`, `Perks.X`,
`getServerOptions():getOptionByName`, `getSandboxOptions():getOptionByName`.

## Cases and harness

`tests/sim/cases/body/` (rates 186, moodles 110) and `tests/sim/cases/skills/` (xp 324, strength 50): **670 cases**, generator `tests/sim/gen_body.py`,
checker `python3 tests/oracle/sim/check_body.py`, goldens `.local/golden/sim/body_*` and `skills_*`, harness definition `tests/sim/harness/sim_body.toml`.

## Not covered (blocked or other specs)

- **Temperature and clothing insulation: now in [calendar-climate](calendar-climate.md) (2026-11-05; Part 3: air temperature, nodes, clothing, hypothermia and hyperthermia levels; the thermoregulator's later updates are partly open).** The drift of B3 is the thermoregulator's fatigue multiplier (T8). The older text: the body's thermoregulator is a live state (its fatigue multiplier moves every update) and depends on the
  square's climate and on the clothing worn; a spec needs a climate control (set air temperature, wind, rain) and clothing creation, not yet
  investigated; it also fixes the drift of B3. Planned next.
- Sleep (sleeping rates, the "no sleeping with a Bad Smell" rule of the pinned build, waking), the Bad Smell moodle, wounds, infection, healing,
  sickness, traits' other effects, nutrition and weight, running and walking effects (they need a moving character), endurance.
- Level effects of skills other than Strength: the figures the engine reads are in [skills-traits](skills-traits.md) K1 (2026-11-05); the rest belong to their domains (carpentry recipes, cooking, farming, combat).
