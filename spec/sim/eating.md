# Eating: what a bite of food does to a character

Ledger ids: sim.items.eat.001, sim.items.eat.002
Tier: exact (every rule below except the draw of rule E8, which is statistical)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/eating.md". How the cases are run: [oracle-capabilities](oracle-capabilities.md), [scenario-format](scenario-format.md).
Companions: [items-containers](items-containers.md) (the food values by state, F1 to F6, which this spec uses as its inputs), [body-skills](body-skills.md) (what the statistics do
afterwards), [fluids-water](fluids-water.md) (drinking from a fluid container is a different call).

Written oracle only (Track C): the decompiled game and the shipped Lua's behaviour were not opened. Every rule was measured on the stock dedicated server with a character made by a
script (the `Eat` call of the character, `player:Eat(food, share, false)`), the model `tests/oracle/sim/model_items_wave.py` and the checker `tests/oracle/sim/check_items_wave.py`
(sections eat, eatrot, foodsall). Runs `items_wave_ca`, `items_wave_cb`, `items_wave_rot`, `items_wave_rot2` under `.local/golden/sim/`; cases `tests/sim/cases/items/eat_*.jsonl`
(generator `tests/sim/gen_eat.py`: 2,166 base cases over every food of the build at three shares, 260 states, 288 trait mixes, 108 edge cases, 142 statistical cases of rotten food).

## Behaviour

A character eats a share of a food item. The statistics move by the food's own values (the ones of items-containers F2 for its state) times the share that the bite takes; the
nutrition counters grow by the food's calories and nutrients times the same share; a poisonous or spoiled food adds poison, pain or food sickness. The item keeps the rest, or
disappears when nothing worth keeping is left. Nothing about the character (traits, skills, moodles) changes what a bite gives, except that a smoker's smoke differs.

## Inputs

The food item (its state: age, cooked, burnt, the hunger left on it), the share of the item the caller asks for (a number; the interface asks 0.25, 0.5, 0.75 or 1), the character's
statistics and nutrition counters. Item script values: `HungerChange` and the other changes (items-containers F2), `Calories`, `Carbohydrates`, `Lipids`, `Proteins`,
`FatigueChange` (3 foods: coffee drinks, -50 and -15 hundredths), `DangerousUncooked` (81 foods), `PoisonPower` (set on the item; a draw for wild foods, E7), `FoodSicknessChange`
(8 foods), `OnEat` (19 foods).

## Outputs

The character's HUNGER, THIRST, STRESS, ENDURANCE, FATIGUE (0 to 1), BOREDOM, UNHAPPINESS, FOOD_SICKNESS, PAIN, POISON (0 to 100 scales as the interface keeps them) and the four
nutrition counters; the item's remaining values or its removal from the inventory.

## Rules

- **E1 The share a bite takes.** The caller's share is a share of the item's *base* amount (the hunger the script gives, converted as in F2: `HungerChange / 100`), so two bites of 0.25
  and 0.5 take 0.75 of the original and leave a quarter, not three eighths. With `B` the base hunger, `H` the hunger now stored on the item and `f` the caller's share:
  `f <= 0` takes nothing (no value changes, the item stays; 0 and -0.5 measured); otherwise the bite is `f x |B|` of hunger, and when `|H|` less that is **below 0.01** the bite takes the
  whole item; else the share of what is left is `min(1, f x |B| / |H|)`. A food whose hunger is exactly 0 takes `min(1, f)` of itself. Examples: an apple (`B` = -0.16): share 0.93 takes 93
  percent and leaves a rest of -0.0112, share 0.94 takes the whole apple (rest 0.0096); a food of hunger -0.01 is always eaten whole whatever the share (a caterpillar, a herb: 64 of
  64 cases of 32 foods at shares 0.5 and 0.2); an apple whose stored hunger was set to -0.05 is eaten whole by a bite of 0.3 (rest 0.002). The arithmetic is 32-bit (a steak at 0.975 leaves 0.0099999 and goes whole
  where a double-precision test would keep it). Shares above 1 count as 1. 108 edge cases and 2,166 base cases agree.
