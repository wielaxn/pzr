//! The renderer's switches as `pz-settings` declares them (`docs/design/engine-settings.md`), and the one place that turns the settings'
//! answers into a [`RenderRules`].
//!
//! The registry rows are in `docs/parity/fixes.md`. A switch of kind `Quirk` reproduces a behaviour of the stock picture when on; a `Fix`
//! or `Cosmetic` one replaces it with the cleaner picture when on. The profile decides:
//!
//! | profile | picture |
//! |---|---|
//! | `faithful` | the stock picture (every parity harness and heatmap forces it) |
//! | `faithful-cosmetic` (player default) | the stock picture's content, order and last-pass blend, read by nearest everywhere (no late-pass softening, sharp zoom), without stray pixels |
//! | `clean` | every quirk off, every fix on |

use pz_settings::{
	NumberDecl, Registry, ResolvedSettings, SettingsError, SwitchDecl, SwitchKind, SwitchScope,
	load,
};

use crate::rules::{DEFAULT_QUICK_FADE_IN_MILLIS, DEFAULT_QUICK_FADE_OUT_MILLIS, RenderRules};

/// Q112: one depth for a whole tree picture.
pub const TREE_SINGLE_DEPTH: &str = "quirk-tree-single-depth";
/// Q076: closed west doors take the colours of the door model's skin.
pub const WEST_DOOR_SKIN: &str = "quirk-west-door-skin";
/// Q272: gates and fence doors take the picture of the door model.
pub const GATE_MODEL: &str = "quirk-gate-from-model";
/// Q082: the plain tie rule for the faint pixels of roof edges.
pub const FAINT_ROOF_TIES: &str = "fix-faint-roof-ties";
/// Q063: no blend with the right and upper neighbours in the last pass. In `faithful.render.final-pass-filter`, outside the sampling
/// area the player default excludes: the owner likes the look the blend gives, so the player default keeps it (a user can turn it off).
pub const FINAL_PASS_FILTER: &str = "fix-final-pass-filter";
/// Q113: nearest neighbour at every zoom factor.
pub const ZOOM_FILTER: &str = "fix-zoom-filter";
/// Q344: furniture, windows and fading objects are smooth at the window's resolution when the picture is zoomed in by a whole number.
pub const LATE_OBJECTS_SMOOTH_ZOOMED_IN: &str = "quirk-late-objects-smooth-zoomed-in";
/// Q081a: the late pass read with a bilinear filter. An extra: off in every profile (the harness limits are measured without it).
pub const LATE_PASS_BILINEAR: &str = "extra-late-pass-bilinear";
/// Q081b: the late pass 0.44 pixel lower. An extra, like the bilinear read.
pub const LATE_PASS_SHIFT: &str = "extra-late-pass-shift";
/// Q114: ground cover never covers a late-pass object of another square.
pub const GROUND_COVER_BEHIND_OBJECTS: &str = "extra-ground-cover-behind-objects";
/// Q115: furniture is painted in square order with the ordinary objects, not in the late pass.
pub const FURNITURE_IN_ORDINARY_PASS: &str = "fix-furniture-in-ordinary-pass";
/// Q070: the pixels of sprite art that the depth picture does not draw.
pub const STRAYS_DEPTH_HOLES: &str = "fix-sprite-strays-depth-holes";
/// Q082a: the faint pixel of one tile beating the opaque pixel of the next.
pub const STRAYS_EXACT_TIES: &str = "fix-sprite-strays-exact-ties";

/// Q226: the roof pieces of the tile types B, M and T beside a collapsed building fade (the whole roof of `r_roof_z1` goes faint).
pub const ROOF_OVERHANG: &str = "quirk-cutout-roof-overhang";

/// Q265: tall trees lose their crown near buildings, inside rooms, when aimed at and beside a vehicle (Q266 to Q268 ride on this switch).
pub const TREE_CROWN_CUT: &str = "quirk-tree-crown-cut";
/// Q215: the bare branches of a faded tree get the dark outline too. An extension: off in every profile.
pub const TREE_BRANCH_OUTLINES: &str = "extra-tree-branch-outlines";
/// Q300: the fade of a tree near the character runs at its own lengths (the numbers below) instead of the original's 0.70 s both ways. Look only.
pub const TREE_QUICK_FADE: &str = "extra-tree-quick-fade";
/// Q300: the number (settings file `[numbers]`, command line `number.NAME=seconds`): how long a tree takes to fade out, in seconds.
pub const TREE_FADE_OUT_SECONDS: &str = "extra-tree-fade-out-seconds";
/// Q300: the number: how long a tree takes to fade in, in seconds.
pub const TREE_FADE_IN_SECONDS: &str = "extra-tree-fade-in-seconds";
/// The longest and the shortest fade a number may ask for, in seconds.
const QUICK_FADE_SECONDS: (f64, f64) = (0.05, 5.0);
/// Q298: a tree drawn for the first time fades in from nothing.
pub const TREE_NEW_FADE_IN: &str = "quirk-tree-new-fade-in";
/// Q299: a tree is not drawn when the middle of its square is outside the window by more than a margin, though its crown reaches in.
pub const TREE_CULL_BY_FOOT: &str = "quirk-tree-cull-by-foot";
/// Q297: the ramp of a tree's fade is a dissolve of single pixels. Look only: off in `faithful`, on in `faithful-cosmetic` and `clean`.
pub const TREE_DITHER_FADE: &str = "extra-tree-dither-fade";
/// Q182: a free camera with no character cuts nothing away.
pub const FREE_CAMERA_WHOLE_BUILDINGS: &str = "fix-free-camera-whole-buildings";

