# Zombie crowd: several zombies in contact with a standing player

Ledger ids: zombie.crowd.separate.001, zombie.crowd.contact.001, zombie.crowd.pushplayer.001, zombie.crowd.attacktiming.001, zombie.attack.dragdown.001, zombie.attack.dragdown.keys.001, zombie.crowd.eatbody.001, zombie.trip.001, zombie.attack.wounds.crowd.001 (`spec/ledger/zombies.tsv`)          Tier: statistical (the counts, distances and times), exact for the drag-down rule and its timing
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/zombie-crowd.md". Companions: [zombie-behaviour](zombie-behaviour.md) (F1 contact distances, F6 the wound of one attack, F8 eating), [zombie-catalogue](zombie-catalogue.md) (ZC9, ZC16: the source-only rules this run tests), [player-collision](player-collision.md) (PK11 to PK15), [sandbox-effects](sandbox-effects.md) (SB-Z2, SB-Z14).
Written by a harness author from stock observations only (class E: not read; the decompiled game and the shipped Lua's behaviour were not opened). Every number is an oracle measurement of the stock client; method names are the Lua-visible API (class D), state names are what the game reports.

## Behaviour

A crowd of zombies that all know where a standing player is walks and runs to it, lunges at about 3.4 squares, and attacks from 0.44 to 0.5 squares of the player's centre. Zombies do not stack: they overlap each other by up to 0.3 to 0.4 squares (down to 0.1 or 0.2 in a pile of 50) and form a pile round the player that holds at most about 15 attackers; the rest stand behind. A standing player is **not** pushed by the pile (0.00 squares in 52 crowd trials, 5 to 50 zombies, 25 s). While zombies bite it, the player is held in a bite reaction of 1.45 s per bite, in which its keys do nothing. When the number of zombies attacking at one moment reaches 2, 3 or 6 (the Strength option 1, 2 or 3) the player is **dragged down**: 33 updates after the first of those attacks begins the drag-down flag turns true, the player goes into a death reaction, lies on the floor 205 updates later and is dead; the zombies then eat the body, at most three at a time. Below that number the zombies' wounds kill a naked or lightly dressed player in 10 to 40 s. A sprinter did not trip in 343,000 updates of chasing. A player that runs (shift and a direction) leaves a crowd of shamblers behind; one that walks does not get away from three.

## Method (what was run)

Stock client 42.22, solo world, through `tools/oracle/client_motion.py` behind `tools/oracle/resource_guard.py` (private display, silenced audio, scratch profile, client lock; no Steam). Harness `tests/oracle/zombie_crowd/` (README there): 69 sessions in all (4 survivable, 2 trip, 63 drag-down; the two pilots are left out), listed in `.local/golden/zombie_crowd/manifest.jsonl`.
- **Survivable sessions** `s1` to `s4` (25 minutes each, four separate client starts): blocks `sep`, `att`, `keys`, `trip`, `hurt`. The client was started with `-debug` so that the player's god mode works (without `-debug` the call is ignored: found by `isGodMod()` reading false). Everything else is the stock's defaults: ZombieLore Strength 2 (Normal), Sight and Hearing 2, ZombiesDragDown true, ZombiesCrawlersDragDown false, noon, the open grass field of `tests/oracle/motion/lib.lua`.
- **Trip sessions** `trip_a`, `trip_b`: the `trip` block alone with a wider detection (animation state names and more flags), the two controls below.
- **Drag-down sessions** (one fatal cell each, 63 sessions): the player not in god mode, k zombies evenly round it at 2.5 squares, made aware at once; the Strength option 1, 2, 3; speeds shambler (most), fast shambler, sprinter; keys none, `w`, shift+`w`, space (the shove key every second), left click every second; two cells with the third attacker made late (8 squares away); two with a client started without `-debug`. A drag-down kills the player and nothing brings it back (README: five ways tried), so there is one cell per session.
- Rows are the script's own events: every state change of every zombie and of the player with its update number, a sample every 6 updates (the player's place and every zombie's place and state). Time in seconds is updates over 60 (the client ran at 60 updates a second).
- **Intervals.** Means carry 95 percent Student-t intervals over trials (n in the table); shares use Wilson; a count of nothing uses the exact Poisson upper bound. **Between-session spread** is the unit that matters for a gate: the four survivable sessions are given as per-session means and their standard deviation (section "Spread"). Unlike the armour probe (sessions 2 to 5 times chance), the sessions here agree closely: the sd between sessions is 0.01 to 0.05 s in the attack gaps and 3 to 9 pairs in 140; the harness is deterministic in its set-up (exact places) and the zombies' choices have little chance in them.
- Ours was measured only through the existing tool `tools/parity/client_window/window_checks.py crowd` (two runs, builds of 2026-11-17 and 2026-11-22; both agree to 0.01 squares on the metrics below); no new crate code.

## Rules

### CR1 Contact: how close the attackers come (statistical)

The nearest zombie to the standing player stands at **0.44** squares (sd 0, n 16 trials) at 2 and 5 s and at 0.47 to 0.50 later; the median of the attackers is 0.54 (5 zombies), 0.88 (20), 1.03 (50) at 20 s, the 90th percentile 0.77, 2.3, 2.7. In a pile of 50 the nearest zombie ends at **0.11 +-0.02** squares from the player's centre (0.19 +-0.10 at 14 s). F6 measured 0.48 to 0.53 for a lone attacker at the moment of the wound; F1 gave 0.62 and 0.68 as the distance at which a lunge ends in an attack: the zombie closes in further during the attack. (Ours stands at 0.63 to 0.68 and never closer.)

### CR2 Separation between zombies: overlap, not stacking (statistical)

Pairs closer than 0.6 squares (the sum of two bodies) and the nearest pair, at 2, 5, 9, 14, 20 s after the zombies were made aware, on the spiral places of `window_checks.py crowd` (3 to 7 squares out, speeds shambler, fast shambler, sprinter in turn); mean +- 95 percent interval over trials (5 zombies: 16 trials in 4 sessions; 20: 12; 50: 8):

| Zombies | | 2 s | 5 s | 9 s | 14 s | 20 s |
|---|---|---|---|---|---|---|
| 5 | pairs < 0.6 | 0.0 | 0.8 +-0.5 | 1.1 +-0.3 | 0.9 +-0.4 | 0.9 +-0.5 |
| | nearest pair | 2.95 +-0.17 | 0.61 +-0.07 | 0.50 +-0.04 | 0.58 +-0.03 | 0.59 +-0.02 |
| 20 | pairs < 0.6 | 4.4 +-1.3 | 17.0 +-4.0 | 27.2 +-5.2 | 33.8 +-3.1 | 34.5 +-2.7 |
| | pairs < 0.3 | 0.2 | 0.2 | 0.5 | 1.5 +-0.8 | 0.6 +-0.5 |
| | nearest pair | 0.39 +-0.11 | 0.34 +-0.07 | 0.30 +-0.06 | 0.25 +-0.05 | 0.28 +-0.06 |
| 50 | pairs < 0.6 | 16.5 +-8.3 | 32.4 +-3.9 | 69.0 +-16.6 | 123.8 +-12.6 | 142.1 +-6.9 |
| | pairs < 0.3 | 3.1 +-2.5 | 2.4 +-2.0 | 7.1 +-1.0 | 10.2 +-2.4 | 9.8 +-1.7 |
| | nearest pair | 0.09 +-0.09 | 0.20 +-0.07 | 0.09 +-0.05 | 0.10 +-0.05 | 0.18 +-0.04 |

20 shamblers only: pairs < 0.6 at 20 s 35.8 +-3.8, nearest pair 0.35 +-0.03; 20 sprinters only: 49.6 +-4.7 and 0.13 +-0.03 (sprinters arrive together, so they overlap more and earlier: 8.4 +-2.4 pairs under 0.3 at 20 s against 0.1 for shamblers). The pile is settled by 14 s. So there is a soft push between zombies (nothing sits on the same point for long, the nearest pair is 0.1 to 0.2 in a pile of 50), weaker than a hard separation: attacking zombies are not pushed by anyone (PK15).

### CR3 The pile does not push a standing player (statistical)

The player's place moved by **0.00** squares (largest 0.01) at 2, 5, 9, 14, 20 s in all 52 crowd trials (5, 20, 50 zombies; 4 sessions), with up to 15 zombies attacking at once and the player in the bite reaction. (PK11 to PK15 say the same: a standing player in the hit reaction is not pushed.) Ours moves it 3.0 squares (20 zombies) and 11.4 (50) in 20 s.

### CR4 How many attack at once (statistical)

Zombies in the attack state at 20 s: 5 zombies 3.6 +-0.4; 20 zombies 7.6 +-0.5; 50 zombies **15.0 +-1.3**; 20 sprinters 13.0 +-0.9; 20 shamblers 7.1 +-0.5 (the sprinters get there first; at 14 s shamblers 6.1). The ring that can reach the player holds about 15; the other 35 stand behind (median distance to the player 1.0, 90th percentile 2.7).

### CR5 The attack cycle with several attackers (statistical; god mode, shamblers at 2.5 squares, 35 s, 12 trials per k, 4 sessions)

The first zombie's attack begins 1.37 to 1.39 s after the zombies are made aware (they lunge 2.5 squares). An attack state lasts **76 or 79 updates (1.27 or 1.32 s)** in 68 percent (k=1) to 89 percent (k=8) of attacks (also 75 updates; the rest are cut short: 28 percent last 1 update at k=1, 16 percent at k=2, 9 percent at k=3, 1 percent at k=8, when the bite reaction or a stagger ends them at once). After it the zombie either goes straight back into a lunge and attacks again (gap between attack starts **82 updates = 1.37 s**; 89 in a fifth of the attacks of a lone zombie) or steps back (stagger-back 41 updates) and comes again (gap **163 updates = 2.72 s**, F6's gap). The share of straight re-attacks rises with the number of attackers:

