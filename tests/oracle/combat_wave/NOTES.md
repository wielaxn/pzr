# Combat wave: working notes (spec writer + harness author, Track C, oracle only)

Started 2026-11-06. Scope: the open items of sim.combat, sim.zombies, sim.movement, sim.skills, sim.traits, sim.body, sim.oracle
(`python3 tools/open_items.py --area sim.combat` and so on). No edit under crates/. Plain notes for a fresh agent; refresh after each round.
Nothing here is committed; local data is under `.local/combat/`.

## Tools made here

| File | What |
|---|---|
| `tests/oracle/combat_wave/lib.lua` | helpers prepended to every block (`PW.player`, `PW.zombie`, `PW.zstate`, `PW.hist`, `PW.dump`) |
| `tests/oracle/combat_wave/q.py` | `python3 tests/oracle/combat_wave/q.py NAME FILE.lua [--wait S]` submits a block to the persistent server (queue `.local/combat/queue`), prints the lines, keeps them in `.local/combat/results/NAME.out` |
| persistent server | `python3 tools/oracle/resource_guard.py run --role combat --label combatserve -- python3 tests/oracle/zombies/navrun.py serve --debug --port 27741 --queue .local/combat/queue --label COMBATSERVE > .local/combat/serve.log 2>&1 &` then wait for `serving` in the log; stop with `touch .local/combat/queue/STOP` (wait for the guard to exit). It holds one of the three server slots: stop it whenever you stop exploring. |

## Key discoveries (round 1)

1. **The stock server can compute melee damage without a client**: `zombie:Hit(weapon, attacker, damageSplit, ignoreDamage, modDelta, remote)` on a fresh `IsoZombie.new(cell)` placed
   next to a script-made `IsoPlayer` returns the damage and lowers the zombie's health by 0.15 x damage (melee) or 1 x damage (firearm); the result is deterministic.
2. Dependencies found so far: product of damageSplit and modDelta; weapon level factor; x1.5 constant; x1.5 more unless the zombie faces the attacker within 67.5 degrees;
   a two-handed weapon held in one hand halves it; the weapon's own damage range and Strength are NOT inside this call (they belong to the caller).
3. Weapon level (`getWeaponLevel`): every weapon with the AXE category reads the skill, every other melee weapon reads skill - 1 (not below 0); ranged and improvised-only read 0 (409 weapons).

## Traps

- **Do not create thousands of `IsoPlayer.new` objects in one block**: the 2 GB server heap runs out (OutOfMemoryError, the main thread dies, the queue hangs). One attacker per block; zombies are cheap.
- Strings are not accepted for weapon categories: use `WeaponCategory.AXE` and so on.
- `p:update()` on the script-made player inside the persistent server works only after the sim driver's setup? (not yet checked; prefer the standard runner `tools/oracle/sim.py` for cases that need updates).

## Etiquette incident (2026-11-06)
While killing my own queued client job I first killed the guard (pid 1582239) of ANOTHER agent's `zfollow3` client run (the slot listing showed role `motion`
for both). Its `client_motion.py` child kept running (still waiting for the client lock) but no longer holds a slot. Always identify a pid by its `--label`
before a kill (`ps -o pid,cmd -p PID`).

## State after round 1 (2026-11-06, written while the runs queue for a slot)

Files made: `spec/sim/combat-hit.md` (draft: numbers to be confirmed against the golden), `tests/sim/gen_combat_wave.py` (cases: hit 772, hitpart 5, weaponlevel 408,
critranged 382, jam2 7, combatspeed 101), `tests/oracle/sim/model_hit.py` + `check_hit.py`, `tests/oracle/sim/run_combat_wave.sh`, runner step
`tests/oracle/sim/runner/reset_zombie_steps.lua` (op `zombie_at`), probes `tests/oracle/combat_wave/probes/b2.lua` (swing speed, zombie hearing multipliers, toughness,
client Lua loading, attack code) and `m7_edges_list.lua` (every edge of two 22 x 22 areas), `net_chain.py` (two-bot run with a server-side hit logger),
`tests/oracle/motion/swing.lua` (client swings; not run yet).

