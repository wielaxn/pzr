# What each of the 97 character traits does (HB-18)

Ledger ids: sim.traits.effects.stats.001 to sim.traits.effects.foraging.001 (the rows proposed in the session report; `spec/ledger/gameplay.tsv` rows `sim.traits.effects.001`, `sim.traits.phobias.002` and `sim.traits.healing.001` stay as they are)          Tier: exact where the rule is a formula (every figure below is a plain function of the trait set and of the state it names); statistical where a Java roll decides (marked)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/trait-effects.md". Companions: [skills-traits](skills-traits.md) (T1 to T9, C1 to C5: measured engine figures of 34 traits, character creation), [player-creation](player-creation.md) (the per-trait table PT, replaced by the table here), [character-definitions](../data/character-definitions.md) and `spec/data/traits-professions.tsv` (cost, exclusions, granted traits, boosts: data, not repeated), [body-skills](body-skills.md), [injury-medicine](injury-medicine.md), [movement-combat](movement-combat.md), [combat-hit](combat-hit.md), [noise-hearing](noise-hearing.md), [player-stealth](player-stealth.md), [eating](eating.md), [oracle-capabilities](oracle-capabilities.md).

Written by a spec writer who read the decompiled game (class E: yes, paths in `.local/class-e-reads/trait-effects-2026-11-11.txt`) to find every rule that reads a trait, and then reproduced as many rules as the stock dedicated server can reach with the probes in `tests/oracle/traits/` (`t1_det.lua`, `t2_stat.lua`, `t3_misc.lua`, checker `check_traits.py`, 27 rule checks, 0 differ). Track C output of a session that read class E: an implementer must not read what this writer read. The confirmation level of every rule is one of **M** measured (an oracle run reproduces the number; the run is named), **D** data or shipped Lua run on the server (a shipped table or script that a call reads; the engine owes the call, not the number), **S** source only (read in the decompiled game, no oracle run: extra review, listed again in "Open"), **C** creation data (the boosts and granted items of character creation, [skills-traits](skills-traits.md) C2 to C5).

## Behaviour

A trait is a flag in the character's trait set. Nothing about a trait is stored anywhere else: each rule below tests the flag at the moment it runs, so a trait added or removed later acts from the next evaluation (PT0, [skills-traits](skills-traits.md) T1 to T9). Traits act in eight places: (1) the **rates of the body** each update (hunger, thirst, fatigue, sleep, nutrition weight, stress, panic, cold, nicotine), (2) **events that hurt the body** (zombie wounds, falls, vehicle hits, poison, spoiled food, infection duration), (3) **numbers a combat call reads** (hit force, damage dealt, grapple, jam clearing, aiming speed, sight range), (4) **what the character hears and sees** (detection range, hearing modifier, sound muting for Deaf, blur), (5) **noise the character makes** (footsteps), (6) **climbing, bumping and forcing** (fail points, trip chances, door and window forcing), (7) **experience, reading and crafting** (factors on skill experience, reading and research time, building time, item transfer time) and (8) **creation** (boosts, granted recipes, starting items, key rings). Most of (7) and part of (6) are shipped Lua that the Lua runtime runs unmodified: the engine owes those scripts the trait test and the API they call, nothing more.

## Inputs

The character's trait set; its skill levels (Fitness, Strength, Nimble, Lightfoot, Aiming, Doctor); its weight and nutrition state; the raw per-update multiplier `m` and the day-length factor `dmpd = 30 / minutes per day` (oracle-capabilities O8; `thirty = 0.625 m` is the game's "thirty-frame" multiplier, measured 2.8125 at m = 4.5); sandbox options `ZombieLore.Mortality`, `DamageToPlayerFromHitByACar`, `InjurySeverity`, `BoneFracture`; whether the character is in a room, in a vehicle, sneaking, wearing shoes or glasses; the second actor of an event (a zombie, a door, a window, a tree, a vehicle).

## Outputs

Changes to statistics, wounds, the figures a call returns, the radius of a sound, the time a shipped action takes. Everything is observable through the Lua API of the last section.

## Rules

Run ids: **T1** = `traits_t1/20261112T003437Z-4dd53b` (tests/oracle/traits/t1_det.lua, valid, no probe error); **T2** = `traits_t2/20261112T003913Z-37d31a` (t2_stat.lua, valid; an earlier run `20261112T003738Z-8f42dc` of the same script had probe bugs in four sections that the second run fixes: the wound count used the return value, the falls carried a full load, the hemophobia panic started at 0, the vehicle section yielded inside a protected call; its other sections agree); **T3** = `traits_t3/20261112T004103Z-26a7c9` (t3_misc.lua, valid). All three: raw multiplier 4.5 (a few sections state another), 90 minute day, a script-made player on a loaded outdoor square next to the bot (a room square where a rule says indoors), no zombies in the world, no sound, no client. Nothing else was happening in any capture: the scenario player is not updated by the world (oracle-capabilities O6), no weather acts on it, nothing is in its inventory except what a section adds, and no wound, moodle or statistic other than the ones read was set.

### TR0 Names, the flag and the API

- **TR0.1 The trait flag.** `getCharacterTraits():add(t)`, `:remove(t)`, `p:hasTrait(t)` act on one flag per trait; 97 traits are registered (the data table). Fitness, Strength and weight families are rewritten by character creation, by the Strength and Fitness level handlers and by the weight rewrite (skills-traits C4, PS4, PS6); this spec does not repeat them. M (T1, 98 sets).
- **TR0.2 Names.** `CharacterTrait.get(ResourceLocation.of(name))` resolves a name in any letter case, with or without the `base:` prefix: `base:formerscout`, `formerscout`, `Formerscout`, `BASE:Formerscout`, `FORMERSCOUT` all give the same trait; names with spaces (`out of shape`, `very underweight`) resolve in the spellings `out of shape`, `Out of Shape` and `base:out of shape`. The constant `CharacterTrait.SCOUT` is the Former Scout trait. M (T3 N, 8 spellings; the shipped foraging tables name their traits in mixed case and every one matched, T1 G).
- **TR0.3 (quirk Q327) `hasTrait` takes a trait object.** Called with a plain string it has no implementation and raises an error (T3 N, all 8 spellings). A shipped function that passes strings (`VehicleUtils.testTraits` in `server/Vehicles/Vehicles.lua`, used only if a vehicle part script lists required traits; none of the stock scripts was checked) would fail the same way. Quirk (candidate in the session report).

### TR1 Rates of the body: hunger, thirst, fatigue, experience, capacity (measured earlier)

- **TR1.1** Hunger x1.5 (Hearty Appetite), x0.75 (Light Eater); the appetite term `1 - hunger` is scaled the same way: body-skills B1. Thirst x2 (High Thirst), x0.5 (Low Thirst): B2. Awake fatigue x0.7 (Needs Less Sleep), x1.3 (Needs More Sleep): B3, T7. M.
- **TR1.2** Experience factors (Fast Learner x1.3 except Fitness and Strength categories, Slow Learner x0.7, Pacifist x0.75 on the six melee skills and Aiming, Crafty x1.3 on the Crafting category): body-skills X2, skills-traits X6. M. The server's own plausibility check of reported experience uses the same factors (1.3 Fast Learner outside the physical category, 1.3 Crafty on Crafting): S.
- **TR1.3** Container capacity Organized, Disorganized: skills-traits T6. M.

### TR2 Sleep

