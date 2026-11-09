# Extensions (ideas beyond the original)

Not scheduled. Each idea is its own crate (or crate group) behind a cargo feature, off in the parity baseline, so it
cannot change vanilla behaviour. Owner idea list, started 2026-11-03.

| Idea | What | Crate (proposed) | Notes |
|---|---|---|---|
| Server spectator client | A client window running inside or beside a dedicated server as a read-only spectator, experimental | `pz-ext-spectator` | Reuses the client renderer on the server's world state; must never write simulation state |
| Enhanced rendering | Visual upgrades over the parity baseline | `pz-render-enhanced` | See [enhanced-rendering](enhanced-rendering.md) |
| Desync reduction | Less multiplayer desync | `pz-ext-desync` | See [desync](desync.md) |
| Peer-to-peer hosting without steam | A host behind a NAT or on a console becomes reachable through a lobby and relay service; vanilla clients can join | `pz-ext-relay` (and a separate service) | See [platforms](platforms.md) |
| Region-parallel simulation | True multithreading of the heavy simulation phases; baseline stays as threaded as the original. Spike 2026-11-04: one World with parallel phases over spatially ordered storage, no region sharding needed | `pz-ext-parallel` | See [architecture](../design/architecture.md), "Threading is an extension" and "True multithreading" |
| Local splitscreen and shared-screen co-op | Two or more local players on one machine, each with their own view, input device and (optionally) profile, in a window or across monitors | `pz-ext-splitscreen` | See [below](#local-splitscreen-idea-owner-2026-11-04) |
| Ray-traced sound | Sound travels through the world's real geometry (walls, doors, open windows, floors) for what zombies hear and for what the player hears; zombies' senses become configurable (turn senses off, strengthen others) | `pz-ext-raytraced-sound` | See [below](#ray-traced-sound-idea-owner-2026-11-07) |
| Real plumbing and real electricity | Graph-flow simulations of pipes (pressure, flow, contamination, freezing, sewage) and wires (load, gauge, overload, short circuit, signal logic), with player-restorable city-scale water and power | `pz-ext-utilities` | See [below](#real-plumbing-and-real-electricity-idea-owner-2026-11-07) |
| Soft-body vehicles | Car damage and handling as a soft-body simulation on the engine's physics, with physical parts, towing and repairs | `pz-ext-vehicles` | See [below](#soft-body-vehicles-idea-owner-2026-11-07) |
| Bug-fix switches | One switch per fixed original bug | features in the owning crates | See [parity policy](../design/parity-policy.md) |

Rules: an extension depends on baseline crates, never the other way; it adds no code to the baseline crates beyond
documented hook points; it ships with its own tests and is off by default.

Plugins as the form of an extension (and of a possible Rust-side mod): see [ecs](../design/ecs.md), section 13.

## Local splitscreen idea (owner, 2026-11-04)

Status: idea only, not scheduled. Modelled on Horizon's splitscreen extra (MIT; ideas only,
`docs/references/horizon/docs/extras.md` "Splitscreen" and `docs/design/compositor.md`; check its licence before copying anything).

**First check, not yet done: does the original already have local co-op?** The Lua API list holds `getNumActivePlayers`,
`getSpecificPlayer` and `isLocalPlayer`, and vision and cut-away calls take a player index (`isCanSee(playerIndex)`,
`getPlayerCutawayFlag(playerIndex, ...)`, `spec/render/vision.md` V-rules, the seen memory is per player). That points to a
multi-local-player design in the original. If the pinned build has working local splitscreen, it is a **parity feature** and not an
extension; the oracle must say what it looks like (layouts, input, joining, pause menu, per-player UI) before anything is built
(question `ext.splitscreen.original.001`). The extension would then only be what goes beyond it (more players, flexible layouts,
per-player profiles, several windows or monitors, joining on external servers).

**Why it matters now, even though it is far off.** The cost of adding it later is decided by whether the baseline carries a *player
index* instead of assuming one player. Cheap rules to follow from today:

- Every per-player thing takes a player index or a `LocalPlayerId`: vision (could-see, can-see, seen memory), cut-away flags,
  the view camera, the Lua `getSpecificPlayer(i)` family, input state, the UI root, the sound listener.
- The `WorldView` (`docs/design/world.md`) is read-only and shared; per-player state lives in per-player structs, never in the world.
- The renderer draws from a view description (camera, zoom, player index, target size), so it can draw into an offscreen target of
  any size; one window with several views is then a compositing step, not a renderer change.
- Nothing in the baseline reads a global "the player"; the single player is `LocalPlayerId(0)`.

**Sketch of the extension.**

| Piece | Idea |
|---|---|
| Views and layouts | One `View` per local player, each rendered offscreen at its size, composed into the window: two players side by side or stacked, three as one wide plus two small, four as a grid; an optional "merged view" that follows both players while they are close |
| Process model | Two options to weigh: one process with several views (shared world, cheap), or one process per player joined to one server (Horizon's way: simple isolation, more memory). One process fits our shared `WorldView` and the single in-process server |
| Input | One device per player (keyboard and mouse, controllers); joining by pressing a button; per-player bindings and focus; the Lua side already addresses players by index |
| Profiles and options | Per-player options (volume of its own listener, UI scale, key bindings) and saves per player; the world and the server settings stay shared |
| UI | One UI root per player drawn in its view (the shipped Lua UI already runs per player index); pause menu per player; a player-join and leave screen |
| Audio | One listener per view; the loudest or nearest mix, or per-player panning; decide with the audio crate |
| Windows | A second window or monitor per view later (the compositor idea): views are offscreen targets, so moving one is changing where it is copied to |
| Multiplayer | Local players joining an external server as several clients from one machine (later and optional) |

**Open questions:** whether the original splits the screen at all in this build (see above), how the seen memory and the could-see
flags are stored per player in the world view, and how the fixed tick interacts with several camera updates per frame (one update per
rendered frame in client mode; the update count with two views needs the time spec).

## Ray-traced sound idea (owner, 2026-11-07)

Status: idea only, not scheduled. It changes the game a great deal, so it is an extension that is off in the parity baseline and must never change vanilla behaviour when off.

**Zombie senses.** Zombies hear through the real geometry: a sound's path runs through the world (walls, closed and open doors, windows, floors and stairs) instead of the baseline's distance-and-places hearing rule. Senses become configurable per profile: turn a sense off (for example no sight, or no hearing) and strengthen others (hearing range and sharpness, smell, sight cone), so a server can run, for example, a blind but sharp-eared horde.

**Player audio.** The same traced paths drive what the player hears: occlusion, muffling through walls, direction around corners, doors opening and closing changing the mix. It feeds the audio plugin's listener and mix changes, not the zombies' rule, so the two uses share one tracing service.

**Where it plugs in (the plugin model, not a rewrite).** The zombies' hearing and sight are separate single-purpose systems (`perceive_hearing`, `perceive_sight`), so the extension replaces them with `replaces(...)` (ecs.md 28) and keeps the same typed handoffs (`Sounds` in, `HearingResponses` out). Turning a sense off is a replacement that returns no notices; strengthening is a replacement with other tunables. The player-audio side adds systems that post `MixChange` values to the audio plugin. The tracing service is a resource of the extension that reads the world plugin's terrain and object state; it is a pure read, so it can run in parallel with other readers.

**Open questions.** How a traced path maps to the baseline's "worth" of a sound (the baseline rule is measured: noise N1 to N9), cost per sound at crowd size (ray count against the tick budget; the nav batch idea of running searches as one parallel batch applies), determinism (the same hash at 1, 2 and 8 threads), and whether doors and window states update the tracing structure incrementally. The parity oracle cannot judge it; it needs its own acceptance tests (a closed door must muffle, an open window must not).

## Real plumbing and real electricity idea (owner, 2026-11-07)

Status: idea only, not scheduled. Taken from the owner's older game design notes (outside this repository). It cannot be done from Lua: it needs a simulation of its own running every tick, so it is an engine extension, off in the parity baseline.

**Electricity.** Instead of the original's radius-based generators (place an object and it powers a radius, with no routing and no failure modes), power is a graph: nodes (outlets, switches, breakers, appliances, generators, batteries, solar panels) and edges (wire runs), with real load numbers (watts and amps), wire gauge setting how much load a run carries, and two failure states with different severity. An overload trips a breaker safely and is fixed by reducing the load or upgrading the wire. A short circuit is dangerous: it can start a fire, destroy appliances, or shock a player. Generators need fuel and maintenance and make noise, smoke and heat, which feed the stealth and base-signature rules. Solar panels are quiet but depend on weather and daylight. Automation goes past switches and timers into signal logic (AND and OR gates, thresholds), for conditional traps, multi-stage alarms and automated lighting. City-scale power (substations, power plants) can be restored by the player as a large project.

**Plumbing.** Pipes are a graph with flow and pressure, not a connected-or-not flag: pressure loss over distance, pumps, tanks, wells, rain collection and pumped surface water as sources, and water quality as a property that flows through the graph. Contamination is chemical (the toxicity and lacing rules) or biological (its own waterborne-illness symptoms). A frozen pipe blocks flow until it thaws, with no lasting damage. The same graph covers waste and sewage, so a backed-up line has real hygiene consequences. City-scale water can be restored by the player; the open question is where clean water comes from at that scale (a treatment facility, probably tied to the crafting chemistry and to the wiring for pumps).

**One engine for both.** Wiring and plumbing are both flow graphs (nodes, edges, capacity, propagation), so one shared flow-graph engine with different node and edge types and rules per system is the likely shape. The player still sees two distinct systems.

**Where it plugs in (the plugin model).**
- It is a simulation plugin (`pz-ext-utilities`) with its own stage, running a flow solve over components on the pipe and wire entities. The world plugin's object state provides the physical objects, and the existing `ShutoffDays` resource (the day public water and power stop, already drawn at world start but read by nothing yet) is the first thing it would consume.
- The original's generator, fluid and electricity rules (specs `sim/electricity-generators.md`, `sim/fluids-water.md`, `sim/fire-power-fluids.md`) are the parity baseline. The extension replaces those systems with `replaces(...)` and keeps their handoff types where it can, so the off state is exactly the baseline.
- The flow solve is a pure function over a graph, so it can be batched and run in parallel, as the nav searches are.

**Open questions.** How the extension's numbers map to the baseline's measured generator rates and fluid capacities (parity must hold when it is off, so the baseline rules stay as they are); how a saved game stores a wire and pipe graph next to the original's save format (the extension's data must be namespaced and refused clearly when the extension is missing); how vanilla clients see a world whose power does not follow the radius rule (a server-side extension must not change what vanilla clients expect unless it is opt-in); and the cost of solving large graphs every tick at the server's rate.

## Soft-body vehicles idea (owner, 2026-11-07)

Status: idea only, not scheduled. Cars as a soft-body simulation in the style of BeamNG, on the engine's physics (the owner's solver is AVBD, which stays stable at the game's tick rate without needing a rate of 2,000 Hz or more). Damage is physical, so a wrecked car needs a tow truck, and a dead battery or a bent frame are real problems with physical fixes: straightening a frame could mean chaining it to a wall and pulling with another car on a winch, with no other way to do it. Upgrades are physical too: parts must exist as objects and be compatible (engine, oil, lights), and a repair means taking the car apart and using the lifts and chains of a repair shop. It is meant to be much cheaper to run than BeamNG while being nearly as good.

It depends on the physics plugin that does not exist yet (docs/design/physics.md; the owner's AVBD solver is the candidate, compared against Rapier and others in the physics spike) and on the vehicle rules (`sim/vehicles.md`) as the parity baseline. Open questions: the cost per car at server rate, and what vanilla clients see (vehicle state is part of the original's protocol, so this is for a native client or an opt-in).


## Translucent roofs and walls idea (owner, 2026-11-08)

Status: idea only, not scheduled; an optional extension, off in every profile (`faithful`, `faithful-cosmetic` and `clean`), to be tried and judged by the owner, who expects to like it. The stock game cuts a roof or a wall away completely when the player is inside or near (the cutaway, the roof fade of the cutout audit `spec/render/cutout-audit.md`): the roof goes to alpha 0.05 or is not drawn at all, and wall pieces are removed. The extension keeps them visible instead.

- **Roofs never go fully transparent.** Where the stock hides a roof, the extension draws it at a fixed partial alpha, the one windows are drawn at (the value is a setting; the measured window alpha of the cutaway and fade specs is the starting point), so the shape of the building stays readable from inside.
- **Walls the same way.** A wall that the cutaway removes is drawn at the same partial alpha, not removed.
- **Stateful and local.** Instead of the stock's whole-object on/off switch, each roof and wall piece keeps a fade value over time (as the trees now do, `spec/render/tree-fade.md` TF8: a per-object value stepping per drawn frame) and the change is a dithered disc around the player, or around the mouse cursor, so that inside a building the area near the player clears while the rest stays translucent or opaque. The dither is the stock's own look (the owner prefers it; tree fade uses it in every profile), and the disc can reuse the machinery of the tree mask (a picture decides per pixel, read as data from the install, never committed).
- **Settings.** Mode (off, partial alpha, dithered disc), alpha value, disc radius, centre (player or mouse), fade speed; engine settings per `docs/design/engine-settings.md`, an extension row `pzr:ext D###` in `docs/parity/deviations.md` with the tag where the choice is made. With the extension off the pictures must stay equal to the profile it is added to (the harness checks this).
- **Where it goes.** The renderer's plan systems for the cutaway and the roof fade (after the roof/cutout implementation of the audit is done, so it sits on the stock rules it modifies), with a per-object state resource like `TreeFadeStates`, and the painter's per-pixel zone term for the disc.

**Tuning (owner, 2026-11-08).** The window alpha is only a starting point: the extension will likely need its own transparency values, tuned by eye for this use (separate settings for roofs, for walls and for the disc's edge, since a roof seen from inside and a wall next to the player read differently from a window). Keep them as settings with defaults the owner picks after trying it, not as constants copied from the stock.

**Open questions.** Interior visibility: whether the translucent roof should also stop the vision darkening above the player's room; how the disc follows the mouse in the free camera with no player; how it combines with the stock cutout flags in the faithful profiles (the extension replaces only the look, not the rules that decide which pieces are cut).

## Dithered fades for cutout and transparency state changes idea (owner, 2026-11-08)

Status: idea only, not scheduled; an optional extension, off in every profile, to be tried and judged by the owner. The owner finds the instant change of state of cutouts and transparency an eyesore, in the stock and in ours. The extension makes every such change a timed fade drawn with the dither look (the stock's own random dither, which the owner prefers), so a wall, roof, building collapse or other piece that changes state fades in or out over a short time instead of popping.

- **What is instant today.** From the cutout audit (`spec/render/cutout-audit.md`) and the tree spec (`spec/render/tree-fade.md`): the stock already ramps some things over time (trees, 0.7 s linear; furniture, windows and roofs, measured in the audit; the audit's numbers are in its fade rows), and ours has no clock for any of it yet. The state changes that are all-or-nothing in the stock and so are the target of this extension are the ones the audit lists as flags without a ramp: the wall cutaway of a cut wall piece, the collapse of a building when the player enters, the peek at a doorway, and whatever else the audit's rows mark as an immediate change. The extension's first job is that list: which changes are instant, measured by frame-by-frame traces, before any is smoothed.
- **How.** The per-object fade value of the trees (a state per object that steps per drawn frame, `TreeFadeStates` in the tree rebuild) generalised to a state for every object the cutout rules can flag; the look is the dither with the picture alpha equal to the fade value. The faithful profiles keep the stock timing; the extension changes only the timing and the look, never which pieces are cut.
- **Settings.** Mode (off, on), duration or speed per kind (wall, roof, building, furniture), the dither on or off; engine settings per `docs/design/engine-settings.md`; an extension row `pzr:ext D###` in `docs/parity/deviations.md`. With it off the pictures equal the profile.
- **Ties to the translucent roofs and walls idea** above: both need the same per-object state and dither machinery and should share it; build the state and the dither once.

**Open questions.** The right duration per kind (the stock's 0.7 s tree fade is a starting point, a shorter time may feel better for walls); whether the fade should be frame-rate independent by the thirty-fps multiplier as the stock's own fades are; what a fade does to the depth and ordering of a piece that is half faded (the tree rebuild's late pass, no depth write, is the model).

## Sound filter idea, like Minecraft's Sounds Be Gone (owner, 2026-11-08)

Status: idea only, not scheduled; an optional extension, off by default. A tool to mute or turn down individual sounds. The owner knows a mod of that kind for Project Zomboid, but it does not list the recently played sounds correctly and has no way to preview a sound and its volume.

- **What it does.** A list of every sound the game plays, with a per-sound volume (0 to full, and mute), a way to find a sound by name or by category, and a "recently played" list that records what actually played, with name, category, volume and time, newest first, so the player can hear something annoying, find it in the list and turn it down. A preview button plays any sound at a chosen volume, from the menu, with no game events needed. Settings persist in a file of ours.
- **Where it fits.** The audio plugin loads the user's FMOD and plays the events (`docs/design/audio.md`, `spec/audio/*`: the sound script categories, the 3,594 sound names, the Lua audio surface: the sound manager's play, stop and volume calls). A filter belongs at the one place where an event is started: the engine side can scale or drop a sound by name before it reaches FMOD, and it can record exactly what is started (name, category, parameters, the update). That is the reliable "recent sounds" source, which a Lua-only mod lacks because it only sees calls made from Lua, not the engine's own starts. This is why it may not be possible as a Lua mod and is natural as an engine extension.
- **UI.** Built in the shipped UI toolkit (Lua UI, so it works as a mod screen) over a small engine API: list sounds with categories, get and set the per-sound volume, read the recent-play log, preview a sound. The API names go with the audio plugin's Lua surface when the Lua client role exists.
- **Settings.** An engine extension row `pzr:ext D###`; off or empty by default, so audio is unchanged; the per-sound table in a file of ours (not in `options.ini`, which stays the stock's).
- **Open questions.** Which sounds are started by the engine without a script name (music, ambience, positional loops); whether per-sound volume should also scale the sound's range for the noise zombies hear (no: the noise model stays unchanged; the filter only changes what the player hears); how looping sounds are handled when muted (keep them playing silently so they stay in sync).

## In-game ponder idea, like Create's Ponder (owner, 2026-11-08)

Status: idea only, not scheduled. The owner would like a system like the Ponder screens of the Create mod for Minecraft: short, interactive, animated scenes that explain how a mechanic works, shown in the game's own world and UI. It would also serve the owner's other extension ideas (plumbing and electricity, ray-traced sound, translucent roofs and the rest), which are hard to understand without a demonstration.

- **What it is.** A scene is a small scripted world: a few placed objects in a clean field, a camera path, step captions, highlights on parts, objects that animate, and a "next" and "replay" control. The player opens one from a menu, from a button on an item or object, or from the context menu on a thing in the world ("how does this work").
- **What there is to explain in Project Zomboid.** Candidates: electricity (generators, switches, the shutoff), plumbing and water, farming stages, crafting and the evolved recipes, cooking and nutrition, fire spread, vehicle parts and repair, carpentry and building, the moodles and the body (injuries, infection), noise and how zombies sense, and how the extensions of this project work. The base game has the data for much of it, but it has no such viewer, so the content would be written by us.
- **How it could be built.** A scene file format (data, plain text) describing objects, camera, captions and steps; a scene player in the client that builds a tiny isolated world from the file (no save, no server), draws it with the normal renderer on the plain-background approach of the motion oracle (`motion-oracle.md`), and the existing UI toolkit for captions and controls. The scripted-actor and event layer planned for the motion oracle (spawn, use an item, switch a light, set the time) is the same machinery: a scene is a script that the engine plays for the player, not for a test. Mods could add scenes the same way (a scene file in a mod folder).
- **Depends on.** The UI (Lua client role), a way to run an isolated small world beside the main one, and the actors and events layer. Not before phase 2 of `docs/plans/to-playable.md`.
- **Open questions.** Whether scenes run on the real simulation (accurate, but heavy) or on scripted visuals; how to keep scenes in step with rule changes (generate the numbers from the rules, not from text); whether the scenes are shipped (they would be our own content, so they could be committed: they describe our own engine's behaviour, not the game's assets, but any picture of game assets stays loaded from the install).
