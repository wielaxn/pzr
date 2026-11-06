//! Allowed workspace dependencies per crate. Mirrors the tables in docs/design/architecture.md.
//! Edit this table and the architecture doc together.

/// Each entry is a crate and the workspace crates it may depend on.
pub const ALLOWED: &[(&str, &[&str])] = &[
	("pz-core", &[]),
	("pz-entities", &["pz-core", "pz-probe-kit"]),
	// pz-core: optional, behind the `testing` feature (and a dev dependency): only `test_support` draws random scripts with it.
	("pz-data", &["pz-core", "pz-probe-kit"]),
	("pz-data-text", &["pz-core", "pz-data", "pz-probe-kit"]),
	("pz-data-options", &["pz-core", "pz-data", "pz-probe-kit"]),
	// pz-core: the id type of the item keys; pz-probe-kit: dev only (the fluids probe)
	("pz-data-items", &["pz-core", "pz-data", "pz-probe-kit"]),
	("pz-data-presentation", &["pz-data"]),
	// pz-data-items: the item catalog of the finish step.
	("pz-data-vehicles", &["pz-data", "pz-data-items"]),
	// pz-data-items: the item catalog (hit reactions) and the perk list (trait boosts).
	(
		"pz-data-characters",
		&["pz-data", "pz-data-items", "pz-probe-kit"],
	),
	// pz-data-items: the item components and the craft recipes the entity checks name.
	(
		"pz-data-entity-scripts",
		&["pz-data", "pz-data-items", "pz-probe-kit"],
	),
	// pz-data: the small XML reader of the street zones and the error type; pz-probe-kit is dev only (the survey probe).
	("pz-data-maps", &["pz-data", "pz-probe-kit"]),
	// pz-data: the entity script files that name sprites, the shared block grammar and the error type; pz-probe-kit is dev only.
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
	(
		"pz-items",
		&[
			"pz-core",
			"pz-entities",
			"pz-data",
			"pz-data-appearance", // dev only (the probe reads the clothing file table)
			"pz-data-items",
			"pz-data-tiles", // the sprite table, for the weight of a moveable item
			"pz-probe-kit",
		],
	),
	(
		"pz-world",
		&[
			"pz-core",
			"pz-entities",
			"pz-data",
			"pz-data-items",
			"pz-data-maps",
			"pz-data-options", // dev only (the probes `map-extras` and `spawn-draw`)
			"pz-data-tiles",
			"pz-items",
			"pz-erosion",
			"pz-save",
			"pz-probe-kit",
		],
	),
	("pz-climate", &["pz-core", "pz-entities", "pz-world"]),
	// pz-data, pz-data-tiles, pz-probe-kit: dev only (the probe reads the install's tile definitions)
	(
		"pz-erosion",
		&["pz-core", "pz-data", "pz-data-tiles", "pz-probe-kit"],
	),
	("pz-light", &["pz-core", "pz-world", "pz-climate"]),
	(
		"pz-vision",
		// pz-probe-kit: dev only (the probe); pz-entities: dev only (the tests of sight through doors edit the world)
		&["pz-core", "pz-world", "pz-probe-kit", "pz-entities"],
	),
	(
		"pz-nav",
		// pz-probe-kit: dev only (the probes); pz-entities: dev only (the real-map probe and tests edit the world)
		&["pz-core", "pz-world", "pz-probe-kit", "pz-entities"],
	),
	(
		"pz-actors",
		&[
			"pz-core",
			"pz-entities",
			"pz-data",
			"pz-data-appearance",
			"pz-data-characters",
			"pz-data-items",
			"pz-items",
			"pz-world",
			"pz-climate",
			"pz-content", // dev only (the probe `trait-exclusions`)
			"pz-probe-kit",
		],
	),
	(
		"pz-zombies",
		&[
			"pz-core", // the tick, the random streams
			"pz-entities", // the components are entity components; pz-actors already depends on it
			"pz-actors",
			"pz-nav",
			"pz-light",
			"pz-world",
			"pz-vision",
			"pz-probe-kit", // dev only (the case probe)
		],
	),
	("pz-animals", &["pz-actors", "pz-nav", "pz-world"]),
	(
		"pz-vehicles",
		&[
			"pz-actors",
			"pz-items",
			"pz-world",
			"pz-nav",
			"pz-data",
			"pz-data-vehicles",
			"pz-content", // dev only (the probe and the tests read vehicle scripts with every kind loaded)
			"pz-probe-kit", // dev only (the probe)
		],
	),
	(
		"pz-sim",
		&[
			"pz-core",
			"pz-entities",
			"pz-items",
			"pz-world",
			"pz-vision",
			"pz-climate",
			"pz-light",
			"pz-nav",
			"pz-actors",
			"pz-zombies",
			"pz-animals",
			"pz-vehicles",
			"pz-probe-kit",
		],
	),
	("pz-save", &["pz-core", "pz-probe-kit"]),
	("pz-lua", &["pz-core"]),
	(
		"pz-lua-api",
		&[
			"pz-lua",
			"pz-sim",
			"pz-entities",
			"pz-items",
			"pz-world",
			"pz-vision",
			"pz-climate",
			"pz-light",
			"pz-nav",
			"pz-actors",
			"pz-zombies",
			"pz-animals",
			"pz-vehicles",
			"pz-audio", // the sound trait and request types only (docs/design/audio.md, section 3)
			"pz-probe-kit",
		],
	),
	(
		"pz-lua-ports",
		&["pz-core", "pz-lua", "pz-lua-api", "pz-sim"],
	),
	("pz-protocol", &["pz-core"]),
	(
		"pz-net",
		&["pz-core", "pz-entities", "pz-protocol", "pz-sim"],
	),
	(
		"pz-server",
		&[
			"pz-sim",
			"pz-lua",
			"pz-lua-api",
			"pz-net",
			"pz-save",
		],
	),
	("pz-assets", &["pz-core", "pz-probe-kit"]),
	(
		"pz-render-shared",
		&[
			"pz-core", // the one hash helper, `pz_core::hash::sha256_hex`
			"pz-assets",
			"pz-data-tiles",
			"pz-items",
			"pz-world",
			"pz-vision",
			"pz-climate",
			"pz-light",
			"pz-nav",
			"pz-actors",
			"pz-zombies",
			"pz-animals",
			"pz-vehicles",
			"pz-settings", // declares the render switches, builds `RenderRules` from the resolved values
			"pz-entities", // dev only (the tests of object states edit the world)
		],
	),
	("pz-render-vanilla", &["pz-render-shared", "pz-core"]), // pz-core: dev only (the offscreen example)
	("pz-render-enhanced", &["pz-render-shared"]),
	("pz-platform", &["pz-core"]),
	("pz-audio", &["pz-core"]),
	(
		"pz-client",
		&[
			"pz-core", // the repository root and the install of `.local/config.toml`
			"pz-render-shared",
			"pz-render-vanilla",
			"pz-render-enhanced", // optional, behind the `enhanced` cargo feature
			"pz-platform",
			"pz-audio",
			"pz-settings", // the `audio.*` settings of the client
			"pz-assets",
			"pz-net",
			"pz-server",
			"pz-lua-api",
		],
	),
	("pz-harness", &["pz-core", "pz-sim", "pz-lua-api"]),
	("pz-probe-kit", &["pz-core"]),
	("pz-settings", &["pz-core"]),
	("xtask", &[]),
];
