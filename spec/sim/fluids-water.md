# Fluids in use: drinking, what a container reports, rain collection, water supply

Ledger ids: sim.fluids.drink.001, sim.fluids.drink.alcohol.001, sim.fluids.drink.poison.001, sim.fluids.read.001, sim.fluids.rain.001, sim.fluids.rain.mix.001,
sim.fluids.watershut.001, sim.fluids.items.001
Tier: exact (every rule below that is marked "measured"); the rain rule is exact per world update
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/fire-power-fluids.md". Index and shared facts: [fire-power-fluids](fire-power-fluids.md). Companions:
[items-containers](items-containers.md) (capacity, adding, removing, blending, mixtures and transfer between containers: L1 to L8), [fluids data](../data/fluids.md)
(what a fluid definition says), [item-derived-properties](../data/item-derived-properties.md) (the fluid container each item makes).

Written on Track C, oracle first: every rule was measured on the stock dedicated server (silent, scratch cache, one slot behind the resource guard). Where a rule
has a "source" note, the decompiled game was read after the oracle had shown the effect and the rule was then confirmed again by the oracle (see the provenance
entry). No constant comes from the shipped Lua.

## Behaviour

A character drinks part of what a container holds. The drunk amount, in litres, multiplies the per-litre values of each fluid inside (thirst, hunger, stress,
fatigue, endurance, unhappiness and boredom changes, alcohol, poison, calories and the three nutrients), and the container is left with the rest. Alcohol raises
intoxication by an amount that depends on how hungry the drinker is; poison raises the poison counter, less when the container holds tainted water. A container
can report what it holds in a few yes/no questions (poisonous, tainted, a water source) that the interface uses to warn the player. A container lying outdoors in
the rain fills with tainted water at a rate set by its item data. A building's plumbing stops delivering water on a shut-off day set by the sandbox.

## Inputs

- The fluid definitions of the install's scripts: per fluid a block of per-litre values (thirst, hunger, stress, fatigue as hundredths; unhappiness, alcohol,
  calories, lipids, carbohydrates, proteins, endurance, flu and pain reductions, food sickness as written) and a poison block (maximum effect, minimum amount,
  dilute ratio), categories and blend lists ([fluids data](../data/fluids.md) F5 to F9).
- The drinker: current statistics, traits (Iron Gut, Weak Stomach).
- For rain: the item's rain factor (item data key `RainFactor`; 45 of the 133 stock items with a fluid container have one: 0.2, 0.3, 0.5, 0.6, 0.7, 0.8 or 1.0),
  the rain intensity of the climate (0 to 1), whether the square is roofed.

## Rules

### Drinking

- **F1 The share (measured).** Drinking asks for a share of the container's content. A share of 1 or more drinks everything, a share of 0 or below drinks
  nothing (the container keeps its amount, no value changes), and any share between drinks that fraction of what is inside, taken from each fluid in proportion
  to its amount. The drunk amount is `share * content` litres. Four drinks of a quarter from 1 litre left 0.75, 0.5625, 0.4219 and 0.3164 (each a quarter of the
  rest). Cases: fpf.drink.share.* (7); the grid of amount and share (80 reads) is probe f3.
- **F2 Per-litre effects (measured on all 61 stock fluids, 1 litre and 0.1 litre).** For each fluid inside the container, the drunk litres times the fluid's
  per-litre value is added to the drinker: thirst, hunger, stress, fatigue and endurance changes on the 0 to 1 scale (the data value is in hundredths: water's
  -50 is -0.5 thirst per litre); the unhappiness change is added to **both** unhappiness and boredom (0 to 100 scale; -10 per litre means -5 for half a litre);
  calories, lipids, carbohydrates and proteins are added to the drinker's nutrition. Values are clamped to their range after the addition (a thirst of 0 stays 0;
  endurance, hunger, thirst, fatigue and stress stay within 0 and 1, unhappiness, boredom, intoxication and poison within 0 and 100). A mixture adds the sum over
  its fluids (water 0.5 and bleach 0.5 drunk whole: thirst -0.25 + -0.1 = -0.35). Cases: fpf.drink.<fluid>.* (136), mix.* (24) and clamp.* (8): 168 in all.