Findings already read from probe b2 (run `combatw_b2`, first version, kept under `discarded/` because the later part of the script errored):
- swing speed is `clamp(base x U(1.1, 1.2))`, base = 0.8 (x BaseSpeed, axe x chop factor ...) + 0.03 per weapon level + 0.02 per Fitness level - 0.07 per endurance level; floor 0.8;
  bat s0 f0: 0.88 to 0.96, one-handed two-hander 0.8, arm pain 30 gives 0.8; sledgehammer base differs (BaseSpeed 0.9, needs both hands): fit with the combatspeed cases.
- weather hearing multiplier of a zombie = 1 - 0.33 x rain - 0.1 x fog (wind none; 9 states, exact); worn items gave 1.0 for script zombies (needs a world zombie that uses worn items).
- `require("TimedActions/ISBaseTimedAction")` and `require("ISUI/ISPanel")` work on the server: the shipped client Lua CAN be loaded there (answers sim.oracle.clientlua.001).
- toughness option does not change what a hit does; script zombies start at 1.8 to 2.03 health whatever the option.

## Traps (more)

- The server heap (2 GB) dies after about 4,200 `IsoPlayer.new` or about 5,000 `IsoZombie.new` objects in ONE run: a run of case files must stay under about 3,000 such objects in total
  (reuse one zombie inside `repeat`). Symptom: `OutOfMemoryError` in the server log, results stop, run discarded for timeout.
- The slot wait counts against any outer `timeout`: do not wrap sim.py in `timeout`.
- The slots were all busy for 20 minutes at a time (a navigation server held one for hours); queue the runs early and keep each to one slot-turn.
- `IsoGridSquare:Is(flag)` does not exist, use `has(flag)`; the property names of a square: `getProperties():getPropertyNames()`.


## STATE AT THE END OF ROUND 2 (2026-11-06; refresh below when you continue)

### Commands (all behind the guard; every run is ONE slot turn of 3 to 25 minutes, slots are often full)
- Waves of case files: `bash tests/oracle/sim/run_combat_wave.sh N` with N = 1 (hit weaponlevel hitpart critranged jam2), 2 (combatspeed combatspeedall), 3 (combatspeed2 weather), 4 (hit2), 5 (phobia nutrition), 6 (hit3); goldens `.local/golden/sim/combatw`, `combatw2` ... `combatw6`.
- Probes: `python3 tools/oracle/sim.py --bot --port P --script tests/oracle/combat_wave/probes/b2.lua --script tests/oracle/combat_wave/probes/m7_edges_list.lua --id combatw_b2` (b3.lua is a first version with a multiplier bug: do not rerun as is).
- Two-bot runs: `python3 tools/oracle/resource_guard.py run --role combatnet --label X -- python3 tests/oracle/combat_wave/net_chain.py chain|misc --debug --port 1733x`; reports `chain_report.py`, `chain_roll.py` (newest `.local/golden/ownership/*/events.jsonl`).
- Client swings: `python3 tools/oracle/resource_guard.py run --role combatclient --label swing -- python3 tools/oracle/client_motion.py --accept-tos --label swing --script tests/oracle/motion/swing.lua --seconds 1500 --lock-wait 14400` (queued at 2026-11-06 ~00:08 local; result in `.local/motion/swing-*/mod_output.jsonl`; first read the `trial`, `swing`, `hitchar`, `swing_done` rows; the script is a first version and may need fixes: aim with ctrl, mouse right of the player, zombie 1.1 tiles in front).
- Checkers (all 0 differ): `python3 tests/oracle/sim/check_hit.py` (1,267 hit cases + 408 weapon levels + 20,000 body parts + 382 ranged crits + 7 jam cases + 60 weather), `check_swing.py` (1,019), `check_edges.py` (1,936 edges), `check_wave_body.py` (67); `python3 tools/regen_tables.py --check`; `cargo xtask check-tree`; `cargo xtask check-silence`; `python3 tools/spec_names.py --check`.