- **TR2.1 Fatigue falls while asleep** per update by `h / H x F x mul` with `h = m / (2 x minutes per day x 60)` hours (1/90/60 x m / 2), `F = 0.3` and `H = 7` hours when fatigue is at most 0.3, `F = 0.7` and `H = 5` hours when it is above; `H` is multiplied by **0.75** with Needs Less Sleep and **1.18** with Needs More Sleep; `mul` is **0.5** with Insomniac and **1.4** with Night Owl (both: 0.7). The bed quality factor (floor 0.6, bad bed 0.9, good bed 1.1, good bed with pillow 1.15) multiplies as well; it is not a trait term. M (T1 B: 6 sets x 3 fatigue levels, asleep and awake, 36 cases, model agrees to 0.2 percent; ratios to the trait-less rate: Insomniac 0.500, Night Owl 1.400, Needs Less Sleep 1.334, Needs More Sleep 0.848, Insomniac + Night Owl 0.700). The no-trait values were measured in body-skills B9.
- **TR2.2 Falling asleep and the bed menu (shipped Lua and S).** The delay before sleep starts after lying down is a uniform draw up to `0.3` hours, `1.0` with Insomniac, times 0.5 with Night Owl, plus pain and stress terms, capped at 2 hours (S). The sleep length the bed menu asks for (`ISWorldObjectContextMenu`) is a draw between fatigue x 10 and fatigue x 13 hours plus 1, minus 1 for a good bed, plus 1 for a bad bed, x0.7 on the floor, then **x0.5 Insomniac, x0.75 Needs Less Sleep, x1.18 Needs More Sleep**, held to 3 to 16 hours (D: the multipliers are shipped Lua, the draw is a Lua roll).
- **TR2.3 Nightmares (S).** After at least 3 hours of sleep the chance of a nightmare wake-up is 5 percent, **+5 with Desensitized**, +10 per level of the Stress moodle.

### TR3 Nutrition: weight gain and loss

- **TR3.1 The state flags.** Per update the nutrition rule sets "increasing weight" when calories are above `G` and "decreasing weight" when calories are below `L`, with `G = base + (weight - 80) x 40` and `L = min(0, (weight - 70) x 30)`; `base = 1000`, **700 with Weight Gain when weight is below 90**, **1800 with Weight Loss when weight is above 70** (Weight Loss wins when both would apply). The comparison sees the calories after that update's burn (0.016 x weight-factor per game second burn, body-skills B8). M (T1 C: 3 sets x 8 weights x 19 calorie levels = 456 cases, 0 differ against `check_traits.py` model_C using the calories read after the update).
- **TR3.2 The change in weight** per update while increasing: `1.3e-5 x min(1, calories / 4000) x s` kg, tripled when carbohydrates or lipids are above 700 and doubled above 400 (S for the multipliers, not reached); while decreasing: `8.5e-6 x min(1, |calories| / 2500) x s` kg, with `s` the game seconds of the update (1.5 at m = 4.5 and 90 minute days). M (the 456 cases: every gain and loss step equals the formula to 0.2 percent). The weight bands that rewrite the Underweight/Overweight family every 2000 nutrition updates are skills-traits PS6.
- **TR3.3 (quirk Q329) Fitness experience gate (M, T2 FX, 30 cases).** The weight traits stop Fitness experience: Obese, Very Underweight and Emaciated at Fitness level 6 and above; Overweight at level 9 and above; Underweight and no trait never. (A source quirk: Very Underweight appears twice in the check and Underweight not at all.)

### TR4 Endurance and exertion

- **TR4.1 Recovery** modifier x0.4 Obese, x0.7 Overweight, x0.7 Very Underweight, x0.3 Emaciated: skills-traits T2. M.
- **TR4.2 Endurance loss modifier** 1.2 with Asthmatic, 1 otherwise (the figure M, T1 A: `endloss`). It multiplies the endurance a melee swing costs (S).
- **TR4.3 The cost of an effort**: `exert(f)` removes `f x 0.9` endurance with Jogger, `f` otherwise (M, T1 A: 0.1 gave 0.09). The same call is made by forcing a door, a window or a thumpable.
- **TR4.4 Running and sprinting cost (S, unreached).** The base `d` of the running cost is 1.4, **2.9 with Overweight, 0.8 with Athletic** (Athletic wins over Overweight), multiplied by 2.3 and the pacing and heat factors; the factor `a` is **0.7, 1.0 with Asthmatic**: movement-combat E1, E2. A moving player is needed (open: `sim.traits.endurance.001`).
- **TR4.5 No speed from traits.** The movement multiplier terms for Athletic (x1.2), Overweight (x0.99), Obese (x0.85), Out of Shape (x0.99), Unfit (x0.8) and over 120 kg (x0.97) are computed and discarded in this build; do not implement (player-locomotion PL-V7, S).

### TR5 Fear, panic and stress

- **TR5.1 (quirk Q331) Panic gain from zombies seen.** `IncreasePanic(n)` adds `7 x n x f` to Panic, `IncreasePanicFloat(d)` adds `0.035 x d x f`, with `f = 2` Cowardly, `0.3` Brave, `0.15` Desensitized (and then the panic is reset to 0 at once, so Desensitized gains nothing); the first factors multiply (Cowardly + Brave 0.6, never both through creation). M (T1 A: 98 sets; 7, 21, 0.035 without a trait; 14, 42, 0.07 Cowardly; 2.1, 6.3, 0.0105 Brave; 0, 0, 0 Desensitized). In a vehicle the count `n` is halved first as a whole number (one new zombie counts 0; S). The number of newly seen zombies per update is the vision spec's.
- **TR5.2 Panic falls** every update by `0.06 x thirty` (x (1 + months survived, at most 5), x2 asleep): measured with `m = 1` as 0.0375 (body-skills M1 note) and as the difference below. S for the month and sleep terms.
- **TR5.3 Agoraphobic** outdoors (outside any room): Panic gains `0.5 x thirty` per update before the fall of TR5.2: **1.2375 per update at m = 4.5** (= 0.5 x 2.8125 - 0.06 x 2.8125); indoors nothing. **Claustrophobic** in a room or a vehicle with room size `n` squares below 70 (60 in a vehicle): `0.6 x (1 - n / 70) x thirty` before the fall: net **`0.3375 m (1 - n / 63)`**, the same law as skills-traits T8b with the mechanism named (0.54 x (1 - n / 63) = 0.6 x (1 - n / 70) - 0.06). M (skills-traits T8, T8b, 27 + 4 cases); mechanism derived from the source and reproduced at room sizes 2 and 41 (1.4705, 0.5300 against the measured 1.47054, 0.53036). S for the vehicle size 60.
- **TR5.4 Hemophobic.** (a) Stress rises per update by `B x 3.333e-7 x (m / 0.8) x dmpd` with `B` the sum of the blood levels over the body parts (two parts at 1: +1.25e-6 at m = 4.5; the constant is the shipped `StressFromHemophobic`). (b) A bleeding wound adds Panic per update `k x (1 - health / 100) x bleeding parts x thirty` with `k = 0.4` for Hemophobic and `0.2` for everybody (extra 0.0338 measured against 0.0338 predicted at health 93.99 and one bleeding part). (c) Shipped Lua adds **+50 Panic** when Hemophobic finishes bandaging a bleeding part, a cataplasm on a bleeding part, cleaning a burn, removing a bullet, removing glass or stitching, and Stress `blood level x m / 10000` per update while handling a bloody item in transfer and craft actions (D). (d) A Hemophobic player gets no "Medical Check" and related options on another player in the world menu (S). M for (a) and (b) (T2 K2).
- **TR5.5 Corpse handling (shipped Lua, D).** Moving items out of a corpse's container adds Unhappiness `m / 100` per update (x2 Cowardly, x0.5 Brave, none for Desensitized); the same stress rule for crafting from a corpse container.
- **TR5.6 Desensitized elsewhere (S).** The panic increase value is held at 0 when set; the clothing discomfort modifier is not added; a zombie that rises from fake death adds no panic.
- **TR5.7 Adrenaline Junkie.** At Panic moodle level 3 or more the base walk and run speed gains `(level + 1) / 20` (M: movement-combat V8); at level 4 the player's move-speed figure is also multiplied by `1 + (level + 1) / 50` = 1.1 when no wound slows it (S).

