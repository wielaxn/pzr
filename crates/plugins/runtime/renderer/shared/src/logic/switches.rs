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
	Registry, ResolvedSettings, SettingsError, SwitchDecl, SwitchKind, SwitchScope, load,
};

use crate::rules::RenderRules;

/// Q112: one depth for a whole tree picture.
pub const TREE_SINGLE_DEPTH: &str = "quirk-tree-single-depth";
/// Q076: closed west doors take the colours of the door model's skin.
pub const WEST_DOOR_SKIN: &str = "quirk-west-door-skin";
/// Q082: the plain tie rule for the faint pixels of roof edges.
pub const FAINT_ROOF_TIES: &str = "fix-faint-roof-ties";
/// Q063: no blend with the right and upper neighbours in the last pass. In `faithful.render.final-pass-filter`, outside the sampling
/// area the player default excludes: the owner likes the look the blend gives, so the player default keeps it (a user can turn it off).
pub const FINAL_PASS_FILTER: &str = "fix-final-pass-filter";
/// Q113: nearest neighbour at every zoom factor.
pub const ZOOM_FILTER: &str = "fix-zoom-filter";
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
			// pzr:fix Q082 a faint roof-edge pixel that ties in depth with a solid pixel to the south loses to it, so no wall pixel shows through
			faint_roof_edge_pixels_lose_to_the_south: on(FAINT_ROOF_TIES, false)
				|| on(STRAYS_EXACT_TIES, false),
			// pzr:fix Q063 the final screen pass does not blur and shift the picture by a sixth of a pixel when the switch is on
			final_pass_blends_neighbours: !on(FINAL_PASS_FILTER, false),
			// pzr:fix Q113 zoomed pictures take one pixel of the zoom-1 picture by nearest neighbour instead of the soft stock filter when on
			zoom_filter_is_the_stocks: !on(ZOOM_FILTER, false),
			// pzr:ext Q081 the late pass is read with the stock's bilinear sampling and drawn lower, as an opt-in extra that is off by default
			late_pass_reads_bilinear: on(LATE_PASS_BILINEAR, false),
			late_pass_sits_lower: on(LATE_PASS_SHIFT, false),
			// pzr:ext Q114 grass tufts on a square do not poke over objects standing behind them; an opt-in extra, off in every profile
			ground_cover_stays_behind_objects: on(GROUND_COVER_BEHIND_OBJECTS, false),
			// pzr:fix Q070 holes of alpha 0 in a sprite's depth picture are closed, so no wall pixel shows through an opaque sprite pixel
			depth_picture_holes_are_closed: on(STRAYS_DEPTH_HOLES, false),
			// pzr:fix Q115 translucent furniture is painted in square order with the rest, so faint grass edges cannot cut holes in it
			translucent_objects_are_ordinary: on(FURNITURE_IN_ORDINARY_PASS, false),
		}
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
	fn the_clean_profile_has_every_quirk_off_and_every_fix_on() {
		let clean = rules(CLEAN_PROFILE);
		assert!(!clean.trees_have_one_depth && !clean.west_doors_from_skin);
		assert!(!clean.final_pass_blends_neighbours && !clean.zoom_filter_is_the_stocks);
		assert!(
			clean.depth_picture_holes_are_closed && clean.faint_roof_edge_pixels_lose_to_the_south
		);
		assert!(clean.translucent_objects_are_ordinary);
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
}
