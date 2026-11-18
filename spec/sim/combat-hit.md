# What a hit does to a zombie: damage, health, stagger, hit counter, body part, weapon level, ranged critical chance

Ledger ids: sim.combat.melee.001, sim.combat.melee.003, sim.combat.crit.002, sim.combat.jam.002, sim.combat.firearm.001 (part), sim.combat.shove.001 (part)          Tier: exact (every rule except the body part and the jam term), statistical (body part, jam term)
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/combat-hit.md". Companions: [movement-combat](movement-combat.md) (the numbers *before* a hit: critical chance C3, jam chance F1, swing speed C5), [zombie-behaviour](zombie-behaviour.md) (what a zombie is), [simulation-ownership](../protocol/simulation-ownership.md) (who decides what in a server game), [oracle-capabilities](oracle-capabilities.md).

Written oracle first (spec writer, Track C, class E read: no). Every number was measured on the stock dedicated server with the combat-wave cases
(`tests/sim/cases/combat/hit.jsonl` and its siblings, golden `.local/golden/sim/combatw/`); the checker is `tests/oracle/sim/check_hit.py`, the model
`tests/oracle/sim/model_hit.py`. The decompiled game and `../pzr-reference` were not opened.

## Behaviour

When a swing or a shot reaches a zombie, the game applies the hit with one call that takes the weapon, the attacker, a **damage number** (what the swing or shot rolled),
a **delta** (a scale the caller chooses), and two flags. The call returns the damage it applied, lowers the zombie's health, remembers the hit on the zombie
(a counter of recent hits, the body part, how long it staggers and how hard it was pushed) and fires the hit events. It is a pure function of its inputs and of the weapon,
the attacker's weapon skill and the way the zombie faces: **no random draw is inside it** except the choice of the body part. The dedicated server can run this call for a character made by
a script and a zombie made by a script, so the whole rule below is measured with exact comparison. What the *caller* rolls before it (the weapon's damage range, the
strength, endurance and moodle terms, the critical hit, the hit chance, the reach test) is the subject of [movement-combat](movement-combat.md) C2 and C3 and of the
client rules; this file is the second half of a melee hit and all of a firearm hit's effect on the zombie.

## Inputs

Damage number `D`, delta `M` (both from the caller; 1 and 1 in the measurements unless said); the weapon (script data: melee or ranged, two-handed, push-back value, categories, whether it is
a thrown weapon); the attacker's level in the skill of the weapon's category and Strength level; whether the weapon is in both hands; the zombie's facing and its position
relative to the attacker; the count of recent hits on the zombie; the `remote` flag (the hit is a report that the server only applies) and the `ignore damage` flag.

## Rules

### Weapon level (C2.2; measured: 408 weapons of the item scripts x skill 0 to 10, 4,488 cases, 0 differ)

- **W1 The weapon level is a function of the skill of the weapon's category.** Category to skill: Axe, Blunt, Small Blunt, Long Blade, Small Blade, Spear. A weapon whose categories include
  **Axe reads the skill itself**; every other melee category reads **the skill minus 1, not below 0**. A weapon with no category of those six (the improvised and unarmed
  categories alone, thrown weapons and explosives with no category), and every ranged weapon, reads **0** whatever the skills are. A weapon with a second category beside the improvised one
  uses the skill of the first (Axe + Improvised: Axe level; Blunt + Improvised: Blunt skill minus 1). The other five melee skills do not matter (each case set the others to a
  different level). This replaces the reading "skill minus 1 for every weapon" of movement-combat C2 item 2, and answers QUESTIONS sim.combat.melee.003 (the axe is not an exception to
  a rule but the only category that has none).

### The damage applied (H1 to H8; measured: 1,267 hit cases, 0 differ in `check_hit.py`)

