//! Allowed workspace dependencies per crate of the workspace `crates/` (docs/design/ecs.md section 12). The shared libraries of
//! group A (12.3a) are members under `crates/libs/` and have rows of their own. Edit this table and docs/design/architecture.md together.

/// Each entry is a crate of the workspace and the crates it may depend on.
pub const ALLOWED: &[(&str, &[&str])] = &[
	// The shared libraries (group A, 12.3a): pure code with no world coupling, under `crates/libs/`.
	("pz-core", &[]),
	("pz-probe-kit", &["pz-core"]),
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
	// other workspace crate, so that it can be extracted. `hecs` is a dev-dependency (a benchmark baseline) and is not a
	// workspace crate.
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
	// Light and animals have no rule yet: empty packages that keep the names.
	("pz-light", &[]),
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
			"pz-probe-kit",
		],
	),
	// The input plugin (ecs.md section 30): raw input, physical keys, actions and gestures, with no window library in it.
	("pz-input", &["pz-entities", "pz-stages"]),
	// The window plugin on SDL3 (ecs.md section 30): windows as entities, the event pump and flush, and the typed events of the old
	// `pz-platform` taken over. `pz-core` (group A) gives it the client's tick rate.
	(
		"pz-platform",
		&["pz-entities", "pz-stages", "pz-input", "pz-core"],
	),
	// The camera plugin: the view's place and zoom and the systems that move it from the actions (pan, drag, zoom, reset, quit).
	(
		"pz-camera",
		&[
			"pz-entities",
			"pz-stages",
			"pz-input",
			"pz-platform",
			"pz-render-shared",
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
			"pz-render-shared",
			"pz-render-vanilla",
			"pz-audio",
			"pz-core",
		],
	),
	// The client (ecs.md section 45): a wrapper that wires the window half of the renderer, the camera and the sound start-up, and plays a
	// game beside the window: a single-player world assembled by the server app's library, or a session of the net plugin's client. `pz-core`
	// (group A) gives the repository root and the player ids.
	(
		"pz-client",
		&[
			"pz-entities",
			"pz-stages",
			"pz-render-window",
			"pz-camera",
			"pz-platform",
			"pz-input",
			"pz-render-shared",
			"pz-audio",
			"pz-server",
			"pz-actors",
			"pz-items",
			"pz-persistence",
			"pz-lua-api",
			"pz-net",
			"pz-core",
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
	// The climate plugin (PT): the clock; it follows the time plugin's pacing; `pz-core` (group A) gives the calendar date.
	(
		"pz-climate",
		&["pz-entities", "pz-stages", "pz-time", "pz-core"],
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
			"pz-probe-kit",
		],
	),
	// The actors plugin (PA): the characters; it reads the item store, the pacing and the clock of the plugins before it. The
	// appearance and character readers are shared libraries (group A); `pz-content` and `pz-probe-kit` are the tests'
	// dev dependencies.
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
			"pz-content",
			"pz-probe-kit",
		],
	),
	// The Lua plugin (PL): the host over the characters, items, clock and sound of the plugins before it. The patched LuaJIT host
	// `pz-lua` has no world coupling and is a shared library (group A); `pz-probe-kit` is the probes' and case runner's
	// dev dependency.
	(
		"pz-lua-api",
		&[
			"pz-entities",
			"pz-stages",
			"pz-actors",
			"pz-items",
			"pz-climate",
			"pz-time",
			"pz-audio",
			"pz-lua",
			"pz-core",
			"pz-probe-kit",
		],
	),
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
			"pz-assets",
			"pz-world",
			"pz-vision",
			"pz-settings",
		],
	),
	// The vanilla view: the GPU half that draws the frames of the renderer plugin. Its passes are systems of the renderer's app
	// (pz-entities); pz-assets is for the test of the app's order.
	(
		"pz-render-vanilla",
		&["pz-render-shared", "pz-entities", "pz-assets", "pz-core"],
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
