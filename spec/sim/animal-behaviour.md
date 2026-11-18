# Animals: what an animal does and what the player does with it (catalogue, source read, no oracle run yet)

Ledger ids: the `animal.*` rows of `spec/ledger/animals.tsv` that name a rule AB1 to AB26 here          Tier: statistical
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/animal-behaviour.md" (class E read: yes, paths only in `.local/class-e-reads/ledger-thin-areas-2026-11-17.txt`; the action Lua of the install was listed as class A, names only).

[animals-farming](animals-farming.md) is the animal's **body**: needs, health, growth, birth, milk, wool, eggs, death, measured on the stock server. This file is its **behaviour and the player's dealings with it**,
which the server probes could not show (an animal walks, flees, sleeps, fights, eats by itself; the shipped timed actions act on it). Everything below was read from the decompiled game and the install's action Lua, and **has not been
confirmed by a stock run**: every number is "source only"; the measurements of animals-farming win where they overlap. No class or method names.

## Behaviour

A tame (domestic) animal lives in the world, wanders, goes to water and food, mates, goes in and out of its hutch by the hour, fights males of its own kind in the mating season, and gets stressed by hunger, rain, heights, driving and zombies.
It gets used to a player who stays near and treats it well (its "acceptance" of that player), and follows a player who lures it with food. A wild animal keeps away from people and flees. The player feeds, waters, pets, lures, ties, picks up, milks, shears, takes eggs, kills and butchers.

## Rules: what an animal does on its own

- **AB1 The order of what a free animal does (source only).** When it is not already doing something, it is not lured, held or blocked, an animal chooses, in this order: drink if thirsty and water is near; eat if hungry and food is near; look for a mate (females in season that a male can fertilise);
  go to its hutch at the hutch hour; else, for a male, start a fight with another male; else wander. The wander interval is drawn from a range of the animal's definition.
- **AB2 Where an animal eats and drinks (source only).** It drinks from a feeding trough, a puddle, water in a river or a water object within a search radius; it eats from a trough, from the grass floor (grass that regrows after `AnimalGrassRegrowTime` hours, [sandbox-effects](sandbox-effects.md) SB-A12) or from food a player offers by hand or on a lure;
  a trough gives only what its definition lists for that kind. A baby eats from its mother (milk) and forces the mother to stand for it.
- **AB3 Hutch hours (source only; the hutch itself is [animals-farming](animals-farming.md) H1).** An animal with hutch hours goes in at its evening hour and out at its morning hour if the door is open and the hutch has room (20 animals); a closed door keeps it in or out.
- **AB4 A mating season fight (source only).** In the mating season a male adult of a kind that fights looks for another adult male of the same kind in its connected pen zones that is free, and runs at it; each hit does the attacker's base damage times its strength gene; a fight also has a timer between attacks (details unread).
- **AB5 A wild animal's alarm (source only).** A wild animal flees a person within 3 squares at once; farther, a moving person is noticed with a chance per update that is small for a sneaking player, far larger for a running one, falls with the Tracking, Sneak, Lightfoot and Nimble levels, grows for a person in front of the animal and is cut for one behind it or on another level;
  a noticed person makes the animal flee or, for some kinds, become alerted first. A hunter's Tracking and Sneak experience grows while an animal does not notice a sneaking player.
- **AB6 Zombies near an animal (source only).** A zombie within 10 squares raises an animal's stress a little each update (more the nearer); within 6 squares a kind that flees zombies runs from it. A zombie's attack on an animal target is dropped at once; whether a zombie ever picks an animal as its target is open.
- **AB7 Sounds (source only).** A loud world sound makes an animal flee away from it for a time that grows with the sound's radius, to a distance of the radius plus 10 (a wild animal: three times the radius plus 20), and raises its stress by 5 percent of the radius;
  a call from a player the animal accepts (40 or more) brings a tame animal to the player; the radio and the television do not scare. Vehicle sounds do not scare tame animals. An animal's own cry makes a world sound that zombies hear ([sandbox-effects](sandbox-effects.md) SB-A8).
- **AB8 A hurt wild animal (source only, details unread).** A wild animal that is hurt is marked so and drops dead after a timer.
- **AB9 Stress (source only; the hourly drift and the rain, hunger rises are measured, animals-farming AN-ST1).** Stress rises per update while held in a moving vehicle above 5 km/h, while hunger or thirst is above 0.8, while above ground (for kinds flagged), in rain without a roof (for kinds flagged), when a player runs near, and when zombies are near; it falls while the animal is held by a player and otherwise by a small steady amount.
  Stress above 40, 60 and 80 makes the animal refuse a lure sometimes, often and always; a stressed animal (above 80) of a kind that attacks may attack a player of low acceptance (under 30). Stress lowers milk and wool growth (SB-A3: a factor of 40 over the stress above 40).

## Rules: the player and the animal