- **F3 Fluids with no per-litre block do nothing (measured).** Stock fluids without a properties block (Blood, Animal Blood, Animal Grease, Petrol, Acid, Poison
  Potent, Cleaning Liquid, Dye, Hair Dye, Secret Flavoring) can be drunk, the container empties, and no value of the drinker changes, whatever their poison
  effect says. (Rubbing alcohol, Cologne and Perfume have properties: alcohol and, for the last two, poison.)
- **F4 Alcohol (measured; the form of the stomach factor was read in the game source after the oracle showed it).** Intoxication is raised by
  `400 * (alcohol per litre) * litres * f`, where the stomach factor `f` is read after the hunger change of the same drink has been applied: 1.1 when hunger is
  above 0.8, 1.25 when it is above 0.6 up to and including 0.8, and 1 at 0.6 or below. A drink of 0.5 litre of beer (alcohol 0.05) at hunger 0.8 raises
  intoxication by 12.5; 1 litre of wine (0.12) at hunger 0.8 ends at hunger 0.6 and raises it by 48 (not 60); the same wine at hunger 0.5 start raises 48 as well.
  Several alcoholic fluids add their alcohol first and the factor applies once. Intoxication stops at 100. Cases: fpf.drink.hunger.* (26: hunger 0 to 1 in 13
  steps for beer and wine), fpf.drink.clamp.intox*.
- **F5 Poison (measured; the 0.75 and the trait factors were read in the game source after the oracle showed them, then confirmed by cases).** Each
  fluid's poison value is 7 per level of its maximum effect (None 0, Mild 1, Medium 2, Severe 3, Extreme 4, Deadly 100; so Tainted Water and Cologne 14,
  Bleach 700, as the fluid data shows). The poison counter rises by `value * litres`, but only for fluids that have a properties block (F3). If the container
  holds any tainted water, the whole poison of the drink is multiplied by 0.75 (1 litre of tainted water: 10.5; 10 % tainted water in a litre drunk whole: 1.05). Traits: Iron Gut sets the poison to 0 when the container held tainted water, otherwise halves it unless the container's main fluid is bleach; Weak Stomach
  multiplies it by 1.2 when the container held tainted water and by 2 otherwise. The counter stops at 100 (a litre of bleach, 700, reads 100; 0.01 litre reads 7).
  Dilution is linear in amount: bleach at 1 %, 5 %, 10 % of 1 litre gave 7, 35, 70. The "minimum amount" and "dilute ratio" of the poison block did not change the
  counter in any case. Cases: fpf.drink.taintedwater.*, mix.water_*, trait.* (10).
- **F6 What drinking does not do (measured).** No sickness counter, pain or health changed in any of 61 fluids at 1 litre (food sickness change is 0 in the
  stock data; flu and pain reductions are 0 for every stock fluid that has a properties block).

### What a container reports

- **F7 Readings (measured, 68 cases).** Over the fluids inside (after the blend rule has refused what it refuses, items-containers L4): *poisonous* is true when any
  fluid has a poison effect other than None; the *poison ratio* is the share of the total that those fluids make; the *poison effect* is the strongest of them
  (`None` when there is none); *tainted* is true when Tainted Water is inside; the *status known* flag is true when Tainted Water or Bleach is inside and false for every
  other poison (Poison Potent, Cleaning Liquid, Acid and the rest, even on their own); *water source* is true when any fluid with the Water category is inside (Water,
  Tainted Water, Carbonated Water), *water only* when all are; *mixture* is more than one kind. The poison ratio does not depend on the minimum amount or dilute
  ratio of the poison block: 1 % tainted water in 1 litre is still poisonous with ratio 0.01 and effect Medium. Petrol and rubbing alcohol refuse to join water
  (blend rule), so the container stays pure water and none of these flags show them. The "filled with clean water" question answered no in every case, also
  for a full container of water. Re-measured 2026-11-06 over 30 states (run `r3_fl1`, with the true answer separated from a failed call): six item kinds (a water bottle that starts full, a
  bottle, a bucket, a pot, a mug, a teacup and a forged bucket) new, filled and half full, and free containers with water (full, half), water with a hundredth of tainted water, water with
  bleach, carbonated water, tainted water, water and beer, and empty: the answer is false in all 30. Pure full water included, so it is not a function of what is inside; an engine
  answers false (no stock rule or shipped item reads it as true on the server).

