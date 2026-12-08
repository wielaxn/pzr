# Clothing as a system: wearing, protection, wear and tear, warmth, wetness, weight

Ledger ids: sim.clothing.wear.001, sim.clothing.protection.001, sim.clothing.hit.001, sim.clothing.holes.001, sim.clothing.thermal.001, sim.clothing.wet.001,
sim.clothing.weight.001, sim.clothing.speed.001, sim.clothing.zombie.001 (and sim.body.clothing.001, which this spec completes)          Tier: exact (data
rules, wearing, defense values, hole and patch results, node values), statistical (what a zombie wound does and what it costs the clothes)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/clothing.md". Companion of [calendar-climate](calendar-climate.md) (Part 3 gives the thermal nodes and the
clothing formula this spec extends), [items-containers](items-containers.md) (weights, condition), [body-skills](body-skills.md) (moodles, wetness moodle), [injury-medicine](injury-medicine.md) (what a wound does to the part once it gets through; its W5 left the stopping of wounds by clothing open and H1 to H3 here answer it),
[movement-combat](movement-combat.md) (shoe factor, bags, wound speed), [clothing-outfits](../data/clothing-outfits.md) (item files, outfit tables, what a zombie
is dressed in: not repeated here) and [oracle-capabilities](oracle-capabilities.md) (what a script can force: the hit rolls are Java rolls, so the hit rules are
statistical).

Written by a spec writer on Track C, oracle first, research only (no `crates/` edit, nothing committed). No class, method or Lua call names appear in this
file (the exact calls are in the probe scripts under `tests/oracle/clothing/` and in the local goldens); item data keys, sandbox option names and item names are
game data and are written as they appear in the data. No number comes from the shipped Lua or from the decompiled game. Per-item numbers are read from the item
scripts of the install (class A) and are referred to by key name, not copied: the engine reads them at run time.

## Behaviour

A character wears items on **body locations** (114 of them in the stock build); the location of an item is a key of its script. Wearing an item can take off
others that share or exclude its location. Each worn item covers a set of **body parts** (the 17 parts of the body plus the back) and gives them a **defense**
against bites, scratches (and cuts) and bullets, a share of **insulation** and **wind resistance**, and a **water resistance**. When a zombie's attack reaches a
part, an item that can fall off may fall (chance to fall), the wound kind is rolled and then the part's defense is the chance, in percent, that the wound is stopped; a wound that gets through puts a **hole** in the
item (it loses its defense at that part and some of its condition), a wound that is stopped may still damage the item. A **patch** closes a hole. Condition
scales warmth; wetness lowers it. Rain wets the clothes and the skin; time dries the clothes.

## Inputs

Per item (keys of the item script, class A): `BodyLocation`, `BloodLocation` (which parts it covers), `BiteDefense`, `ScratchDefense`, `BulletDefense`,
`NeckProtectionModifier`, `CanHaveHoles` (default true), `ConditionMax` (default 10), `ConditionLowerChanceOneIn` (default 10), `Insulation`, `WindResistance`,
`WaterResistance`, `RunSpeedModifier`, `CombatSpeedModifier`, `DiscomfortModifier`, `ChanceToFall`, `StompPower`, `FabricType` (for patching), `Weight`. Per
character: the worn items with their condition, holes, patches, wetness; the skills (tailoring for patches). Per hit: the body part reached. Per world: rain, air
temperature, the sandbox options `ZombieLore.ZombiesArmorFactor` (stock value 2) and `ZombieLore.ZombiesMaxDefense` (stock 85).

## Outputs

The defense of each part (bite, scratch, bullet), the worn list in layering order, the condition, holes and patches of each item, the wetness of each item and of
the body, the thermal node values, the carried weight, the wounds of a hit and what the hit cost the clothes.

## Rules

Evidence tags: **measured** with the case or sample count; **unconfirmed** where only a belief or one sample; **open** with the QUESTIONS id.

### Wearing (W)