| k | gap = 82 or 89 updates | gap = 163 or 164 | stagger-backs per zombie in 35 s | attack starts per zombie in 35 s | mean gap, s | mean attack length, s |
|---|---|---|---|---|---|---|
| 1 | 51 percent (28 at 82, 23 at 89) | 40 percent | 11.4 +-0.6 | 16.9 +-3.4 | 2.03 +-0.10 | 0.90 +-0.08 |
| 2 | 64 percent | 19 percent | 8.3 +-1.1 | 19.0 +-0.3 | 1.82 +-0.07 | 1.03 +-0.05 |
| 3 | 69 percent | 12 percent | 7.0 +-0.5 | 20.1 +-0.7 | 1.71 +-0.04 | 1.09 +-0.03 |
| 5 | 84 percent | 4 percent | 4.2 +-0.7 | 22.7 +-0.2 | 1.52 +-0.02 | 1.20 +-0.02 |
| 8 | 77 percent (all at 82; the rest 70 to 99) | 1 percent | 2.6 +-0.2 | 22.6 +-0.2 | 1.51 +-0.02 | 1.25 +-0.01 |

(What makes the zombie step back after an attack is not known: 69 percent of attacks of a lone zombie end in a stagger-back, 12 percent of attacks at k=8; the player in god mode does nothing.) A zombie attack that lands starts the player's bite reaction at once (CR8).