### TR6 Illness, poison, infection

- **TR6.1 Cold progression.** A cold's strength changes per update by `0.0112 x m x f` (+ outdoors or when wet, tired, hungry or thirsty; - when rested indoors); `f` is **1.2 Prone to Illness, 0.8 Resilient** when it grows and **0.5 Prone to Illness, 1.5 Resilient** when it recovers (Outdoorsman none). M (T1 D, 8 cases, 20 updates each, 0 differ).
- **TR6.2 Catching a cold (S, unreached).** The per-update increase of the "catching" counter is multiplied by **1.7 Prone to Illness, 0.45 Resilient, 0.25 Outdoorsman** (they multiply). The counter's input (the thermoregulator's delta) cannot be forced from a script (open: `sim.traits.catchcold.001`).
- **TR6.3 Infection duration.** The time from infection to death, with `ZombieLore.Mortality` at 4 (3 to 12 hours) or 5 (2 to 3 days), is scaled by **1.25 Resilient, 0.75 Prone to Illness**. M (T2 M: 3,000 draws per cell; means 7.50, 9.34, 5.60 hours and 59.95, 75.07, 45.07 hours; the bounds scale exactly).
- **TR6.4 Corpse sickness (S).** The food-sickness rate from nearby decaying corpses x0.75 Resilient, x1.25 Prone to Illness.
- **TR6.5 Poison from poisonous food.** `poison = power x amount`, halved by Iron Gut (not for Bleach) and doubled by Weak Stomach (both: unchanged); the pain added is `power x amount / 6` whatever the trait. M (T1 F: poison power 10, amount 1 and 0.5: 25 / 20 / 35 / 25 because the made item was also a raw dangerous food, see TR6.6; pain 1.667).
- **TR6.6 (quirk Q328) Raw dangerous food** (a raw egg, bacon and others with the dangerous-uncooked flag, not cooked, not burnt, character not infected): adds a fixed **15 x amount** poison provided an "illness chance" is above 0; the chance is 75 percent (eggs 5), **halved by Iron Gut (an egg then 0)**, **doubled by Weak Stomach**; only the test "above 0" is used, so the traits change the outcome only for eggs: Iron Gut: no poison from a raw egg. M (T1 F: raw egg 15 / 0 / 15 / 0, raw bacon 15 in all four sets). Quirk (candidate).
- **TR6.7 Spoiled food** (age at or beyond the maximum off age, not infected): with chance `c` percent, `c = int(offness / (offAgeMax - offAge) x 100)` (offness the age beyond the maximum, 1 if 0, at most 5; 100 if the two ages are equal), **halved by Iron Gut, doubled by Weak Stomach**, a heavy draw `5 x |hunger change x 10| x amount` is added, otherwise `2 x |hunger change x 10| x amount`. Statistical. M (T2 S: apple, c = 40: heavy 0.393 (1,219 of 3,000), Iron Gut 0.192 (577), Weak Stomach 0.771 (2,314); against 0.40, 0.20, 0.80 at 5 sigma).
- **TR6.8 Drinks.** Tainted water adds poison 10.5 for a full drink (base 14 x 0.75), **0 with Iron Gut, x1.2 with Weak Stomach**; bleach adds 100 whatever the trait (Weak Stomach x2 would pass the cap of 100; Iron Gut does not halve bleach); water 0. M (T1 F drink rows). The edible buff timer set after a food-sickness reduction is 80 to 150 (Iron Gut), 200 to 280 (Weak Stomach), 120 to 230 otherwise (S). The shipped bottle action adds poison 5 (Iron Gut), 10, 15 (Weak Stomach) up to a cap of 20 when drinking tainted water from a bottle (D, `ISDrinkFromBottle`).
- **TR6.9 Smoker.** Time since the last smoke grows `1e-4 x m` per update; once above 1, Nicotine Withdrawal grows per update by `0.00005 / 8 x min(10, floor(t / 10) + 1) x m` up to **0.51**; non-smokers none. M (T1 E: 24 points at m = 30 and 4.5 up to 8,000 updates; the single point 0.5000 of skills-traits T8 is the same law; the time figure reads 10 from t = 10). Unhappiness then rises with the Stress moodle (as for everyone). Smoking is a recipe effect in Lua and Java: a smoker gets unhappiness and stress back and withdrawal reset, a non-smoker gets food sickness (S); a healthy smoker's cough is never a sneeze (S).

### TR7 Wounds and healing

- **TR7.1 A zombie attack on a character** wounds when a whole-number roll of 0 to 99 is above `b`, `b = 15 + melee combat modifier` (weapon level 0: -5, so 10) minus 10 per extra attacker, then **Thick Skinned `int(b x 1.3)`, Thin Skinned `int(b / 1.3)`**, then minus 15 behind, minus 30 at the side (plus the sandbox rear-vulnerability terms) (a larger `b` means fewer wounds; for a negative `b` every attack wounds). Frontal, no attacker besides the first, upper torso asked: wounds 5,346 of 6,000 = 0.891 (model 0.89), Thick Skinned 5,178 = 0.863 (0.86), Thin Skinned 5,546 = 0.924 (0.92); from behind 1,000 of 1,000. Statistical. M (T2 W). The kind of wound (bite, laceration, scratch) is not trait dependent (injury-medicine W6). **Order measured 2026-11-23 ([player-danger](player-danger.md) DG4, P1.3): the trait factor comes before the side terms; a bat at perk 5 (weapon level 4), one zombie behind, Thick Skinned: no wound 0.085 of 6,000 (the factor after the side terms would give 0.03); the cells measured here at weapon level 0 cannot tell the two orders apart.** The weapon level of the melee modifier is the perk level minus 1 (the axe: the perk level).
- **TR7.2 Walking through trees (S).** Every roll one in `50` (30 running) **+50 with Outdoorsman** plus clothing defence makes a hole; then a scratch with chance one in `6`, **13 with Thick Skinned, 3 with Thin Skinned** (player-locomotion PL-S3).
- **TR7.3 Healing times of a new wound** (statistical; Fast Healer / none / Slow Healer): scratch 4..10 / 7..15 / 15..25, cut 5..10 / 10..20 / 20..30, deep wound 11..15 / 15..20 / 20..32 (M: skills-traits T9, injury-medicine W4); S for the others: bite 30..50 / 50..80 / 80..150, weapon scratch 1..5 / 5..10 / 10..20, window scratch 5..10 / 12..20 / 20..30, bullet 12..18 / 17..23 / 22..28 (minus half the Doctor level), fracture time x0.6 / x1 / x1.8.
- **TR7.4 Vehicle hits on a character** damage per struck part x**0.8 Fast Healer, x1.2 Slow Healer** (after the floor of 5). M (T2 V, 200 hits per cell at raw speeds 5 and 10 with `DamageToPlayerFromHitByACar` 3: body health lost 2.705 / 2.120 / 3.288 and 2.626 / 2.155 / 3.264: ratios 0.78, 0.82 and 1.22, 1.24, tolerance 6 percent). The same factor applies to the damage a driver takes in a crash (S).
- **TR7.5 A fall** (the landing call): the health lost is `115 x ease(speed) x U(0.5, 1) x load ratio x terrain x trait x fitness x nimble` where the **load ratio is carried weight / maximum weight, at most 1.8 (an empty inventory takes no damage)** and the trait factor is **x1.4 Obese, Emaciated; x1.2 Overweight, Very Underweight**; the fracture draw after an injury (chance equal to the health lost in percent) is `Rand < base + 20` (Obese, Emaciated) or `base + 10` (Overweight, Very Underweight). M (T2 F: 250 falls per cell at landing speeds 2.0, 2.5, 3.0, half-loaded: mean loss 14.40 / 19.89 for none, 19.53 / 28.09 Obese, 19.37 / 27.92 Emaciated, 16.60 / 23.93 Overweight, 16.19 / 24.16 Very Underweight, 14.50 / 20.14 Underweight; 0 at speed 2.0 for all; T3 R: 1,200 falls at 3.0: loss ratios 1.40 and 1.19 and fracture counts 81 none, 86 Underweight, 115 Overweight, 119 Very Underweight, 173 Obese, 178 Emaciated). The fracture model has one **fitted** constant, the base term 32 (fitted on the trait-less count of T3 R, hold-out: the 250-fall cells of T2 F predicted 17, 27, 27, 38 and 38 against 17, 30, 27, 37 and 46 observed for Underweight, Overweight, Very Underweight, Obese and Emaciated). It corrects injury-medicine W7 (see "Open"): falls of 2 and 3 levels there took no health because the characters carried nothing.
- **TR7.6 A hit on a character's weapon arm** (S): a swing strains the arm half as often with Burglar.

