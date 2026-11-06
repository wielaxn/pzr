# Crafting: what the craft executor does when a recipe is performed, and what adding an ingredient does to an evolved dish

Ledger ids: sim.crafting.run.001, sim.crafting.build.001, sim.crafting.evolved.run.001 (covers gameplay.cooking.evolved.001, except the open parts)
Tier: exact for consumption, outputs, lists, skill and time rules and the evolved arithmetic below; the rolls inside chance outputs are statistical and
were not exercised
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/crafting.md". How the cases are run: [oracle-capabilities](oracle-capabilities.md). Recipe
data: [craft-recipes](../data/craft-recipes.md); evolved recipe data: [evolved-recipes](../data/evolved-recipes.md); items:
[items-containers](items-containers.md); experience: [body-skills](body-skills.md).

Written oracle first (spec writer, Track C). Every rule below is a measurement on the stock dedicated server: a sample of recipes was performed
and the model `tests/oracle/sim/model_crafting.py` was checked against the golden runs by `tests/oracle/sim/check_crafting.py`. The decompiled
source was not read. The exact calls the probes make are in the probe scripts under `tests/oracle/crafting/probes/` (our own harness code), not
in this spec. Rules marked "open" are measured facts without a rule behind them; "not measured" is said where it applies. The compatibility rule
applies: nothing here depends on a rule that only vanilla data could satisfy.

## Behaviour

Performing a craft recipe has two halves from the point of view of a script. The **executor** is an object made for a character, a list of
containers and a recipe. It decides which items of the containers stand for each input, performs the recipe, and reports four lists: the items
consumed, the tools kept, the items destroyed, and the items created. For a real player it also awards the recipe's experience. A second
step, run by the shipped crafting action after the creation function, removes what was consumed and wears the tools and drainable items. The
shipped action puts the created items into the character's inventory (or drops them). A buildable (an entity recipe such as a wall or a furnace)
goes through the same executor; it has no outputs, and the world object is made by shipped Lua.

Adding an ingredient to an evolved dish moves the ingredient's food values into the dish in proportion to the share of the ingredient that was
used, or, for a spice, records the spice. When the recipe's result is another item type the call returns that new item and the old base is left
as it was.

## Inputs