/// Q301: the played character is drawn as the stock body model (unclothed, bind pose until a pose is given) in the 3D pass. Owner task, 2026-11-08.
pub const CHARACTER_MODEL_3D: &str = "extra-3d-character";

/// Q333: a character above the font's highest glyph code is drawn with the Japanese, Chinese, Korean or Thai font of the install, not as `?`. Drawing
/// only: the measured width stays 0. Client-local; off in `faithful`, on in `faithful-cosmetic` and `clean`.
pub const FALLBACK_GLYPH_FONT: &str = "fix-fallback-glyph-font";

/// Q296: the played character is drawn as a capsule with a facing mark until the real model exists. Owner decision, 2026-11-08.
pub const PLACEHOLDER_CHARACTER: &str = "extra-placeholder-character";

/// Q290: the sky light reaches the squares with the climate colour's red and blue channels exchanged. A quirk: on in `faithful` and `faithful-cosmetic`.
pub const SKY_LIGHT_RED_BLUE_SWAP: &str = "quirk-light-sky-red-blue-swap";
/// Q295: two of the four corner colours of a wall quad are nudged by 4.5 percent. A quirk, source only: on in `faithful` and `faithful-cosmetic`.
pub const WALL_CORNER_NUDGE: &str = "quirk-wall-corner-nudge";
/// Q320: the window client follows the scene file's debug option that switches the lighting off. An extension for the harness: off in every profile.
pub const SCENE_LIGHTING_OPTION: &str = "extra-honour-scene-lighting-option";
/// The number that fixes the hour of the day of the sky light: 0 to 24, and -1 for no fixed hour (settings file `[numbers]`, command line
/// `number.NAME=hour`). A test setting: it wins over the climate of a played game, and a picture with neither is lit as a clear noon.
pub const FIXED_HOUR_OF_DAY: &str = "extra-fixed-hour-of-day";
/// The value of [`FIXED_HOUR_OF_DAY`] that leaves the hour to the climate.
const NO_FIXED_HOUR: f64 = -1.0;
/// The range of [`FIXED_HOUR_OF_DAY`]: no fixed hour, or an hour of the day.
const FIXED_HOUR_RANGE: (f64, f64) = (NO_FIXED_HOUR, 24.0);

const fn render_switch(
	registry_id: &'static str,
	slug: &'static str,
	namespace: &'static str,
	kind: SwitchKind,
	description: &'static str,
) -> SwitchDecl {
	SwitchDecl {
		registry_id,
		slug,
		namespace,
		kind,
		description,
		scope: SwitchScope::ClientLocal,
		restart_required: false,
	}
}