### CR6 Drag-down (exact rule; statistical times)

**The model** (`crowd_report.py --part model`, a spec model of the tier exact): an attack's bite lands 33 updates after the attack begins (if the attack is still on); the drag-down flag turns true at the first landing at which the number of zombies in the attack state at that update is at least 2, 3 or 6 (Strength option 1, 2, 3), and never otherwise (never with the player in god mode). It is right, to 2 updates, in **53 of 53** fatal cells (every cell with attackers in step, the three speed kinds, the late arrivals, the client without `-debug`), and in 5 of 5 running cells (no flag, none predicted) and 4 of 5 shove cells (to 3 updates; the fifth predicted 442 and saw 332).

With the player not in god mode, the drag-down flag of the player turns true **exactly 33 updates after the first attack begins in a crowd that has reached the number**, in 30 of 31 cells that attack in step (32 once), whatever the speed kind. The number of zombies attacking at that moment is 2, 3 or 6 for the Strength option 1 (Superhuman), 2 (Normal, the stock's), 3 (Weak) (SB-Z2's table is confirmed):

| Strength option | k zombies at 2.5 squares | flag seen | first attack, s | drag-down, s | attackers at the drag-down | on the ground and dead, s |
|---|---|---|---|---|---|---|
| 1 | 1 | 0 of 3 | 1.43 | - | - | 26.9 to 48.4 (wounds) |
| 1 | 2 | 3 of 3 | 1.39 | 1.94 | 2 | 5.34 +-0.02 |
| 1 | 3 | 2 of 2 | 1.38 | 1.93 | 3 | 5.34 |
| 2 | 2 | 0 of 2 | 1.40 | - | - | 16.4 and 20.2 (wounds) |
| 2 | 3 (shamblers) | 5 of 5 (3 with `-debug`, 2 without) | 1.39 +-0.05 | 1.94 +-0.05 | 3 | 5.36 +-0.02 |
| 2 | 3 (fast shamblers) | 3 of 3 | 1.36 | 1.91 | 3 | 5.32 |
| 2 | 3 (sprinters) | 3 of 3 | 0.60 | 1.14 | 3 | 4.55 |
| 2 | 4 | 3 of 3 | 1.39 | 1.94 | 4 | 5.34 |
| 2 | 6 | 2 of 2 | 1.37 | 1.92 | 6 | 5.32 |
| 3 | 4 | 0 of 2 | 1.38 | - | - | 11.5 and 11.5 (wounds) |
| 3 | 5 | 0 of 2 | 1.38 | - | - | 10.4 and 10.1 (wounds) |
| 3 | 6 | 3 of 3 | 1.36 | 1.91 | 6 | 5.32 |
| 3 | 8 | 2 of 2 | 1.40 | 1.95 | 8 | 5.0 to 5.4 |

