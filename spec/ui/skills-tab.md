# The skills the character window reads: the perk list, the skill objects and the Skills and Info tabs (measured)

Ledger ids: ui.skills.perklist.001, ui.skills.perkobject.001, ui.skills.tab.001, ui.skills.boosts.001          Tier: exact for the rows (every value below is a measurement), by eye plus imgdiff for the pictures
Pinned build: 42.22 (`research-lock.json`)

Measured by the stock client in its own solo world (UI oracle, `tools/oracle/ui_oracle.py`, silenced, scratch profile) with the script
`tests/oracle/ui/skills_tab/skills_body.lua` through `skills_a.lua` (profession Carpenter chosen on the occupation screen, then experience added) and `skills_b.lua`
(no profession, the traits Gardener, Mason and Dextrous chosen), runs `skillsA-20261116T063703Z-e85b60` and `skillsB-20261116T064217Z-7ee626`. The stock rows are
kept in `.local/golden/skills_tab/` (not in the repository). No decompiled source and no shipped Lua behaviour was read: the tabs are the shipped Lua's, and only the
answers the engine gives it were measured (names, values, the tabs' own elements and pictures). Our side runs the same script text
(`crates/apps/client/tests/skills_tab.rs` headless, `tools/parity/client_window/skills_tab.py` in the window, pictures compared by
`tools/parity/client_window/skills_tab_compare.py` with `tools/imgdiff.py`).

## The perk list

SK1. **`PerkFactory.PerkList` holds 42 skills, in the order of `spec/data/perks.tsv`** (Combat, Axe, Blunt, SmallBlunt, LongBlade, SmallBlade, Spear, Maintenance,
Firearm, Aiming, Reloading, Crafting, Woodwork, Carving, Cooking, Electricity, Doctor, Glassmaking, FlintKnapping, Masonry, Blacksmith, Mechanics, Pottery, Tailoring,
MetalWelding, Survivalist, Fishing, PlantScavenging, Tracking, Trapping, PhysicalCategory, Fitness, Strength, Agility, Lightfoot, Nimble, Sprinting, Sneak,
FarmingCategory, Farming, Husbandry, Butchering). It is an ArrayList. A skill of the list and its member of the table `Perks` are one object: `perk:getType() == perk`
and `PerkFactory.getPerk(Perks.X) == Perks.X` are true.

SK2. **The groups.** The skills with no group (`getParent()` answers `Perks.None`) are Combat, Firearm, Crafting, Survivalist, PhysicalCategory, Agility and
FarmingCategory; every other skill answers its group: the melee skills (Axe, Blunt, SmallBlunt, LongBlade, SmallBlade, Spear, Maintenance) Combat; Aiming and Reloading
Firearm; Woodwork, Carving, Cooking, Electricity, Glassmaking, FlintKnapping, Masonry, Blacksmith, Mechanics, Pottery, Tailoring and MetalWelding Crafting; Doctor,
Fishing, PlantScavenging, Tracking and Trapping Survivalist; Fitness, Strength, Lightfoot, Nimble, Sprinting and Sneak PhysicalCategory; Farming, Husbandry and
Butchering FarmingCategory. (Agility has no group and is no group of anything.)

SK3. **The skill object answers** (`getName` is the translation of the key in `spec/data/perks.tsv`; the stock's English names include "Combat - Melee" for Combat,
"Combat - Firearms" for Firearm, "Carpentry" for Woodwork, "Running" for Sprinting, "Survival" for Survivalist, "First Aid" for Doctor):

| Call | Answer |
|---|---|
| `getType()` | the object itself |
| `getId()`, `toString()` | the member name (`Woodwork`) |
| `getName()` | the display name in the language in force; for `Perks.None` its own name |
| `getParent()` | see SK2 |
| `isPassiv()` | true for Fitness and Strength, false for the other 40 |
| `isCustom()` | false |
| `getXp1()` to `getXp10()` | the experience a level costs from the level below: 75, 150, 300, 750, 1500, 3000, 4500, 6000, 7500, 9000 for 40 skills; 1500, 3000, 6000, 9000, 18000, 30000, 60000, 90000, 120000, 150000 for Fitness and Strength |
| `getXpForLevel(n)` | `getXp1()` to `getXp10()` (the n-th) for n from 1 to 10; **-1** for 0 and for 11 |
| `getTotalXpForLevel(n)` | the experience at which level n is reached (75, 225, 525, 1275, 2775, 5775, 10275, 16275, 23775, 32775; Fitness and Strength 1500, 4500, 10500, 19500, 37500, 67500, 127500, 217500, 337500, 487500); **0 for level 0 and the total of level 10 for level 11** |
| `index()` | the number in the game's enumeration: Combat 34, Axe 8, Blunt 7, SmallBlunt 33, LongBlade 32, SmallBlade 31, Spear 29, Maintenance 30, Firearm 21, Aiming 14, Reloading 15, Crafting 4, Woodwork 13, Carving 41, Cooking 2, Electricity 24, Doctor 23, Glassmaking 43, FlintKnapping 38, Masonry 39, Blacksmith 25, Mechanics 28, Pottery 40, Tailoring 35, MetalWelding 26, Survivalist 17, Fishing 18, PlantScavenging 22, Tracking 36, Trapping 19, PhysicalCategory 45, Fitness 5, Strength 6, Agility 1, Lightfoot 9, Nimble 10, Sprinting 11, Sneak 12, FarmingCategory 44, Farming 16, Husbandry 37, Butchering 42 |
| `PerkFactory.getPerkName(perk)` | the same text as `getName()` |
| `PerkFactory.getPerkFromName(text)` | the skill whose **display name** is the text (`Axe` finds Axe; `Combat` and `Woodwork` find nothing, `Carpentry` finds Woodwork) |

SK4. **The table `Perks`** also holds `None` (0), `Melee` (3), `Passiv` (20), `Melting` (27) and `MAX` (46), which are no skill of the list; `Perks.getMaxIndex()`
answers 46, `Perks.fromIndex(3)` answers `Melee`, `Perks.fromIndex(20)` answers `Passiv`, `Perks.FromString(name)` finds a member by name. `Perks.None:getName()` and
`Perks.None:getParent()` answer `None`. (The number of `Melting`, 27, is the one number left over by the others: no probe asked for it.)

## What the character gives the tabs

SK5. **Level, experience, boost** of every skill, read with `getPerkLevel`, `getXp():getXP`, `getXp():getPerkBoost` after the description of the Carpenter (occupation
screen, nothing else): Woodwork boost 3, level 4, experience 1275; SmallBlunt, Maintenance, Carving, Masonry boost 1, level 1, experience 75; Fitness and Strength boost 3,
level 5, experience 37500; every other skill boost 0, level 0, experience 0. `getMultiplier` answers 0 for every skill. The traits Gardener, Mason and Dextrous with no
occupation: Farming boost 1, level 1, experience 75; Masonry boost 2, level 2, experience 225; Fitness and Strength boost 3, level 5, experience 37500; the rest 0.

SK6. **The description's boost map** (`getDescriptor():getXPBoostMap()`, a HashMap from skill to level) holds the boosts of SK5 that are not zero:
Carpenter {Woodwork=3, SmallBlunt=1, Maintenance=1, Fitness=3, Carving=1, Masonry=1, Strength=3}; the three traits {Fitness=3, Farming=1, Strength=3, Masonry=2}.
Adding 700 experience to Woodwork with `AddXP(perk, 700, false, false, false)` gives 1975 (level stays 4), 100 to Cooking gives level 1, 80 to Aiming level 1
(experience 80).

## The tabs

SK7. **Skills tab.** The tab is the shipped panel (class of the first element `ISCharacterInfo`); the window it sits in is at x 300, y 0 for the page (the Info tab's window
is at x 300, y 100), 289 wide and **839 high** (taller than the 720 pixel screen). Its elements: the panel at (0, 22), 289 by 800; a scroll bar at (273, 0), 17 by 800; one
button (22 by 22, at x 11) for each of the seven groups with a skill under it, the groups listed alphabetically by display name (Combat - Firearms, Combat - Melee, Crafting,
Farming, then the others), and below each group's button one `ISSkillProgressBar` (120 by 11, at x 146) per skill of that group at 22 pixel spacing, the first at y 47.5. The
picture: the group names in white bold, the skills in grey with a ten-box bar each, a boosted skill's name in white, the skill with the highest boost (Carpentry for the
Carpenter) in yellow, the gained levels as filled yellow boxes. The stock's page background covers the grey line (102 of 255) the tab bar draws at the row where the bar ends; ours showed it (`ui.skills.tab.line.001`). Counts: 30 bars and 7 group buttons in the stock's tab (the Carpenter's list; the page is scrolled by its own scroll bar, which stops 233 pixels up: `getYScroll` -233 after a request for -330); the skills with no group
(Agility) have no row.

SK8. **Info tab.** The first element is `ISCharacterScreen` (at (0, 22), 335 high); its width differs from run to run (343 to 376 in the stock's runs, with the name, sex and hair pinned too: `ui.skills.info.width.001`)
and the profession's icon sits 74 pixels from its right edge. Children: the profession icon (64 by 64, y 11), the character's avatar (128 by 256 at (13, 13)), the hair
Change button (70 by 22, at x width-116, y 92), for a character with a beard row the beard Change button (y 124, disabled with a tooltip while there is no beard) and the
"Discovered Recipes and Media" button (167 by 22). The character's name, sex, hair and the carried weight are random draws and are not compared.

## Not measured

SK9. `getXp():getTotalXp()` answers 0 in both runs (before and after experience was added with the multipliers off); its rule is open
(`spec/QUESTIONS.md`, ui.skills.totalxp.001).