- The recipe (craft recipe or buildable) as the script manager holds it (craft-recipes); the character; the containers searched (the
  character's inventory in the measurements); the items in them; the character's skill levels.
- For evolved dishes: the recipe, the base item (its cooked, burnt, rotten or frozen state), the ingredient item and its state, the character.
  The number of uses an ingredient adds comes from the item's `EvolvedRecipe` entry (evolved-recipes L1 to L3).

## Outputs

- Four lists from the executor: consumed, kept, destroyed, created (R4 to R8); the experience of a real player (R10).
- The character's inventory and the items' own values (condition, uses) after the used-items step (R6).
- For evolved dishes: the changed food values of the base, or a new item (E1 to E8).

## Rules: the executor

Measured on 178 recipes (138 craft recipes, 23 categories x 6, chosen by evenly spaced names, and 40 buildables): run `craft_b2`
(`20261105T093451Z-4f1b5d`) and the follow-up run `craft_f2` (`20261105T095901Z-2c4108`, the same 178 with skill levels set), selection
`tests/sim/cases/crafting/sample_recipes.tsv` (generator `tests/sim/gen_crafting.py`). The runner gives a fresh script-made player one stock item for
each item input (the first candidate the executor accepts, as many as the amount), learns the recipe when it must be learned, and performs it.
Rules K1 to K8 and S1 to S2, T1, X1 of the checker are the numbers quoted.

- **R1 How a script drives it.** Make an executor for the character; give it the containers as a list; set the recipe; ask it to match the
  inputs; ask it to perform (it answers true or false); read the consumed, kept and destroyed lists from its recipe data and the created list
  through a call that fills a list the script supplies; then call the creation step and the used-items step of the recipe data. Recipes are found
  by their short name in the script manager, craft recipes and buildables alike (178 of 178). Probes p1 to p8.
- **R2 The executor sees only the items that were in the containers when it matched the inputs.** With the items added after the recipe was set,
  0 of 178 recipes had a satisfied input; an executor made after the items were in place satisfied 161 of 178 (the other 17 were not
  satisfied by the stock items the runner chose). Make the executor after the items are in place (runs `craft_b1`, `craft_b2`).
- **R3 When the executor performs.** It performs a recipe exactly when every item input is matched and the character has every required skill
  level. At exactly the required levels all 92 of the 92 skill-requiring recipes with matched inputs (67 craft recipes, 25 buildables) were
  performed; with the first required skill one level lower, 0 of 92 were (S1: 253 of 253 cases agree, together with 69 recipes without any
  requirement, all performed). A world, a workbench, a square or the check of R4 are not needed: the 88 recipes for which the check of R4
  answered false were all performed.
- **R4 The check "can this recipe be performed now".** It is a different test from R3 and is true exactly for hand crafts (recipes marked as
  made in the hands) and buildables, false for recipes that need a workbench object (a forge, furnace, kiln, drying rack, quern, press) and for
  recipes that can be done on any surface (S2: 161 of 161 recipes with matched inputs; 73 true, 88 false). The executor's own answer does not
  stop it from performing. A caller that wants the game's rule "needs a bench" must use this check; an engine that refused to perform on it would
  differ from the oracle for those 88.
- **R5 The lists.** After a true perform the **consumed** list holds one entry per consumed whole item or per unit of an input amount (an input
  `item 4 [Base.Log]` gives four entries), the **kept** list one entry per tool input (`mode:keep`), the **destroyed** list the items of
  `mode:destroy` inputs, and the created list the outputs: every direct item output line with its amount, and for a mapper output the item the
  mapper picks. K1 (kept = tools given, 69 of 69), K2 (consumed = the items given, by type and count, 69 of 69), K3 (destroyed = destroy-mode
  inputs, 69 of 69), K4 (every direct output is created, 69 of 69). A buildable gives an empty created list (15 of 15). Mapper outputs were not
  checked beyond their presence. A tool input is satisfied by one item (K1).
- **R6 The two steps remove items in different places.** The perform step itself removes the **destroyed** items from the inventory (11 of 11
  recipes that have destroy inputs) and no other item (0 of 69 recipes lost another item at that point); it puts the created items nowhere. The
  used-items step removes the consumed whole items: for 106 of the 107 consumed kinds that are not destroyed the inventory loses exactly the
  consumed count, or the item's values drop instead (K5). The one apparent exception, `ReplaceSmallSawBlade`, is the swap of R15: the part it
  consumes comes back as a new item, so the count of that type does not fall (69 of 69 with R15 applied).
- **R7 Used items lose values, not themselves.** Drainables and tools change in place in the same step: `Twine` 5 uses to 3, `Wire` 10 to 5,
  `DuctTape` 4 to 2, `Lighter` 32 to 31 (use of a fire source), a `CeramicCrucible_Iron` 20 to 8 uses (and the empty crucible appears in the
  inventory), `MasonsTrowel` condition 6 to 5, `CrudeWoodenTongs` condition 1 to 0 (tool wear flags `MayDegradeLight` and the like). 17
  recipes of the sample changed such values (field `changed` of run `craft_b2`). The wear amounts per flag were not measured (open).
- **R8 The created items are new objects, not in any inventory.** 51 performed craft recipes created at least one item; 3 created none
  (`scrap_jewellery`, `DrawRandomCard`, `remove_oxygen_tank`: outputs made by the creation function or by a mapper that found no match: open).
- **R9 The creation function.** The creation step ran without error for all 69 performed recipes of the first run. The server loads the shared
  and server Lua only; a recipe whose function lives in a client file would fail (not seen in this sample).
- **R10 Experience.** The perform step awards the recipe's listed experience to a **real player** (the connected player of the oracle's bot):
  `SawLogs` (Woodwork 5) gave Woodwork +1.25, all of it in the perform step (0 after the creation step, 0 after the used-items step). A
  script-made player received none in any of the 69 performed recipes (K6: 69 of 69), among them 14 with a listed award. What makes a player
  "real" for this (being in the world's player list, being connected, being local) is open (QUESTIONS sim.crafting.xp.001).
- **R11 The recipe's own award call** (run for each recipe with an award on the real player, 113 of 113): each listed perk gains
  `award x 0.25` for a player with no profession boost on that skill (X1; the same 1.25 from a direct experience add of 5 with the boost
  switched on, 5 without it; Woodwork at level 0 and at level 5 gave the same). For a script-made player the call changes nothing. The
  multiplier is the experience rule of [body-skills](body-skills.md), not a crafting rule.
- **R12 The recipe's time for a character.** Time is the script time less a whole-number twentieth of it, taken off for every level the
  character's skill is above the recipe's requirement: `time = script - floor(script / 20) x max(0, level - required)` (T1: 14 of 14 recipes x
  11 levels, times 50 to 800, requirements 0 to 8; two earlier points agree: `SawLogs` 230 to 142 at Woodwork 8, `Forge_Spoons` 200 to 100 at
  Blacksmith 10). The skill that counts is the recipe's own skill (in the 14 sampled recipes the award skill, which is also the required skill); with several
  required skills (an armor needing Blacksmith 8 and Tailoring 4) the highest requirement counts and the same sweep of the main skill alone gave
  the same times. For a level-0 character the time is the script time (69 of 69). The requirement of a recipe that lists none is 0.
  The length of the action is in R13.
- **R13 Action duration.** The shipped crafting action, built from a script (with an empty table of manual inputs; passing `false` there wedged
  the first attempt), reports a duration of 1150 for `SawLogs` at skill 0 and 820 at Woodwork 6, which is **5 times the recipe's time for the
  character** (230 and 164 from R12; run `craft_f4`, probe `followup4.lua`). The factor 5 is measured on these two points; the case of a
  character with instant timed actions switched on was not measured. Running the action's own perform step from a script left the inventory
  and experience unchanged because its executor had no inputs: after the action is built, its start call made and `autoPopulateInputs` called on its executor, the action's perform
  call does the whole craft in one step (a log and a saw: the log is consumed, three planks appear in the inventory; the used-items step is part of it; the completion call
  answers true; the experience of a script-made character stays 0; the action's finishing call needs the client's interface tables and errors on the server). Run `r3_cr1`.
- **R14 Recipes that must be learned** (`needToBeLearn`): the runner taught them before performing; whether the executor refuses an unlearned
  recipe was not measured (open).

- **R15 Recipes whose output names an item type that one of their inputs can be** (answers sim.crafting.replace.001). In the recipe data 39 of the
  965 craft recipes have an input and an output that can be the same item type (by direct output or by a mapper's choice); the list is
  `tests/oracle/crafting/replace_shapes.tsv`. Item by item (which objects leave the inventory, which new objects appear, their condition), run
  `craft_replace3` (all 39: 20 could be performed by the generic runner, the other 19 could not be provisioned or need a workbench or heat: the seven
  `Forge_*_Blade` recipes, `Forge_Tongs`, `Forge_Metalworking_Pliers`, `CopyBuildingKey`, `CutBar`, `AssembleShortImplement`, `RechargeFilters`,
  `RefillHurricaneLantern`, `HalveFillet`, `SmeltSmallerIronItem`, `SmeltSmallerSteelItem` and the two refills, which the focused run did measure)
  and the focused run `craft_replace2` (conditions set by hand):
  - **R15a The ordinary case.** For 18 of the 20 performed recipes the objects named by the consumed list disappear (the destroyed ones in the perform
    step, the others in the used-items step; drainables, crucibles and tools used by value stay and change their values, R7), no new object appears in the
    inventory, and the created items are separate new objects (`ScratchTicket`: one of two tickets leaves, a new ticket is created; the two refills
    `InsertPropaneBottleIntoLantern` and `RefillBlowTorch`: the empty lantern or the torch is destroyed, a new full one is created, the gas bottle is
    consumed or, for the tank, kept; `GetLongStick`: the broom leaves). Being named by both lists does not make an item stay: 18 of 18 agree.
  - **R15b The swap (the two blade recipes).** A recipe with a tool input that is destroyed even when broken, a second input of one other item type that
    passes its condition on, and an output of the tool's type, gives the part back. There are two in the data: `ReplaceSmallSawBlade` (small saw, small
    saw blade) and `ReplaceHacksawBlade` (saw, hacksaw blade). The perform step removes the tool (and nothing else, 3 of 3). The used-items step removes
    the consumed part and puts a **new item of the part's type** into the inventory, so the inventory holds the same number of that type afterwards.
    The conditions change places: the created tool has the condition of the part that was consumed, and the part that comes back has the condition of
    the tool that was destroyed (tool 4 and part 7: created tool 7, returned part 4; tool 9 and part 8: created 8, returned 9; both recipes). With two
    parts in the inventory only one is replaced and the other is left alone (3 of 3).
  - Why this looked like "the part stays": the first run counted items by type, and the returned part has the type of the consumed one. The consumed
    list names the part, the inventory loses an object of that type and gains one, and the net count is unchanged (K5 with this rule: 69 of 69).
  - Not measured: the same recipes with a tool that is already destroyed (condition 0), a part with other flags, whether the shipped action puts the
    returned part into the inventory or drops it (it is made in the same place as the used-items step, which is where the inventory gains it), and the
    seven forge recipes that reforge a blade into a blade (they need a heat source).

## Rules: evolved recipes

Measured on all 63 evolved recipes x 5 ingredients (315 single additions to a fresh base item and the same 5 added in order to one dish, run
`craft_b1`, `20261105T093142Z-2e840a`), and in the follow-up run `craft_f2` (10 recipes x 2 ingredients x 9 states, single-factor probes, 14
additions in a row, the facts of every recipe). Selection `tests/sim/cases/crafting/sample_evolved.tsv`. The base is a fresh item of the recipe's
base type (0 days old, uncooked) unless a state is named.

- **E0 Outcome.** Of 315 single additions 309 gave a changed dish or a new item; 229 produced a **new item** of another type (the call returns
  it and the base is unchanged, for example a tortilla and corn give a `BurritoRecipe`), 86 changed the base itself (a pot or bait keeps its type);
  124 + 53 added a food and 105 + 27 a spice. Six additions of the first run left everything unchanged (`BerryGeneric4` to the two fruit salads,
  `MushroomGeneric2` to roasted vegetables and the three stir fries). **Explained (2026-11-06, runs `r6_ev1`, `r6_ev3a`, `r6_ev3b`, `r6_ev4a`; checker section `evolved`, 827 of 827):** in the world of the first run those two
  were the world's *poisonous* wild berry (poison power 5) and mushroom (power 10); each world has exactly one of each (eating E7), drawn when the world is made, so in later worlds `BerryGeneric4` and
  `MushroomGeneric2` were harmless and were accepted. The rule: **a harmless ingredient is always taken** (124 of 124 over 63 recipes; the recipe's list of ingredients only shapes the menu of the interface);
  **an ingredient with poison power above 0 is taken only into a dish that already is the recipe's result item and only if the recipe lists it**, and is refused (dish and ingredient unchanged, the call returns
  nothing) otherwise (124 of 124 pairs: oatmeal takes the poisonous berry, soup, hotdog, burger, pizza and omelette bases take the poisonous mushroom; a bowl, pan or pot that starts a fruit salad, stir-fry, stew or
  pasta refuses it, and so does a dish whose recipe does not list that kind). The player's foraging level (0 to 10) changes nothing (572 of 572 over four worlds). Only the poison power on the ingredient decides (the caterpillars with power 1
  were not tried).