- **H1 Damage applied.** With the `remote` flag off, the call returns
  `D x M x (0.3 + 0.1 x weapon level) x 1.5 x F x H x E`, where
  - `1.5` always (a zombie takes half as much again as a player would);
  - `F` = 1 when the zombie **faces** the attacker, else **1.5** (from the side or behind). Facing: the zombie's forward direction is first rounded to the nearest of the **eight compass directions**, and it faces the attacker when the
    cosine of the angle between that direction and the direction from the zombie to the attacker is **above 0.3** (a difference of 72 degrees faces, 73 does not; 210 cases at three headings, both sides; 90 degrees, 75 degrees, 135 and 180 do not). So a zombie standing
    exactly toward the attacker and one 45 degrees off both count as facing, one at a right angle does not. It applies to firearms too;
  - `H` = 0.5 for a **two-handed weapon (melee or ranged) held in one hand**, else 1;
  - `E` is the **recent-hit escalation**, melee only: with `n` the zombie's count of recent hits before this one, `E = 1` for n = 0, 1, 2 and `1.5 x (n - 1)` for n >= 3 (3, 4.5, 6, 7.5, 9, ...).
  Strength, the weapon's own damage range, endurance, panic and the zombie's clothing, toughness option and posture (on the floor, crawling, knocked down, sitting, fake dead) change nothing here.
  Example: bat in both hands, skill 0, facing: 0.45; from behind: 0.675; one hand: 0.225; skill 6 (level 5): 1.2.
- **H2 Remote flag.** With `remote` on, the damage applied is the damage number as given (`D`; the delta is ignored: 0.5, 1, 2, 5, 50 returned 0.5, 1, 2, 5, 50), the hit force reads 0, the stagger-back flag stays off, and a melee hit still adds 1 to the counter.
- **H3 Health.** The zombie's health falls by the damage applied times **0.15 for a melee weapon** and **1.0 for a firearm or a thrown weapon**; it is cut at 0, and the zombie is dead at 0 (single precision: a health of 0.0675 against a damage of 0.45 is
  dead, 0.07 is left with 0.0025). With the `ignore damage` flag on, nothing falls and the counter does not move; the damage is still returned.
- **H4 The hit counter.** A melee hit adds 1 to the zombie's hit counter; a firearm hit, a thrown weapon and an ignore-damage hit do not. The counter is the `n` of H1. (It does not fall by itself on a zombie that is not in the world: how fast it falls in play is a rate of the zombie's own
  update and is not measured here.)
- **H5 Stagger and push.** After every hit (not a remote one) the zombie is in the stagger-back state. Its **stagger time modifier is the weapon's push-back value times the attacker's hitting modifier** (0.75 + 0.05 x Strength; bat 0.5: 0.375 at Strength 0, 0.5 at 5, 0.625 at 10;
  sledgehammer 1: 0.75; shotgun 0.8: 0.6; push-back 0.3 (axe, pistol): 0.225; thrown weapons 1) with two exceptions: **weapons of the Small Blade category give 0** (59 of the 408 weapons: knives, trowels, chisels, forks; the same push-back values on other categories give a time), and **an axe whose weapon level is 6 or more doubles it**
  (levels 0 to 5 do not; three axes and two more; no other category changes with the level). The **hit force** is `min(2, (1.5 + 0.1 x Strength) x D x M x E)` (1.5, 1.6, ... 2.0 at Strength 0 to 5, 2 above; 0.75 for D 0.5; 2 after the third recent hit), 0 for a remote or thrown hit;
  for an **ignore-damage hit** it is `min(1, (1.5 + 0.1 x Strength) x D x M / 5.4)` (0.2778 at D 1, Strength 0). None depends on facing. A hit does not knock a zombie down on the server (knocked-down, on-floor and hit-reaction readings stay false and empty for every weapon, including the always-knockdown ones):
  knockdown is decided by the owner's client from the weapon's knockdown value and the zombie's state (needs the client; QUESTIONS sim.combat.hit.001).
- **H6 Body part (statistical).** The zombie is hit on the **head, the upper torso or the lower torso, never elsewhere**; over 20,000 hits (five weapons, melee and firearm) the shares are head 0.1404, lower torso 0.4244, upper torso 0.4353 (standard errors 0.0025 to 0.0035; one seventh and two times three sevenths
  are inside 1.2 sigma and are not excluded); the weapons agree with the pooled shares at 5 sigma. The damage applied does not depend on the part. The part is reported by the hit event.
- **H7 Hit events, in order** (server): the zombie-hit event (zombie, attacker, part, weapon), the weapon-hit-character event (attacker, target, weapon, **the damage number D as passed**, not the damage applied), the damage event of the target (name `WEAPONHIT`, `D`), and when the hit kills: the zombie-dead event, then the
  character-death event. The attacker's experience, endurance and the weapon's condition are not touched by this call (they belong to the caller). The same events fire for a hit that arrives as a network report (net run, 1,417 hits).