### TR8 Combat numbers

- **TR8.1 Hit force** of a melee weapon x**1.4 Strong, x0.6 Weak**, applied after the weapon and Strength terms and the cap of 1 (not for ranged weapons). M (T1 I: force 0.30 / 0.42 / 0.18 at damage 0.2, 0.45 / 0.63 / 0.27 at 0.3 for none / Strong / Weak, Athletic unchanged). Compare combat-hit H5 (the formula there is for the trait-less case).
- **TR8.2 Damage dealt** by a melee weapon x1 x0.8 Underweight, x0.6 Very Underweight, x0.4 Emaciated (they multiply; ranged weapons exempt): the factor M (skills-traits T2); its application S.
- **TR8.3 Grapple effectiveness** is the product of **x0.8 Very Underweight, x0.6 Emaciated, x1.1 Overweight, x1.05 Obese, x1.25 Strong, x1.25 Athletic, x1.1 Brave, x0.9 Cowardly, x1.15 Speed Demon**. M (T1 A: every single trait, 98 sets).
- **TR8.4 Marksman**: the aiming delay runs down x1.1 faster (`0.625 x m x (1 + 0.05 x Aiming + 0.1)` per update; 3.058 against 3.364 at m = 4.892, ratio 1.100; M, T2 AIM); the hit chance of a firearm gets +20 in the combat configuration (M, movement-combat F3b); +10 in the player's critical-chance estimate for a ranged weapon (S); the wind part of the weather penalty is multiplied by 0.6 instead of 1.0 (S). Dextrous x0.8 and All Thumbs x1.2 on the delay set when a weapon is raised (M: 60 -> 48 and 72, T1 A).
- **TR8.5 Clearing a firearm jam** succeeds with chance `1 - (8 - 0.5 Aiming + 3 (panic, stress, drunk levels) - 2 Dextrous + 2 All Thumbs + wear term) / 100`: at full condition and level 0 **0.92, 0.94 Dextrous, 0.90 All Thumbs** (7,319, 7,520, 7,210 of 8,000). Statistical. M (T2 J).
- **TR8.6 Axeman**: the weapon's swing-speed modifier x0.95 for an axe (M, T1 A: 0.95 against 1); tree chopping speed figure 1 instead of 0.8 (M); a tree hit with an axe does x1.5 damage with the whole number below kept (M, T3 T: 35 against 52.5, a 500-health tree 465 against 447).
- **TR8.7 Weather penalty modifier** 1.5 and **1 for Outdoorsman**, multiplied into the ranged-weapon weather penalty (rain, wind, fog; M for the figure, S for the use).
- **TR8.8 Sight range of a scoped weapon**: the maximum is multiplied by 1.2 with Eagle Eyed; Short Sighted without glasses has the minimum range as its maximum. M (T1 A, A2: a rifle 10 / 12 / 2, with glasses 10).

### TR9 What the character hears and sees

- **TR9.1 Hearing range** 3.5, +3 Keen Hearing, -1 Hard of Hearing, 2 Deaf (Deaf then +3 Keen), never below 2 before worn-item factors and minus the fatigue statistic; **hear-distance modifier** x4.5 Hard of Hearing: skills-traits T1; M again (T1 A).
- **TR9.2 Deaf mutes the world (S).** A Deaf character hears no ambient sound, alarm clock, alarm, radio or television on its square, helicopter, vehicle horn or crash, flies, chat bubble or server-sent world sound; no world-sound stress is added; the "deaf" and "hard of hearing" audio parameters are set. The audio spec owns these.
- **TR9.3 Vision.** Short Sighted without glasses: blur factor 1 (`getBlurFactor` after the targets converge: 0.99999976), 0 with glasses (M, T1 A, A2). Eagle Eyed raises the vision cone by 36 degrees x the daylight share and Night Vision by 36 degrees x the night share (measured: vision V26) and the ambient light is never below 0.2 with Night Vision; the fade-in rate of seen objects is x1.5 Eagle Eyed, x0.5 Short Sighted (S). The Short Sighted flag is also handed to the native lighting step: its effect there was not reached (open `sim.traits.shortsighted.cone.001`).

### TR10 Noise made

- **TR10.1 Footstep sound radius** for a character on foot: `ceil(10 x v x 1.4 x g x c x s x lf x (2 - nimble) x sn)` with `v` the gait (**sneak walk 0.25, sneak run 0.25, strafe 0.5, walk 0.5, run 0.75, sprint 1.0**), `g = 0.6` Graceful, `c = 1.2` Clumsy, `s = 0.5` without shoes, `lf` the Lightfoot figure (0.99 at level 0), `sn` the sneak-spot figure (1.14 at level 0) when sneaking (radius at least 1), then `int(radius x 0.5)` in a room. A call makes a sound with chance 1/2, sneaking 1 in `min(12, 4 + Lightfoot)`. M (T1 H: 80 cells = 4 trait sets x 2 rooms x 2 shoe states x 5 gaits, every radius equal to the model; e.g. shod walk 7, Graceful 5, Clumsy 9, both 5; sprint 14, 9, 17, 10; sneak walk 4, 3, 5, 3; barefoot walk 4, 3, 5, 3; in a room halved), the sound share 0.46 to 0.58 over 80 calls (5 sigma).

### TR11 Zombies noticing the player (S, unreached)

- **TR11.1** The chance a zombie notices a player is multiplied by **0.8 Inconspicuous, 1.2 Conspicuous**; in the low-chance roll (the sneaking branch) by **0.5 and 2.0**, followed by factors that do not depend on the trait (player-stealth). A zombie that thinks needs a client (open `sim.traits.noticing.001`).