- **E1 Hunger.** The dish's hunger falls by `use / 100` hundredths, where `use` is the ingredient's amount from the item entry, but not by more
  than the ingredient has: the used amount is `min(use, floor(100 x |hunger of the ingredient|))` (131 of 131 fresh additions; with the
  ingredient's own hunger changed to -0.05, -0.1, -0.2 and -0.4 under a use of 10, the dish fell by 0.05, 0.1, 0.1 and 0.1).
- **E2 Nutrition and thirst.** The dish gains the ingredient's calories, carbohydrates, lipids, proteins and thirst change times the share
  `used amount / 100 / |hunger of the ingredient|` (131 of 131 for each of the five values; with ingredient calories 250 and hunger -0.2 under a
  use of 10 the dish gained 125; at hunger -0.4, 62.5; at -0.05, 250). The nutrition and hunger used are those of the fresh ingredient.
- **E3 Weight.** The dish's weight rises by 0.6 times the ingredient's weight, whatever the share (53 of 53 additions that keep the base's type;
  the weight of a new item type is the new type's own).
- **E4 Unhappiness.** A food added to a dish that stays the same item lowers its unhappiness by 5, whatever the ingredient's and the dish's own
  unhappiness (53 of 53 first-run additions; 15 of 15 combinations of ingredient -20 to 30 and dish -10 to 20). A spice lowers it by 2 per use
  (27 of 27: use 1 gives -2, use 2 gives -4, use 4 gives -8, use 10 gives -20; the ingredient's own unhappiness does not matter). When the
  result is a new item type its unhappiness is the new item's own value and the change against the base is not a rule (the earlier spread of
  -25, +5, -15, +15 came from those).
- **E5 Spices.** A spice adds no hunger and no weight and joins the dish's spice list; its calories (and, by the same rule, its nutrition)
  join by the share of E2, with `use` the spice's amount: `Margarine` (use 4, hunger -0.24, calories 3255) gives 542.5, `Lime` (use 10, hunger -0.1,
  calories 17) gives 17, `SageDried` gives 0.02 of 0.1 (27 of 27). An ingredient that is not in the recipe's own list does nothing.
- **E6 State of the dish.** When the dish is a food that can be cooked, burnt or rotten, the hunger it reports is its stored hunger times a factor:
  cooked 1.3, burnt 1/3, rotten (age beyond its limit) 5/11. The added amount is unchanged, so the reported fall of a cooked dish is 1.3
  times larger (32 of 32 same-item cases with E1 to E4; the first-run `Omelette` row: cooked 0.104 against 0.08). A frozen dish and a dish with
  only the rotten flag set (not aged) behave as fresh (24 of 24). Bait and its dish (`AddBaitToChum`) ignore burnt and rotten (10 of 10) and show
  the cooked factor. For a dish that becomes a new item, the new item carries its own values (open: the factor of the inherited state).
- **E7 State of the ingredient.** A cooked ingredient adds the same amounts as a fresh one (its extra reported hunger is not used); a burnt
  or a rotten ingredient adds less, because its hunger is read through its factor: the used amount is `min(use, floor(100 x factor x |raw
  hunger|))`, and the nutrition follows the same share (`Avocado` use 8: burnt 5, rotten 7; cheese powder use 14: burnt 4, rotten 6; 32 of 32). A
  frozen ingredient and one with only the rotten flag behave as fresh.
- **E8 Limits.** The number of ingredients is not limited by the call: in 7 of 10 recipes whose limit is 3 to 10 the dish's extra-item count reached 14 after 14
  additions (the other 3 add spices, which are recorded in the spice list; the limit is enforced where the game offers ingredients, shipped Lua:
  not measured). Minimum water (0.9 on 9 recipes) was not exercised.
- **E9 Chains.** Five ingredients added one after the other to one dish: the first addition equals the single addition (16 of 16 recipes that
  change the base itself) and every later addition lowers hunger by the same step as the single addition (64 of 64 steps); the dish's
  extra-item list grows by one entry per accepted addition.

## Rules: tool wear, drainable inputs and repairing (items wave, 2026-11-06)

Measured on the stock server with scripts that perform a recipe or a repair many times; checker `tests/oracle/sim/check_items_wave.py` (sections wear, fixing, fixgain), model
`tests/oracle/sim/model_items_wave.py`. Runs: `r2_craft` (cw1, fx1), `r3_cw` (cw2), `r3_fx2` (fx2) under `.local/golden/sim/`.

### Tool wear (answers sim.crafting.wear.001)

- **U1 Chance.** A tool input marked `MayDegradeVeryLight`, `MayDegradeLight`, `MayDegrade` or `MayDegradeHeavy` loses one point of condition in a craft with the chance
  `1 / (L x m + M)`, where `L` is the tool's `ConditionLowerChanceOneIn`, `m` is 6, 3, 2 and 1 for the four flags in that order, and `M` is the crafter's Maintenance level
  (0 to 10). At level 0 the chances are one sixth, one third, one half and 1 of `1/L`; each Maintenance level adds one to the divisor. The tool's current condition does not matter (a
  tool at half condition wore as often as a new one, 4 pairs). A craft takes at most one point from one tool. Measured: 47 series of 300 to 1,500 crafts (11 tools, 12
  recipes, all four flags, `L` from 1 to 30, Maintenance 0, 3, 6 and 10), every count within 5 sigma of the model. Tools with a head condition (the hammers) lose the point from the head, not
  from the condition, in the one series per tool that showed a hit (not confirmed). Tool inputs without a flag did not wear (cw1: 2 recipes). Not measured: a tool at condition 1 (whether it
  breaks), the crafter's skill in the recipe's own skill, several flagged tools in one recipe.