(The two sessions of a client started without `-debug` flagged at 1.86 +-0.95 s, the same within noise.) From the flag: the hit reaction starts at once, the animation goes to a death clip 1 update later, **204 or 205 updates (3.41 s) after the flag the player lies on the floor and is dead in the same update** (30 of 31; one at 167). With fewer attackers than the number the zombies' wounds kill the player: 2 zombies (Normal) in 16.4 and 20.2 s, 1 zombie (Superhuman) in 26.9, 37.6 and 48.4 s, 4 zombies (Weak) in 11.5 and 11.5 s, 5 in 10.4 and 10.1 s. The third attacker arriving late (8 squares out, about 4 s later): the flag comes when it begins to attack (option 2: 11.8 +-4.6 s, n 3, with 2.7 attackers counted; option 1 with 2 zombies: 14.7 s, n 2), or never when the first zombies have killed the player before (option 3 with 6: 0 of 2).
**`ZombiesDragDown` false** (one exploration session, not a recorded cell: a client without `-debug`, 8 shamblers at 3 squares, the player not in god mode): no flag, the player in the bite reaction, `PlayerFallDownState` and dead at 4.6 s by wounds. **God mode** stops the drag-down: with the player in god mode (client with `-debug`) 3 and 8 zombies (option 2) attacked for 37 s with no flag and no death. A crawler counts only with ZombiesCrawlersDragDown (stock false; not run).

### CR7 After the death: who eats (statistical)

At 4 s after the death the number of zombies in the eat state is **at most 3** whatever the crowd: 3 of 3, 3 of 4, 3 of 6, 3 of 8 (option 3), 2.5 of 5; the rest stand round it (median distance to the body 0.34 to 0.66; with 6 zombies 6.5 pairs are closer than 0.6, with 8 zombies 7.5). F8 saw three sprinters eat for 40 s.

### CR8 What the keys do while grabbed (statistical; god mode, k = 1 and 3 shamblers at 2.5 squares, keys for 6 s from the first update the player is in a bite reaction, 12 trials per cell, 4 sessions)

