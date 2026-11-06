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
