//! The vanilla passes in the renderer's app: which systems the Canvas and Compose stages hold once the vanilla plugins are added, and in
//! which order.

use std::path::Path;

use pz_assets::AssetsPlugin;
use pz_entities::App;
use pz_render_shared::ecs::{ComposePlugin, RenderStage, RendererPlugin};
use pz_render_vanilla::{VanillaComposePlugin, VanillaScenePlugin};

fn scene_order(stage: RenderStage) -> Vec<String> {
	let install = Path::new("/nonexistent-install");
	let mut app = App::new(&RenderStage::ALL);
	app.add_plugin(AssetsPlugin::open(install));
	app.add_plugin(RendererPlugin::open(install));
	app.add_plugin(VanillaScenePlugin);
	let runner = app.finish().expect("the plan holds");
	runner.order(stage).into_iter().map(str::to_owned).collect()
}

#[test]
fn the_canvas_stage_makes_the_canvas_finds_its_depth_draws_it_and_holds_it() {
	let order = scene_order(RenderStage::Canvas);
	let position = |name: &str| {
		order
			.iter()
			.position(|system| system.ends_with(&format!("::{name}")))
			.unwrap_or_else(|| panic!("{name} is in the stage: {order:?}"))
	};
	eprintln!("{order:?}");
	assert!(position("make_canvas") < position("keep_canvas_depth"));
	assert!(position("keep_canvas_depth") < position("world_pass"));
	assert!(position("world_pass") < position("hold_canvas"));
	assert!(position("hold_canvas") < position("publish_picture"));
	assert!(!order.iter().any(|system| system.ends_with("::draw_with_painter")));
}

#[test]
fn the_compose_stage_holds_the_final_pass_and_not_the_painter_call() {
	let mut app = App::new(&[RenderStage::Compose]);
	app.add_plugin(ComposePlugin);
	app.add_plugin(VanillaComposePlugin);
	let runner = app.finish().expect("the plan holds");
	let order: Vec<&str> = runner.order(RenderStage::Compose);
	assert_eq!(order.len(), 1, "{order:?}");
	assert!(order[0].ends_with("::final_pass"), "{order:?}");
}