### Per item
| id | status | where |
|---|---|---|
| sim.combat.melee.001, .002, .003 | answered | spec/sim/combat-hit.md H1 to H8, W1, "damage a hit report carries" |
| sim.combat.melee.004 | partly: endurance, strength, weapon-damage terms of the roll measured; panic, stress, arm pain need the client | combat-hit.md "The roll D"; swing.lua queued |
| sim.combat.crit.002, sim.combat.jam.002 | answered | combat-hit.md F3, F1 |
| sim.combat.hit.001 | partly: stagger/force/part/facing/escalation exact; hit chance, knockdown, swing outcome need the client | swing.lua queued |
| sim.combat.death.001 | zombie death events measured; player death: net_chain.py misc (check its result) | combat-hit.md H7 |
| sim.combat.shove.001, durability.001 | open (client: shove/stomp, weapon wear per swing) | swing.lua has no shove yet |
| sim.movement.adrenaline.002, collision.002 | answered | movement-combat V8, W5 |
| sim.movement.collision.001 | partly (character vs character, sliding, climbing: client) | |
| sim.movement.endurance.001 | open: E1 to E4 factors (load, traits, sandbox) need the client with the factors varied | client-rates endurance section |
| sim.zombies.hearing.weather.001 | weather part answered; worn part: net_chain.py misc (check) | |
| sim.zombies.hearing.busy.001 | open (client) | |
| sim.traits.phobias.001 | claustrophobic room-size law answered; agoraphobic room dependence none | skills-traits T8b |
| sim.body.nutrition.weight.001 | answered | body-skills B8 |
| sim.oracle.clientlua.001, sandboxvars.001 | answered | QUESTIONS |
| sim.skills.xp.actions.001 | narrowed (client classes load on the server) | |
| not touched | sim.body.details.001, sim.body.wetness.sweat.001, sim.body.temperature.energy.001, sim.skills.sleep.001, sim.skills.endurance.001, sim.skills.passive.001, sim.skills.sprintmod.001, sim.traits.events.001, sim.traits.points.001, sim.traits.healing.001, sim.oracle.addxp.001, sim.zombies.hearing.busy.001 | next rounds |

### Plan for the next rounds
1. Read the client swing result (swing.lua), fix the script, answer: the roll D under panic/stress/arm pain (event `hitchar` damage), hit chance of firearms is NOT in this script (needs aiming at a zombie with a pistol: add), knockdown rates per weapon (`knocked`, `floor` fields), endurance cost per swing (`dendurance`), weapon wear (`dcond`), experience per hit (`dxp`), critical hits.
2. sim.body.details.001 (cheap, server): new character's endurance start value, what `setPerkLevelDebug` does to the experience total, rounding of the maximum weight; sim.skills.sleep.001 (set the asleep flag and watch fatigue with the server sleep options on).
3. Worn items of a world zombie (hearing, vision factors) and the player's death (net_chain.py misc rows `hearing_row`, `death_*` in events.jsonl).
4. Trait events (sim.traits.events.001): add Thick/Thin Skinned damage taken through the hit call on a player (`IsoPlayer:Hit` with a zombie attacker), Conspicuous and Inconspicuous through the zombie sight cone (client).
5. Endurance E1 to E4 on the client: swing.lua pattern with `Pz.key` run and loads.

### Late additions (2026-11-06, end of the session)
- `net_chain.py misc` ran (events.jsonl rows `hearing_row`, `death_*`): server zombies, also world ones, do not use worn items (hearing and vision multipliers read 1 whatever they wear: client matter); killing a connected bot's character: dead, one body with all 9 items on its square, only the character-death event on the server. Written into combat-hit.md.
- Probe b4 ran (run combatw_b4): new character endurance 1; asleep rates; documented as body-skills B9. The bad-smell rule needs a corpse near (not tried).
- The client swing job was cancelled twice because a queued client job holds a server slot while it waits for the client lock (it blocked my own server runs). Relaunch it LAST, when no server job of yours is queued:
  `python3 tools/oracle/resource_guard.py run --role combatclient --label swing -- python3 tools/oracle/client_motion.py --accept-tos --label swing --script tests/oracle/motion/swing.lua --seconds 1500 --lock-wait 14400 > .local/combat/client1.log 2>&1 &`
  (swing.lua has never run: expect to fix it.)
- `python3 tools/spec_names.py --check` showed 1 to 3 class B names in docs/design/ecs.md (another agent's file); none in my files.
