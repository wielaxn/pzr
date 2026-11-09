# The order of one update of the local player

Ledger ids: sim.player.update.* (`spec/ledger/player.tsv`)          Tier: exact for the order (it decides which rule sees which value), free for the cosmetic steps
Pinned build: 42.22 (Steam build 26221929; `research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/player-update.md". The rules each step runs are in the specs named in the right column; this file only fixes the order and the early exits, which an implementation that splits the player into single-purpose systems must reproduce.

Written by a spec writer who read the decompiled source (class E, the player update and the character update) and wrote the order in words. **All of it is source only**: the order cannot be observed from outside except through effects (two measured effects are given at the end). Names in the steps are plain words; the Lua events are Lua-visible names.

## Behaviour

Once per client update (60 per second by default) the local player runs its update; the frame multiplier (30 times the frame time) scales every rate ([time](../time/frame-time-multiplier.md)). The player's update first does the player-only work (input, movement request, attack, interaction), then the common character update (statistics, body, actions, state machine) runs, then the position is sent to the server (multiplayer). A remote player (another client's player on this machine) runs only a short path of the same function. The server runs the character update for connected players with the player-only input steps skipped.

## Rules: the sequence (local player, in order)

1. **Housekeeping.** A test mode may make the player a non-player character. If the player is falling, burning, or the game speed is above 1 on a client, the game speed is set to 1; a falling player that is grappling lets go. If no attack is under way the "attack started" flag and the attack kind are cleared. The running time counts up while running or sprinting with movement, else resets. The last-collide timer counts down.
2. **Dying and cheats.** The death-drag-down check (player-death PE1 e); the debug god-mode key; the network update of the player's own sync state; the deferred movement of the animation is applied to the position (`doDeferredMovement`: the movement the animation asks for this update); vehicle collision tests; the equipped items' sounds; the emitter.
3. **Slow statistics of the player.** Mechanics items; temperature check; the aiming stance if the weapon is ready; the reticle mode; the nutrition update; the fitness update (the exercise stiffness); the vision-effect targets (the objects whose visibility depends on the player).
4. **Sound listener, safety system (multiplayer; [player-multiplayer](player-multiplayer.md) PG3), dead-and-finished exit.** In a solo or hosted game a player whose death has finished stops here (nothing more is updated). The building definition the player stands in is marked visited unless invisible. On a server, every 200 updates the safehouse trespass check runs.
5. **Timers.** A remote player not heard from for 600 ticks is removed from the cell. Time since last network data, since a door was opened or closed, since being targeted, are increased by the multiplier; the "targeted by zombie" flag is cleared (set again by zombies' spot tests during the update).
6. **Action group, endurance alarm.** The animation action group is checked. If the player did not move by own input and endurance is below the danger warning (0.25), a one in `300 / multiplier` draw adds 1 Fitness experience. If the player moved by own input the game speed resets to 1, and the Lua event `OnPlayerMove` fires on a non-network game.
7. **Remote player branch.** For a remote player: if it is dead, finish. Otherwise the attack-loop and heart sounds, the near-wall and near-vehicle checks, the idle fidget (`Ext`), moving and sprinting timers, the aiming delay, the walk-speed variables (on the server), and the endurance (in a vehicle a separate rule) run, and the update ends.
8. **Local player pre-input.** The camera follows this player; the moodle display is bound; the "zombie slows you" timer is cleared when no zombie is within 1.2 tiles; the context panic falls by `1.5 x time delta`; the time since a zombie was seen grows; **`OnPlayerUpdate` fires**; movement-press timers update; the pressed-movement variable is set; the dead-player update runs and, if the player is dead, the update ends; sounds, vocal properties, the worn bag container, **the sneak key** ([player-stealth](player-stealth.md) PH1), near wall/vehicle, the fidget, the interact-key panic, music intensity events.
9. **Early exits.** A sleeping player: not moving. If movement is ignored (a state flag) or the player sleeps: the interact-key state is cleared and the update ends. If an action that blocks movement is running: the interact state is cleared, a driver's controls are reset, and the update ends.
10. **Vehicle, reload, walk-to.** Enter/exit vehicle requests; action group; the reload check; the walk-to request (the click-to-walk path of the Lua `pathToLocation`); if an action now blocks movement, end. A player in a vehicle runs the vehicle update and ends here. Vehicle containers are checked; the player is made collidable; the seen flags are reset.
11. **The interact key** ([player-interaction](player-interaction.md) PI1): if a decision was made and performed, the update ends.
12. **Input state.** The charge time counts while aiming; the input state is read: melee (shove), grapple, attacking, aiming, running, sprinting ([player-combat](player-combat.md) PA1); running needs "allow run", sprinting needs movement and cancels running; picking up a body cancels aiming; the aim flag is set (an attack press forces aiming); aiming stops the timed-action queue if the action says so ([player-interaction](player-interaction.md) PJ5) and sets not-moving; a farming player cannot aim; the zombie-seen tick counter increases.
13. **Movement from input.** If the player is not in the stagger-back or fake-dead state: the movement request is read from the keys or stick (up to eight directions and the aim vector) into the move direction and facing; the aiming delay updates; the "been moving / sprinting for" timers update; the endurance update runs ([movement-combat](movement-combat.md) E1 to E4); a set of speed factors is computed from gait, traits and weight (a sprint modifier; Athletic x1.2; Overweight x0.99, Obese x0.85, weight over 120 kg x0.97, Out of shape x0.99, Unfit x0.8 when running or sprinting; aiming while moving x0.7 and the Nimble factor) and used to decide the walking state; **no observable effect on the measured speeds was found** for these factors (speed comes from the animation and the speed variables; client-rates G2), so they are listed, not specified further. Drunk adjustments to the move request are applied for a player at Drunk level 2 or more (below).
14. **Attack triggers.** Shove, then grapple, then aimed attack: [player-combat](player-combat.md) PA2, PA26, PA27. Head-look-around when idle and aim keys held. Facing: an aiming player faces the aim vector; the move direction follows facing when not aiming.
15. **Movement speed request.** If the player moved: sprinting gives a current speed of 1.5, running 1.0, walking 0.5 (these are the lengths compared in the spot chance, [player-stealth](player-stealth.md) PH6); else 0. Unless an action overrides the animation: a moving player without a path stops walk-stopping actions (walking) or run-stopping actions (running or sprinting); with a path, walking actions are stopped. A slow timer from zombies holding the player multiplies the speed by `1 - slow factor` and the factor falls by `multiplier / 100` per update. The move direction is set to the current speed length.
16. **Late.** The recalculation of the visible squares is requested when the position, facing or path square changes; the closest-zombie distance is reset to a large number for this update; the player separates from other characters ([player-collision](player-collision.md)); sleeping pills wear off (one per 2 game hours); the torch strength updates; the "moving" flag is set; trees: an in-trees speed variable is set; **a sprint is refused and turned into a run (and the Cant-sprint moodle shown) when the player is in trees, on a collapsed fence, or the walk speed is under 0.4 or the leg injury over 0.5**, and a sprint into trees or a collapsed fence makes the player stumble (bump type "left", fall, trip obstacle type tree: the measured falls of client-rates I1); wind speed and force are read.
17. **After the player-only steps the character update runs** (statistics, body damage, moodles, the action stack of [player-interaction](player-interaction.md) PJ2 and PJ3, the state machine, animation, falling and landing, the nutrition, the thermoregulator: [body-skills](body-skills.md) B7 gives the order inside the statistics), then the player's position is sent to the server.

## Drunk movement (source only; measured effect: none)

With the Drunk moodle at level 2 or more: a delay timer counts up by the multiplier; while it is below `4 x Drunk level` (adjusted for frame rate) the move request and facing repeat the previous update's. When the timer has run out it resets; then, if the player is moving and a draw `0 to 159` is below the Intoxication statistic, the facing is turned one step (a one in 20 chance of two steps) to the left or the right (to the side that reduces the angle to the wanted facing when it is 2 or more steps away, else a coin flip), and the move vector follows the new facing; if running or sprinting and a draw `0 to 1999` is below `Intoxication x Drunk level`, the player trips: a bump of type "tripping from sprint" with a fall, forward or backward (one in 5 forward), as a bumped state. The probe `tests/oracle/player/locomotion_drunk.lua` (by the locomotion pass) measures it; see [player-locomotion](player-locomotion.md).

## Measured effects of the order

- The speed variables read by the animation are those of the previous update's moodle levels (movement-combat V1, V7 and the "three updates" of that case design).
- The endurance cost and recovery of one update use the moodle level of the previous update (movement-combat V1) because the moodles update inside the character update, after step 13.

## Corrections to earlier specs

None.

## Quirks

- The speed factors of step 13 look like they should change the speed and do not (no effect measured): a candidate for the implementer to skip.
- A held interact key that finds nothing leaves the decision pending and fires `OnContextKey` every update (player-interaction PI1).

## Ranges and edge cases

A dead player: steps 1 to 8 run, then the update ends. A sleeping player: the update ends at step 9. A player in a vehicle: ends at step 10. A player whose movement is ignored (a state like a hit reaction): ends at step 9.

## Randomness

The fitness experience draw (6), the drunk draws (13), the attack variation (player-combat PA2).

## Lua-visible API

`IsoPlayer:update/isJustMoved/isRunning/isSprinting/isAiming/isAsleep/getVehicle/hasPath/pressedMovement/getPlayerMoveDir/getCurrentSpeed`, the events `OnPlayerUpdate`, `OnPlayerMove`, `OnContextKey`, `OnTick`.

## Harness

None specific; the effects are covered by the measured specs cited. A client trace with the update order would need instrumentation the oracle does not have.

## Coverage ledger

Examined: the whole update from the start to the late steps (the code between step 8 and step 16 for the local player in full; the remote branch in outline). Not examined: the walk-to path following (steps 10), the vehicle update (player-vehicles), the exact formulas of the speed factors in step 13 (no effect), the joypad branches, the AI-controlled (NPC) player branch, the spectator and debug branches.
