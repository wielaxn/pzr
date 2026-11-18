//! The renderer's app: which systems each stage holds and the order they run in. A change to this list is a change to how a picture is
//! made and is read in review.

use std::path::Path;

use pz_assets::AssetsPlugin;
use pz_entities::App;
use pz_render_shared::ecs::{RenderStage, RendererPlugin};

fn order_of(stage: RenderStage) -> Vec<String> {
	let install = Path::new("/nonexistent-install");
	let mut app = App::new(&RenderStage::ALL);
	app.add_plugin(AssetsPlugin::open(install));
	app.add_plugin(RendererPlugin::open(install));
	let runner = app.finish().expect("the plan holds");
	runner.order(stage).into_iter().map(str::to_owned).collect()
}

#[test]
fn extract_reads_the_request_then_the_area_then_the_facts_of_its_squares_then_the_sky_light() {
	assert_eq!(
		order_of(RenderStage::Extract),
		["read_request", "find_window_area", "read_square_facts", "work_out_sky_light"]
			.map(|name| format!("renderer::{name}"))
	);
}

#[test]
fn plan_chooses_the_cuts_lists_the_sprites_places_them_and_orders_them() {
	assert_eq!(
		order_of(RenderStage::Plan),
		[
			"select_cuts",
			"keep_cuts_in_reach",
			"find_visible_squares",
			"remember_seen_squares",
			"light_the_squares",
			"read_shadow_casters",
			"cast_vision_shadow",
			"find_kept_lists",
			"split_missing_lists",
			"load_missing_sprites",
			"model_missing_gates",
			"repaint_missing_west_doors",
			"find_missing_images",
			"keep_missing_lists",
			"choose_squares",
			"raw_square_lists",
			"load_sprites",
			"swing_doors",
			"model_gates",
			"repaint_west_doors",
			"cut_walls_down",
			"find_images",
			"assemble_square_lists",
			"count_squares",
			"place_window_sprites",
			"collect_character_models",
			"pose_characters",
			"place_body_footprint",
			"place_placeholder_character",
			"add_character_sprite",
			"order_sprites",
			"map_sprites",
		]
		.map(|name| format!("renderer::{name}"))
	);
}

#[test]
fn check_compares_with_the_canvas_and_canvas_packs_draws_and_publishes() {
	assert_eq!(
		order_of(RenderStage::Check),
		["compare_with_canvas", "canvas_is_exact"].map(|name| format!("renderer::{name}"))
	);
	assert_eq!(
		order_of(RenderStage::Canvas),
		[
			"choose_sprites_to_draw",
			"pack_atlas",
			"make_frame_draws",
			"attach_vision_shadow",
			"attach_weather",
			"make_frame_stats",
			"make_canvas",
			"draw_with_painter",
			"hold_canvas",
			"publish_scene_check",
			"publish_plan",
			"publish_picture",
		]
		.map(|name| format!("renderer::{name}"))
	);
}

#[test]
fn compose_has_no_system_in_the_shared_crate() {
	assert!(order_of(RenderStage::Compose).is_empty());
}