- **E2 The statistics.** For each of hunger, thirst, stress, boredom, unhappiness and endurance the value after the bite is the value before plus the food's reading for that statistic (the
  state-adjusted getter of F2: a cooked food gives 1.3 times its hunger, a stale one less, ...) times the share of E1 (times what is left of the item if it was eaten from before), clamped
  to 0 and 1 (boredom and unhappiness: 0 and 100). The reading is the one of the food *before* the bite. 260 state cases (cooked, burnt, stale, rotten, frozen, hot, cold, in 17 foods) and
  288 trait cases agree with this rule for all six statistics; nothing else moves (fatigue, sickness, morale, intoxication stay unless E4, E5 or E6 say so).
- **E3 Nutrition.** The counters grow by `share x` the food's calories, lipids, carbohydrates and proteins as it reports them, a **burnt** food counts a fifth of each (an apple: 19
  calories instead of 95; cooked, stale and rotten food count in full). The calorie counter stops at 3,700 (16 cases) and the protein counter at 1,000 (3 cases); lipids and
  carbohydrates never reached a limit in the cases.
- **E4 Fatigue.** A food with a `FatigueChange` adds `share x FatigueChange / 100` to fatigue (coffee: -0.5 for a whole cup, -0.25 for half; chocolate-covered coffee beans -0.05).
- **E5 Poison and pain from poisonous foods.** A food with poison power `p` (read on the item) adds `share x p` to POISON and `share x p / 6` to PAIN. A food that is dangerous when uncooked and
  is neither cooked nor burnt adds a further `15 x share` to POISON (81 foods: raw meat and fish; a burnt steak adds none, a cooked one none). 2,650 comparisons agree. Iron Gut and Weak Stomach
  do not change any of it (8 foods x 2 shares each, including the raw fish).
- **E6 Food sickness.** `share x FoodSicknessChange` is added to FOOD_SICKNESS (tobacco foods have 14 to 28), plus `50 x share` for a wild berry or mushroom whose poison power is above 0 (E7).
- **E7 Wild foods: one poisonous berry and one poisonous mushroom per world.** Of the 13 foods with the wild-food `OnEat` hook (five generic berries, ivy berries, seven generic mushrooms) exactly one berry
  type and one mushroom type carry poison in a given world: the berry has poison power 5 (and a poison detection level of 1), the mushroom power 10 (detection level 2); every other generic berry and mushroom
  and the ivy berries carry 0 (detection level -1). The two types are drawn when the world is made and do not change inside it: 600 of 600 made items per type agreed in the first world (berry 3, mushroom 1), 100 of
  100 in two more (berry 4 with mushroom 2; berry 4 with mushroom 6); so the poisonous types differ between worlds (berry 3, 4, 4 and mushroom 1, 2, 6 in three worlds) and are not a property of the item script. A bite follows E5 and E6 with these values (the
  extra 50 x share of food sickness is for a power above 0). The four caterpillar and millipede foods carry power 1 in the script. A script that needs a poisonous wild food reads the power of a made item
  instead of assuming a type. Runs `r6_ev1`, `r6_ev3a`, `r6_ev3b` (probes `ev1.lua`, `ev3.lua`).
- **E8 Rotten food adds poison by a draw.** A food whose age has passed its rotten age adds `share x |B| x d` to POISON, where `|B|` is the food's base hunger and `d` is 20 (light dose) or 50
  (heavy dose) (apple -0.16: 3.2 or 8.0; bread -0.3: 6 or 15; steak -0.4 cooked: 8 or 20, raw 23 or 35 with the 15 of E5; cheese -0.15: 3 or 7.5; the same with the share of the bite). The
  heavy dose is drawn with the chance `min(1, min(days past the rotten age, 5) / (days to rotten - days fresh))`, where the two ages are the item script's `DaysTotallyRotten` and `DaysFresh`;
  exactly at the rotten age the days count as 1 (apple 0.37 against 0.33 expected, bread 0.30, steak 0.48 against 0.5, banana 0.53, cheese 0.17, egg 0.14). So an apple (window 3 days) is
  certain to give the heavy dose 3 days after rotting, a cheese (window 6) never exceeds 5/6. Whether the food is cooked does not matter. Measured with 6 foods at 13 ages (300 bites each) and 64
  further series (cooked or not, shares 1 and 0.5, ages 0, 0.5, 3 and 20 days past): all 142 series agree at 5 sigma and all 42,600 reads are one of the two doses. A food that is rotten from the start
  (`DaysFresh` and `DaysTotallyRotten` both 0, the rat king, base hunger -1.1) has a window of 0 and always gives the heavy dose: 55 plus 15 for raw, 70 for a whole one (3 of 3 shares).