- **W1 Layering order** (measured, 5 items worn out of order, and the group's own list). The 114 body locations have a fixed order, inner to outer: bandage,
  wound, belt, belly button, make-up, masks, underwear (six), hat, full hat, ears, nose, singlet, T-shirt, short-sleeve shirt, wrist, shirt, arms, neck, necklace,
  fingers, hands, socks, legs, shoes, codpiece, shorts, trousers, skirts, dresses, forearm, long skirt, long dress, costume, shoulder pad, gorget, jersey, sweater,
  jackets (five), suits, boiler suit, knee, calf and thigh guards, shoulder pads, elbow guards, full top, bathrobe, belts and holsters, torso extras, cuirass,
  tail, full robe, back, eyes, scarf, zombie-damage overlay. The worn list is kept in this order, not in the order of wearing (shoes, T-shirt, trousers, hat,
  jacket worn in that order read T-shirt, shoes, trousers, jacket). The order is data of the game (the body location definitions that the shipped Lua
  builds); the engine reads it from there.
- **W2 Wearing never fails; the later item wins** (measured: one item for each of 104 locations that have a clothing item, all 10,712 ordered pairs of distinct
  locations, 0 differ from the group's own exclusion table which was read in the same run). Wearing an item at location B (a) removes the item worn at B, and (b) removes
  every worn item whose location is exclusive with B. Of the 10,712 ordered pairs, 10,090 keep both items, 622 (311 pairs, both orders alike: the relation is
  symmetric) remove the earlier one; no pair refuses the new item and no pair removes both. Examples: a jacket excludes the other four jacket locations, bathrobe, suits,
  boiler suit, full top, shoulder pads and torso extras; a hat-jacket (hooded) location excludes the hat, full hat, cuirass, SCBA, vests and every jacket; trousers
  exclude skirts, dresses, shorts, trousers-skinny and the suits; the T-shirt and the shoes exclude nothing. Of the pairs 166 (ordered) are also marked "hides the
  other's model" (a drawing rule, not tested for values: the hidden item still counts for every rule here).
- **W3 Two items of one location** (measured, two padded jackets): the second replaces the first, the first is no longer worn (worn count 1).
- **W4 Edges** (measured): an item removed from the carrier's inventory while worn stays worn (worn count 1, still reported worn); wearing does not need the item
  to be in the inventory beforehand; a worn item may be in a hand at the same time (a jacket worn and in the main hand), and an item held then worn stays held.
- **W5 Hands** (measured, 17 steps): the engine's hand slots take what they are given. A two-handed weapon (axe, bat) in the main hand and a knife in the other hand
  stay together; the same item can be in both hands; clearing one hand leaves the other; a bag can be set as the back item (it then shows in the worn list with no
  location). The two-handed rule (a two-handed weapon takes both hands) is therefore not enforced here: it belongs to the equip action of the shipped Lua, which
  runs unmodified. Weapons carry a two-handed flag (axe and bat true, kitchen knife false).

### Protection per part (D)

- **D1 Defense of an item at a part** (measured: 1,395 clothing items worn alone, 3 kinds x 18 parts = 75,330 readings; 234 case runs; 0 differ). The item's own
  defense at a part it covers is its script value: `BiteDefense` for bites, `ScratchDefense` for scratches and cuts, `BulletDefense` for bullets (0 when the key is
  absent). At the neck the value is multiplied by `NeckProtectionModifier` (default 1; 61 items have 0.5, one 0.3). A part the item does not cover reads 0.
  Reported values are percents, 0 to 100.
- **D2 Covered parts** (measured on all 1,395 clothing items, 0 differ). An item covers the union of the parts of the words in its `BloodLocation` key (words
  separated by `;`). The words the clothing items use and the parts each covers (the back counts as an eighteenth part, number 17; the hands, feet and
  head are parts of the body):

  | Word | Parts |
  |---|---|
  | Head, FullHelmet | Head |
  | Neck | Neck |
  | UpperBody | Torso_Upper |
  | JumperNoSleeves, ShirtNoSleeves | Torso_Upper, Torso_Lower, Back |
  | Shirt | those three and both upper arms |
  | Jumper, ShirtLongSleeves | those three, both upper arms and both forearms |
  | Jacket | Jumper and the neck |
  | LongJacket | Jacket and the groin and both upper legs |
  | Apron | both torsos and both upper legs |
  | Trousers | groin, both upper and both lower legs |
  | ShortsShort | groin and both upper legs |
  | Groin | Groin |
  | Shoes | both feet |
  | Hands | both hands |
  | UpperArms | both upper arms |
  | Bag | Back |
  | Hand_L, Hand_R, ForeArm_L, ForeArm_R, UpperArm_L, UpperArm_R, UpperLeg_L, UpperLeg_R, LowerLeg_L, LowerLeg_R | that part only |
  | LowerLegs | both lower legs |

  531 clothing items have no `BloodLocation` (glasses, jewellery, caps without cover) and cover nothing, so they protect nothing.
- **D3 Layers add** (measured: 378 pairs of 28 items, 3 kinds x 18 parts, 1,005 differing-layer part readings; 117 case runs). The defense of a part is the sum of
  the defenses of the worn items over it, at most 100.
- **D4 Condition** (measured: 4 items at every condition from the maximum to 0, 177 readings; 59 case runs; every clothing item at half and at zero condition).
  An item above condition 0 gives its full defense whatever its condition; an item at condition 0 (broken) gives none. The condition as a share of the
  maximum (0 to 100) is the current-condition reading used by warmth (I1).
- **D5 A hole** (a zombie made by an outfit gets random holes when it is made: weapon-melee WM8a) at a part removes that item's defense at that part only (measured, 18 parts, 144 case runs). A patch at a part gives that part a defense of its
  own instead (D6). Holes exist only on items that can have them (`CanHaveHoles` not false) and only at parts they cover.
- **D6 Patches** (measured: three fabrics, 4 case-run families). A patch on a part gives bite and scratch defense by fabric: cotton strips (Ripped Sheets)
  0 and 1, Denim Strips 1 and 1, Leather Strips 1 and 2. The numbers above are the level-0 values. With the wearer's tailoring level L the patch gives, for each kind, `max(base, floor(multiplier x L))`: bite
  (base, multiplier) cotton (0, 0), denim (1, 0.5), leather (1, 1); scratch cotton (1, 0.5), denim (1, 1), leather (2, 2) (measured at levels 0, 3, 6 and 10: 12 of 12;
  the other levels are not measured). Examples at level 10: cotton 0 and 5, denim 5 and 10, leather 10 and 20.
- **D7 Patching a hole** (measured: 18 case runs, 12 level runs, a sequence): a patch over a hole closes it (the hole count falls by one), gives the item condition
  back (the hole's loss less 2, at least 1: a padded jacket 9 to 10, a T-shirt 8 to 9, boots with 15 lost give 13 back; measured on 864 items, 0 differ), and the part is then protected by the patch **alone**: the item's own defense at that part
  does not come back (a padded jacket with 10 and 20 reads 0 and 1 after a cotton patch at level 0). A patch on a part that has no hole is recorded as well and **adds**
  to the item's own defense (padded jacket 10 and 20 plus a level 10 leather patch 10 and 20 reads 20 and 40); a patch on a part the garment does not cover is recorded
  and protects nothing (trousers patched at the torso); a second patch on a part that has one is not recorded; a new hole at a patched part removes the patch. The
  items for patches (Ripped Sheets, Denim Strips, Leather Strips) and the skill are chosen by the shipped Lua's tailoring action, not by the engine.

### What a zombie wound does (H, C)

A wound is made at a given body part; the part is chosen by the attacker's animation (not measured here). Rolls are Java rolls (oracle-capabilities O2), so every
rule below is a distribution (tier statistical, 5 sigma tests).

- **H1 Wound kind of an unblocked wound** (measured: 17 parts x 1,000 wounds on a naked body, 17,000 in all). A wound is a bite with
  probability 0.386, a cut (laceration) 0.424 or a scratch 0.190 (pooled standard error 0.004 each). The shares do not depend on the part (17 parts, no
  difference at 5 sigma). Every wound on a naked part is made (0 of 17,000 blocked).
- **H2 Block** (measured: 31 item-part cells of 2,000 to 4,000 wounds, 128 outcome rates inside 5 sigma, for items that cannot fall; F1 adds the fall).
  After the kind is rolled, the part's defense of the kind's own type is the probability, in percent, that the wound is stopped: a bite uses the bite defense, a
  cut and a scratch use the scratch defense. So the chance of an injury of kind k at a part is `share(k) x (1 - defense(k) / 100)`, and the chance of no injury is
  the rest. The neck modifier of D1 is already in the defense. Examples at 4,000 wounds each: a padded jacket (10 and 20) on the torso blocks 16.6 percent, a hockey
  helmet (70 and 80) on the head 75.9 percent, thigh protection (80 and 90) 86.2 percent, a neck guard (100 and 100) 100 percent.
- **C1 Condition lost to one hole** (measured: 864 items that report it, 0 differ). `max(1, floor(ConditionMax / number of covered parts))`; examples: a
  jacket covering 9 parts at maximum 10 loses 1; boots covering 2 parts at 30 lose 15; a neck guard covering 1 part at 10 loses 10; a T-shirt loses 2.
- **C2 A hole call** at a part (used by every wound that gets through, and by blocked wounds with the chance of C3): if the item covers the part, can have holes
  and has no hole there yet, it gets the hole and loses the condition of C1 (the item is then less warm, I1, because its condition fell). It returns true when a
  hole was made. A hole call on an uncovered part or an item that cannot have holes makes none.
- **C3 Wear caused by a wound** (measured: 15 items, 60,000 hole calls and 31 item-part cells of 2,000 to 4,000 wounds). A wound that gets through always makes a hole in the
  item (every item that can have holes: 100 percent of 55 cell outcomes). A **blocked** wound makes a hole with probability `1 - 0.65 x d / 100`, where d is the defense (the
  type's, as in H2) that stopped it: 20 of 20 hole-call cells and 20 of 20 blocked-wound cells inside 5 sigma (d = 100 still leaves 35 percent; d = 0 leaves 100).
- **C4 Items that cannot have holes** lose one condition instead, with chance `1 / ConditionLowerChanceOneIn` when a wound gets through (36 of 36 cells, masks that fall included) and `(1 - 0.65 d / 100) / ConditionLowerChanceOneIn` when it is blocked (14 of 14, and 8 of 8 hole-call cells).
- **H3 Several layers**: not measured with more than one item at the hit part (the wear was measured one item at a time). Open: sim.clothing.layerwear.001.
- **F1 Chance to fall** (measured: the value swept 0 to 100 on the hockey helmet at the head, 3 defense settings, 5 other items at 8 parts, 100,000 wounds; the two gas
  masks and the hand-set cells agree at 5 sigma). Before the block roll of a wound, an item whose `ChanceToFall` is above 0 falls off the body with a chance of
  `ChanceToFall` percent, plus 40 percent when the wound is at the head or the neck (at most 100). The fallen item is no longer worn, is no longer in the inventory, lies on the
  floor, takes no hole and no wear, and protects nothing against that wound, which is made (a wound through a fallen item is always a wound). If it does not fall, H2 applies as
  written. So the chance that an item stops a wound of a kind with defense d is `(1 - fall) x d / 100`. Examples: a hockey helmet (70 and 80) with the value set to 5 stops 41
  percent of head wounds instead of 76, with 20 stops 30, from 60 up none; a jacket on the torso with the value 20 stops 80 percent as much as without; the gas mask (value 5)
  falls in 45 percent of head wounds and the improvised gas mask (value 20) in 60 percent. The 40 percent bonus was seen at the head and the neck, not at the hands, torso or
  feet (value 5 and 20, one item each); other parts were not measured. A value of 0 (the data's explicit 0 of the football helmet, or none) never falls. 224 clothing items
  carry a value above 0 (many caps and glasses that cover nothing); 30 of them also protect (gas masks and respirators, head sacks, army and SWAT hats, bandana masks, Halloween masks, goggles),
  and only the two gas masks with a filter were measured as wearers. This explains the "gas mask exception" of the first pass: it was the mask's `ChanceToFall` (5 and 20), not the mask as such.
- **F2 An item that is worn down to condition 0 by a hole is destroyed** (measured: the rag gorget and neck guard, 1,995 of 2,000 wounds): it is taken off, leaves the
  inventory and two objects (the pieces) appear on the floor. This differs from an item whose condition is only set to 0 by hand (D4), which stays worn and protects nothing.
  Not measured for items with `RemoveOnBroken = false` (33 items), which should stay.
- **B1 Bullets**: the bullet defense of D1 is read back correctly, but the call that wounds a body part with a bullet ignored it (600 of 600 bullets stayed in the
  part with a cuirass at 20 and with thigh armour at 100). The path that shots take through the clothes was not reached. Open: sim.clothing.bullet.001.

### Insulation, wind resistance and holes (I)

- **I1 Node values** (measured: 710 node readings of 6 garments with a hole, half condition, wetness 50, dirt and blood). The thermal node of a body part (the 17
  parts; the back is not a node) takes, from every worn item that covers it and has insulation or wind resistance, the values of
  [calendar-climate](calendar-climate.md) T7: true insulation x (1 - 0.75 wetness) x (0.5 + 0.5 condition share) and true wind resistance x (1 - 0.45 wetness) x (0.5
  + 0.5 condition share), plus 0.05 for each such item. **Additions measured here**: (a) an item with a hole at the node's part contributes only its 0.05 at that
  node, and since the hole took condition (C1) every other node of the item shows the lower condition factor (a padded jacket with one torso hole: 2.2623 on the
  arm nodes instead of 2.3787); (b) dirt and blood, in any amount, change nothing (dirt 100, blood and dirt on the torso, and the visual dirt and blood at 1:
  identical node values); (c) layers add (a T-shirt under a jacket: the sum of the two; five items worn one after the other: the hat, worn last, removed the hooded jacket by W2, and the other four added up; 34 node readings).
- **I2 Water resistance does not enter the node values.** It lowers how fast the clothes get wet (R1).

### Getting wet and drying (R)

- **R1 Rain wets the clothes and the skin only outdoors** (measured: 7 outfits x 3 rain levels, 21 water resistances, 8 multiplier cases, and all 1,395 clothing items at
  water resistance 0 and at their own; indoors, with the same rain, nothing: 2 of 2). Per update, at raw update multiplier m and rain intensity r (0 to 1):
  a bare body gains `0.0135 x m x r` of body wetness (0 to 100 scale; 0.06075 at m = 4.5, r = 1), and a clothed body gains that times the share of the 17 body parts that
  no worn item covers (a T-shirt covering 4 skin parts gives 13/17, 21 of 21 readings): the body wetness does not depend on the water resistance of the clothes.
  A worn item (alone) gains `0.015 x m x r x (1 - WR) x k / n`, WR its water resistance (0 to 1; linear, 21 steps of 0.05 on one shirt), n the number of parts it covers
  (D2) and k the number of those that are not the back (so k / n is 1 for an item without the back and 4/5 for a T-shirt, 8/9 for the padded jacket, 2/3 for a
  sleeveless top); an item that covers nothing gains nothing. 1,395 of 1,395 items agree to 2e-5, and a change of WR set by hand changes the item exactly like its own
  value. The rate is proportional to m (1, 2, 4.5, 9) and the same at 90 and 180 minutes a day. A garment under another garment gains nothing (a T-shirt under the padded
  jacket 0, the jacket 0.024; one pair). Item wetness is 0 to 100.
- **R2 Clothes dry by a fixed amount per update** (measured: 13 air temperatures, 7 items x 5 settings). With no rain, outdoors, a wet T-shirt loses 0.0664 per update at 5
  degrees C and colder, and 0.0036 more for each degree above 5 (0.1025 at 15, 0.1384 at 25, 0.1752 at 35, 0.1947 at 40; the rise is a little steeper above 30). The
  amount depends on the item and not on its water resistance, insulation or wind resistance (identical for 5 settings of each of 7 items): at 15 degrees a winter hat
  loses 0.0652, shoes and gloves 0.0809, a T-shirt 0.1025, an apron 0.1123, denim trousers 0.1281, a padded jacket 0.1697. Indoors at 15 degrees a padded jacket loses the
  same as outdoors at first (0.17). Dried wetness is not below 0. **Unexplained**: the same drying measured on one character updated 650 times in a row (probe c17: every clothing item in turn) came out about half as large and
  nearly the same for all items (0.0495 to 0.063), so the rate also depends on the character's own state (not on the clothes); the values above are for a fresh character.
  Open: sim.clothing.dryrate.001.
- **R3 Moodle and warmth**: the wet moodle thresholds are body-skills M1; wetness enters warmth as in I1 (insulation x (1 - 0.75 wetness), wind x (1 - 0.45 wetness)).
  Body drying (the skin's own wetness falling) was not measured here. Open: sim.clothing.bodydry.001.

### Carrying and moving (S)

- **S1 Speed fields of clothing are not used** (measured: 352 clothing items that have a `RunSpeedModifier` or `CombatSpeedModifier` other than 1, each worn over black shoes
  on a fresh character; base speed 0.8, run modifier 1 and the walk and run variables stay as with the shoes alone in all 352). The shoe and bag rules of movement-combat V3
  and V4 are the only clothing effects on speed. How the combat speed field would enter an attack was not reached. Open: sim.clothing.combatspeed.001.
- **S2 Discomfort** (measured: 247 items): the character's clothing discomfort reading is the item's `DiscomfortModifier` for one worn item (0.04, 0.08, 0.48...), and the
  discomfort statistic then rises by `0.0125 x m x modifier` in one update from 0 (0.00225 for 0.04 at m = 4.5). Several items: not measured. What the statistic does is
  body-skills.
- **S3 Wet weight** (measured: 4 items, 8 wetness levels): an item weighs `weight x (1 + 0.25 x wetness / 100)` (a padded jacket 3 to 3.75); the script's wet-weight key was
  0 for all four. The carried-weight total did not move in the same script (unconfirmed whether it is refreshed later). Worn items count 0.3 of their weight
  ([items-containers](items-containers.md) W4).
- **S4 Not reached**: the chance to fall, the stomp power of shoes, the vision and hearing modifiers of hats and masks and their use (client or zombie side), the combat
  speed of S1.

### Zombies (Z)

- **Z1 What a zombie wears** is chosen by its outfit (see [clothing-outfits](../data/clothing-outfits.md)); a zombie dressed by an outfit name has defense readings like a
  player's (D1 to D3): a police outfit reads bite 20 on the torso and arms, 10 on the neck and feet; an army outfit 70 on the head and 100 on the feet. The sandbox factor
  `ZombiesArmorFactor` (stock 2; 0, 2 and 5 tried on 6 outfits) and `ZombiesMaxDefense` (stock 85) do **not** change those readings: they act elsewhere (movement-combat C2
  item 6). The spawn call by outfit name made no zombie on the stock server; a zombie made by the game's constructor and dressed by name did.
  **Measured 2026-11-22 (WPN-PROBE-ARMOUR-1, 72,000 `Generic01` zombies made by the client's spawn call, six sessions; weapon-melee "Measured on the stock: the zombie's clothes"):** the zombie's drawn clothes are its item visuals; its worn list and inventory are made later and then hold exactly those garments; the character's per-part defense call reads them and equals the sum of the garments' script values over the unholed garments, **the neck at the garment's `NeckProtectionModifier`** (jacket and hoodie 0.5, a polo-neck jumper 1); every zombie wears one garment a body location (D1 to D5 hold for zombies); the creation holes land on the outermost covering garment (0 of 6,251 exceptions) and 2.92 land per zombie; the mean over the ten hit parts is 0.852 (sd 0.0055 between sessions).
- **Z2 Weapon damage against a zombie in armour** (measured once, 40 bat hits at a claimed damage of 1 on a zombie at health 1, 3 outfits): bare and in a leather jacket the
  health fell the same way (0.966, 0.966, 0.966, then 0.051 a hit, dead at the 22nd hit); in a metal cuirass, a hockey helmet and thigh protection it fell faster (0.949
  to 0.848, then 0.076 a hit, dead at the 15th), not slower. The armour did not protect; the cause (the part hit, the reduction by the zombie's
  clothing) was not found. Open: sim.clothing.zombiearmor.001.

## Quirks

Registry rows (see [fixes](../../docs/parity/fixes.md)): Q160 (speed fields of clothing unused, S1), Q161 (patches, D7), Q162 (worn items out of the inventory, hand slots, W4 and W5), Q163 (the gas mask, H4). Also noted without a row: a blocked wound can still hole the clothes (C3) and a wound that gets through always does (this looks designed); the clothing discomfort statistic and the wet weight are not understood to be used anywhere yet (S2, S3).

## Ranges and edge cases

Defense 0 to 100 (the sum of layers is cut at 100); condition 0 to the item's maximum; a broken item stays worn and counts as nothing (D4); the neck modifier 0 would
remove an item's neck protection (no stock item has it). Holes: one per part per item. A patch needs no hole (the patch is still recorded).

## Randomness

The kind and the block of a wound, the damage a blocked wound does to the item, and the fall of an item are Java rolls: distributions (H1, H2, F1, C3, C4),
5 sigma tests, N of 1,000 to 4,000 per cell (sample sizes in the checker output). Everything else is deterministic.

## Lua-visible API

Names the scripts and the shipped Lua call for this system (class D; behaviour is in the rules above, not in the names): the character's worn-item list and
body-location group, the item's covered-part list, defense, insulation, wind and water resistance, wetness, condition, hole, patch and dirt readings and setters,
the per-part clothing defense reading of a character, the thermal node readings, and the call that wounds a given body part from a zombie. The exact list is in
the probe sources and in `.local/golden/api_dump`.

## Harness

Probes `tests/oracle/clothing/probes/c1` to `c18` (c6b sets the cell set of c6) (`run.sh`, `run_cases.sh`, `show.py`), cases `tests/sim/cases/clothing/` (generator `tests/sim/gen_clothing.py`),
model `tests/oracle/sim/model_clothing.py`, checker `tests/oracle/sim/check_clothing.py`. Counts below.

## Counts (2026-11-05)

Result of `python3 tests/oracle/sim/check_clothing.py`: **32,735 comparisons agree, 0 differ**, with no special case. By rule:

| Rule | Agree |
|---|---|
| C1 condition lost per hole | 864 of 864 |
| C1 condition lost with the hole | 20 of 20 |
| C1 maximum condition and lower chance read back | 864 of 864 |
| C2 case: a hole call and its cost | 144 of 144 |
| C3 a blocked wound damages the item with chance 1 - 0.65 d | 20 of 20 |
| C3 a wound through a holeable item makes a hole and costs its condition unless the item fell | 55 of 55 |
| C3 hole chance after a block | 20 of 20 |
| C4 a blocked wound costs a holeless item one condition | 14 of 14 |
| C4 a wound through a holeless item costs one condition with chance 1 / lower chance unless the item fell | 36 of 36 |
| C4 holeless item loses one condition | 8 of 8 |
| D1 case: defense of one worn item | 234 of 234 |
| D1 defense per part | 4,185 of 4,185 |
| D2 covered parts | 1,395 of 1,395 |
| D3 case: two layers | 100 of 100 |
| D3 layers add, at most 100 | 1,005 of 1,005 |
| D4 broken item protects nothing | 4,185 of 4,185 |
| D4 case: defense and condition at a set condition | 59 of 59 |
| D4 condition percent | 59 of 59 |
| D4 condition sweep | 177 of 177 |
| D4 half condition keeps the defense | 4,185 of 4,185 |
| D6 case: a patch closes a hole and gives its own defense | 18 of 18 |
| D6 patch defense by fabric and tailoring level | 12 of 12 |
| D7 a patch gives back the hole's condition less 2, at least 1 | 582 of 582 |
| F1 a fallen item is never counted as stopping the wound | 15 of 15 |
| F1 chance to fall and block together | 8 of 8 |
| F1 chance to fall set by hand: wound outcomes | 116 of 116 |
| F1 fallen items per wound | 15 of 15 |
| H1 wound kinds of an unprotected hit | 51 of 51 |
| H2 block chance is the defense in percent | 128 of 128 |
| I1 layers add on a node | 34 of 34 |
| I1 node insulation and wind resistance with holes, condition, wetness, dirt and blood | 710 of 710 |
| R1 body wetness per update in rain | 21 of 21 |
| R1 item wetness per update falls linearly with water resistance | 21 of 21 |
| R1 item wetness per update in rain | 18 of 18 |
| R1 item wetness per update in rain 1 at water resistance 0 and at its own, all clothing items | 1,395 of 1,395 |
| R1 no wetting indoors | 2 of 2 |
| R1 wetness per update is proportional to the update multiplier and not to the day length | 8 of 8 |
| R2 drying per update of a T-shirt by air temperature | 13 of 13 |
| S1 run and combat speed modifiers of items change no speed reading | 251 of 251 |
| S2 discomfort reading is the item's modifier and the statistic rises by 0.0125 x m x modifier | 251 of 251 |
| S3 an item weighs a quarter more when wet through | 32 of 32 |
| W1 a later item removes exactly the worn items whose location excludes it | 10,712 of 10,712 |
| W2 case: the later item of a conflicting pair is the one left | 17 of 17 |
| W2 wearing a later item replaces the same location | 104 of 104 |
| cases answered | 572 of 572 |