A bite puts the player into a **hit reaction of 1.45 s (87 updates)** (1.46 to 1.52 s for 1 zombie; with 3 zombies it is renewed by the next bite: 1.58 to 2.0 s with 0.25 to 0.5 s of spread). In it the player does not move whatever it presses: displacement after 1 s is 0.00 in all 168 trials. The key presses are not buffered as taps: **held** keys act at the first update after the reaction (walk `w` or `s`: first movement at 1.53 s with 1 zombie; shift+`w` run 1.47 s), **tapped** keys do not (the shove key pressed once a second first acts at 2.18 s with 1 zombie, 2.27 s with 3: the press at 2.0 s). Left click and ctrl+click do nothing (no weapon; the aim state at 1.47 s). Displacement after 6 s: none 0.00; click 0.00; ctrl+click 0.02 to 0.08; shove 0.06 to 0.10 (the zombies are shoved, the player stays); `w` 9.7 (1 zombie) and 8.6 +-1.7 (3 zombies); `s` 9.8 and 3.4 +-1.8; shift+`w` 19.2 and 16.3 +-1.9 (with 3 zombies the run bumps into one: bumped, bump and get-up states in 12 of 12 trials, the player falls and gets up).
In the **drag-down** cell (not in god mode, k = 3, option 2) the keys do not prevent it: `w` 6 of 6 (flag at 1.93 s, as with no key), click 5 of 5; **shove** every second: the flag 4 of 5, delayed to **4.9 +-0.7 s** with 2.8 attackers counted (one run died of wounds first), the player dead at 9.7 s; **running** (shift+`w`): 0 of 5, the player ran away from three shamblers (203 +-43 squares by the end of the cell) and lived.

### CR9 A sprinter that chases does not trip (statistical; source-only ZC16 contradicted)

48 batches of 40 sprinters (speed option 1, the five sprint walk types) chasing the standing player from 8 to 12 squares, 7 s each: 806,400 zombie-updates of which **343,048 walking, path-finding or lunging**. In sessions 1 to 4 (219,808 walking updates) every update the state and the flags (tripping, bumped, bump-fall, falling, on the floor, knocked down, fake dead) were read; in the two trip sessions (123,240) also the animation state and nine animation variables. **No zombie ever tripped, bumped or fell: 0 events** (the 41 flagged changes are zombies with no state in their first 10 updates and one face-target state). The exact 95 percent upper bound is 3.0 events in 343,048 updates = **8.7 x 10^-6 per update (0.0065 per 750 updates)**: the source's rate of one update in 750 (1.3 x 10^-3) is refuted by a factor of 150. **Controls:** (1) making five zombies trip by hand (`setTripping`) at update 100 produced nothing in the flags (the setter does not set what the reader reads: the detection is not proven to see a real trip by this control); (2) the player sprinting into a standing, aware zombie produced no bump either (the zombie lunged: its states idle then lunge only). What a real trip looks like on the stock is therefore not known; but a trip that left the states, the animation state, the flags and the variables listed unchanged is not a trip. See `spec/QUESTIONS.md` `zombie.trip.001`.

### CR10 The wounds of a crowd (statistical; the player not in god mode, 3 wound changes or 15 s, 24 trials per k, 4 sessions)

First wound at **1.93 s** (1.92 for 2 zombies; 1.93 +-0.00 over 24 trials) after the zombies are made aware, i.e. the bite 33 updates after the first attack begins. Further wound changes (a new kind on a part, or a new part) came every **2.97 +-0.17 s** with one zombie and every **1.01 +-0.28 s** with two. Kinds of the 72 changes with one zombie: laceration 32, bite 31, scratch 9; of the 72 with two: bite 35, laceration 27, scratch 10 (the player in its random start clothes). A change is only counted when the part's kind flags change, so a second wound of the same kind on a part is not counted: the numbers are a lower bound of the wounds. Lethal without a drag-down: see CR6 (one shambler 26.9 to 48.4 s, two 16.4 and 20.2 s, four or five weak ones about 10 to 11.5 s), by wounds to the neck and the torso.

### CR11 What is not like the earlier notes

- "The invulnerable player ended lying" (fight_field, client-rates Z3): the god mode of those runs was off (it only works under `-debug`), the player was dragged down and killed.
- The F6 bite mix (scratch 15, laceration 13, bite 5 of 33 for a naked player) and this mix (clothed) are different draws; the clothes and the part decide.