- **AB10 Acceptance (source only).** Each animal keeps a number from 0 to 100 for each player, starting at a random value from 0 to 20; it rises slowly while the player stays within 10 squares (faster the lower the animal's stress), a little each update while the player holds it (times `1 + Husbandry / 10`), and by 1 to 3 points when fed by hand and 2 to 6 when petted; capped at 100. The player sees it as a word (the shipped UI).
- **AB11 Petting (source only).** A pet lowers stress by 8 to 11 plus the Husbandry level, raises acceptance by 2 to 6, and starts a timer of 15,000 to 25,000 units (200 fewer per Husbandry level) before the next pet takes effect; it gives 5 to 9 Husbandry experience.
- **AB12 Feeding by hand (source only).** An animal eats what its definition lists for hand feeding or trough eating, and milk if it is a baby; the item's hunger value is eaten into the animal's needs, stress falls by 2 to 4 plus a fifth of the Husbandry level, acceptance rises by 1 to 3, Husbandry experience 4 to 9.
- **AB13 Luring (source only).** A player holding food the animal eats, in sight of the animal, makes it follow when a draw of 0 to 99 is above `(80 - acceptance) x (1 + Husbandry / 10)` (so more acceptance helps; read literally more Husbandry hurts, suspected inverted, QUESTIONS animal.lure.001); stress over 40, 60, 80 then refuses 1 time in 5, 1 in 3, always; after a wait of 100 to 200 units the animal walks to the player and eats from the player's hand; Husbandry experience 5 to 9 per success.
- **AB14 Tying and carrying (shipped actions).** An animal can be tied to a tree or a fence post (an object with the can-attach property) or to the player, picked up when small, put in a hutch, put in a vehicle trailer, put on a butcher's hook; it stays tied if the tree or post exists, and re-attaches to its mother or its place when released.
- **AB15 Milk, shear, eggs (shipped actions on the numbers of animals-farming P1 to P4).** Milking takes the milk quantity out and raises the actual maximum ([animals-farming](animals-farming.md) AN-M1); shearing takes the wool; eggs are taken from nest boxes, and the hutch's nest and floor can be cleaned.
- **AB16 Killing and butchering (shipped actions; the body is animals-farming AN-B1, AN-B2).** A killed animal leaves a body that the player can carry, hang on a hook, bleed (blood), skin (leather), take the head, bones and meat from; the outputs per kind and breed come from the animal parts table of the definitions and the meat ratio gene (animals-farming G3). Animal bodies rot in stages by `HoursForCorpseRemoval` / 4 ([zombie-catalogue](zombie-catalogue.md) ZC37).
  An animal does not become a zombie after death.
- **AB17 Hunting and traps (shipped Lua and engine, source only).** Wild animals killed by a hunter leave bodies; traps catch small animals by type, bait and place (backlog sim.trapping.catch.001). Animal tracks and paths are laid in the world by `AnimalTrackChance` and `AnimalPathChance` ([sandbox-effects](sandbox-effects.md) SB-A9, SB-A10) and can be read with the Tracking skill.

## Rules: where animals are

- **AB18 Animal zones.** The map's animal zones (wild areas, ranch and farm zones) decide where animals live; a ranch zone becomes a ranch with `AnimalRanchChance` and is filled from the ranch definitions ([sandbox-effects](sandbox-effects.md) SB-A11, [loot-stories](loot-stories.md) sim.stories.ranch.001). Wild animals move between zones in groups defined by the migration group definitions (source only, unread in detail).
- **AB19 Pens (source only).** The player marks a fenced area as an animal zone (designation zone); animals "connected" to it eat its grass, may fight inside it, and are counted by it. An animal outside a zone is free to wander, and an animal that finds no zone to its place goes wild (`shouldCreateZone`).
- **AB20 Unloaded animals (meta, source only).** An animal whose area is unloaded is kept as a virtual animal with a position and stats; it is stepped by the clock rules away (SB-A4 `AnimalMetaStatsModifier`, SB-A7 `AnimalMetaPredator` for hutch animals).
- **AB21 Animals and vehicles.** A vehicle that hits an animal damages it by speed ([vehicle-catalogue](vehicle-catalogue.md) VH2); an animal inside a vehicle (trailer) is stressed while the vehicle moves faster than 5 km/h (AB9) and is stepped by the part update for each full hour (Lua, trailer food part).
- **AB22 Animals and fire, water, weather** are not read here (open).

## Quirks

SB-A11's ranch table order is already a registry candidate. AB5's three divisors (a person behind the animal is 16 times less likely to be noticed than one in front is, in the source's arms) are a plain rule, not a quirk.

## Ranges and edge cases

All numbers source only. The numbers of [animals-farming](animals-farming.md) are measured and win.

## Randomness

Every draw above is a distribution; the check is counts over many animals.

## Lua-visible API

`IsoAnimal:getStress()`, `getAcceptanceLevel(player)`, `getPlayerAcceptance(player)`, `petAnimal(player)`, `feedFromHand(player, item)`, `tryLure(player, item)`, `isWild()`, `isBaby()`, `getHunger()`, `getThirst()`, `getAge()`, `canBePet()`, `fleeTo(square)`, `pathToTrough(trough)`, `getEatTypePossibleFromHand()`,
`getData()`, `getHealth()`, `getBreed()`; and the animal timed actions of the install (`ISPetAnimal`, `ISFeedAnimalFromHand`, `ISLureAnimal`, `ISMilkAnimal`, `ISShearAnimal`, `ISButcherAnimal`, `ISPickupAnimal`, `ISPutAnimalInHutch`, `ISAttachAnimalToTree`, `ISHutchGrabEgg`, `ISGiveWaterToAnimal`) as the shipped Lua calls them.

## Harness

None yet. The stock client is needed for the animal's own movement (the server probes of `tests/oracle/animals/` ran with no walking animals). First runs: AB1 and AB2 (one hungry cow beside a trough and grass), AB10 to AB13 by scripted calls (acceptance and stress read before and after), AB5 by a scripted player at set distances and gaits.
