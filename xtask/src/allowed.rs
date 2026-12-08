//! Allowed workspace dependencies per crate of the workspace `crates/` (docs/design/ecs.md section 12). The shared libraries of
//! group A (12.3a) are members under `crates/libs/` and have rows of their own. Edit this table and docs/design/architecture.md together.

/// Each entry is a crate of the workspace and the crates it may depend on.
pub const ALLOWED: &[(&str, &[&str])] = &[
	// The shared libraries (group A, 12.3a): pure code with no world coupling, under `crates/libs/`.
	("pz-core", &[]),
	// The logging facade: no workspace dependency, so that every crate can use it. External: `libc` for the local time of log stamps.
	("pz-log", &[]),
	// The stock layer of the command line: no workspace dependency; the client and the server read their stock arguments through it.
	("pz-cli", &[]),
	// The Steam finder and verifier (spec mods/pzr-layout.md section 6): reads Steam's files through a read-only file view, checks the
	// install against the pin; `pz-core` is the one SHA-256 helper. The client and the server take the working folder's install from it.
	("pz-install-finder", &["pz-core"]),
	// The module system (spec mods/pzr-layout.md): the manifest, the loader and the shipped-files check. `pz-content` holds the one load-order
	// function and the Lua sort and merge rules that the workshop mods and the modules share; `pz-core` is the SHA-256 helper.
	("pz-modules", &["pz-core", "pz-content", "pz-lua"]),
	// The program's memory allocator (queue task MEM9): no workspace dependency; the client installs it and the probes' counting allocator forwards to it.
	("pz-allocator", &[]),
	("pz-probe-kit", &["pz-core", "pz-allocator"]),
	// pz-core: optional, behind the `testing` feature (and a dev dependency): only `test_support` draws random scripts with it.
	("pz-data", &["pz-core", "pz-probe-kit"]),
	("pz-data-text", &["pz-core", "pz-data", "pz-probe-kit"]),
	("pz-data-options", &["pz-core", "pz-data", "pz-probe-kit"]),
	// pz-core: the id type of the item keys; pz-probe-kit: dev only (the fluids probe)
	("pz-data-items", &["pz-core", "pz-data", "pz-probe-kit"]),
	("pz-data-presentation", &["pz-data"]),
	("pz-data-vehicles", &["pz-data", "pz-data-items"]),
	(
		"pz-data-characters",
		&["pz-data", "pz-data-items", "pz-probe-kit"],
	),
	(
		"pz-data-entity-scripts",
		&["pz-data", "pz-data-items", "pz-probe-kit"],
	),
	("pz-data-maps", &["pz-data", "pz-probe-kit"]),
	("pz-data-tiles", &["pz-data", "pz-probe-kit"]),
	// pz-skeleton: the clip types the readers fill (a clip from any file format is one type); pz-core: dev only (the install of
	// `.local/config.toml` for the tests that read the stock files)
	("pz-data-models", &["pz-core", "pz-skeleton"]),
	// The pure pose maths (skeleton, sampler, mixer, skin matrices, root motion): reads no file; its only dependency is glam, which is
	// not a workspace crate.
	("pz-skeleton", &[]),
	(
		"pz-data-appearance",
		&[
			"pz-data",
			"pz-data-items", // dev only (the appearance probe reads the item scripts)
			"pz-data-text",  // dev only (the appearance probe reads the translation tables)
			"pz-probe-kit",  // dev only (the probe)
		],
	),
	(
		"pz-content",
		&[
			"pz-core", // dev only (a test draws from the world generator)
			"pz-data",
			"pz-data-characters",
			"pz-data-entity-scripts",
			"pz-data-items",
			"pz-data-presentation",
			"pz-data-vehicles",
			"pz-probe-kit", // dev only (the probe)
		],
	),
	// pz-data, pz-data-tiles, pz-probe-kit: dev only (the probe reads the install's tile definitions)
	(
		"pz-erosion",
		&["pz-core", "pz-data", "pz-data-tiles", "pz-probe-kit"],
	),
	("pz-save", &["pz-core", "pz-probe-kit"]),
	("pz-lua", &["pz-core"]),
	("pz-protocol", &["pz-core"]),
	// The ECS core (docs/design/ecs.md section 8, 18): a port of the author's own engine. It depends on no game crate and no
	// other workspace crate, so that it can be extracted. `hecs` is its store, and `bevy_ecs` and `bevy_tasks` are dev-dependencies of the scheduler comparison bench
	// (`benches/vs_bevy`, docs/dev/conventions.md third-party crates); none of them is a workspace crate.
	("pz-entities", &[]),
	// The stages of the simulation tick (they implement the core's `Stage` trait), and the seed and age resources the stages share; it
	// moves into pz-core later.
	("pz-stages", &["pz-core", "pz-entities"]),
	// The world plugin (PWo): the map readers, the erosion tables and the save codecs are shared libraries (group A);
	// `pz-data-options` and `pz-probe-kit` are the probes' dev dependencies.
	(
		"pz-world",
		&[
			"pz-entities",
			"pz-stages",
			"pz-core",
			"pz-data",
			"pz-data-items",
			"pz-data-maps",
			"pz-data-tiles",
			"pz-data-models", // the length of the clip a door's mesh plays
			"pz-data-options",
			"pz-erosion",
			"pz-save",
			"pz-probe-kit",
		],
	),
	// The audio plugin (PM): the sound backend trait, the backends and the FMOD loader taken over from the old crate; it reads the
	// actors plugin's positions for the listeners and the settings plugin's audio values for the mode. `pz-core` (group A) gives the
	// player ids.
	(
		"pz-audio",
		&[
			"pz-entities",
			"pz-stages",
			"pz-core",
			"pz-actors",
			"pz-settings",
			"pz-options",
		],
	),
	// The vision plugin (PM): the rules over the world plugin's view and the Vision stage systems.
	(
		"pz-vision",
		&[
			"pz-entities",
			"pz-stages",
			"pz-core",
			"pz-world",
			"pz-probe-kit",
		],
	),
	// The crawl rule over a vehicle script (the script reader is a shared library, group A); `pz-content` and `pz-data`
	// load scripts for the test and the probe, `pz-probe-kit` is the probe's dev dependency.
	(
		"pz-vehicles",
		&["pz-data-vehicles", "pz-content", "pz-data", "pz-probe-kit"],
	),
	// The light rules (sky light, light grid, vertex colours) are pure and read the world through a trait; `pz-core` (group A) is the golden
	// tests' dev dependency (the repository root of the oracle's probe rows).
	("pz-light", &["pz-core"]),
	// Animals have no rule yet: an empty package that keeps the name.
	("pz-animals", &[]),
	// The nav plugin (ecs.md section 26). `pz-world` and `pz-vision` are plugins of this workspace; `pz-probe-kit` is the probes' dev
	// dependency.
	(
		"pz-nav",
		&[
			"pz-entities",
			"pz-stages",
			"pz-core",
			"pz-world",
			"pz-vision",
			"pz-probe-kit",
		],
	),
	// The zombies plugin: the placement types and the player marker come from the actors plugin; the world and the sight law are plugins of
	// this workspace.
	(
		"pz-zombies",
		&[
			"pz-entities",
			"pz-stages",
			"pz-nav",
			"pz-core",
			"pz-world",
			"pz-actors",
			"pz-vision",
			"pz-options",
			"pz-probe-kit",
		],
	),
	// The zombie testbed (queue task ZOMBIE-TESTBED): places an inert zombie and links its fight state to the animation. It builds on the
	// zombies plugin (health, hits, stagger, fall) and the animation plugin (the machine over the `zombie` kind); the world and the nav plugin
	// are the dev dependencies of its tests (the app the zombies plugin needs).
	(
		"pz-zombie-testbed",
		&[
			"pz-entities",
			"pz-stages",
			"pz-actors",
			"pz-zombies",
			"pz-animation",
			// How a placed zombie takes part in the pushing apart of characters.
			"pz-player",
			"pz-core",
			"pz-world",
			"pz-nav",
		],
	),
	// The input plugin (ecs.md section 30): raw input, physical keys, actions and gestures, with no window library in it.
	// The stock game's own options (options.ini, the server ini, the sandbox variables) as resources, over the option readers of group A.
	("pz-options", &["pz-entities", "pz-data-options"]),
	("pz-input", &["pz-entities", "pz-stages"]),
	// The window plugin on SDL3 (ecs.md section 30): windows as entities, the event pump and flush, and the typed events of the old
	// `pz-platform` taken over. `pz-core` (group A) gives it the client's tick rate.
	(
		"pz-platform",
		&["pz-entities", "pz-stages", "pz-input", "pz-core"],
	),
	// The camera plugin: the stock camera (follow, pan, zoom, viewport) and the viewer's free camera, and the systems that move them from
	// the actions. `pz-settings` declares the camera's quirk switches; `pz-core` (group A) is a dev-dependency, the repository root the
	// oracle replays find the golden traces from.
	(
		"pz-camera",
		&[
			"pz-entities",
			"pz-stages",
			"pz-input",
			"pz-platform",
			"pz-render-shared",
			"pz-settings",
			"pz-options",
			"pz-core",
		],
	),
	// The collision crate (spec player-collision, owner decision 2026-11-08): the step against the squares, the sliding, the diagonal rule,
	// the separation of characters and the sprint fall rule as pure rules over the `CollisionView` trait, and the view over the world's
	// squares. It reads the world plugin's squares and the nav plugin's facts of a square and depends on nothing above them (no player, no
	// actors). `pz-core` (group A) is the matrix test's dev dependency (the repository root).
	("pz-collision", &["pz-world", "pz-nav", "pz-core"]),
	// The player plugin (spec player-locomotion, player-collision): the keys, the gait, the speed with its start-up curves, the turning,
	// and the systems that run the step against the squares and the separation of characters, over the characters of the actors plugin
	// and the collision crate's rules. The items, climate and time plugins are the tests' dev dependencies (the app the actors plugin
	// needs); `pz-core` (group A) gives the golden tests the repository root. `pz-nav` answers the routes of the player's path follower.
	(
		"pz-player",
		&[
			"pz-entities",
			"pz-stages",
			"pz-actors",
			"pz-world",
			"pz-collision",
			"pz-nav",
			"pz-settings",
			"pz-options",
			"pz-items",
			"pz-climate",
			"pz-time",
			"pz-core",
		],
	),
	// The animation plugin (animation-state, animation-clips; docs/design/animation.md): the action state machine over the action groups
	// of `pz-data-characters`, the animator over the pose maths of `pz-skeleton`, and the clip files of `pz-data-models` (read by its
	// install module). It reads the actors plugin's movement variables and the player plugin's locomotion for the local player's
	// variables, and writes the clip speed the player's step may read. The world, items, climate and time plugins are the player speed
	// test's dev dependencies (the app the actors plugin needs); `pz-core` (group A) gives the random streams, the repository root and
	// the install path. `pz-vision` is the look angle's receiver (the animation writes it, V37 a); `pz-probe-kit` reads the stock's face probe
	// runs for the twist and look tests.
	(
		"pz-animation",
		&[
			"pz-entities",
			"pz-stages",
			"pz-skeleton",
			"pz-data-characters",
			"pz-data-models",
			"pz-actors",
			"pz-player",
			"pz-core",
			"pz-world",
			"pz-items",
			"pz-climate",
			"pz-time",
			"pz-vision",
			"pz-probe-kit",
			"pz-settings",
			"pz-nav", // the edges a swing's reach crosses on its way to a tree or a built object
			// dev only: the melee tests dress the zombies they swing at with the body locations the shipped Lua builds
			"pz-lua-api",
		],
	),
	// The one registry of the engine's settings: joins the switches, numbers and key actions the owners declare (the renderer, the camera,
	// the player, the animation), and lists the stock's options (`pz-options`) beside them. The programs that read settings depend on it.
	(
		"pz-engine-settings",
		&[
			"pz-settings",
			"pz-options",
			"pz-render-shared",
			"pz-camera",
			"pz-player",
			"pz-items",
			"pz-animation",
			"pz-lua-classes", // the Lua host's random seed number
		],
	),
	// The renderer's window half: the frame runner, the scene thread, the swapchain and the presentation systems, the renderer choice, the
	// timing log and the run summary (ecs.md section 45). `pz-core` (group A) gives the repository root.
	(
		"pz-render-window",
		&[
			"pz-entities",
			"pz-stages",
			"pz-platform",
			"pz-input",
			"pz-camera",
			"pz-player",
			"pz-engine-settings",
			"pz-render-shared",
			"pz-render-vanilla",
			"pz-render-ui",
			"pz-audio",
			"pz-options",
			"pz-core",
			"pz-allocator",
		],
	),
	// The client (ecs.md section 45): a wrapper that wires the window half of the renderer, the camera and the sound start-up, and plays a
	// game beside the window: a single-player world assembled by the server app's library, or a session of the net plugin's client. `pz-core`
	// (group A) gives the repository root and the player ids. `pz-vision` gives the played character its viewer and the flag log its flags.
	(
		"pz-client",
		&[
			"pz-entities",
			"pz-stages",
			"pz-render-window",
			"pz-engine-settings",
			"pz-options",
			"pz-camera",
			"pz-platform",
			"pz-input",
			"pz-render-shared",
			"pz-render-ui",
			"pz-lua",
			"pz-audio",
			"pz-server",
			"pz-actors",
			"pz-player",
			"pz-animation",
			"pz-items",
			"pz-collision",
			"pz-vision",
			"pz-world",
			"pz-persistence",
			"pz-lua-api",
			"pz-session",
			"pz-net",
			"pz-time",
			"pz-climate",
			"pz-core",
			"pz-cli",
			"pz-install-finder",
			"pz-modules",
			"pz-allocator",
			// The zombie testbed: its skin rules name the body texture of a placed zombie, and the zombies plugin's types are what it is hit with.
			"pz-zombie-testbed",
			"pz-zombies",
			// Only the title-video test (menu_picture.rs) uses it, as a dev-dependency.
			"pz-video",
			// Only the save test (save_continue.rs) uses it, as a dev-dependency: it reads the player database of the folder the game wrote.
			"pz-save",
		],
	),
	// The game session (slice S0.4): a built world taken into the simulation, the stages with the Lua events, the speed and pause. No window,
	// renderer, camera or audio device: the client and, later, the server wrap it.
	(
		"pz-session",
		&[
			"pz-entities",
			"pz-stages",
			"pz-lua-api",
			"pz-world",
			"pz-climate",
			"pz-time",
			"pz-items",
			"pz-actors",
			"pz-vision",
			"pz-audio",
			"pz-settings",
			"pz-options",
			"pz-zombies",
			// The path service the zombie rules need when a debug session runs them.
			"pz-nav",
		],
	),
	// The dedicated server (ecs.md section 45): a wrapper over the simulation plugins, the net, save and Lua plugins, on the fixed server
	// tick. `pz-core` (group A) gives the repository root and the seed text.
	(
		"pz-server",
		&[
			"pz-entities",
			"pz-stages",
			"pz-settings",
			"pz-options",
			"pz-time",
			"pz-climate",
			"pz-items",
			"pz-actors",
			"pz-world",
			"pz-nav",
			"pz-zombies",
			"pz-vision",
			"pz-audio",
			"pz-persistence",
			"pz-net",
			"pz-lua-api",
			"pz-core",
			"pz-cli",
			"pz-install-finder",
			"pz-modules",
		],
	),
	// The determinism app (ecs.md section 38): every simulation plugin in one app on the real map, run under every executor.
	(
		"pz-sim-determinism",
		&[
			"pz-entities",
			"pz-stages",
			"pz-world",
			"pz-nav",
			"pz-zombies",
			"pz-actors",
			"pz-player",
			"pz-animation",
			"pz-items",
			"pz-time",
			"pz-climate",
			"pz-vision",
			"pz-audio",
			"pz-core",
			"pz-placebo-mods",
		],
	),
	// The placebo mods (ecs.md section 41): Rust mods written against the public API of the simulation plugins only.
	(
		"pz-placebo-mods",
		&[
			"pz-entities",
			"pz-stages",
			"pz-world",
			"pz-zombies",
			"pz-actors",
			"pz-climate",
			"pz-time",
			"pz-core",
		],
	),
	// The settings plugin (PT): pure apart from the scheduler core, which carries the plugin and the resource.
	("pz-settings", &["pz-entities"]),
	// The time plugin (PT): the pacing resource and its system; `pz-core` (group A) gives the tick rate type.
	("pz-time", &["pz-entities", "pz-stages", "pz-core"]),
	// The climate plugin (PT): the clock and the climate manager; it follows the time plugin's pacing; `pz-core` (group A) gives the calendar date;
	// `pz-erosion` (group A) gives the calendar of seasons; `pz-log` (group A) gives the host's local time, which the front strength reads
	// (spec weather WP2, owner decision sim.weather.dst.001).
	(
		"pz-climate",
		&["pz-entities", "pz-stages", "pz-time", "pz-core", "pz-erosion", "pz-log"],
	),
	// The items plugin (PA): the item rules are pure apart from the scheduler core, which carries the plugin and the resources; the
	// script readers and the sprite table are shared libraries (group A); `pz-probe-kit` is the case runner's dev
	// dependency, and `pz-data-appearance` the items probe's (it reads the clothing file table).
	(
		"pz-items",
		&[
			"pz-entities",
			"pz-stages",
			"pz-core",
			"pz-data",
			"pz-data-items",
			"pz-data-tiles",
			"pz-data-appearance",
			"pz-settings",
			"pz-probe-kit",
		],
	),
	// The actors plugin (PA): the characters; it reads the item store, the pacing and the clock of the plugins before it. The
	// appearance, character and model-script readers are shared libraries (group A; the model scripts give the meshes and attachments of what the
	// hands hold); `pz-content` and `pz-probe-kit` are the tests' dev dependencies.
	(
		"pz-actors",
		&[
			"pz-entities",
			"pz-stages",
			"pz-items",
			"pz-time",
			"pz-climate",
			"pz-core",
			"pz-data",
			"pz-data-appearance",
			"pz-data-characters",
			"pz-data-items",
			"pz-data-presentation",
			"pz-content",
			"pz-probe-kit",
		],
	),
	// The Lua-visible classes (owner decision 2026-11-08): one file per class over the characters, items, clock and sound of the
	// plugins before it, and the generator of the placeholders for every other name of the install's list. It sits below the host,
	// depends on the domain plugins directly, and is the only crate besides the host that knows the surface list. The patched LuaJIT
	// host `pz-lua` has no world coupling and is a shared library (group A); `pz-core` gives the calendar date;
	// `pz-probe-kit` is the case runner's dev dependency. The client's classes run over the interface tree (`pz-ui`), the textures of the
	// install by name (`pz-assets`), the item scripts the script manager finds items in (`pz-data-items`) and the trait and profession
	// definitions of the character creation screens (`pz-data-characters`, with `pz-data` for the translation table) and the translation tables
	// of the install by language (`pz-data-text`) and the system colour table (`pz-data-entity-scripts`).
	(
		"pz-lua-classes",
		&[
			"pz-entities",
			"pz-actors",
			"pz-items",
			"pz-climate",
			"pz-time",
			"pz-data-appearance", // the hair styles file: `getHairStylesInstance`
			"pz-audio",
			"pz-ui",
			"pz-input",
			"pz-assets",
			"pz-video",
			"pz-data",
			"pz-data-items",
			"pz-data-characters",
			"pz-data-text",
			"pz-data-maps",
			"pz-world", // the world the client's build makes, kept in the client state
			"pz-nav", // the edge rules (wall, window, closed door) behind the squares' `isBlockedTo` and `canReachTo`
			"pz-data-entity-scripts",
			"pz-data-options",
			"pz-save", // the players.db of a save folder: `checkSavePlayerExists`, `getSaveInfo`
			"pz-log", // the local time of the load screen's `lastPlayed`
			"pz-options",
			"pz-settings", // the number that pins the host's random seed
			"pz-lua",
			"pz-core",
			"pz-probe-kit",
		],
	),
	// The interface plugin (interface steps U0 to U2): the element tree the shipped interface Lua builds, its frame (update, render order) and the
	// rules of the drawing (quads, text, clips, overlays), as pure logic. It reads the textures and fonts of `pz-assets`; the input step adds the
	// scheduler and the window.
	("pz-ui", &["pz-assets"]),
	// Our own interface library (spec/ui/debug-framework.md, task DBG-A1a): the Lua widget set `pzr.ui` as the real .lua files of the module folder
	// `lua/modules/ui/`. The package has no code: the tests and examples load the module through the module loader (`pz-modules`) in the VM
	// (`pz-lua`) over the classes the library's Lua calls (the handles of the built-in font, `pz-lua-classes`). Every dependency is for the tests and the
	// picture example: the host that runs the frames (`pz-lua-api`, `pz-actors`, `pz-ui`) and the painter (`pz-render-ui`, `pz-render-shared`, `pz-assets`).
	(
		"pz-ui-kit",
		&[
			"pz-modules",
			"pz-lua",
			"pz-lua-classes",
			"pz-lua-api",
			"pz-actors",
			"pz-ui",
			"pz-render-ui",
			"pz-render-shared",
			"pz-assets",
		],
	),
	// The interface painter (interface step U2): turns the draw list of `pz-ui` into pixels on a texture, with the pictures of `pz-assets` and the
	// device of `pz-render-shared`. `pz-core` gives the tests the install.
	("pz-render-ui", &["pz-ui", "pz-assets", "pz-render-shared", "pz-core"]),
	// The Lua plugin (PL): the host that boots the shipped Lua over the classes of `pz-lua-classes`, fires the events and carries the
	// Rust events to Lua. `pz-actors` and `pz-probe-kit` are the probes' dev dependencies.
	(
		"pz-lua-api",
		&[
			"pz-entities",
			"pz-stages",
			"pz-lua-classes",
			"pz-actors",
			"pz-save", // the world folder the build and the exit write and the Continue reads
			"pz-player", // the interact key's requests of the host: a door to toggle, the event of a key that found nothing
			"pz-audio",
			"pz-items",
			"pz-assets",
			"pz-video", // where the install's Bink runtime is (the library path)
			"pz-ui",
			"pz-options",
			"pz-lua",
			"pz-core",
			"pz-data",              // the sound scripts' files, read for the client's sound table
			"pz-data-presentation", // the sound script reader
			"pz-world",             // the world the loading screen builds (the map and the chunk window)
			"pz-climate",           // the clock the tick events read
			"pz-time",              // the pacing system the first tick event runs before
			"pz-data-tiles",        // the tile definitions' sprite table, which the Lua's sprite lookup reads
			"pz-data-characters",   // the trait and profession definitions the new character's levels and recipes are made from
			"pz-probe-kit",
		],
	),
	// The video plugin (task VID1): the loader of the install's own Bink runtime (`unsafe` only in `sys`) and the worker thread that owns every
	// open video. `pz-core` (group A) gives the SHA-256 of the runtime file for the identity check.
	("pz-video", &["pz-core"]),
	// The assets plugin (renderer step): pack reading, PNG pages and depth pictures as logic, the tile packs of an install as a resource.
	// `pz-core` (group A) and `pz-probe-kit` are the texture pack probe's dev dependencies.
	("pz-assets", &["pz-entities", "pz-core", "pz-probe-kit"]),
	// The renderer plugin (ecs.md 12.10, section 35): the render rules as logic and the stages with their systems; it reads the world
	// plugin's squares through a snapshot, the vision plugin's sight law, the assets plugin's packs and the render switches of the
	// settings plugin. The tile definitions of the install (group A) come from `pz-data-tiles`.
	(
		"pz-render-shared",
		&[
			"pz-entities",
			"pz-core",
			"pz-data-tiles",
			"pz-data",
			"pz-content",
			"pz-data-items",
			"pz-data-presentation",
			"pz-data-models",
			"pz-skeleton",
			"pz-assets",
			"pz-world",
			"pz-vision",
			"pz-light",
			"pz-settings",
			"pz-options",
		],
	),
	// The vanilla view: the GPU half that draws the frames of the renderer plugin. Its passes are systems of the renderer's app
	// (pz-entities); pz-assets is for the test of the app's order; pz-engine-settings is a dev dependency (the offscreen example takes
	// every switch of the engine in `--setting`).
	(
		"pz-render-vanilla",
		&["pz-render-shared", "pz-entities", "pz-assets", "pz-core", "pz-engine-settings"],
	),
	// The far-future enhanced view: a placeholder that does nothing.
	("pz-render-enhanced", &["pz-render-shared"]),
	// The ported gameplay Lua: empty so far; it keeps the package name.
	("pz-lua-ports", &["pz-lua-api"]),
	// The save plugin (PP): reads the world plugin's dirty chunks and writes the chunk files with the save codecs, a shared
	// library (group A); `pz-probe-kit` is the golden round trip's dev dependency.
	(
		"pz-persistence",
		&[
			"pz-entities",
			"pz-stages",
			"pz-world",
			"pz-save",
			"pz-probe-kit",
		],
	),
	// The net plugin (PNet, vanilla backend only): the wire protocol is a shared library (group A); `pz-probe-kit` is the
	// probes' dev dependency.
	(
		"pz-net",
		&[
			"pz-entities",
			"pz-stages",
			"pz-protocol",
			"pz-world",
			"pz-probe-kit",
		],
	),
];
