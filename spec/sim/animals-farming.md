# Animals: needs, growth, old age, birth, milk, wool, eggs, death (crops are in [farming](farming.md))

Ledger ids: sim.animals.clock.001, sim.animals.genes.001, sim.animals.needs.001, sim.animals.health.001, sim.animals.options.001, sim.animals.stages.001, sim.animals.oldage.001,
sim.animals.pregnancy.001, sim.animals.genome.001, sim.animals.production.001, sim.animals.death.001, sim.animals.hutch.001, sim.animals.world.001          Tier: exact (every
rule with a number that comes from the definitions, the genes and the options), statistical (litter sizes, sex, gene inheritance and mutation, eggs)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/animals-farming.md". Cases are run as in [oracle-capabilities](oracle-capabilities.md); animals need clock steps with server
updates between them, so a dedicated probe per rule runs them (see Harness). Companions: [calendar-climate](calendar-climate.md) (the clock), [farming](farming.md) (crops),
`spec/save/animals.md` and `spec/save/corpses.md` (how an animal and its body are saved).

Written by a spec writer on Track C, research only: the stock dedicated server was the oracle (one protocol bot, silent, scratch cache, one slot behind the resource guard); the
decompiled source (class E) was **not** read and no number comes from reading a shipped Lua file: every number below was measured by a probe, and the definition tables
(class A: 30 animal kinds with their stage, breed and gene tables) were read through the running game, not from their files. The spec states how the engine uses the definition
tables, never their contents; a number given as "the definition's X" is read from the table at run time. Plain words only: the exact calls are in the local probes under
`tests/oracle/animals/`.

## Behaviour

Domestic and wild animals are living characters with a kind (30 in the build: chick, hen, cockerel; cowcalf, cow, bull; lamb, ewe, ram; piglet, sow, boar; turkeypoult,
turkeyhen, gobblers; rabkitten, rabdoe, rabbuck; fawn, doe, buck; raccoonkit, raccoonsow, raccoonboar; ratbaby, ratfemale, rat; mousepups, mousefemale, mouse), a breed, a sex,
an age in days, a weight and a size, two copies (alleles) of each of a dozen genes, and statistics (hunger, thirst, health, stress). While an animal stands in a loaded area,
the world steps it once for every change of the clock's hour, and once more for every whole day it has lived. Hunger and thirst rise with the hour, health falls when they are
high or when the animal is very old, the day step grows weight and size and adds a day of age, a young animal turns into the adult kind of its sex on the day its age reaches
its growth days, a pregnant female gives birth on the day her pregnancy time reaches its period, and milk, wool and eggs accumulate at rates set by the genes and the sandbox
speed options. Where the animal goes and what it does (walking, sitting, eating, entering a hutch) is the animals' behaviour, not specified here (client or AI oracle).

## Inputs

- The definition tables: per kind the hunger and thirst multipliers, the health loss multiplier, minimum and maximum weight and size, the old-age limit (`maxAgeGeriatric`),
  the first-litter age (`minAgeForBaby`), the pregnancy period (`pregnantPeriod`), the time before the next pregnancy, the litter size (`babyNbr`, `low,high`), minimum and maximum
  milk, maximum wool, eggs per day, the baby kind and the mate kind; per group the stage table (`ageToGrow` per kind, `nextStage` and `nextStageMale`); per kind a breed list.
  Counts measured: 30 kinds in 10 groups (chicken, cow, deer, mouse, pig, rabbit, raccoon, rat, sheep, turkey), 15 domestic kinds (the other 15 are wild).
- The animal's genes: 13 to 16 genes per kind (agetogrow, aggressiveness, fertility, hungerresistance, lifeexpectancy, maxmilk, maxsize, maxweight, meatratio, milkinc,
  resistance, strength, stress, thirstresistance; sheep also maxwool and woolinc). Each gene has two alleles; one is flagged **used**; its value (a number, mostly 0.05 to 1.1) is
  what every rule below calls "the gene". A genetic disorder name may sit on an allele (blind, bony, brave, bully, craven, dwarf, feeble, fidget, ... 28 names).
- Sandbox options (names as in `spec/data/sandbox-options.tsv`): `AnimalStatsModifier`, `AnimalMetaStatsModifier`, `AnimalPregnancyTime`, `AnimalAgeModifier`,
  `AnimalMilkIncModifier`, `AnimalWoolIncModifier`, `AnimalEggHatch` (each 1 to 6, default 4), `AnimalMatingSeason` (true), `AnimalRanchChance` (5 of 7), `AnimalGrassRegrowTime`
  (240), `AnimalMetaPredator`, `AnimalSoundAttractZombies`, `AnimalTrackChance`, `AnimalPathChance`.