- **U2 Drainable inputs.** An item input of amount `N` that a drainable item satisfies takes `N` uses in total (a use is the item's `UseDelta`): two uses off a roll of tape of 4, five off
  a wire of 10, one off a lighter of 32 (an input with a fire-starting tag). The uses come from the matching items one after another, and an item left with no uses is removed (400 units of
  thread took twenty reels of twenty uses). With the flag `ItemCount` the amount counts whole items (ten cigarette packs of twenty cigarettes each are all consumed); in mode `destroy` the
  whole item goes whatever it still held (a spray can with 10 uses), in mode `keep` the item stays untouched. Measured over the 130 performed recipes with a drainable input: 99 of the 101 recipes in the default mode take exactly `N`
  uses; the other two are the `ItemCount` recipe and a recipe whose input names an alternative with its own amount (`25:Base.Thread_Sinew`, data), which the runner did not match.

### Repairing with a fixer (answers sim.crafting.fixing.run.001)

A fixing (data: [fixing](../data/fixing.md)) names the items it repairs, its fixers in order (each with the skills that make the repair better), an optional global item and a
condition modifier `c`. The game's repair has two numbers a script can read before it repairs and one action.

- **X1 Chance of failure** (percent) for a fixer whose skills are `s_i` at the levels `r_i` required, a character at levels `l_i`, and an item repaired `n` times before:
  `clamp(5 + 30 x sum(r_i - l_i for shortages) - 5 x sum(l_i - r_i for surpluses) + 2 n, 0, 100)`. Every skill in the fixer's list counts, so a fixer needing two skills adds the
  shortages of both. The item's condition and the fixer's place in the list do not matter. 2,520 of 2,520 reads agree (29 fixings, 68 fixers, levels 0, 2, 5, 8, 10, `n` 0, 1, 2, 4).
- **X2 Share repaired** (percent of the condition missing): `clamp(c x (g + b_p / (n + 1)), 0, 100)` where `g` is the sum over the fixer's skills of `15 x (l_i - r_i)` for a
  shortage and `min(25, 5 x (l_i - r_i))` for a surplus, and `b_p` is 50, 20 and 10 for the fixer in place 0, 1 and 2 of the fixing's list (a value below 0 counts as 0). 2,520 of 2,520
  reads agree. A fixer later in the list repairs less and a repeated repair repairs less (share 50 percent, then 25, 16.7, 12.5, 10 at the requirement).
- **X3 The repair.** The action fails with the chance of X1. On success the item gains `max(1, round(share / 100 x (maximum condition - condition)))` points of condition (round half up, not
  past the maximum) and its times-repaired counter rises by one; on failure it loses one point of condition (none at 0) and the counter does not change. It returns the item. The action
  takes the fixer's number of uses of the fixer item and the global item's number of uses from the character's inventory (a sheet of metal and two uses of a blowtorch); a separate use
  call takes one more fixer item. Measured: 91 series of 25 to 200 repairs over conditions 0 to 95 of 10 and 100 (success gain and count 91 of 91, failure rate 91 of 91), 36 series
  at levels 0, 5 and 10 (rate 36 of 36, gain 28 of 28). The experience of a repair is awarded by the shipped timed action (a script-made character received none).

## Rules: resource kinds, inherited state, wild foods (items wave, 2026-11-06)

- **K9 Resource kinds in the recipes of this build (answers sim.crafting.fluids.001).** A census of all 965 craft recipes through the script manager (run `r3_cr1`) found only item inputs
  (3,348) and item outputs (984): **no fluid or energy line exists in any craft recipe or buildable of build 42.22** (the earlier runner skipped fluid inputs that are not in the data), and no output
  has a chance below 1. The only variable amounts are 33 input lines and 33 output lines of the drying recipes (`item variable[1:20] [Base.X] flags[ItemCount] mode:destroy` with `item variable[1:20] Base.XDried`):
  the amount is chosen at craft time, between 1 and 20. Flags that copy state from an input to the output: condition (87 inputs), food age (46), colour (33), favourite (54), food values (17), cooked
  (11), uses (9), sharpness (14), freezing time (3), head condition (3). The mappers (218 inputs, 227 outputs) pick the item by the input; see R5 for their presence in the created list.
- **K10 State of an evolved dish that becomes a new item (answers part of sim.crafting.evolved.state.001; run `r4_ev2`, 47 pairs x 8 states).** When the addition makes a new item type, the new item
  is **not cooked, not burnt and not frozen** whatever the base was (cooked, burnt, frozen and cooked-rotten bases: 0 of 188 inherited), and its age is the base's age times the ratio of the
  new item's rotten age to the base's (Burger to the burger recipe item: rotten ages 6 and 5, ages 2.5, 3.1 and 7 became 2.08, 2.58 and 5.83; equal rotten ages leave the age as it
  was: burrito, cake, cone; a rotten base stays rotten). A base that cannot rot (hot drinks, fruit salads: rotten age 1,000,000,000) gives age 0. The minimum water, the limit on ingredients and the usable-ingredient query are K12.
- **K11 State a craft recipe passes from an input to its outputs (answers sim.crafting.fluids.001; run `r6_ev1`, 199 recipes of the 311 that carry an inherit flag or a variable amount, performed with each input
  in a set state; checker section `inherit`, 78 of 78 comparisons).** An input line with a flag passes the named part of its state to the new items; without the flag the new item starts fresh (full
  condition, age 0, not cooked). The flags measured:
  - *Condition*: the output keeps the same **share** of its own maximum, rounded down (3 of 5 into an item with maximum 7 gives 4; 2 of 5 into maximum 3 gives 1; 1 of 3 into maximum 5 gives 1; equal maxima keep the number: 17 of 17).
    Several outputs of one recipe each take it (the two stick halves of a sawn stick), and an output that has no condition flag is full.
  - *Cooked* (the food flag or the cooked flag): the new foods have the input's cooked state (14 of 14); the age flag alone does **not** pass it (14 of 14 uncooked, also from cooked input).
  - *Food age* (the age flag or the food flag): the new food's age is the input's age times the ratio of the two items' fresh ages (`DaysFresh`): ham sliced (fresh 5 to 3) 3.5 becomes 2.1; roe in a jar (14 to 30) 5.5 becomes 11.79;
    a fried onion ring (14 to 4) 1.57; equal fresh ages keep the age (26 of 26). This differs from the evolved-dish rule of K10, which scales by the rotten ages. With two flagged inputs (a hot dog: bun and sausage) the result is not the first input's scaled
    age (3.5 from 2.5 and 3.5) and is not modelled. A pizza (15 cheese, 15 sauce, flagged) starts at age 8e-8, not at an input's age.
  - *Uses* (drainable inputs): the share of uses left carries over, whatever the two maxima (a lighter with 10 of 20 uses becomes a battery with 71 of 142; a candle 166 of 333 stays 166 of 333; a propane lantern 71 of 142
    becomes a refill bottle with 50,000 of 100,000; 7 of 7). Rounding of other shares was not measured (all seven were halves).
  - *Sharpness*: the sharpness of the input is the new item's (a crude knife 0.5, a small knife 0.4, 3 of 3); an axe with 0.46 gave an axe head 0.4, so the item's own maximum may cap it.
  - *Head condition*: the head condition of a tool becomes the condition of the head that comes off it, as a share of the head's own maximum (a hammer with head 5 gives a head with condition 5 of 10; an old axe with head 6 gives
    6 of 15; a spear with head 5 gives its knife 4 of 8). Three cases: the exact rule for other maxima is open.
  - *Variable amounts* (the drying recipes): with 3, 7, 20 or 25 pieces on hand the executor created 20 outputs every time, whatever the number on hand (what stays in the inventory afterwards depends on the line's mode and was not tied to a rule); the amount a player chooses is
    set by the interface, which the executor alone does not do, so the choice itself is not measured (open).
  Not measured: colour, favourite, model variation, name, equipped and ammunition inheritance (single recipes each).
- **K12 Minimum water and the limit on ingredients (answers the rest of sim.crafting.evolved.state.001; runs `r6_ev5`, `r6_ev6`, checker section `evolved`).** The recipes of the soups, stews and hot drinks (20 of the 63)
  name a *minimum water* (0.9 for pots and buckets, 1.0 for cups) and every recipe a *maximum number of ingredients* (2 to 6 in the cases). Neither is enforced by the addition: adding a harmless ingredient to a pot with
  no water at all was accepted (14 of 14 recipes) and 9 ingredients were added in turn where the limit is 6 and 7 where it is 4 (14 of 14). The two numbers are for the interface, which asks
  the query below before it offers an ingredient. The minimum-water query answers yes when the base has a fluid container, every fluid inside is a water kind (Water, Tainted Water, Carbonated Water; one drop of beer
  or any other fluid says no) and the amount inside is at least `minimum x capacity` (a pot of capacity 1.5 and minimum 0.9: 1.34 no, 1.35 yes; a bucket of 10: 8.9 no, 9 yes; a cup of 0.2 and minimum 1: 0.19 no, 0.2 yes);
  with a minimum of 0 an empty container says yes. A base without a fluid container says no (164 of 164). Measured with Water, Tainted Water, Carbonated Water, Beer and mixes of them. Two spice
  additions (pepper to a made soup or hotdog) were refused once and then accepted in turn (the first addition to a dish of 0 ingredients; not tied to a rule). Not measured because the query
  that asks whether an ingredient is usable answered no for every call of the script (its third argument was not identified): the sound, the herbal-tea and poison-level fields (they read 0 on made dishes).

## Quirks

No quirk was registered. Candidate, not yet in [fixes](../parity/fixes.md): the executor performs recipes that the "can this recipe be performed
now" check refuses, 88 of 161 (R3, R4); and the first run's six refusals (explained in E0 by the poisonous wild foods of that world).

## Ranges and edge cases

Not measured: variable-amount inputs, fluid and energy inputs (see "Resource kinds" below), chance outputs, multicraft (several crafts at once), a recipe item held in the
hand, manual input selection, frozen or rotten craft inputs, inputs inside bags, a full inventory, the save and load of a half-finished craft,
unlearned recipes, a skill above the requirement for the lists, and the multiplier of experience with professions or traits.

## Randomness

None in the lists measured (every output line had chance 1 in the sample). Chance outputs, which are random in the executor, are statistical and
unmeasured.

## Lua-visible API

Names and signatures are in the probe scripts of `tests/oracle/crafting/probes/` (class D, never in a spec).

## Harness

Selection and generator: `tests/sim/gen_crafting.py`. Runners: `tests/oracle/crafting/run_batch.sh` (first runs), `run_followup.sh` (follow-up).
Model: `tests/oracle/sim/model_crafting.py`. Checker: `python3 tests/oracle/sim/check_crafting.py` (craft K1 to K8, evolved E1 to E4 of the
first run, follow-up S1, S2, T1, X1, W1 to W6, replace shapes R15a to R15g; 0 differ). Runner of R15: `tests/oracle/crafting/run_replace.sh` (probes
`replace_outputs.lua`, `replace_batch.lua`, list `replace_shapes.tsv`).