- **H8 Thrown weapons** (the script has a physics object: grenades, traps, bombs, flame and noise traps): the call applies `D x M` (no weapon level, no facing, no halving), health falls by that (factor 1.0), the stagger modifier is push-back times the hitting modifier (0.75 for push-back 1 at Strength 0), the hit force 0, the counter does not move.

### The damage a hit report carries (C2 completed; net run `chain` of `tests/oracle/combat_wave/net_chain.py`, 1,417 relayed hits, relayed damage over predicted = 1.0000 with spread 0.0000 in every batch)

The damage the server relays to other players for a melee hit against a zombie is exactly the damage applied of H1, with `D` the number in the hit event and `M` the distance factor **`2 x distance / reach`** (distance between attacker and zombie in tiles at the hit, reach the weapon's MaxRange: bat 1.25, axe 1.2, machete 1.23, knife 0.9,
sledgehammer 1.35), replaced by 1 when it is below 0.3. This replaces the unexplained factor of QUESTIONS sim.combat.melee.002: the old chain used 1.5 for every target, but the target's facing makes it 1 or 1.5 (a mix), and the distance factor was applied to a mean.
(The roll `D` itself: see the next rule.)

### Death of a connected player and of a zombie (server side; two-bot run `net_chain.py misc`, one kill)

- A zombie killed by a hit: events in the order of H7; the attacker's zombie-kill counter rises by one.
- A connected player's character killed by a script (`Kill` with no killer): at once `dead` is true and health 0; **one dead body appears on the square where the character stood** (flagged as a player's body) and **holds every item the character owned** (9 of 9: the 7 it started with and 2 added; the character's
  own inventory is empty afterwards); of the Lua events only the **character-death event** (for the player) fired within 4 s on the server (the player-death and dead-body-spawn events are client events). The disconnect of a dead player and the respawn were not run.
- A server zombie does not use worn items (`using worn items` is false, no item worn after the spawn call), so the worn-item hearing and vision multipliers read 1 for every server zombie whatever is put on it (14 sets, incl. ear muffs, helmets, head sacks, eye patches, goggles); those multipliers are therefore a client matter (sim.zombies.hearing.weather.001).

### Swing duration factor (C5, S1 to S4; measured: 408 weapons x skill 0 and 10 with 30 draws, 1,019 checks in `check_swing.py`, 0 differ)

The factor that scales how long a swing takes (the character's combat speed; larger is faster) is drawn at each swing: a deterministic **base** times a random number
**uniform between 1.1 and 1.2**, held between **0.8 and 1.6**, and for a weapon with the heavy swing animation multiplied by **1.2 after the hold** (so a heavy weapon runs from
0.96 to 1.92). Checked as a range: every draw lies inside the model's range and the draws reach both ends (30 to 120 draws per case).

- **S1 Base.** `base = (0.8 x B x A x G + 0.03 x weapon level + 0.02 x Fitness level - 0.07 x (endurance moodle level + heavy-load moodle level)) x (1 - arm slowing) x clothing`, with
  `B` the weapon's `BaseSpeed` (item script, default 1), `A` = 0.8 for a weapon with the Axe category and 1 with the Axeman trait (otherwise 1), `G` = 0.77 for a two-handed weapon
  held in one hand (else 1). Only the weapon term takes `B`, `A` and `G`. The weapon level is W1; the other melee skills do not matter. Ranged weapons and thrown weapons
  have level 0 and use the same formula (a pistol at Fitness 10: 1.0 before the random factor). Panic, stress, tiredness (fatigue) and the left arm change nothing.
- **S2 Arm slowing and arm pain** (right arm only: Hand_R, ForeArm_R, UpperArm_R; the left hand, forearm and upper arm and the torso and head changed nothing in 42 cases). For each of the three parts
  the injuries give the **slowing value of movement-combat V6** (scratch time above 2 over 85, cut time above 5 over 95, burn time over 45, deep-wound time over 60 on the hand and forearm; over 65, 75, 35, 40 on the upper arm; a fracture 0.4 up to a time of 10 and 0.7 above),
  which multiplies the base by `1 - slowing` (a scratch time of 10 on the hand: 1.27 becomes 1.1204; a burn of 15 on the upper arm: 0.4286 off; a fracture of 3: 0.4 off). **Pain is a cliff**: when the part's pain (injury-medicine D3: added pain,
  1.7 x scratch, 2.5 x cut, 3.7 x deep wound, burn, fracture, 50 for a bite) is **above 20** the factor is held at its floor (0.8) whatever the skills (added pain 20: no effect; 22: floor; a cut of 10 on the hand
  has a pain of 25 and so is at the floor although its slowing is 0.105). A bite or stitches on the part are at the floor. The slowings of several parts at once were not tried (they may add).