- **E9 Smoking.** The `OnEat` hook for tobacco foods (6 foods: cigar, cigarettes, pipe tobacco) lowers hunger by 0.03 whatever the share (a whole cigar, half a cigar: 0.47 from 0.5) and, on top of E2
  and E6, a **smoker** (trait `SMOKER`) gets no food sickness and a further 0.1 x share off stress and off unhappiness (a whole cigar: stress 0.3 instead of 0.4, unhappiness 9.9 instead of 10;
  half: 0.4 and 29.95). 18 base cases, 2 smoker cases and 28 non-smoker trait cases agree.
- **E10 What is left.** After a bite that is not the whole item, the item's stored hunger, thirst and the other values fall by the share (`H` x (1 - share); a half apple has hunger -0.08), its calories
  and weight follow F5, its age and state are unchanged. After a whole bite the item is no longer in the inventory. A further bite of an item that was eaten whole sets every statistic of the
  character to not-a-number (2 cases: bites 1 then 1, and 0.94 then 0.5; a quirk of calling the eat function twice on a finished item, not reachable through the interface).
- **E11 Not changed by the character.** None of the traits `IRON_GUT`, `WEAK_STOMACH`, `HEARTY_APPETITE`, `LIGHT_EATER`, `COOK`, `NUTRITIONIST`, `NUTRITIONIST2`, `HERBALIST`, `HIGH_THIRST`,
  `LOW_THIRST`, `RESILIENT`, `PRONE_TO_ILLNESS`, `OBESE` changed any statistic or counter for a bite (9 foods, 2 shares, 16 trait sets, 288 cases): hunger-rate traits act on hunger over time, not
  on a bite.

## Ranges and edge cases

Share 0 or negative: nothing. Share 0.001: calories rise by 0.095 and hunger by 0.00016 (a bite of a thousandth). Statistics clamp after the bite (a bite at hunger 0.05 of a -0.4 food leaves 0).
Fish are made with a random size (the item's hunger is drawn at creation), so their readings differ from the script's and are left out of the checks. Foods with the `Fishing`
creation hook and tobacco hooks are the only foods whose numbers cannot be read from the script alone.

## Randomness

E8 (the dose of rotten food) is drawn at each bite; E7 is drawn once per world. The rest is deterministic.

## Lua-visible API

`IsoGameCharacter:Eat(food, share, useUtensil)`, `getStats():get(CharacterStat.X)`, `getNutrition():getCalories/getLipids/getCarbohydrates/getProteins`, `Food:getHungerChange/getThirstChange/
getStressChange/getBoredomChange/getUnhappyChange/getEnduranceChange/getCalories/getLipids/getCarbohydrates/getProteins/getPoisonPower/getFoodSicknessChange/getHungChange/setHungChange/setCooked/setBurnt/
setAge`, `ItemContainer:AddItem/contains`.

## Harness

`python3 tests/sim/gen_eat.py` writes the case files; `tests/oracle/items_wave/run_cases.sh items_wave_ca tests/sim/cases/items/eat_base.jsonl ...`; checker `python3 tests/oracle/sim/check_items_wave.py eat eatrot
foodsall floor`. Result at the time of writing: eat 48,697 of 48,697 comparisons agree; rotten-poison doses 19,200 of 19,200 (light or heavy); every food of the build in 3 cooking states and 3 or 4 ages 7,740 of 7,740
(only the 20 fish are left out).