/// Every render switch, as the renderer declares them to the registry.
pub const SWITCHES: &[SwitchDecl] = &[
	render_switch(
		"Q112",
		TREE_SINGLE_DEPTH,
		"faithful.render.trees",
		SwitchKind::Quirk,
		"A whole tree picture sits at one depth, so what stands in front of the trunk covers the crown the way it does in the original.",
	),
	render_switch(
		"Q076",
		WEST_DOOR_SKIN,
		"faithful.render.west-doors",
		SwitchKind::Quirk,
		"A closed door on a west wall is drawn in the lighter colours of the original's door model, not the darker flat picture.",
	),
	render_switch(
		"Q272",
		GATE_MODEL,
		"faithful.render.gates",
		SwitchKind::Quirk,
		"A gate or fence door is drawn the way the original's door model draws it, a little higher and read through the model's own texture, not as the flat picture the artists made of it.",
	),
	render_switch(
		"Q082",
		FAINT_ROOF_TIES,
		"faithful.render.ties",
		SwitchKind::Fix,
		"The faint edge pixel of a roof edge never cuts a hole in the next tile to the south when both are exactly as near.",
	),
	render_switch(
		"Q063",
		FINAL_PASS_FILTER,
		"faithful.render.final-pass-filter",
		SwitchKind::Fix,
		"The last screen pass no longer blurs the whole picture by a sixth of a pixel.",
	),
	render_switch(
		"Q113",
		ZOOM_FILTER,
		"faithful.render.sampling.zoom-filter",
		SwitchKind::Fix,
		"Every zoom factor shows the picture with sharp square pixels instead of the original's smooth filter.",
	),
	render_switch(
		"Q344",
		LATE_OBJECTS_SMOOTH_ZOOMED_IN,
		"faithful.render.late-objects-zoomed-in",
		SwitchKind::Quirk,
		"Zoomed in, furniture, windows and fading objects have smooth edges beside the square pixels of floors and walls, as in the original.",
	),
	render_switch(
		"Q081a",
		LATE_PASS_BILINEAR,
		"faithful.render.sampling.late-bilinear",
		SwitchKind::Extra,
		"Furniture, windows and fading objects are read with a smooth filter, which softens their edges as in the original. Off unless asked for.",
	),
	render_switch(
		"Q081b",
		LATE_PASS_SHIFT,
		"faithful.render.sampling.late-shift",
		SwitchKind::Extra,
		"Furniture, windows and fading objects sit 0.44 pixel lower than the tile grid, as in the original. Off unless asked for.",
	),
	render_switch(
		"Q114",
		GROUND_COVER_BEHIND_OBJECTS,
		"faithful.render.cosmetic.ground-cover-behind-objects",
		SwitchKind::Extra,
		"Grass blades and small plants never cover a pallet or a piece of furniture standing on the next square. Off unless asked for: it also hides blades that stand in front of the object.",
	),
	render_switch(
		"Q115",
		FURNITURE_IN_ORDINARY_PASS,
		"faithful.render.cosmetic.furniture-in-ordinary-pass",
		SwitchKind::Cosmetic,
		"Crates, pallets and other furniture are drawn in square order with the rest, so the faint edge of grass in front of them no longer lets the ground show through. Windows, doors and curtains keep the original's order.",
	),
	render_switch(
		"Q070",
		STRAYS_DEPTH_HOLES,
		"faithful.render.cosmetic.sprite-strays.depth-holes",
		SwitchKind::Cosmetic,
		"A single art pixel that the original leaves out of a sprite (the hole in the plastic chair's rim) is drawn.",
	),
	render_switch(
		"Q082a",
		STRAYS_EXACT_TIES,
		"faithful.render.cosmetic.sprite-strays.exact-ties",
		SwitchKind::Cosmetic,
		"A few wall pixels no longer show through a roof edge where a faint pixel and a solid one are exactly as near.",
	),
	render_switch(
		"Q265",
		TREE_CROWN_CUT,
		"faithful.render.trees",
		SwitchKind::Quirk,
		"A tall tree (the big jumbo pictures) loses its whole crown near a building, inside a room, when aimed at and beside a vehicle, as in the original; off, it only fades like any tree.",
	),
	render_switch(
		"Q215",
		TREE_BRANCH_OUTLINES,
		"faithful.render.cosmetic.tree-branch-outlines",
		SwitchKind::Extra,
		"The bare branches under the leaves of a faded tree get the dark outline too, a thin dark drawing of the branches that the original does not show. Off unless asked for.",
	),
	render_switch(
		"Q300",
		TREE_QUICK_FADE,
		"faithful.render.cosmetic.tree-quick-fade",
		SwitchKind::Cosmetic,
		"The fade of a tree near the character (becoming see-through, becoming whole again, a new tree appearing) takes the lengths set by the numbers extra-tree-fade-out-seconds and extra-tree-fade-in-seconds (starting values 0.25 and 0.5 seconds, the same at any frame rate) instead of the original's 0.70 seconds both ways.",
	),
	render_switch(
		"Q298",
		TREE_NEW_FADE_IN,
		"faithful.render.trees",
		SwitchKind::Quirk,
		"A tree that comes into the picture for the first time fades in from nothing over about three quarters of a second, as every tree of the map does in the original; off, it appears whole.",
	),
	render_switch(
		"Q299",
		TREE_CULL_BY_FOOT,
		"faithful.render.trees",
		SwitchKind::Quirk,
		"A tree is left out of the picture when the middle of its square is a little outside the window (about 100 units at the sides, 64 above), though the crown of a big tree may reach well into the window, as in the original; off, a tree is drawn whenever any of it is in the window.",
	),
	render_switch(
		"Q297",
		TREE_DITHER_FADE,
		"faithful.render.cosmetic.tree-dither-fade",
		SwitchKind::Cosmetic,
		"The fade of a tree near the character (out when he walks near it, back in when he leaves, and a new tree appearing) dissolves pixel by pixel in a fixed random pattern, as the edge of the see-through area does, instead of the whole picture turning to one see-through level as in the original.",
	),
	render_switch(
		"Q182",
		FREE_CAMERA_WHOLE_BUILDINGS,
		"faithful.render.cosmetic.free-camera-whole-buildings",
		SwitchKind::Cosmetic,
		"A free camera with no character shows every roof and wall whole, instead of cutting away the buildings in front of an imagined player under the camera.",
	),
	render_switch(
		"Q226",
		ROOF_OVERHANG,
		"faithful.render.cutout.roofs",
		SwitchKind::Quirk,
		"The roof pieces that overhang beside a building that is cut away (the red roof of a flat-roofed office) fade to almost nothing, as in the original. Off: only the gutters and eaves fade and the whole roof stays drawn.",
	),
	render_switch(
		"Q296",
		PLACEHOLDER_CHARACTER,
		"faithful.render.cosmetic.placeholder-character",
		SwitchKind::Cosmetic,
		"The character you play is drawn as a plain coloured capsule with a dark mark on the side it faces, until its real model and animations are built. Off in the faithful profile, which draws no character in the picture.",
	),
	render_switch(
		"Q290",
		SKY_LIGHT_RED_BLUE_SWAP,
		"faithful.render.lighting",
		SwitchKind::Quirk,
		"The colour of the sky reaches the ground with its red and blue exchanged, as in the original: a pure red sky colour lights the ground blue, and dawn reads warm and dusk cold only because of it; off, red lights red.",
	),
	render_switch(
		"Q295",
		WALL_CORNER_NUDGE,
		"faithful.render.lighting",
		SwitchKind::Quirk,
		"Two of the four corners of every wall are lit 4.5 percent brighter than the others where the light is even, as in the original; off, a wall in even light is lit evenly.",
	),
	render_switch(
		"Q320",
		SCENE_LIGHTING_OPTION,
		"faithful.render.cosmetic.scene-lighting-option",
		SwitchKind::Extra,
		"The window follows the scene file's debug option that switches the lighting off, as the stock's pictures of the controlled scenes were taken. Off unless asked for: the window then lights the world, with the unseen squares dark, whatever the scene says.",
	),
	render_switch(
		"Q301",
		CHARACTER_MODEL_3D,
		"faithful.render.cosmetic.3d-character",
		SwitchKind::Cosmetic,
		"The character you play is drawn as the game's own body model (unclothed, in its bind pose until the animation is wired in) instead of the plain capsule; the capsule stays when the model cannot be read. Off in the faithful profile, which draws no character in the picture.",
	),
	render_switch(
		"Q333",
		FALLBACK_GLYPH_FONT,
		"faithful.render.cosmetic.fallback-glyph-font",
		SwitchKind::Cosmetic,
		"A character the font of the text lacks (Japanese, Chinese or Korean letters in an English text) is drawn with the install's Chinese, Japanese, Korean or Thai font at the same size, on the same baseline, instead of as a question mark. Only the drawing changes: the text measures as before, so no layout moves; a character that no font of the install has still draws a question mark.",
	),
];