## Gates for the implementer (ZOMBIE-CROWD in `docs/plans/agent-queue.md`)

Each gate is the stock's mean with the stock's interval, widened to the sd between the four sessions where that is larger. The scene is the crowd mode of `window_checks.py crowd` (5, 20, 50 active zombies on the spiral places, the character standing, the debug game) read at 20 s, a gate holds when ours is inside the range.

| Gate | Range |
|---|---|
| player's move at 20 s, 5, 20 and 50 zombies | at most 0.05 squares (stock 0.00; ours 0.00, 3.0, 11.4) |
| nearest zombie to the player at 20 s | 5: 0.46 to 0.53; 20: 0.30 to 0.45; 50: 0.07 to 0.20 (ours 0.63, 0.36, 0.28) |
| pairs closer than 0.6 at 20 s | 5: at most 3; 20: 28 to 41; 50: 129 to 150 (ours 0, 37, 145) |
| nearest pair at 20 s | 5: 0.54 to 0.65; 20: 0.20 to 0.36; 50: 0.11 to 0.22 (ours 0.60, 0.37, 0.22 to 0.24) |
| attackers at 20 s | 5: 3 to 4.5; 20: 6.8 to 8.3; 50: 13 to 17 |
| attack length | 76 or 79 updates in at least 65 percent of attacks (k=1) and 85 percent (k=5, 8); gap between one zombie's attack starts 82 updates (straight re-attack) or 163 (after a stagger-back of 41 updates); the share of 82 or 89 rises from 51 percent (1 attacker) to 84 percent (5) |
| first attack of a ring of shamblers at 2.5 squares | 1.37 to 1.40 s |
| drag-down | the flag exactly 33 updates after the first attack that makes the attackers reach 2, 3, 6 (Strength 1, 2, 3); never below that number; never with the player in god mode; the player dead and on the floor 204 or 205 updates later; 3 zombies at most eat the body |
| bite reaction | 87 updates; no key moves the player in it; held movement keys act in the first update after it; a tapped shove key acts only if pressed after it |
| trips | none (a sprinter chase of 340,000 updates: 0 events) |
| first wound of one zombie's attack on a vulnerable player | 1.93 s (33 updates after the attack began, 1.38 s after the aware) |

## Ours, measured with the existing tool (no stock-side change)

| | Stock (this run) | Ours (window_checks.py crowd, 2026-11-17 and 2026-11-22 builds) |
|---|---|---|
| player moved by the pile at 20 s (5, 20, 50) | 0.00, 0.00, 0.00 | 0.00, 3.00, 11.4 |
| nearest zombie to the player at 20 s (5, 20, 50) | 0.49, 0.38, 0.11 | 0.63, 0.36, 0.28 |
| pairs under 0.6 at 20 s (5, 20, 50) | 0.9, 34.5, 142 | 0, 37, 139 to 145 |
| nearest pair at 20 s (5, 20, 50) | 0.59, 0.28, 0.18 | 0.60, 0.37, 0.22 to 0.24 |
| median distance to the player at 20 s (5, 20, 50) | 0.54, 0.88, 1.03 | 0.68, 0.83, 1.06 to 1.09 |
| 90th percentile distance at 20 s (20, 50) | 2.3, 2.7 | 1.1, 5.7 to 6.0 (the pile's stragglers are left behind as the player is carried away) |
| attack timing, drag-down, keys, trips, wounds | CR5 to CR10 | not built or not measured: the active zombie's attack repeats are not in the window tool's output; the player has no damage path, so there is no bite reaction, no drag-down and no wound |

The separation of zombies from each other is close to the stock's (the pile settles with the same overlap, within 10 percent on the pair counts); what is wrong is the player: pushed by the crowd where the stock's is held, and the attackers' final distance (0.63 to 0.68 against 0.44 to 0.5, and the nearest zombie of a 50-pile at 0.28 against 0.11).

## Spread (the stock's own noise; four survivable sessions)

Per-session means (`crowd_report.py --part spread`): the attack gap of one zombie in seconds, k=1 2.057, 2.045, 2.018, 2.018 (sd 0.020); k=3 1.687, 1.778, 1.720, 1.677 (sd 0.046); k=8 1.520, 1.508, 1.504, 1.521 (sd 0.008). Pairs under 0.6 at 20 s: 20 mixed 34.7, 38.3, 35.0, 30.0 (sd 3.4); 20 shamblers 38.0, 39.0, 37.5, 28.5 (4.9); 50 mixed 145, 147, 147, 129.5 (8.5). Nearest pair at 20 s: 20 mixed 0.340, 0.306, 0.244, 0.246 (0.047); 50 mixed 0.202, 0.138, 0.180, 0.190 (0.028). The session is not a large source of variation here, but the fourth session of the pile counts was lower than the other three in every pile cell (30 against 35, 28.5 against 38, 41 against 52, 129.5 against 146): note it, do not average it away.

## Quirks

None registered: the stock's behaviour is taken as it is (the god-mode exception to the drag-down is the stock's rule). Ours' push on the player is a defect of ours (task ZOMBIE-CROWD).

