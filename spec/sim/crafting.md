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
  and experience unchanged (its executor was not matched first: open, QUESTIONS sim.crafting.duration.001).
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
  `MushroomGeneric2` to roasted vegetables and the three stir fries). **They did not reproduce**: the same pairs were accepted 36 of 36 times in
  12 repeats each (fresh player each time), with cooked and uncooked ingredient and base, after reading every value of the ingredient first, and
  in the first run's order with one player (`craft_f2`, `craft_f3`). The cause of the first run's six refusals is unknown (open, QUESTIONS
  sim.crafting.evolved.refuse.001); treat refusal by an ingredient as unmeasured.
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

## Quirks

No quirk was registered. Candidate, not yet in [fixes](../parity/fixes.md): the executor performs recipes that the "can this recipe be performed
now" check refuses, 88 of 161 (R3, R4); and the first run's six unexplained refusals (E0).

## Ranges and edge cases

Not measured: variable-amount inputs, fluid and energy inputs, chance outputs, multicraft (several crafts at once), a recipe item held in the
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