- **S3 Clothing.** Each worn item with a `CombatSpeedModifier` in its script (0.9, 0.92, 0.95, 0.96, 0.97, 0.98, 0.99: padded jackets 0.96, hockey gloves and ghillie 0.9, plates and cuirasses 0.95) takes its shortfall from the base: the factor is
  `1 - sum of (1 - modifier)` over the worn items, **not the product** (a cuirass 0.95 with hockey gloves 0.9: 0.85, not 0.855; four pair cases). Items without the key (leather and surgical gloves, bullet-proof vest, denim shirt, shoes) change nothing; left and right pieces both count.
- **S4 Moodle levels are those of the character's last update**: the endurance level is 1 at endurance 0.75 or below and so on (movement-combat V1); with the character at endurance 0.7 the base lost 0.07, at 0.4 lost 0.14, at 0.2
  0.21, at 0.05 0.28. Carrying 14 against a limit of 12 (heavy-load level 1) lost 0.07; carrying up to 12 lost nothing.

### The roll D of a melee hit report (server path; net run `chain`, 1,417 hits, same run, 1,417 hits)

Measured as the damage number of the server's own hit event for a hit report with a claim above 200 (the server then rolls its own, simulation-ownership D2). With the weapon's script range `lo` to `hi` (MinDamage, MaxDamage):
**`D = U(lo, hi) x 2 x (strength modifier) x (weapon damage modifier) x (endurance multiplier) x ...`** for the first hit of a swing, and the same **without the 2** for later hits of the swing (between a fifth and a third of the reports of a batch were of that kind, found as the lower of two clusters 2:1 apart in the damage numbers; the claim does not say which: how the server decides is **unconfirmed**). (2026-11-17: the game's own client rule is the hit index of [weapon-melee](weapon-melee.md) WM7 c: the damage is divided by `(i + 1) x 0.5` for the i-th target of a swing, so x2, x1, x0.667, ...; this is the likely source of the two clusters.) Factors found in the maxima of the batches:
- strength modifier = the hitting modifier of the Strength level, 0.75 + 0.05 x Strength (maxima 0.747, 0.896, 0.994, 1.249 of `2 hi` at Strength 0, 3, 5, 10);
- weapon damage modifier by weapon level: **1.0 for levels 0 to 2, 1.1 for levels 3 to 6, 1.2 from level 7** (maxima 0.984, 1.097, 1.194 of `2 hi` at skills 2, 5, 10: levels 1, 4, 9);
- endurance multiplier by the attacker's endurance moodle level 0 to 4: **1, 0.5, 0.2, 0.1, 0.05** (maxima 0.954, 0.492, 0.197, 0.100, 0.050);
- panic and stress (levels 1 to 4) lower it by amounts the run could not hold fixed (the statistics decay between the set and the server's roll): maxima 0.998, 0.882, 0.862, 0.786 for panic stat 10, 40, 70, 90. The exact terms, the arm-pain term and the critical hit remain **open** with the client rows of
  `tests/oracle/motion/swing.lua` (QUESTIONS sim.combat.melee.004).
The batch means are not "weapon mean x factors": a first-hit mean over 30 draws sits at about 0.95 of the upper limit because the draw is uniform.

### Ranged critical chance (F3; measured: 382 cases, 0 differ in `check_hit.py`, `critranged` cases)

`calculateCritChance` for a firearm against a zombie at distance `d` tiles (integer percent, read from the character; `C` the script's CriticalChance, `a` the script's AimingPerkCritModifier (6, shotguns 6 or 10), `lo` and `hi` the script's MinSightRange and MaxSightRange):

- `lo' = lo x (1 - Aiming / 30)`, `hi' = hi x (1 + Aiming / 30)`.
- `chance = C + a x Aiming + max(point-blank(d), bell(d)) - falloff(d)`, then Marksman +10, panic **-5 per panic moodle level**, truncated to a whole number and held between **10 and 90**.
- point-blank(d) = `40 x (3.5 - d) / 3.5` for d < 3.5, else 0 (the combat configuration's point-blank distance and bonus, live).
- bell(d) = `15 x exp(-(d - mid)^2 / (2 sigma^2))` for lo' <= d <= hi' (mid = (lo' + hi') / 2, sigma = (hi' - lo') / 5), else 0.
- falloff(d) = `(d - hi') x (4 + 0.3 x (d - hi'))` for d > hi', else 0.
Pistol (C 20, a 6, sight 2 to 6) at Aiming 0: 60 at 0 tiles, 48 at 1, 37 at 2, 26 at 3, 32 at 3.5, 35 at 4, 20 at 6, 10 beyond 9; at Aiming 10 it is 90 up to 2.5 tiles and 70 at 10. Pistol, revolver (same numbers), shotgun (C 70), hunting rifle (C 30), assault rifle (C 20), double-barrelled shotgun (C 70): all fit.
Desensitized and Nervous change nothing. This answers QUESTIONS sim.combat.crit.002 (at 1, 2, 3.5 and 10 tiles, Aiming 0 to 10, clamp 10 to 90). Not measured: the charge below 2 (a ranged weapon has none), weather and moodles other than panic.

### Jam chance, the clumsy-shooter term (F1 completed; 7 cases of 25,000 draws, 0 differ at 5 sigma)

The extra 0.5 percent of a clumsy shooter (Aiming below 3 and Strength below 5, or Aiming below 5 and Strength below 3) applies when the gun is **not racked and its spent rounds are not removed by hand**: the script key is **`ManuallyRemoveSpentRounds = true`** (the four revolvers). Pistol with the jam chance set to 1, clumsy, not racking:
1.616 percent (expected 1.5); racking 0.900; skilled 0.940. Revolver with the chance set to 1: 0.960 clumsy not racking, 0.968 racking, 1.016 skilled (the term absent). A weapon with the chance 0 (all revolvers as made) never jams, clumsy or not (0 of 25,000). Answers QUESTIONS sim.combat.jam.002.

### The weather factor of a zombie's hearing (N7b; measured: 60 cases, exact; plus 9 in probe b2)

The weather multiplies the distance a zombie hears at: **`1 - 0.33 x rain - 0.1 x fog`** (rain = the precipitation intensity 0 to 1, fog = the fog intensity 0 to 1; wind changes nothing): 0.9175 at rain 0.25, 0.67 at rain 1, 0.9 at fog 1, 0.57 with both at 1. The worn-items hearing and vision factors read 1.0 for every
script-made zombie because such a zombie does not use worn items; a zombie spawned in the world of the two-bot run also uses no worn items on the server (next section): the worn-item factors need the client (sim.zombies.hearing.weather.001, the worn part). Items with a hearing or vision modifier in the data: hearing 0.75
(28 baseball helmets), 0.5 (ear muffs, ripped ears), 0.85 (head sacks); vision 0.75 (monocles), 0.5 (eye patches, goggles), 0.25 (Spiffo hat, shotgun face).

## Quirks

None registered.

## Ranges and edge cases

Damage number 0 returns 0 and changes nothing (health, counter stay; the counter does move for a melee hit); a negative number was not tried. A zombie made in a script faces a random direction until the case sets it.

## Randomness

The call is deterministic except for the body part (H6). The caller's rolls are not covered.

## Lua-visible API

`IsoZombie:Hit(weapon, attacker, damage, ignoreDamage, delta, remote)` -> damage applied, `IsoZombie:getHealth/setHealth/isDead/getHitTime/setHitTime/getHitForce/getStaggerTimeMod/isStaggerBack/getLastHitPart/setForwardDirection`, `IsoPlayer:getWeaponLevel/getHittingMod/setPerkLevelDebug/setPrimaryHandItem/setSecondaryHandItem`, `HandWeapon:getPushBackMod/isRanged/isTwoHandWeapon`,
`Events.OnHitZombie/OnWeaponHitCharacter/OnPlayerGetDamage/OnZombieDead/OnCharacterDeath`.

## Harness

Cases `tests/sim/cases/combat/{hit,hitpart,weaponlevel,critranged,jam2}.jsonl` (generator `tests/sim/gen_combat_wave.py`), runner step `tests/oracle/sim/runner/reset_zombie_steps.lua`, run `tests/oracle/sim/run_combat_wave.sh`, checker `tests/oracle/sim/check_hit.py`.