/// Every render number, as the renderer declares them to the registry: the two lengths of the quick tree fade (Q300) and the fixed hour of the
/// day of the sky light.
pub const NUMBERS: &[NumberDecl] = &[
	NumberDecl {
		name: FIXED_HOUR_OF_DAY,
		default: NO_FIXED_HOUR,
		range: FIXED_HOUR_RANGE,
		description: "The hour of the day (0 to 24) the light of the sky is made for, so a night or a dusk can be looked at; -1 leaves the hour to the climate: a played game's own, else a clear noon.",
	},
	NumberDecl {
		name: TREE_FADE_OUT_SECONDS,
		default: DEFAULT_QUICK_FADE_OUT_MILLIS as f64 / 1000.0,
		range: QUICK_FADE_SECONDS,
		description: "How long a tree takes to fade out when the character comes near it, in seconds (used when extra-tree-quick-fade is on).",
	},
	NumberDecl {
		name: TREE_FADE_IN_SECONDS,
		default: DEFAULT_QUICK_FADE_IN_MILLIS as f64 / 1000.0,
		range: QUICK_FADE_SECONDS,
		description: "How long a tree takes to fade back in when the character leaves it, in seconds (used when extra-tree-quick-fade is on).",
	},
];

/// The registry of the render switches alone, for a program that has no other owners yet.
pub fn registry() -> Registry {
	Registry::new(&[SWITCHES]).expect("the render switch declarations are well formed and unique")
}