### TR12 Climbing, bumping, tripping

- **TR12.1 Climbing failure points** (the figure of skills-traits K4): +2 once for Gymnast, Dextrous or Burglar, -2 All Thumbs, -12.5 Obese, -7.5 Overweight, halved by Clumsy (S for Clumsy), then the root rule of K4. M (T1 A: 2 for the three, 0 otherwise; skills-traits T5 has the penalties).
- **TR12.2 Climbing speed (S).** The speed over a fence or wall comes from an "effective strength" = max(Strength, Fitness) minus moodle levels, minus 2 Obese and 1 Overweight (going up only), -1 All Thumbs or +1 Dextrous, +1 Burglar, +1 Gymnast, halved in awkward gloves, 0 to 10.
- **TR12.3 (quirk Q329) Vaulting a fence trips** with chance (percent) `10 (sprint) + 10 x endurance, drunk levels + 13 x heavy load + 5 x pain level + trait terms - Fitness level`, trait terms **+10 Clumsy, -10 Graceful, +30 Very Underweight (two checks of +20 and +10), +20 Obese, +10 Overweight** (S).
- **TR12.4 (quirk Q329) Staggering after a crawler's lunge hits** chance `30 + 3 x drunk + 3 x endurance + 5 x heavy load - 2 x Fitness - Nimble` + **10 Clumsy, -10 Graceful, +30 Very Underweight (20 + 10), -10 Obese, -5 Overweight**, at least 5 (S).
- **TR12.5 Staying on one's feet when bumped by a zombie** while sprinting or just bumped: one in `b` with `b = 10 - 3 x bumps + Fitness + Strength - 2 x drunk` **-5 Clumsy, +5 Graceful, -8 Very Underweight, -4 Underweight, -8 Obese, -4 Overweight**, held to 1..80 (S).
- **TR12.6 A fall's fracture** terms are TR7.5.

### TR13 Forcing, containers, items and actions (shipped Lua D unless S)