- The world clock (hour of the day).

## Rules

### Part 0. How the world steps an animal

- **A1 Hour step (measured, 3 runs).** An animal in a loaded area gets one hourly step on the first world update after the hour of the clock differs from the hour at
  the previous update. A jump of 3 or 5 hours at once is one step; a change of minutes within an hour is none; setting the time to
  the same hour (a jump of 3 nights with the time of day unchanged) is none. Natural play passes an hour boundary and the step comes one update after the boundary (the clock's hour and ten-minute events fire at the boundary;
  the animal's step is the next update). An animal's hours-lived counter goes up by one per step.
- **A2 Day step (measured).** On the hourly step where the hours-lived counter is a whole multiple of 24 **and** that multiple exceeds the animal's age in days, the day step
  runs: age + 1, then the rules of Part 3 and 4 (growth, stage change, pregnancy time + 1, birth, milk cap). Measured: a new animal (age 1, 24 hours lived) got its day step after 24 hourly
  steps, again after 48 and 72, whatever the date; an animal whose age was set by a script without setting its hours-lived counter got no day step in 72 hours
  (its counter 24, 25, ... stayed below 24 x age); with both set to age x 24 it got one every 24 steps (30 of 30 young animals reached their growth day after exactly 3 day steps in the stage run; in
  a 144-step run 25 of 30 gained exactly 6 days and 5 gained 5, reason not found: open sim.animals.clock.002). Consequence for the engine: age
  and hours lived are separate numbers; a new animal made by a script starts at the first age of its stage with hours lived = 24 x age.
- **A3 One step per update.** Several hours cannot be caught up in one update: a clock jump of n hours is one hourly step (A1), so a run that needs n steps must advance the
  clock one hour per update.
- **A4 Clock events (measured, relevant to the clock hooks of all of Lua).** The ten-minute event fires when the minute-of-hour bucket (minutes divided by 10) differs from
  the one at the last update: it fires once per update at most, and **not** when the clock is moved by whole hours (+1 h, +3 h, +5 h all gave none; moving by 10 minutes, 20 minutes, 50 minutes
  gave one each). The hour event and the day event fire only when the clock passes the hour or midnight by itself (measured with 330 updates of play across 11:00 and across midnight: the hour event
  once at 11:00.0, the ten-minute event at the same update, the day event once at midnight, the date's day number moved at the same update); setting the clock to another hour fires neither.
  The 24-hour clock wraps at 24 without moving the date when a script sets it.

### Part 1. Genes and the numbers derived from them

- **G1 Stretch (measured, exact in 40 of 40 readings of the limits and for the growth days of 30 of 30 stage changes).** Three ages are the definition's value stretched by a gene g: `stretch(base, g) = base + whole part of
  base x (1 - g) / 4`. Growth days = stretch(stage age of the kind, gene agetogrow). Old-age limit = stretch(definition's maxAgeGeriatric, gene lifeexpectancy). First-litter age =
  stretch(definition's minAgeForBaby, gene agetogrow). A gene of 1 gives the definition value; a gene of 0.5 adds one eighth.
- **G2 Bounds (measured, 120 of 120 weights and sizes of 30 kinds; the milk maxima on 2 cows and the wool maximum on 2 ewes).** Minimum and maximum weight = the definition's values times the gene maxweight; minimum and maximum size = the definition's values times
  the gene maxsize; maximum milk and minimum milk = the definition's values times the gene maxmilk; maximum wool = the definition's value times the gene maxwool. A new animal starts at
  its minimum weight and minimum size.
- **G3 Meat ratio** is the gene meatratio as it is (used by butchering; see D3).

### Part 2. Needs and health

- **N1 Hunger and thirst per hour step (measured, 1,080 animal-hours of 15 domestic kinds agree).** Hunger rises by the definition's hungerMultiplier x (2 - gene
  hungerresistance) x the option factor of N4; thirst rises by thirstMultiplier x (2 - gene thirstresistance) x the same factor. Both stop at 1. The 15 wild kinds have no need rise
  at all (hunger and thirst stayed at 0 over 72 hours; their multipliers in the table are not used while they live in the open world).
- **N2 Sitting (measured).** An animal that is sitting at the step uses half: 93 of 1,080 steps were exactly half steps, and in six animals over 60 hours the half steps were the hours around
  the animal's sitting; an animal in the idle or walking state used the full step. Whether an animal sits is its behaviour (open: sim.animals.behaviour.001); the engine needs only the
  halving.
- **N3 Health loss (measured, 120 of 120 animal-hours, 224 of 224 level readings, and the line below).** In an hour step after which hunger **or** thirst is at or above 0.8, health falls by the
  definition's healthLossMultiplier x (1.5 - gene resistance) / 3. The line is on the level *after* that hour's rise: a cow (rise 0.0053) starting at 0.79 lost nothing and starting at 0.795 lost 0.0033;
  a hen (rise 0.0008) starting at 0.795 lost nothing and starting at 0.8 lost 0.0305. The loss does not depend on how high the level is, does not double when both are high, and a kind without a multiplier
  (the wild ones) loses nothing from needs. Health 0 or below is death (D1). While either need is at 0.8 or more the animal's weight falls by a constant amount each hour down to its minimum weight and each day step's gain is taken back
  within hours (a hen kept at 0.9 and 0.9 for 48 hours, health put back each hour: the day gain 0.0038 was lost at 0.0013 an hour, in 3 hours; a sow: gain 1.395, lost at 0.135 an hour, in 10 hours; the two
  days of the run gave the same figures; in the earlier run without the health reset a hen lost 0.0019 an hour). What sets the hourly loss (about 0.06 to 0.08 percent of the weight range) is open
  (sim.animals.starve.001).
- **N4 Speed options (measured, 96 readings, 94 exact and 2 sitting halves).** The factor on N1 for `AnimalStatsModifier` 1 to 6 is 4, 2, 1.5, 1, 0.7, 0.2. It does not change the
  health loss of N3 (6 kinds x 6 values: the loss in one hour at thirst 0.9 was identical at all six values). `AnimalMetaStatsModifier` is for the unloaded (meta)
  population and was not reached (open).
- **N5 Stress** drifts down by a small constant each hour (cow 10.54 to 10.49 in 72 hours) and is set by events; not modelled here (open: sim.animals.stress.001).

### Part 3. Growth, stage change, old age

- **S1 Daily growth (measured, 180 of 180 daily steps of 30 kinds).** Each day step adds to weight (maximum weight - minimum weight) / growth days (G1) and to size
  (maximum size - minimum size) / growth days. Weight and size do not change between day steps.
- **S2 Stage change (measured, 30 of 30).** When the day step makes age equal to or greater than the animal's growth days, a young animal (a kind with a next stage in the table) is replaced
  by an animal of the next stage: a female by the kind named for its stage (`nextStage`), a male by `nextStageMale` (chick becomes hen or cockerel, cowcalf cow or bull, piglet sow or boar, lamb ewe
  or ram, turkeypoult turkeyhen or gobblers, rabkitten rabdoe or rabbuck, fawn doe or buck, raccoonkit raccoonsow or raccoonboar, ratbaby ratfemale or rat, mousepups mousefemale or mouse). The
  animal keeps its id, hunger and thirst, health, hours lived and its age (= growth days; genes and name were not compared), but it is a **new object** for scripts, and its weight and size restart at the minimum of
  the new kind (chick 0.013 kg at 133 days became a hen of 1.117 kg). The sexes came out 14 females to 16 males in 30 (a fair coin). Growth of the new stage again uses G1 with the new kind's stage age.
- **S3 Adult kinds** (hen, cow, ...) have their own stage entry (`ageToGrow` 360 for cow, bull, ewe, ram, boar, hen, cockerel, turkeyhen and gobblers, 140 for the sow, 60 for the wild small kinds) and grow from their start weight to their maximum over their own growth days;
  they never change kind.
- **S4 Age option (measured).** `AnimalAgeModifier` changes how many days of age one day step adds, not the growth step of S1: with the option at 1 a day step added 90 days of age, at
  2: 10, at 3: 5, at 4, 5 and 6: 1 (5 days in 120 hours at 5 and at 6; the values 5 and 6 are not slower than 4). The calf's weight step per day (0.78 kg) was the same in all six runs, so a young animal
  ages fast but gains weight at the normal daily step; the stage change (S2) comes with the age. Stock gene-stretched limits (G1) did not change with the option.
- **O1 Old age (measured: 88 of 88 percentages, 100 of 100 fine-step readings of the 0.95 line).** The geriatric percentage = (age / old-age limit - 0.7) / 0.3, cut to 0..1. Health falls by an extra **0.1 per hour
  step** while the percentage is above 0.95 (age above 98.5 percent of the limit; no extra loss at 0.95 or below). A very old animal therefore dies within ten hours of passing 98.5 percent of its
  limit (every kind tested: hen, cow, sow, ewe, rat, rabdoe, turkeyhen, doe). Below the line a hen, cow, sow, ewe or turkeyhen loses a further small amount per hour from 0.7 of the limit
  up (0.003 to 0.005 per hour for a kind with a health loss multiplier of 0.1, 0.0003 for one with 0.01, nothing for kinds without a multiplier); its source is open.
  The limit of a wild kind is about 600 days and of a domestic adult 1,950 to 4,860 days.
- **N6 Dead animals leave the live list** within an hour after death (see D1).

### Part 4. Reproduction

- **R1 Who can conceive (measured).** A female can become pregnant only when its age is at least its first-litter age (G1) and it is not already pregnant; a young cow of 180 days was refused
  (first-litter age 383 to 403), a doe of 60 days (definition 10) was accepted. The animal reports a mating season (`AnimalMatingSeason`, on): in July (month 6) the ewe and sow reported out of season and
  the cow, rabbit, rat, mouse, raccoon and doe in season; a conception made by a script worked for the ewes and sows out of season (68 of 68 mothers pregnant), so the season is a check made by the
  mating behaviour, not by the conception itself (open: sim.animals.season.001).
- **R2 Starting a pregnancy.** A conception by a male of the mate kind makes the female pregnant with pregnancy time 0 and records the male as her mate. (A script can do this with one call with the male
  and a flag; the same call with the flag false did nothing.) Pregnancy time rises by one at each day step (A2) (272 of 272 readings).
- **R3 Period (measured).** The period of a pregnancy is the definition's pregnantPeriod times the factor of `AnimalPregnancyTime` (options 1 to 6: 0, 0.2, 0.7, 1, 2, 3), cut to a whole
  number, never below 8 days (cow 280 gives 8, 56, 196, 280, 560, 840; ewe 147 gives 8, 29, 102, 147, 294, 441; sow 120 gives 8, 24, 84, 120, 240, 360; rat 23 gives 8, 8, 16, 23, 46, 69; a doe whose
  definition is 1 day has 8 days at every value). The time before a new pregnancy is allowed (cow 70) scales by the same factor. Measured at 6 values x 6 kinds, 36 of 36 readings agree.
- **R4 Birth (measured, 68 of 68).** At the day step where pregnancy time reaches the period, the female gives birth in the same update: a litter of babies of the definition's baby kind, age 1 day,
  appears in the world, and she stops being pregnant. All 68 test mothers gave birth at exactly the expected step (two days after their pregnancy time had been put two days short of the period).
- **R5 Litter size (measured).** Uniform whole number in the definition's `babyNbr` range (sow 5 to 10: 12 litters, mean 7.6, seen 5 to 10; rabdoe 3 to 7: mean 4.9, seen 3 to 7; ratfemale 2 to 10:
  mean 4.9, seen 2 to 10; mousefemale 5 to 9: mean 6.8, seen 5 to 9); one baby for a kind without a range (cow, ewe, doe, raccoonsow: 1 in 20 of 20). 68 of 68 litters inside the range (the means are
  within the spread of 12 draws of a uniform range). The babies' sexes are a fair coin (164 females of 311 born, 52.7 percent).
- **R6 Babies** are animals of the baby kind, 1 day old, with the mother recorded as their parent (every baby of the 68 litters named its mother); their weight and size were not compared with G2.
- **R7 Genes of babies (measured, statistical; 16 litters of sows by boars, 3,304 alleles; the parents were given distinct allele values so that the origin of each baby allele could be told).**
  A baby has two alleles of every gene. Of the 3,304 alleles, 79 percent equal an allele of the mother (62 percent of the genes have both alleles from the mother's pair), 5 percent equal an allele of the father
  (the father's two alleles 0.90 and 0.92 against the mother's 0.10 and 0.12), and 16 percent are a changed value: a parent's allele plus 0.2, plus 0.05 or minus 0.05, each about a third of the changes.
  Recording the male's genes with a second call changed nothing (62 percent maternal pairs in both groups). The allele flagged used is the mother's in 79 percent of the genes, the father's in 5 percent and a changed
  value in 16 percent. The father's share should be about half if the intent were an even mix: this looks like a defect of the original (Q125); the algorithm behind the numbers was not found
  (open: sim.animals.genome.002).

- **P1 Milk (measured, 58 of 58 readings and 3 series).** A female that is able to give milk (a flag on the animal; the probes set it on cows, ewes, a sow, rabdoe and ratfemale) gains each hour
  `actual maximum x gene milkinc / 20 x factor` of milk up to the actual maximum, where the actual maximum starts at the minimum milk (G2; 1.70 for a cow with gene maxmilk 0.17 against a maximum of 8.5), and the
  factor of `AnimalMilkIncModifier` options 1 to 6 is 30, 5, 2.5, 1, 0.7, 0.2. A cow with gene 0.40 gains 0.034 an hour and fills a cap of 1.7 in two days at the default. The cap did not change in 30 days at
  a fixed rate (cow cap 0.6356 and 1.2976 constant from day 1 to day 30); it rose by 0.5 to 1.5 percent in a run whose age option was 1 (90 days of age a day), so it depends on age or weight, not on
  the days of the clock (open: sim.animals.milkcap.001). Milk gain did not depend on hunger or thirst up to 0.8 (6-hour gains 0.04 to 0.24 at all eight levels, cow-specific, no trend). Animals that cannot give
  milk gain none. A milk quantity is the amount in the animal; taking it out is shipped Lua.
- **P2 Wool (measured, 6 options x 2 ewes, and 20 sheep of ten ages).** The per-hour wool gain is `maximum wool x gene woolinc / 2400 x factor` (same factor table as P1), and every gain read agreed (24-hour gains equal 24 x the per-hour figure in 3 of 3 option runs
  at options 1 to 3 and in 14 of 14 sheep set to 200 days or more). An ewe with a maximum wool of 7.46 and gene 0.454 gains 0.00141 an hour at the default. **A sheep grows wool from the age of 200 days**: 19 ewes set to every age from 181 to 199 gained none in 24 hours except the one set to 199, which turned 200 in the window and gained one hour's worth; sheep set
  to ages of 200 to 400 days gained 24 x the per-hour figure (ewes and rams alike); two ewes aged by the clock from 195 to 205 days (240 hours at the fast option) gained nothing until the hour step that made them 200
  and then 0.0358 an hour (= the per-hour figure) without a break; a ewe whose age was set twice (150, then 250) behaved as 250. Sheep younger than 200 days (the stock sheep start at 180) therefore grow no wool.
  A sheep whose hunger stayed high (never fed for 40 days) stopped (open: how high; sim.animals.wool.001). The wool maximum for a sheep: 20 x gene maxwool (4 to 9 for the sheep seen).
- **P3 Eggs (measured, statistical).** Hens and turkey hens lay about one egg per laying day when they are inside a hutch's nest box (6 hens in a hen hutch: 7 eggs in 10 days, the first at hour 108, all in the
  nest boxes, none on the floor). That an egg appears only after the hen walks to a nest box makes the count behaviour, not a clock rule (open: sim.animals.eggs.001). Eggs are counted per nest box (the hutch object has four boxes, the definition says 3 and the save format 4; they held 1, 2, 1 and 3 eggs after 10 days); dirt accumulates with use (nest dirt 7 after 10 days with 7 eggs, hutch floor dirt 0).
- **P4 Hatch and fertilised eggs.** The time a hen's fertilised egg can wait (336 hours) and the hatch time (hen 504, turkey 672 hours, definition) were read; the sandbox option `AnimalEggHatch` did not change
  the waiting time (336 at all six values); hatching itself was not reached (open: sim.animals.hatch.001).

### Part 6. Death, bodies, butchering

- **D1 Death (measured).** Health at or below 0 kills the animal (alive false, dead true, state "fall down") in the same update as the step that took it there; the dead animal is gone from the live list at that step or
  at the next hour step (starved, old and killed animals observed).
- **D2 Body (not reached).** No body object, moving object, static object or world item appeared on or around the square within two hours of a death by any of three scripted ways (health set to 0,
  the kill call, the die call), nor after 96 hours; so the body of an animal killed by a script on the stock server is not observable by the means the probes had (open: sim.animals.body.001; the
  saved form of bodies is in `spec/save/corpses.md`). The animal's pre-death numbers that butchering would need were recorded: meat ratio 0.62 to 0.99 (the gene), live weights 0.03 to 232 kg.
- **D3 Butchering** is done by the shipped butchering code, which the engine runs unmodified; the engine owes it the body's weight, meat ratio, age and rot stage (G3). The shipped butchering call on
  a body was not run (no body).

### Part 7. Hutches, nest boxes, troughs, pens

- **H1 Hutch.** A hen hutch holds up to 20 animals (definition; 3 nest boxes in the definition, 4 in the object). Animals put inside or in a nest box stay in the hutch's animal list; the animals of the hutch go out and come back during
  the day (inside count 7, 5, 3, 4, 4, 5, 6 over 10 days). The saved form is in `spec/save/animals.md`.
- **H2 Troughs and pens** (feed and water amounts, who eats, grass regrowth `AnimalGrassRegrowTime`): the trough object was not reached (animals drink and eat by walking; open: sim.animals.trough.001).

### Part 8. Animals in the world

- **W1 Wild population.** The stock spawn area (10819, 9437) had **no** animal and no virtual animal in 300 x 300 tiles with ranch and farm zones in it, at `AnimalRanchChance` 5 and 7 (open:
  sim.animals.world.001; migration groups, ranch chance and track chances need a bot that can walk to a ranch zone).

### Part 9. World wave additions (2026-11-05, spec writer and harness author, Track C, oracle only; runs `ww1`, `ww2`, `ww3`, `ww5`)

Probes `tests/oracle/world_wave/probes/wa1_animals.lua`, `wa2_animals.lua`, `wa3_animals.lua`, `wa4_animals.lua`; checker `python3 tests/oracle/sim/check_wave.py animals ww3` (model `tests/oracle/sim/model_wave.py`). Answers
sim.animals.starve.001, .wool.001, .milkcap.001, .season.001, .agemod.001, .clock.002 and .body.001 (first part).

- **AN-S1 Starvation takes 0.125 percent of the weight an hour (15 animals of 5 kinds, 240 hours each, 3,450 steps, 0 differ).** In an hour step after which hunger or thirst is at or above 0.8 the weight becomes `weight x 0.99875` (a hen 2.147 gives 2.1443, a cow 386.26 gives 385.77), for hen, cow, sow, ewe and rabdoe alike, at the need levels
  0.8, 0.9 and 1.0, whatever the genes (the ratio read 0.001250 in all 15 animals). It is a share of the current weight, so the hourly loss shrinks as the animal thins. The day step still adds its daily gain (S1) in the hour it falls: the net change of that hour is the gain minus the loss.
- **AN-S2 The weight stops at the minimum weight.** Four animals put 2 percent of the weight range above their minimum and starved: the hen reached the minimum in 26 hours and read exactly the minimum for the rest of the 120 hours, the ewe in 15 hours; each day step added its gain and the next hours took it off again (hen 1.48133, 1.48133, 1.48666). A refed animal (both needs 0)
  gains nothing at the hour steps: only the day steps add weight (10 days: +0.027 for a hen, +7.2 for a cow); nothing is "regained" faster than the normal daily gain.
- **AN-W1 Wool does not depend on hunger or thirst (15 ewes, 60 hours each at the fast wool option; 900 of 900 hours).** Hunger 0, 0.5, 0.7, 0.79, 0.8, 0.85, 0.9, 1.0, thirst 0.9 and 1.0, both 0.9: every ewe gained the same per-hour figure (P2) every hour, and one that started at 50, 90, 99 and 100 percent of the maximum
  stopped exactly at the maximum (the 90 percent ewe in 28 hours; the full one gained nothing). The "stopped at hunger 0.87" of the older run is not reproduced; it is not a rule of the wool. The age rule (200 days) stands.
- **AN-M1 The actual maximum milk rises when milk is taken out (sim.animals.milkcap.001; 6 schedules x 72 hours, 155 steps, 0 differ).** The cap that P1 calls the actual maximum rises at the hour step that follows a drop of the milk quantity (the milk was taken out since the last step) by a draw uniform
  from 0.01 to 0.03 (mean 0.0205), never above the animal's maximum milk, and does not rise otherwise: with the milk left alone, or set to the cap every hour, it stayed at its starting value (0.571 and 1.145 for 72 hours); with the quantity set to 0 every hour it rose 0.46, 0.50 and 0.50 a day
  (1.995 to 3.462); every six hours 0.07 to 0.09 a day, always in the step after the zeroing; once a day 0.03 and 0.01; half taken every hour 0.44 to 0.50 a day. The age option's rise in the earlier run was the script zeroing the milk. The starting value (the minimum milk) is G2. The milk taken out by a player is the shipped
  milking action's doing: the engine owes it the quantity and this step.
- **AN-R1 The mating season (sim.animals.season.001; 20 kinds x 12 months x 2 days of the month, 480 of 480).** The season is the definition's start and end months, counted from 1, as the half-open range [start, end) with a wrap over the year; the clock's month counts from 0 for January. Ewe, ram and sow (9 to 2) are in season in September to
  January and out from February to August; gobblers (4 to 5) in April only; the boar, cow, bull, hen, cockerel, turkey hen, rabbits, doe, buck, raccoons, rats and mice have no season (always in). The day of the month changes nothing. With the sandbox option `AnimalMatingSeason` off every kind is in season (20 of 20). A script's conception works out of season
  (R1), so the season is a check of the mating behaviour.
- **AN-A1 The age option does not move the limits of an animal that exists (4 kinds x 6 options, 4 of 4 identical).** The old-age limit, the first-litter age, the pregnancy period and the time before the next pregnancy read the same at `AnimalAgeModifier` 1 to 6 for a cow, hen, sow and ewe made earlier (S4 stands: only the age added per day step changes).
- **AN-C1 The lost hour step was a load artefact (sim.animals.clock.002).** Hour-by-hour records of 60 animals (30 young around the stage change, 30 adults; run `ww1`) show that 25 of 60 missed one hour step, 16 of them at the 72nd step, 8 at the 73rd and 1 at the 74th (one animal missed a second at the 125th):
  their hours-lived counter did not rise in that update, so every later day step came one hour late (73, 97, 121) and a 144-step run held 5 day steps instead of 6. The kind, the stage change and young or adult did not matter. It happened in the run where the script spent most of the update on 60 animals x 60 look-ups; in a light run
  (24 animals, 100 steps at four start hours, sleep state recorded; run `ww2`) 1 of 96 series lost a step (at step 17, an awake ewe), none at 72. Conclusion: the hour step is skipped for some animals when the update is overloaded; it is not a rule of the clock, and an engine that never skips matches the light run.
- **AN-B1 A dead animal leaves a body on its square (sim.animals.body.001; 12 animals: hen, cow, ewe, rabdoe by health 0, by the kill call and by making the body).** Within 3 updates of the death a dead-body object stands on the animal's square (and is found as the square's dead body); it is still there nine updates and three clock hours later.
  The earlier "no body" runs looked for it 90 to 150 squares from the connected character, outside the loaded area, where squares do not exist: they proved nothing.
- **AN-B2 What the body carries (run `ww5`, hen, cow, ewe).** The body is flagged as an animal body of the same kind, keeps the animal's genome and visuals, weighs exactly what the live animal weighed (1.5116, 210.70, 40.06 kg; the meat ratio is the animal's, 0.86, 0.87, 0.83), records the clock time of death, and its weight did not change in 6, 24, 48 and 96 clock hours (the rot of an
  animal body is not a weight loss in these hours). The body can become a corpse item (the body object offers a call for that) and has a rot-stage call; the stage did not read on the server (the reading failed for all three bodies). Butchering is the shipped actions' work (the game's butchering, hook and skinning actions are shipped Lua that the engine runs); what they read is this weight,
  the meat ratio, and the animal-parts table (the running game holds a table per kind and breed, for example `henrhodeisland`, `cowangus`, with meat, leather and bone entries). New question sim.animals.butcher.001: the outputs of the butchering actions per kind (needs the client or the action run from a script).
- **AN-E1 Eggs in a hutch (sim.animals.eggs.001, first part; a hutch made by script with 12 hens and 2 cockerels, 20 days, 2 updates per game hour).** 20 eggs in 20 days (5, 10, 15, 18, 20 after 4, 8, 12, 16, 20 days), all in the four nest boxes (10, 2, 7, 1), the nest dirt rose from 0 to 7, the hutch floor dirt stayed 0, all 14 animals stayed inside. That is about one egg a
  day for the whole hutch (0.08 per hen), not the definition's one egg per hen per day, and below the 0.7 a day of the earlier six-hen run. So the number of eggs follows the animals reaching nest boxes (behaviour), not a per-hen clock rate. Hatching and the egg items' fertilised state were not read (the egg list of the boxes read empty: the eggs are a counter).
- **AN-ST1 Stress (sim.animals.stress.001, first part; run `ww6`, cow, ewe, hen, sow, 12 hours each condition).** Stress drifts down every hour in calm weather with nothing wrong: cow -0.00081, ewe -0.0015, hen -0.00045, sow -0.00072 an hour (values 6.5 to 23). A world sound of radius 20 and volume 100 at the animal every hour and a health of 0.5 changed nothing. Rain at intensity 1.0 made the
  stress of the ewe and the sow rise (+0.00045 and +0.00034 an hour) and left the cow and the hen as they were (the definitions flag rain stress per kind). Hunger at 0.9 made all four rise (+0.00029, +0.00036, +0.00024, +0.00027 an hour). What stress does to milk, eggs, flight or health, what a player nearby does, and a fence or floor stress were not measured.
- **AN-W2 Wild and ranch animals stay unreachable (sim.animals.world.001).** The connected character spawns at a place the server picks (10695,9383; 10721,10630; 10911,10037 and 10720,10600 seen in four runs); the server's `SpawnPoint` setting appended to the ini did not move it (run `ww3`), and the scripts cannot move the protocol bot. The
  spawn areas seen held a hutch with animals inside (the farm at 10720,10600: 6 hutches, 3 feeding troughs, 14 compost bins) but no animal on the ground. A ranch zone needs a bot that can walk (`tests/oracle/zombies/navrun.py` moves one in its interactive server) or a custom spawn region file.

## Ranges and edge cases

Hunger and thirst are capped at 1; health at 0 is dead; weights and sizes stop at their maximum (not measured past the growth days); an animal whose age was set by a script without its hours counter does not age (A2);
pregnancy period never below 8 days; baby kinds and litter sizes come from the table.

## Randomness

Litter size, sexes of babies and of grown young animals, gene inheritance and mutation, eggs and the sitting state are random in the original; all other rules above are exact functions of the genes, the table
and the options. The checkers compare distributions with ranges (litter size inside the range for 68 of 68 mothers) and exact rules to 0.2 percent.

## Quirks

- Q123 (see [fixes](../../docs/parity/fixes.md)): setting an animal's age by script without the hours counter freezes its growth (A2), because the day step compares the counter, not the age.
- Q124: the ten-minute event does not fire when the clock moves by whole hours; hour and day events fire only by passage (A4).
- Q125: a baby's genes come about 79 percent from the mother and 5 percent from the father (R7).
- Q180: the cap of a cow's milk grows with every hour step after milk was taken out (AN-M1).

## Harness

Probes in `tests/oracle/animals/probes/` (`alib.lua` helper; `an0_defs` definition dump, `an2_hourly` 72 hours x 30 kinds, `an3_manip` set and starve, `an4_health` level sweep and stats option,
`an5_hloss` 60 animals, `an6c_stages` stage change, `an8_events`, `an8b_natural`, `an9_products`, `an10`/`an16`/`an17_birth`, `an11`/`an22_corpse`, `an14_world`, `an15`/`an19` old age, `an18_options`,
`an20_gates`, `an21_genes`, `an25_wool_milk`, `an26_wool_age_body`, `an27_body`), runner `tests/oracle/animals/run.sh`, session joiner `session.py`; case lists `tests/sim/cases/animals/` (generator `tests/sim/gen_animals.py`); model
`tests/oracle/sim/model_animals.py`; checker `python3 tests/oracle/sim/check_animals.py`. Harness definition: not wired (needs the engine's animal update).

## Answered and open

Answered (with counts from `python3 tests/oracle/sim/check_animals.py`): clock stepping of animals (A1 to A4); gene stretch and bounds (G1, G2: 40 of 40 and 120 of 120); hunger and thirst (N1: 1,080 of
1,080) and the speed option (N4: 94 of 96, the two others are sitting halves); health loss (N3: 120 of 120, 224 of 224); daily growth (S1: 180 of 180); stage change and adult kind (S2: 30 of 30, 30 of 30);
old age (O1: 88 of 88 percentages, line at 0.95); pregnancy period and option (R3: 36 of 36), pregnancy time and birth (R4: 272 of 272 readings, 68 of 68 births), litter size (R5: 68 of 68 in range);
milk and wool per hour (P1, P2: 58 of 58); gene inheritance frequencies (R7: 79 / 5 / 16 percent, 227 changed alleles of the three sizes); age option (S4: 12 of 12); wool by age (P2: 20 of 20 and 56 of 56 at the edge of 200 days); the old-age line (O1: 100 of 100); the health line and the speed option's absence of effect (N3, N4: 84 of 84); clock events and hourly steps (A1, A4: 51 of 51).
Open (spec/QUESTIONS.md): sim.animals.behaviour.001 (sitting, entering a hutch, eating), sim.animals.wool.001 (what stops wool; it starts at 200 days), sim.animals.milkcap.001, sim.animals.eggs.001 and hatch.001,
sim.animals.body.001, sim.animals.trough.001, sim.animals.world.001 (wild population), sim.animals.genome.002, sim.animals.clock.002 (5 of 30 lost a day), sim.animals.season.001, sim.animals.stress.001,
sim.animals.meta.001 (the unloaded population and `AnimalMetaStatsModifier`), sim.animals.agemod.001 (what the age option does to the old-age limits).