/// Resolves the render switches from the settings file text and the command-line `key=value` pairs (`profile=faithful`,
/// `fix-zoom-filter=true`). The player default profile is `faithful-cosmetic`; the harnesses pass `profile=faithful`.
pub fn resolve_render_settings<S: AsRef<str>>(
	file_text: Option<&str>,
	command_line: &[S],
) -> Result<ResolvedSettings, SettingsError> {
	load(&registry(), file_text, command_line)
}

impl RenderRules {
	/// The rules the settings decided. A switch the settings do not know keeps the stock picture's value.
	pub fn from_settings(settings: &ResolvedSettings) -> RenderRules {
		let stock = RenderRules::FAITHFUL;
		let on = |slug: &str, fallback: bool| settings.value(slug).unwrap_or(fallback);
		RenderRules {
			trees_have_one_depth: on(TREE_SINGLE_DEPTH, stock.trees_have_one_depth),
			west_doors_from_skin: on(WEST_DOOR_SKIN, stock.west_doors_from_skin),
			// pzr:quirk Q272 faithful.render.gates a gate or fence door shows its 3D model's picture; the clean profile keeps the flat sprite
			gates_from_model: on(GATE_MODEL, stock.gates_from_model),
			// pzr:fix Q082 a faint roof-edge pixel that ties in depth with a solid pixel to the south loses to it, so no wall pixel shows through
			faint_roof_edge_pixels_lose_to_the_south: on(FAINT_ROOF_TIES, false)
				|| on(STRAYS_EXACT_TIES, false),
			// pzr:fix Q063 the final screen pass does not blur and shift the picture by a sixth of a pixel when the switch is on
			final_pass_blends_neighbours: !on(FINAL_PASS_FILTER, false),
			// pzr:fix Q113 zoomed pictures take one pixel of the zoom-1 picture by nearest neighbour instead of the soft stock filter when on
			zoom_filter_is_the_stocks: !on(ZOOM_FILTER, false),
			bodies_are_drawn_at_the_windows_scale: false,
			// Q344 (kept in the registry) faithful.render.late-objects-zoomed-in furniture, windows and fading objects are read smoothly at the window's resolution when zoomed in by a whole number; the clean profile keeps square pixels
			late_objects_are_smooth_when_zoomed_in: on(
				LATE_OBJECTS_SMOOTH_ZOOMED_IN,
				stock.late_objects_are_smooth_when_zoomed_in,
			),
			// pzr:ext Q081 the late pass is read with the stock's bilinear sampling and drawn lower, as an opt-in extra that is off by default
			late_pass_reads_bilinear: on(LATE_PASS_BILINEAR, false),
			late_pass_sits_lower: on(LATE_PASS_SHIFT, false),
			// pzr:ext Q114 grass tufts on a square do not poke over objects standing behind them; an opt-in extra, off in every profile
			ground_cover_stays_behind_objects: on(GROUND_COVER_BEHIND_OBJECTS, false),
			// pzr:fix Q070 holes of alpha 0 in a sprite's depth picture are closed, so no wall pixel shows through an opaque sprite pixel
			depth_picture_holes_are_closed: on(STRAYS_DEPTH_HOLES, false),
			// pzr:fix Q115 translucent furniture is painted in square order with the rest, so faint grass edges cannot cut holes in it
			translucent_objects_are_ordinary: on(FURNITURE_IN_ORDINARY_PASS, false),
			// pzr:fix Q182 a view with no character cuts no wall and collapses no building, where the stock has no such view to copy
			free_camera_shows_whole_buildings: on(FREE_CAMERA_WHOLE_BUILDINGS, false),
			// pzr:ext Q215 the bare branches under a faded tree's leaves get the dark outline too, where the stock draws none; off in every profile
			tree_branches_get_outlines: on(TREE_BRANCH_OUTLINES, false),
			tall_trees_lose_their_crown: on(TREE_CROWN_CUT, stock.tall_trees_lose_their_crown),
			// Q298 (kept in the registry) faithful.render.trees: a tree drawn for the first time starts at crown value 0 and fades in; the clean profile shows it whole
			new_trees_fade_in: on(TREE_NEW_FADE_IN, stock.new_trees_fade_in),
			// Q299 (kept in the registry) faithful.render.trees: a tree whose square's middle is outside the window by more than a margin is not drawn; the clean profile draws a tree whenever any of it is in the window
			trees_are_culled_by_their_foot: on(
				TREE_CULL_BY_FOOT,
				stock.trees_are_culled_by_their_foot,
			),
			// pzr:ext Q300 faithful.render.cosmetic.tree-quick-fade a tree's fade takes the lengths of the two numbers, where the stock takes 0.70 s both ways; on in the player default and clean
			tree_fade_is_quick: on(TREE_QUICK_FADE, stock.tree_fade_is_quick),
			tree_fade_out_millis: stock.tree_fade_out_millis,
			tree_fade_in_millis: stock.tree_fade_in_millis,
			// pzr:ext Q297 faithful.render.cosmetic.tree-dither-fade the fade of a tree near the character dissolves pixel by pixel, where the stock turns the whole picture to one alpha; on in the player default and clean
			tree_fade_dissolves: on(TREE_DITHER_FADE, stock.tree_fade_dissolves),
			// pzr:quirk Q226 faithful.render.cutout.roofs overhanging roof pieces of the tile types B, M and T beside a collapsed building fade; the clean profile keeps the whole roof
			roof_overhangs_fade_by_tile_type: on(
				ROOF_OVERHANG,
				stock.roof_overhangs_fade_by_tile_type,
			),
			// pzr:ext Q296 the played character is drawn as a placeholder capsule with a facing mark where the stock draws its 3D model; on in the player default and the clean profile, off in the faithful one
			placeholder_character: on(PLACEHOLDER_CHARACTER, stock.placeholder_character),
			// pzr:ext Q301 the played character is drawn as the stock's unclothed body model in its bind pose, where the stock draws the clothed animated model; on in the player default and the clean profile, off in the faithful one
			character_model_3d: on(CHARACTER_MODEL_3D, stock.character_model_3d),
			// pzr:quirk Q290 faithful.render.lighting the sky colour's red and blue channels are exchanged on their way to the squares; the clean profile lights red with red
			sky_light_swaps_red_and_blue: on(
				SKY_LIGHT_RED_BLUE_SWAP,
				stock.sky_light_swaps_red_and_blue,
			),
			// pzr:quirk Q295 faithful.render.lighting two corners of every wall quad are nudged 4.5 percent; the clean profile lights a wall as its vertices say
			walls_nudge_their_corners: on(WALL_CORNER_NUDGE, stock.walls_nudge_their_corners),
			// pzr:fix Q333 faithful.render.cosmetic.fallback-glyph-font a character beyond the font's last code is drawn from the install's CJK and Thai fonts when one has it, where the stock draws `?`; on in the player default and clean
			fallback_glyph_font: on(FALLBACK_GLYPH_FONT, stock.fallback_glyph_font),
			fixed_hour_hundredths: stock.fixed_hour_hundredths,
			// pzr:ext Q320 the window follows a scene file's switch for the lighting off, where the stock's client always lights; off in every profile
			scene_lighting_option_is_honoured: on(SCENE_LIGHTING_OPTION, false),
		}
	}