- **TR13.1 (quirk Q330) Burglar.** Forcing a door, window or thumpable damages it only half the time (**M**: T3 D: 297 and 282 of 600 against 600 of 600); a locked outside window becomes permanently locked with chance **5** percent instead of 10 (S); the shipped `ISForceOpen` fails **5** percent instead of 10 (D); the base chance to force a door is **+20**, but only for doors with a known entity script (wooden level 1 and 2, metal level 1 and 2, gates, garage) and for doors whose sound property says metal (-30 + 20); **a map door without either got 0 for the Burglar and for the trait-less character** (M, T3 D; S for the entity doors); the vehicle menu lets a Burglar hot-wire without Electricity 2 and Mechanics 3 (or Electricity 1 and Mechanics 2 for the other action) (D).
- **TR13.2 Item handling time (D).** Transfers, picking up and dropping (the transfer, ground-cover, world-item and vehicle drop actions and the world-item menu estimate): x**0.5 Dextrous**, x**2 All Thumbs or awkward gloves** (both: x1).
- **TR13.3 Handy (D).** Building takes 50 ticks less (a build action's duration), unbarricading and barricading 20 ticks less, and a built structure's health +100.
- **TR13.4 Reading and research (D, M).** Reading time x0.7 Fast Reader, x1.3 Slow Reader (M: skills-traits B3, B3a, B4); research time x0.7 Fast Learner, x1.3 Slow Learner (`ISResearchRecipe`); an Illiterate character cannot read a skill book (M, B4), cannot use a recipe book except a picture book, cannot read map text, packaging labels or the nutrition tooltip of packaged food (S for the Java parts, D for the menus).
- **TR13.5 Opening a can without an opener** wounds the hand with chance `3 + 1 (chipped stone) - 2 Dextrous + 2 Clumsy - (2 or 1 with Small Blade level over 5 or 3, or +1 with no Cooking and Small Blade level 3 or less)` percent (S).
- **TR13.6 Lighting a kindling fire (D).** Per tick the chance of a spark is one in **150 instead of 300** with Wilderness Knowledge or Former Scout (Outdoorsman for the barbecue), and the kindle breaks one in 450 instead of 300.
- **TR13.7 Disorganized** characters do not put crafting items back after a craft (D, `ISCraftingUI`). Container capacity: TR1.3.
- **TR13.8 Nutritionist** and Nutritionist 2 show the nutrition values of any food in its tooltip (S).

### TR14 Vehicles (S unless noted)

- **TR14.1 Speed Demon**: the gear shift never happens early (engine speed drops are 3 times stronger below 50 km/h), the engine force is cut off beyond **1.15 x the vehicle's top speed** instead of 1.0 x; **Sunday Driver**: engine force x0.75 forward and x0.7 in reverse, and beyond 0.6 x top speed it is cut off to 0 at 0.75 x top speed + 20. Both are measured by no run (a driven vehicle is needed; open `sim.traits.vehicle.001`). Speed Demon also has the grapple factor of TR8.3 (M) and the speeding-ticket and key ring creation items. Crash damage: TR7.4.

### TR15 Foraging (shipped Lua, D)

The foraging functions of `shared/Foraging/forageSystem.lua` add the bonuses of a trait table to the finder. Read on the server with a call per trait (T1 G: 98 sets, the values below equal the table of `forageSkills.lua`; the trait-less character reads 0 vision, 0.9 weather factor, 1 darkness factor, and category factors from its own profession). **Vision bonus** (squares): Agoraphobic -1.5, Short Sighted -2 (nothing while a visual aid is worn), Eagle Eyed 1.0, Formerscout and Hiker 0.7, Hunter and Marksman 0.5, Gardener, Night Vision, Outdoorsman and Wilderness Knowledge 0.4, Cook, Cook 2, Nutritionist, Nutritionist 2, Herbalist and Herbalist (profession) 0.2. **Weather effect reduction** (percentage points, total capped at 75): Formerscout, Hiker, Hunter, Gardener, Outdoorsman, Wilderness Knowledge 13; **darkness effect reduction**: Hunter, Outdoorsman, Wilderness Knowledge 5; Formerscout and Hiker 3. **Category finding bonus** (percent): Whittler Firewood 30; Mason Stones 30; Formerscout MedicinalPlants 5, Trash 10; Hiker MedicinalPlants, Berries, Mushrooms 3; Hunter Animals 5, Berries, Mushrooms, MedicinalPlants 3; Gardener MedicinalPlants 3, Crops, Fruits, Vegetables 5; Outdoorsman Animals, Berries, Mushrooms, MedicinalPlants, WildPlants, WildHerbs 5; Wilderness Knowledge those six plus Firewood and Stones 5; Cook and Cook 2 Animals, Berries, Mushrooms, JunkFood, WildPlants, WildHerbs 5, MedicinalPlants 3; Nutritionist and Nutritionist 2 JunkFood, MedicinalPlants, WildPlants, WildHerbs 5; Herbalist and Herbalist (profession) MedicinalPlants 15, WildPlants, WildHerbs, Crops, Berries, Mushrooms 5; Hearty Appetite Animals, Berries, Mushrooms, JunkFood 3; Marksman Ammunition 3; First Aid Medical 3; Fishing Insects and FishBait 5. Items may also require a trait to be seen (an item definition's `traits` list).

### TR16 Creation (C)

Experience boosts, granted traits and recipes, the Fitness and Strength rewrite and the starting key rings are skills-traits C1 to C5, player-creation PS and PI. Key rings: Adrenaline Junkie, Axeman, Brave, Brawler, Burglar, Cook, Cook 2, Desensitized, Dextrous, Fishing, Gardener, Graceful, Hearty Appetite, Herbalist (both), Hiker, Hunter, Iron Gut, Mechanics, Night Vision, Outdoorsman, Former Scout, Smoker, Speed Demon, Thick Skinned, Weak Stomach, Wilderness Knowledge (shipped `SpawnItems.lua`, with a rare special ring for Speed Demon); starting clothing by trait: Gardener, Fishing, Hiker, Hunter, Wilderness Knowledge, Mechanics, Outdoorsman, Short Sighted (shipped `TraitClothingSelectionDefinitions.lua`).

## The 97 traits, one row each

Type names of the data file (without `base:`). Codes: M measured, D data/Lua, S source only, C creation. "No engine effect" means no rule reads the trait outside creation and shipped Lua. Twins (`cook`/`cook2`, `blacksmith`/`blacksmith2`, `mechanics`/`mechanics2`, `herbalist`/`herbalist_prof`, `inventive`/`inventive_prof`, `nutritionist`/`nutritionist2`) differ only in cost and profession grants unless a row says so.

| Trait | Effects (rule) | Level |
|---|---|---|
| adrenalinejunkie | panic level 3+ adds (level+1)/20 to base speed; move speed x1.1 at level 4 (TR5.7); key rings | M speed, S x1.1 |
| agoraphobic | panic +1.2375/update outdoors at m 4.5 (TR5.3); forage vision -1.5 (TR15) | M, D |
| allthumbs | climbing -4 points (TR12.1); awkward hands true; aiming delay x1.2; jam clearing 0.90; item handling x2 (TR13.2) | M, D |
| artisan | Glassmaking +1, Pottery +1 | C |
| asthmatic | endurance loss modifier 1.2 (TR4.2); running factor 1.0 instead of 0.7 (TR4.4) | M figure, S use |
| athletic | grapple x1.25 (M); running base 0.8 (TR4.4); Fitness +4 and rewrite (C); speed multiplier dead (TR4.5) | M, S, C |
| axeman | chop speed, swing x0.95, tree damage x1.5 (TR8.6); key ring | M |
| baseballplayer | Blunt +1 | C |
| blacksmith, blacksmith2 | Blacksmith +2, Maintenance +1 (blacksmith); recipes | C |
| brave | panic x0.3; grapple x1.1 (TR5.1, TR8.3); corpse unhappiness half (TR5.5); key ring | M, D |
| brawler | Axe +1, Blunt +1; key ring | C |
| burglar | climbing +2; forcing damage half; window lock 5; force fail 5; door +20 for entity doors; hot-wire; arm strain half (TR13.1, TR7.6); key ring | M, D, S |
| claustrophobic | panic in a room or vehicle (TR5.3) | M, S vehicle |
| clumsy | footsteps x1.2 (M); climbing points halved, fence trip +10, lunge stagger +10, bump -5, can-opener wound +2 (TR12, TR13.5) | M, S |
| conspicuous | noticing chance x1.2 (x2 in the low roll) (TR11) | S |
| cook, cook2 | Butchering +1, Cooking +2 (cook); forage (TR15); key ring | C, D |
| cowardly | panic x2; grapple x0.9; corpse unhappiness x2 (TR5) | M, D |
| crafty | experience x1.3 on Crafting skills (TR1.2) | M |
| deaf | detection range 2 (M); world sounds muted, no sound stress (TR9.2) | M, S |
| desensitized | panic gain 0 (M); panic reset, no discomfort, nightmare +5, fake-dead panic none, corpse distress none (TR2.3, TR5.1, TR5.5, TR5.6); key ring | M, S |
| dextrous | climbing +2; aiming delay x0.8; jam clearing 0.94; item handling x0.5; can-opener wound -2; key ring | M, D, S |
| disorganized | capacity x0.7 (min 1); crafting does not return items (TR1.3, TR13.7) | M, D |
| eagleeyed | scope range x1.2 (M); cone +36 x daylight (vision V26, M); fade rate x1.5 (S); forage vision +1 (D) | M, S, D |
| emaciated | weight 50 (PS6); recovery x0.3; damage dealt x0.4; grapple x0.6; fall x1.4, fracture +20; Fitness XP stops at 6 | M |
| fasthealer | healing times shorter (TR7.3); vehicle damage x0.8 (TR7.4) | M (scratch, cut, deep, crash), S (others) |
| fastlearner | experience x1.3 (not physical); research x0.7 (TR1.2, TR13.4) | M, D |
| fastreader | reading time x0.7 | M |
| feeble | Strength -2 | C |
| firstaid | Doctor +1; forage Medical 3 | C, D |
| fishing | Fishing +1; forage Insects and FishBait 5; key ring | C, D |
| fit | Fitness +2 | C |
| formerscout | Doctor, Fishing, PlantScavenging +1; forage; kindling x2 (TR13.6) | C, D |
| gardener | Farming +1; forage; key ring; clothing | C, D |
| graceful | footsteps x0.6 (M); fence trip -10, lunge stagger -10, bump +5 (S); key ring | M, S |
| gymnast | climbing +2 (M); Lightfoot +1, Nimble +1 | M, C |
| handy | Carving, Maintenance, Masonry, Woodwork +1; building time -50 ticks, barricade -20, health +100 (TR13.3) | C, D |
| hardofhearing | detection 2.5, hear-distance x4.5 | M |
| heartyappetite | hunger x1.5 (TR1.1); forage; key ring | M, D |
| hemophobic | stress from blood, panic x0.4 per bleeding part, +50 panic on wound care, no medical check on others (TR5.4) | M, D, S |
| herbalist, herbalist_prof | PlantScavenging +1; herbal book recipe; forage (TR15) | C, D |
| highthirst | thirst x2 | M |
| hiker | PlantScavenging +1, Trapping +1; forage; key ring | C, D |
| hunter | Aiming, Butchering, SmallBlade, Sneak, Tracking +1; forage; key ring; clothing | C, D |
| illiterate | no skill books (M); no recipe books except picture books, map text, package labels (TR13.4) | M, S |
| inconspicuous | noticing chance x0.8 (x0.5 in the low roll) | S |
| insomniac | asleep recovery x0.5 (M); sleep delay 1.0 (S); bed menu x0.5 (D) | M, S, D |
| inventive, inventive_prof | the inventiveness test is true | M |
| irongut | poison halved (not bleach), raw egg none, spoiled chance halved, tainted water 0, buff timer 80..150 | M, S timer; key ring |
| jogger | exert x0.9 (M); Sprinting +1 | M, C |
| keenhearing | detection +3 | M |
| lighteater | hunger x0.75 | M |
| lowthirst | thirst x0.5 | M |
| marksman | aim run-down x1.1 (M), hit chance +20 (M, movement-combat F3b), crit estimate +10, wind x0.6 (S); forage | M, S, D |
| mason | Masonry +2; forage Stones 30 | C, D |
| mechanics, mechanics2 | Mechanics +1 (mechanics); key ring; clothing; recipes | C |
| needslesssleep | fatigue x0.7, hours needed x0.75 | M |
| needsmoresleep | fatigue x1.3, hours needed x1.18 | M |
| nightowl | asleep recovery x1.4 (M); sleep delay x0.5 (S) | M, S |
| nightvision | cone +36 x night share (vision V26, M); ambient floor 0.2 (S); forage vision 0.4; key ring | M, S, D |
| nutritionist, nutritionist2 | nutrition tooltip (S); forage (D) | S, D |
| obese | weight 105 (PS6); recovery x0.4; climbing -12.5, effective strength -2; grapple x1.05; fall x1.4, fracture +20; Fitness XP stops at 6; fence +20, bump -8, lunge -10 | M, S |
| organized | capacity x1.3 (min +1) | M |
| out of shape | Fitness -2 (C); speed term dead (TR4.5) | C, S |
| outdoorsman | weather modifier 1 (M); catch-cold x0.25, tree holes +50 (S); kindling (D); forage; key ring | M, S, D |
| overweight | weight 95 (PS6); recovery x0.7; running base 2.9; grapple x1.1; climbing -7.5, strength -1; fall x1.2, fracture +10; Fitness XP stops at 9; fence +10, bump -4, lunge -5 | M, S |
| pacifist | experience x0.75 melee skills and Aiming | M |
| pronetoillness | cold x1.2 / recovery x0.5 (M); duration x0.75 (M); catch x1.7, corpse sickness x1.25 (S) | M, S |
| resilient | cold x0.8 / recovery x1.5 (M); duration x1.25 (M); catch x0.45, corpse sickness x0.75 (S) | M, S |
| shortsighted | blur, scope range = minimum, forage -2 unless glasses; fade rate x0.5; native lighting flag | M, D, S |
| slowhealer | healing times longer; vehicle damage x1.2 | M, S |
| slowlearner | experience x0.7; research x1.3 | M, D |
| slowreader | reading time x1.3 | M |
| smoker | nicotine withdrawal (TR6.9); cough; key ring | M, S |
| speeddemon | grapple x1.15 (M); gear and top-speed terms (TR14.1); key rings | M, S |
| stout | Strength +2 | C |
| strong | Strength +4 (C); hit force x1.4; grapple x1.25 | M, C |
| sundaydriver | engine force terms (TR14.1) | S |
| tailor | Tailoring +1 | C |
| target_shooter | Aiming +1 | C |
| thickskinned | wound-landing base x1.3 (M); tree scratch 1/13 (S); key ring | M, S |
| thinskinned | wound-landing base /1.3 (M); tree scratch 1/3 (S) | M, S |
| tinkerer | Maintenance +1 | C |
| underweight | weight 70 (PS6); damage dealt x0.8; bump -4 | M, S |
| unfit | Fitness -4 (C); speed term dead | C, S |
| very underweight | weight 60 (PS6); recovery x0.7; damage dealt x0.6; grapple x0.8; fall x1.2, fracture +10; Fitness XP stops at 6; fence +30, lunge +30, bump -8 | M, S |
| weak | Strength -5 (C); hit force x0.6 | M, C |
| weakstomach | poison doubled, spoiled chance doubled, tainted water x1.2, raw egg unchanged, buff timer 200..280; key ring | M, S timer |
| weightgain | calories to gain weight 700-based below 90 kg (TR3.1) | M |
| weightloss | calories to gain weight 1800-based above 70 kg (TR3.1) | M |
| whittler | Carving +2; forage Firewood 30 | C, D |
| wildernessknowledge | Carving, FlintKnapping, Maintenance, PlantScavenging +1; kindling x2; forage; clothing; key ring | C, D |

**Counts (97):** all engine effects measured 31 (Keen Hearing, Hard of Hearing, Hearty Appetite, Light Eater, High Thirst, Low Thirst, Needs Less Sleep, Needs More Sleep, Fast Learner, Slow Learner, Pacifist, Crafty, Fast Reader, Slow Reader, Organized, Disorganized, Inventive, Inventive (profession), Weight Gain, Weight Loss, Axeman, Brave, Cowardly, Jogger, All Thumbs, Gymnast, Strong, Weak, Agoraphobic, Claustrophobic, Emaciated); partly measured 34 (Insomniac, Night Owl, Smoker, Asthmatic, Athletic, Desensitized, Iron Gut, Weak Stomach, Marksman, Dextrous, Burglar, Graceful, Clumsy, Thick Skinned, Thin Skinned, Fast Healer, Slow Healer, Resilient, Prone to Illness, Outdoorsman, Obese, Overweight, Underweight, Very Underweight, Eagle Eyed, Night Vision, Short Sighted, Adrenaline Junkie, Hemophobic, Speed Demon, Illiterate, Nutritionist, Nutritionist 2, Deaf); source only 3 (Conspicuous, Inconspicuous, Sunday Driver); creation or data only 29 (Artisan, Baseball Player, Blacksmith, Blacksmith 2, Brawler, Cook, Cook 2, Feeble, First Aid, Fishing, Fit, Former Scout, Gardener, Handy, Herbalist, Herbalist (profession), Hiker, Hunter, Mason, Mechanics, Mechanics 2, Stout, Tailor, Target Shooter, Tinkerer, Whittler, Wilderness Knowledge, Unfit, Out of Shape); no trait is wholly unreached (the unreached effects are the S entries above).

## Coverage of the search

The decompiled game has 63 files that name a trait constant (a complete search for the constant's text and for the calls that read a trait set; list in the reads file) and the shipped Lua has 41 files that call `hasTrait` or name a trait constant: `client/BuildingObjects/TimedActions/ISBuildAction.lua`, `client/DebugUIs/Scenarios/FenrisScenario.lua`, `client/ISUI/ISCraftingUI.lua`, `ISInventoryPaneContextMenu.lua`, `ISInventoryPane.lua`, `ISWorldObjectContextMenu.lua`, `Maps/ISWorldMapSymbols.lua`, `PlayerStats/ISPlayerStatsChooseTraitUI.lua`, `PlayerStats/ISPlayerStatsUI.lua`, `client/OptionScreens/CharacterCreationProfession.lua`, `client/TimedActions/ISInventoryTransferAction.lua`, `client/Vehicles/ISUI/ISVehicleMenu.lua`, `client/XpSystem/ISUI/ISCharacterScreen.lua`, `server/BuildingObjects/ISBuildUtil.lua`, `server/Vehicles/Vehicles.lua`, `server/XpSystem/XpUpdate.lua` (the Strength and Fitness rewrite), `shared/Camping/TimedActions/ISLightFromKindle.lua`, `shared/Definitions/TraitClothingSelectionDefinitions.lua`, `shared/Foraging/forageSystem.lua`, `forageSkills.lua`, `shared/Items/SpawnItems.lua`, `shared/NPCs/MainCreationMethods.lua`, `SurvivorSwap.lua`, and in `shared/TimedActions/`: `ISApplyBandage`, `ISBarricadeAction`, `ISBBQLightFromKindle`, `ISCleanBurn`, `ISComfreyCataplasm`, `ISCraftAction`, `ISDrinkFromBottle`, `ISDropVehicleItemAction`, `ISDropWorldItemAction`, `ISForceOpen`, `ISGarlicCataplasm`, `ISPickUpGroundCoverItem`, `ISPlantainCataplasm`, `ISReadABook`, `ISRemoveBullet`, `ISRemoveGlass`, `ISResearchRecipe`, `ISStitch`, `ISUnbarricadeAction`. The trait constants that code names: 71 of the 97 in the decompiled files, 50 in shipped Lua, 86 together; the other 11 are named by no code and act only through creation data (and, for three, through the shipped foraging table by name): Artisan, Baseball Player, Blacksmith, Blacksmith 2, First Aid (forage table), Mason (forage table), Mechanics 2, Tailor, Target Shooter, Tinkerer, Whittler (forage table).

## Quirks

Registry rows (`docs/parity/fixes.md`): Q327 to Q331 and Q-loco-2 of player-locomotion. The six candidates: (1) `hasTrait` has no string overload although a shipped function passes strings (TR0.3); (2) the raw-food illness chance is computed and only tested for being above zero, so Iron Gut and Weak Stomach do nothing for raw non-egg food (TR6.6); (3) Very Underweight is tested twice in the fence trip, lunge stagger and Fitness gate terms and Underweight not at all, giving +30 instead of +20 (TR3.3, TR12.3, TR12.4); (4) the Burglar door bonus is missing for doors without an entity script and without a metal sound (TR13.1); (5) the speed multipliers of Athletic and the weight and fitness traits are computed and discarded (TR4.5, already player-locomotion Q-loco-2); (6) one zombie seen from a vehicle gives no panic because the count is halved as a whole number (TR5.1).

## Ranges and edge cases

Panic, Stress and the other statistics are limited to their ranges after each addition (TR5, Poison to 100, Nicotine Withdrawal to 0.51). Traits that exclude each other can be added together by a script and their factors then multiply (Insomniac + Night Owl 0.7; Iron Gut + Weak Stomach x1 on poisonous food; both healers: not tried). A trait added later acts from the next evaluation (TR0.1). Saving and loading keep the trait list (save spec).

## Randomness

Random in this spec: the wound roll (TR7.1), spoiled food (TR6.7), falls (TR7.5), the infection duration draw (TR6.3), jam clearing (TR8.5), the sound chance of a footstep (TR10.1), the healing times (TR7.3). Distributions and counts are in the rules; the trait changes a bound or a probability, never the order of draws.

## Differences from our implementation (crates/, read only, 2026-11-11)

The engine implements the `Trait` flag set for 13 traits in `plugins/simulation/actors` (Hearty Appetite, Light Eater, High Thirst, Low Thirst, Needs Less Sleep, Needs More Sleep, Fast Learner, Slow Learner, Pacifist, Crafty, Organized, Disorganized, Adrenaline Junkie), the container capacity rule in `plugins/simulation/items`, the hearing and sight flags in `plugins/simulation/vision` (Eagle Eyed, Night Vision, Keen Hearing, Hard of Hearing, Deaf), the Marksman hit-chance constants in the combat configuration and the 97 registered identifiers in `libs/data-characters`. By group: **rates of the body** (TR1): yes; **sleep** (TR2): no (awake rates only); **nutrition** (TR3): no (no weight simulation); **endurance** (TR4): no; **fear and panic** (TR5): no (the Adrenaline Junkie speed term only); **illness, poison, smoker** (TR6): no; **wounds, falls, healing** (TR7): no; **combat** (TR8): partial (Marksman constant, a skill-based jam term that is not the trait rule; no hit force, damage dealt, grapple, jam clearing or aim-speed trait term); **hearing and sight** (TR9): yes for detection range and the vision cone flags, no for Deaf's sound muting and the blur; **noise made** (TR10): no; **noticing** (TR11): no; **climbing, bumping** (TR12): no; **forcing, items, Lua actions** (TR13): no engine work beyond `hasTrait` and the called API (runs unmodified when the Lua runtime provides them); **vehicles** (TR14): no; **foraging** (TR15): shipped Lua, needs `CharacterTrait.get`, `ResourceLocation.of` and `hasTrait(trait)` with the case-insensitive resolution of TR0.2; **creation** (TR16): see player-creation.

## Open

Source only and not reachable by the server oracle (a client or a moving player or a world actor is needed): `sim.traits.endurance.001` (TR4.4: running and sprint cost by Athletic, Overweight, Asthmatic; a bot-driven player), `sim.traits.noticing.001` (TR11), `sim.traits.catchcold.001` (TR6.2, TR6.4), `sim.traits.bump.001` (TR12.3 to TR12.5, the climbing speed TR12.2), `sim.traits.vehicle.001` (TR14.1), `sim.traits.burglar.door.001` (TR13.1: the +20 on a door built with an entity script), `sim.traits.deaf.sounds.001` (TR9.2: which of the muted sounds are heard on the server and client; audio pass), `sim.traits.shortsighted.cone.001` (TR9.3), `sim.traits.desensitized.001` (the reset each update and the fake-dead rule), `sim.traits.carrydelta.001` (the carry factor 1.5, 1.25, 0.9, 0.75 written when a player object is built with Strong, Stout, Feeble, Weak: dead for a player whose traits are added afterwards, not reached), `sim.injury.fall.load.001` (injury-medicine W7 must be redone with a loaded character: damage is proportional to carried weight / maximum weight, which that probe did not carry).

## Lua-visible API

`CharacterTrait.get(ResourceLocation.of(name))`, `CharacterTrait.<CONSTANT>` (97 constants, `SCOUT` = Former Scout), `CharacterTraitDefinition.getTraits()`, `getCharacterTraits():add/remove/get/getKnownTraits`, `IsoGameCharacter:hasTrait(trait)`, `calculateGrappleEffectivenessFromTraits()`, `getDetectionRange()`, `getHearDistanceModifier()`, `getClimbingFailChanceFloat()`, `getChopTreeSpeed()`, `getRecoveryMod()`, `getCharacterTraits():getTraitDamageDealtReductionModifier/getTraitEnduranceLossModifier/getTraitWeatherPenaltyModifier()`, `getBodyDamage():IncreasePanic(n)`, `IncreasePanicFloat(d)`, `JustAteFood(food, amount)`, `AddRandomDamageFromZombie(zombie, reaction, part)`, `pickMortalityDuration()`, `getColdStrength/setColdStrength/setHasACold`, `p:exert(f)`, `p:DrinkFluid(fluidContainer, amount)`, `p:DoLand(speed)`, `p:onHitByVehicleApplyDamage(vehicle, speed)`, `p:DoFootstepSound(gait)`, `Events.OnWorldSound`, `p:getNutrition():setWeight/setCalories/isIncWeight/isDecWeight/isIncWeightLot/canAddFitnessXp`, `p:resetAimingDelay/updateAimingDelay/getAimingDelay/setIsAiming`, `HandWeapon:getMaxSightRange(p)/getMinSightRange(p)/getSpeedMod(p)/checkUnJam(p)`, `IsoZombie:Hit(...)/getHitForce()`, `IsoDoor/IsoWindow:getBaseForceOpenChance(p)/forceStruggleDamage(p)`, `IsoTree:WeaponHit(p, weapon)`, `updateVisionEffects()/updateVisionEffectTargets()/getBlurFactor()`, `forageSystem.getTraitVisionBonus/getWeatherEffectReduction/getDarknessEffectReduction/getCategoryBonus`, `setPerkLevelDebug`.

## Harness

Probes `tests/oracle/traits/lib.lua`, `t1_det.lua`, `t2_stat.lua`, `t3_misc.lua` run through `tools/oracle/sim.py --bot --script lib.lua --script tN.lua --id traits_tN`; checker `python3 tests/oracle/traits/check_traits.py` (27 rule checks against a tiny model, 5 sigma for the statistical ones); goldens `.local/golden/sim/traits_t1`, `traits_t2`, `traits_t3` (not committed). Not yet in `tools/parity.py` (it waits for the engine's Lua binding and for the rules of TR2 to TR7 to exist in the engine).
