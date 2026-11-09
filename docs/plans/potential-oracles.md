# Potential oracles (ideas, not scheduled)

Oracles that would use the same structure as the motion oracle (`motion-oracle.md`): a script drives the stock game and ours the same way, a per-update log (or a picture) is written on each side, a comparison prints a table with tolerances taken from the stock's own run-to-run noise, and frame isolation shows the failing rows side by side. Nothing here is started. Each entry says what it checks, what it needs, and what it would replace. Owner request, 2026-11-08: keep these as a list of possible oracles in a file of their own.

Common rules: Lua first and Java only for listed gaps; nothing from the game is committed; audio silenced; scratch directories and the client lock; no class or method names from the decompiled source in committed files.

## Same script, same log, same table

| # | Oracle | Checks | Needs | Replaces or closes |
|---|---|---|---|---|
| 1 | Zombie behaviour per update | A zombie of a given walk type and outfit, spawned at a place, with a target at a distance and doors, fences and windows in the way: position, state, path, senses (sight and hearing events), animation. | Spawn event; zombie log extras; our zombie plugin already exists | Statistical sense checks; the 26 open `zombie_fight` rows (stagger rule, thump pace, one eater, unseen-part bleeding) |
| 2 | Combat per update | Player swing, shove, stomp, aimed shot at a zombie at a set distance and angle: hit frame, damage, knockback, the weapon animation. | Attack event; combat log extras; the player combat slice | Per-hit damage tables; the weapon-use animations |
| 3 | Timed actions and item use | Eating, equipping, opening containers and doors, climbing, crafting: action clock, progress value, animation nodes per update. | Item/action events; the Lua client role on our side | The timed-action specs (PJ rules) |
| 4 | Vehicles | Driving input, steering, wheel rotation, doors, engine state, collision response. | Vehicle spawn and input events; the vehicle plugin and physics | Vehicle spec rows that are source-only |
| 5 | Animals | Movement, states, animation of each animal definition. | Animal spawn; the animal plugin | Animal spec rows |
| 6 | Falls, knock-downs, ragdoll settling | Per-update motion of a drop, a knock-down, a ragdoll. | A way to trigger them; the physics plugin | The landing damage cells (already measured) get the motion on top |

## Same driver, a picture as the output

| # | Oracle | Checks | Needs | Replaces or closes |
|---|---|---|---|---|
| 7 | Scripted render capture | Time of day, weather, light sources, player place, zoom and camera per frame; pictures with a heat map and isolated-frame sheets. | A reliable way to set the clock and weather on the stock (the `hour` scene key did not darken the picture) | The main check for the lighting and vision work; `render_scene` stays for fixed scenes |
| 8 | UI frame capture | A key and mouse script through menus and windows, capturing each screen with the call census per screen. | Mouse events in the script; the Lua client role | The 43 stretches recorded by the UI research; the check for the UI tasks |
| 9 | Audio event trace | The sound events fired per update (which sound, which update, which parameters); no audio played. | The audio plugin's call trace (the call-trace parity of `docs/design/audio.md`) | The audio spec rows that are source-only |

## Network and data variants

| # | Oracle | Checks | Needs | Replaces or closes |
|---|---|---|---|---|
| 10 | Packet scripts | A bot or client script performs actions and logs the packets per update, stock server against ours: order, timing, content. | The bot and stub clients of the multiplayer research | Per-update order checks for the replication specs |
| 11 | Save and load round trips | Perform actions, save, reload, diff the world and player state between stock and ours. | The save plugin for player and world state | The save specs' source-only rows |

## Our side only

| # | Tool | What it does | Needs |
|---|---|---|---|
| 12 | Replay recorder | Record our own key script and the state hash per update, then replay on any thread count; every bug report becomes a replayable file. The position log of `pz-client` is half of it. | An input-script replay in the client (part of the motion oracle, phase 1) |

## Meta-tools

| # | Tool | What it does | Needs |
|---|---|---|---|
| 13 | Auto-bisect | When a harness row fails, run it across a range of working-tree snapshots or commits and name the change that broke it. | Regular commits (it starts to be useful once the owner commits often) |
| 14 | Report dashboard | One page listing every parity harness, its result, when the stock golden was captured and the open differences ranked by size. | `tools/dashboard.py` is the start |

## Suggested order after the motion oracle

1. Zombie behaviour and combat (1 and 2): the simulation exists and the fight rows are open.
2. Scripted render capture (7): the lighting work needs it.
3. The replay recorder (12): cheap and ours.