## Ranges and edge cases

- One session per fatal cell: the numbers are of 3 to 6 sessions each; the Wilson interval of "3 of 3" is 0.44 to 1.00. The rule (flag when the attackers reach the number) fits all 63 cells: of 54 cells with the number reached 46 flagged (the 8 that did not: the 5 that ran away, one shove cell, two with the last attacker too late), of 9 cells below the number none flagged.
- The number of attackers is the number of zombies in the attack state at the same update; zombies attacking in step (as here) reach it together. Not run: zombies arriving one by one at the player's side with a gap of a second, a crawler among them, zombies attacking from one side only, a player in a doorway or against a wall, vehicles, a lying zombie.
- The first attack of a ring at 2.5 squares begins at 1.37 to 1.40 s; from further away the lunge starts at about 3.4 squares (F1).

## Randomness

The drag-down is deterministic in its timing (33 updates, 205 updates). The attack cycle (82 or 163 updates after a stagger-back or not) and the wound kinds are drawn; the shares are in CR5 and CR10 with their trials. Sessions agree (Spread).

## Lua-visible API

The player's `isDeathDragDown`, `isDead`, `isOnFloor`, `isGodMod`, `getCurrentStateName` and `getAnimationStateName` (states: `PlayerHitReactionState`, animation `hitreaction`, `hitreaction-bite`, `hitreaction-endDeath`, then `PlayerOnGroundState` / `onground`); a zombie's `getCurrentStateName` (`AttackState`, `LungeState`, `WalkTowardState`, `StaggerBackState`, `ZombieEatBodyState`, `ZombieIdleState`, `PathFindState`), `isTripping`, `isBumped`; the sandbox options `ZombieLore.Strength`, `ZombieLore.ZombiesDragDown`, `ZombieLore.ZombiesCrawlersDragDown`, `ZombieLore.Speed`.

## What the stock run could not give

- A **real trip** (no instance; the controls could not make one): QUESTIONS `zombie.trip.001`.
- Whether the **attackers' number** counts zombies in the attack state only, or those near too (only synchronous attackers and one late arrival were run), and what a crawler does.
- The player **not standing still** (walking in a crowd: the push on a moving player, PK14), a player **against a wall**, a crowd **in a doorway**, zombies from **one side**; a **lying** zombie in the pile.
- The reason a zombie **steps back after an attack** (69 percent alone, 12 percent in a crowd of 8).
- The **frame cost** of hundreds of zombies on the stock (the harness timestamps exist, the stock's frame rate with 50 was not read: a later step with the population).
- **Sound and picture**: the zombies' voices, the bite cry, the drawn pile (only positions and states).
- The **player's own start clothes** (random per session: they change the wound mix); the weapon in hand (bare hands only: a shove stopped a drag-down for 3 s but no weapon was run).
- **Ours' attack repeats and wounds**: the player has no damage path; nothing to compare.

## Harness

`tests/oracle/zombie_crowd/` (README, `crowd_run.py`, `crowd_report.py`, the Lua); goldens `.local/golden/zombie_crowd/` (69 runs, `manifest.jsonl`, `report_all.txt`). Check with `luac5.1 -p`.