### Rain collection

- **W1 A container left outdoors fills with tainted water, one step per world update (measured).** An item that makes a fluid container and has a rain factor, lying on a
  square that is outside and not roofed, gains `rain factor * rain intensity * 0.012` litres of Tainted Water at each world update (a large wooden bucket, factor
  0.7, rain 1.0: 0.0084 at every one of 60 updates; rain 0.01, 0.03, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0 on ten more: linear). It is the same at 90 and at 8 minutes
  per day and for update multipliers of 4.79 to 4.80, so it is per update, not per game minute. In 100 server updates a container sometimes receives 99 steps
  instead of 100 (one world update is skipped; 7 of 9 runs gave 99). An item with rain factor 0 (a water bottle) gains nothing. The result stops at the
  container's capacity (pot 1.5, bowl 0.3, bucket 20, teacup 0.1, mug 0.2). Cases: probes r1 (10 containers x 12 reads) and r2 (60 updates, 9 intensities).
- **W2 Only unroofed floor items collect (measured).** The same bucket on an indoor square gained 0 in 100 updates at rain 1.0, and one carried in a
  character's inventory gained 0.
- **W3 What it joins (measured).** The collected water is added through the blend rule: a container of water, beer or bleach receives it (the result is a mixture
  whose main fluid stays the old one); a container of petrol receives nothing (blend rule). A **full** container still takes the rain: the container stays at
  its capacity and the tainted share grows (a full 20 litre bucket of clean water: after 200 updates at rain 0.5, 0.8186 litre of tainted water and 19.18 of
  water, where 0.84 was added; the slightly smaller number is each step trimming the others in proportion). So clean water left out in rain becomes tainted
  gradually even when full.
- **W4 Built collectors (measured 2026-11-06, run `r3_fl1`).** The wooden rain collector (`RainCollector`, rain factor 0.4, capacity 400), the round collector (`RainCollectorRound`, 0.25, 600), their tarp
  versions (0.4 and 0.25), the amphora (0.4, 300) and the well (0.1, 10,000) were made on outdoor squares by a script (an object with the tile of the entity's sprite given the entity's data) and
  filled by the same rule as W1: `rain factor x intensity x 0.012` litres of tainted water per world update (0.0048, 0.0030, 0.0048, 0.0030, 0.0048 at intensity 1; at 0.25 and 0.5 the
  100-update gains were 0.1188 and 0.2376 for the 0.4 collectors, 0.0743 and 0.1485 for the 0.25 ones, the 99 steps of 100 of W1); the closed amphora (rain factor 0) and a
  closed collector gain nothing. The well started with 7,617 litres of clean water and gained no more than the 32-bit float step of that amount (0.00098 per update), so its rule is not
  separated from W1. Rain through a window, snow, and collection by a plant or a vehicle were not run.

- **W5 The item-derived container values (survey, agrees with the data side).** Of the stock items, 133 make a fluid container (probe: every item of the script manager made once).
  Capacities run from 0.1 (teacup) to 100 (debug container), the player-visible transfer rate is 1 for 118 of them, 5 for 12 and 2 for 3, 45 have a rain factor (W1), 72
  start with fluid inside (some at a random amount: a hydration backpack 1.23, a sports bottle 0.56) and 5 cannot be emptied by the player (three wines and two beer bottles). The values
  are item data (item-derived-properties C5a and C5b); nothing in this file adds to them.