	/// These rules with the numbers the settings file and the command line gave (`pz_settings::load_numbers`): the quick fade's two lengths, in
	/// seconds, kept between 0.05 and 5. A number that is not given keeps the starting value.
	pub fn with_numbers(
		mut self,
		numbers: &std::collections::BTreeMap<String, f64>,
	) -> RenderRules {
		let millis = |name: &str, fallback: u32| {
			numbers.get(name).map_or(fallback, |seconds| {
				(seconds.clamp(QUICK_FADE_SECONDS.0, QUICK_FADE_SECONDS.1) * 1000.0).round() as u32
			})
		};
		self.tree_fade_out_millis = millis(TREE_FADE_OUT_SECONDS, self.tree_fade_out_millis);
		self.tree_fade_in_millis = millis(TREE_FADE_IN_SECONDS, self.tree_fade_in_millis);
		// pzr:ext D150 a fixed hour of the day for the sky light, where the stock follows the climate; unset in every profile
		self.fixed_hour_hundredths = numbers
			.get(FIXED_HOUR_OF_DAY)
			.filter(|hour| **hour >= 0.0)
			.map(|hour| (hour.clamp(0.0, FIXED_HOUR_RANGE.1) * 100.0).round() as u16);
		self
	}

	/// The rules of a profile by name, with `overrides` (`slug=true|false`, `include=...`) on top: the command line of a program.
	pub fn for_profile<S: AsRef<str>>(
		profile: &str,
		overrides: &[S],
	) -> Result<RenderRules, SettingsError> {
		let mut pairs = vec![format!("profile={profile}")];
		pairs.extend(overrides.iter().map(|o| o.as_ref().to_owned()));
		Ok(RenderRules::from_settings(&resolve_render_settings(None, &pairs)?))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_settings::{CLEAN_PROFILE, FAITHFUL_COSMETIC_PROFILE, FAITHFUL_PROFILE};

	fn rules(profile: &str) -> RenderRules {
		RenderRules::for_profile::<&str>(profile, &[]).unwrap()
	}

	#[test]
	fn the_faithful_profile_is_the_stock_picture() {
		assert_eq!(rules(FAITHFUL_PROFILE), RenderRules::FAITHFUL);
	}

	#[test]
	fn the_player_default_keeps_the_stock_content_and_takes_the_cleaner_look() {
		let player = rules(FAITHFUL_COSMETIC_PROFILE);
		let stock = RenderRules::FAITHFUL;
		assert_eq!(player.trees_have_one_depth, stock.trees_have_one_depth);
		assert_eq!(player.west_doors_from_skin, stock.west_doors_from_skin);
		assert!(player.final_pass_blends_neighbours);
		assert!(!player.zoom_filter_is_the_stocks);
		assert!(!player.late_pass_reads_bilinear && !player.late_pass_sits_lower);
		assert!(player.depth_picture_holes_are_closed && !player.ground_cover_stays_behind_objects);
		assert!(player.faint_roof_edge_pixels_lose_to_the_south);
		assert!(player.translucent_objects_are_ordinary);
	}

	#[test]
	fn zoomed_in_late_objects_are_smooth_in_the_faithful_profiles_and_square_in_clean() {
		assert!(rules(FAITHFUL_PROFILE).late_objects_are_smooth_when_zoomed_in);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).late_objects_are_smooth_when_zoomed_in);
		assert!(!rules(CLEAN_PROFILE).late_objects_are_smooth_when_zoomed_in);
		let off = RenderRules::for_profile(
			FAITHFUL_COSMETIC_PROFILE,
			&["quirk-late-objects-smooth-zoomed-in=false"],
		)
		.unwrap();
		assert!(!off.late_objects_are_smooth_when_zoomed_in);
	}

	#[test]
	fn the_crown_cut_of_tall_trees_is_on_in_the_faithful_profiles_and_off_in_clean() {
		assert!(rules(FAITHFUL_PROFILE).tall_trees_lose_their_crown);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).tall_trees_lose_their_crown);
		assert!(!rules(CLEAN_PROFILE).tall_trees_lose_their_crown);
		let on = RenderRules::for_profile(CLEAN_PROFILE, &["quirk-tree-crown-cut=true"]).unwrap();
		assert!(on.tall_trees_lose_their_crown);
	}

	#[test]
	fn furniture_keeps_the_stock_order_only_in_the_faithful_profile() {
		assert!(!rules(FAITHFUL_PROFILE).translucent_objects_are_ordinary);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).translucent_objects_are_ordinary);
		assert!(rules(CLEAN_PROFILE).translucent_objects_are_ordinary);
		let back = RenderRules::for_profile(
			FAITHFUL_COSMETIC_PROFILE,
			&["fix-furniture-in-ordinary-pass=false"],
		)
		.unwrap();
		assert!(!back.translucent_objects_are_ordinary);
		let forward =
			RenderRules::for_profile(FAITHFUL_PROFILE, &["fix-furniture-in-ordinary-pass=true"])
				.unwrap();
		assert!(forward.translucent_objects_are_ordinary);
	}

	#[test]
	fn a_free_camera_shows_whole_buildings_in_the_player_default_but_not_in_the_faithful_profile() {
		assert!(!rules(FAITHFUL_PROFILE).free_camera_shows_whole_buildings);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).free_camera_shows_whole_buildings);
		assert!(rules(CLEAN_PROFILE).free_camera_shows_whole_buildings);
		let back = RenderRules::for_profile(
			FAITHFUL_COSMETIC_PROFILE,
			&["fix-free-camera-whole-buildings=false"],
		)
		.unwrap();
		assert!(!back.free_camera_shows_whole_buildings);
	}

	#[test]
	fn the_clean_profile_has_every_quirk_off_and_every_fix_on() {
		let clean = rules(CLEAN_PROFILE);
		assert!(!clean.trees_have_one_depth && !clean.west_doors_from_skin);
		assert!(!clean.final_pass_blends_neighbours && !clean.zoom_filter_is_the_stocks);
		assert!(
			clean.depth_picture_holes_are_closed && clean.faint_roof_edge_pixels_lose_to_the_south
		);
		assert!(clean.translucent_objects_are_ordinary);
		assert!(!clean.tall_trees_lose_their_crown);
	}

	#[test]
	fn the_roof_overhang_quirk_is_on_in_both_faithful_profiles_and_off_in_the_clean_one() {
		for profile in [FAITHFUL_PROFILE, FAITHFUL_COSMETIC_PROFILE] {
			assert!(rules(profile).roof_overhangs_fade_by_tile_type);
		}
		assert!(!rules(CLEAN_PROFILE).roof_overhangs_fade_by_tile_type);
		let back =
			RenderRules::for_profile(CLEAN_PROFILE, &["quirk-cutout-roof-overhang=true"]).unwrap();
		assert!(back.roof_overhangs_fade_by_tile_type);
	}

	#[test]
	fn the_placeholder_character_is_drawn_by_default_and_never_in_the_faithful_profile() {
		assert!(!rules(FAITHFUL_PROFILE).placeholder_character);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).placeholder_character);
		assert!(rules(CLEAN_PROFILE).placeholder_character);
		let off = RenderRules::for_profile(
			FAITHFUL_COSMETIC_PROFILE,
			&["extra-placeholder-character=false"],
		)
		.unwrap();
		assert!(!off.placeholder_character);
		let on = RenderRules::for_profile(FAITHFUL_PROFILE, &["extra-placeholder-character=true"])
			.unwrap();
		assert!(on.placeholder_character);
	}

	#[test]
	fn the_3d_character_is_drawn_by_default_and_never_in_the_faithful_profile() {
		assert!(!rules(FAITHFUL_PROFILE).character_model_3d);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).character_model_3d);
		assert!(rules(CLEAN_PROFILE).character_model_3d);
		let off =
			RenderRules::for_profile(FAITHFUL_COSMETIC_PROFILE, &["extra-3d-character=false"])
				.unwrap();
		assert!(!off.character_model_3d);
		let on = RenderRules::for_profile(FAITHFUL_PROFILE, &["extra-3d-character=true"]).unwrap();
		assert!(on.character_model_3d);
	}

	#[test]
	fn the_fallback_glyph_font_is_on_by_default_and_off_in_the_faithful_profile() {
		assert!(!rules(FAITHFUL_PROFILE).fallback_glyph_font);
		assert!(rules(FAITHFUL_COSMETIC_PROFILE).fallback_glyph_font);
		assert!(rules(CLEAN_PROFILE).fallback_glyph_font);
		let off =
			RenderRules::for_profile(FAITHFUL_COSMETIC_PROFILE, &["fix-fallback-glyph-font=false"])
				.unwrap();
		assert!(!off.fallback_glyph_font);
		let on =
			RenderRules::for_profile(FAITHFUL_PROFILE, &["fix-fallback-glyph-font=true"]).unwrap();
		assert!(on.fallback_glyph_font);
	}

	#[test]
	fn one_switch_can_be_overridden_on_top_of_a_profile() {
		let rules = RenderRules::for_profile(FAITHFUL_PROFILE, &["fix-zoom-filter=true"]).unwrap();
		assert!(!rules.zoom_filter_is_the_stocks);
		assert!(rules.final_pass_blends_neighbours);
		assert!(RenderRules::for_profile(FAITHFUL_PROFILE, &["quirk-nonsense=true"]).is_err());
	}

	#[test]
	fn the_stocks_late_pass_softness_is_an_extra_that_a_user_can_turn_on_in_any_profile() {
		let both = ["extra-late-pass-bilinear=true", "extra-late-pass-shift=true"];
		let rules = RenderRules::for_profile(FAITHFUL_PROFILE, &both).unwrap();
		assert!(rules.late_pass_reads_bilinear && rules.late_pass_sits_lower);
		assert!(!rules_of(FAITHFUL_COSMETIC_PROFILE).late_pass_sits_lower);
	}

	fn rules_of(profile: &str) -> RenderRules {
		RenderRules::for_profile::<&str>(profile, &[]).unwrap()
	}

	#[test]
	fn the_plain_tie_rule_alone_also_closes_the_roof_edge_holes() {
		let rules =
			RenderRules::for_profile(FAITHFUL_PROFILE, &["fix-faint-roof-ties=true"]).unwrap();
		assert!(rules.faint_roof_edge_pixels_lose_to_the_south);
	}

	#[test]
	fn the_tree_fade_rules_follow_the_profile_and_the_numbers_only_matter_when_the_fade_is_quick() {
		let stock = rules(FAITHFUL_PROFILE);
		assert!(!stock.tree_fade_is_quick && !stock.tree_fade_dissolves);
		assert!(stock.trees_are_culled_by_their_foot && stock.new_trees_fade_in);
		let player = rules(FAITHFUL_COSMETIC_PROFILE);
		assert!(player.tree_fade_is_quick && player.tree_fade_dissolves);
		assert!(player.trees_are_culled_by_their_foot && player.new_trees_fade_in);
		let clean = rules(CLEAN_PROFILE);
		assert!(clean.tree_fade_is_quick && clean.tree_fade_dissolves);
		assert!(!clean.trees_are_culled_by_their_foot && !clean.new_trees_fade_in);
		assert_eq!((clean.tree_fade_out_millis, clean.tree_fade_in_millis), (250, 500));
		let numbers = std::collections::BTreeMap::from([
			(TREE_FADE_OUT_SECONDS.to_owned(), 0.4),
			(TREE_FADE_IN_SECONDS.to_owned(), 100.0),
		]);
		let tuned = clean.with_numbers(&numbers);
		assert_eq!((tuned.tree_fade_out_millis, tuned.tree_fade_in_millis), (400, 5000));
	}
}