### Heating water (answers sim.fluids.boil.001)

- **B1 Boiling in an oven (measured 2026-11-06, runs `r3_fl1`, `r5_boil3`; the oven is a kitchen stove from the map switched on by a script, see [loot-decay](loot-decay.md) D5).** A pot holding **tainted
  water** inside a lit oven holds **water** about one to two world updates later (52, 58, 73, 79, 87, 95 updates after switching on or putting it in, in six trials; amounts 0.1 and 1 litre; the
  amount does not change, the poison flags go false, the pot's primary fluid reads Water). With the oven off nothing changes in 300 updates. Other fluids in the oven (beer, 1 litre next to
  the tainted pot) and a pot of clean water are unchanged; two pots in one oven both behave this way. A run with nine pots at once (water, tainted, mixed, beer, bleach, milk and petrol in different
  pots) did not convert anything in 600 updates and the oven number stayed 1; the cause was not isolated (more pots than the oven takes, or the petrol). The conversion is not reversed by
  cooling. Not measured: a mixture of water and tainted water in the oven, a campfire or a stove top, how hot the water gets (the pot's heat is not readable through the container), whether
  boiling takes longer for more water.

### Water supply

- **P1 The shut-off day does not show in the fixtures on the server (measured negative).** The world has a water shut-off day set by the sandbox in days
  (`WaterShutModifier`, default 14, minimum -1) with the same arithmetic as the electricity shut-off ([electricity-generators](electricity-generators.md) E1). Eight plumbed
  fixtures (sinks, a toilet, a bath and shower pieces of the stock tile set) around the connected character answered "has water" yes at world ages 10, 119.9, 120.1, 130
  and 1,000 hours with a modifier of 5, and so did their squares; none of them has a fluid container the script could read. So on the dedicated server
  the shut-off is not visible in the fixture's own answer; where the game applies it (the client's interaction code is the likely place) is open, question
  sim.fluids.watershut.002. The effect of the day on a drinkable water source is therefore **not specified**.

## Ranges and edge cases

Share above 1 is 1; negative or 0 is nothing. Drinking with a share of 0 changes nothing (measured); drinking from an empty container was not run. A share
and an amount that leave less than 0.0001 litre: the container is treated as empty (items-containers L8). Statistics are clamped after each drink, so a drink
at thirst 0 changes nothing even though the per-litre value is negative.

## Randomness

None. Rain steps are exact; the 99-or-100 steps per 100 server updates is the server loop, not a random draw.

## Quirks

- Q150: the poison of a drink that holds any tainted water is cut by a quarter even when the rest of the container is not tainted (F5).
- Q151: Iron Gut halves every poison except bleach and removes the poison of tainted water (F5).
- Q152: a full container still takes rain and trades its clean water for tainted water (W3).

## Harness

Cases `tests/sim/cases/fire_power_fluids/` (generator `tests/sim/gen_fire_power_fluids.py`: drink 215, reading 68, grid 101, run as one session with
`tests/oracle/fire_power_fluids/run_cases.sh`). Probes in `tests/oracle/fire_power_fluids/probes/` (`f3_drink` all fluids and shares, `f4_allfluids` 61 fluids at 1 and 0.1
litre, `r1_rain`, `r2_rain`, `f1_drink`). Model `tests/oracle/sim/model_fpf.py`, checker `python3 tests/oracle/sim/check_fpf.py`.

## Answered and open

Answered: share, per-litre effects, no-effect fluids, alcohol and the stomach factor, poison with taint and traits, container readings (the clean-water answer is always false), rain per update, what rain
joins, roofed and carried containers, built collectors, boiling tainted water in an oven. Open (spec/QUESTIONS.md): sim.fluids.watershut.002 (plumbing and the shut-off day: client interaction code) and sim.fluids.pour.001 (pouring onto the ground, filling from a plumbed fixture, the transfer rate per action: shipped client Lua).
