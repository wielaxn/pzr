//! The renderer plugin: the resources and the systems of the five stages.

use std::path::{Path, PathBuf};

use pz_assets::{AssetsPlugin, TexturePacks};
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};

use crate::ecs::conditions::{
	asks_about_a_canvas, asks_whether_the_canvas_is_exact, draws_a_canvas, draws_sprites,
};
use crate::ecs::resources::atlas::CanvasAtlas;
use crate::ecs::resources::character_models::CharacterModels;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::gpu::Gpu;
use crate::ecs::resources::held::HeldSlot;
use crate::ecs::resources::item_models::ItemModelCache;
use crate::ecs::resources::output::PictureOutput;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::placeholder_pictures::PlaceholderPictures;
use crate::ecs::resources::played_body::PlayedBody;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::read_casters::ReadCasters;
use crate::ecs::resources::request::RenderRequest;
use crate::ecs::resources::snapshot::Snapshot;
use crate::ecs::resources::tree_fades::TreeFades;
use crate::ecs::stages::RenderStage;
use crate::ecs::systems::add_character_sprite::add_character_sprite;
use crate::ecs::systems::assemble_square_lists::assemble_square_lists;
use crate::ecs::systems::attach_vision_shadow::attach_vision_shadow;
use crate::ecs::systems::attach_weather::attach_weather;
use crate::ecs::systems::canvas_is_exact::canvas_is_exact;
use crate::ecs::systems::cast_vision_shadow::cast_vision_shadow;
use crate::ecs::systems::read_shadow_casters::read_shadow_casters;
use crate::ecs::systems::choose_sprites_to_draw::choose_sprites_to_draw;
use crate::ecs::systems::choose_squares::choose_squares;
use crate::ecs::systems::collect_character_models::collect_character_models;
use crate::ecs::systems::compare_with_canvas::compare_with_canvas;
use crate::ecs::systems::count_squares::count_squares;
use crate::ecs::systems::cut_walls_down::cut_walls_down;
use crate::ecs::systems::draw_with_painter::draw_with_painter;
use crate::ecs::systems::find_images::find_images;
use crate::ecs::systems::find_kept_lists::find_kept_lists;
use crate::ecs::systems::find_missing_images::find_missing_images;
use crate::ecs::systems::find_visible_squares::find_visible_squares;
use crate::ecs::systems::find_window_area::find_window_area;
use crate::ecs::systems::hold_canvas::hold_canvas;
use crate::ecs::systems::keep_cuts_in_reach::keep_cuts_in_reach;
use crate::ecs::systems::keep_missing_lists::keep_missing_lists;
use crate::ecs::systems::light_the_squares::light_the_squares;
use crate::ecs::systems::load_missing_sprites::load_missing_sprites;
use crate::ecs::systems::load_sprites::load_sprites;
use crate::ecs::systems::make_canvas::make_canvas;
use crate::ecs::systems::make_frame_draws::make_frame_draws;
use crate::ecs::systems::make_frame_stats::make_frame_stats;
use crate::ecs::systems::map_sprites::map_sprites;
use crate::ecs::systems::model_gates::model_gates;
use crate::ecs::systems::swing_doors::swing_doors;
use crate::ecs::systems::model_missing_gates::model_missing_gates;
use crate::ecs::systems::order_sprites::order_sprites;
use crate::ecs::systems::pack_atlas::pack_atlas;
use crate::ecs::systems::place_body_footprint::place_body_footprint;
use crate::ecs::systems::place_placeholder_character::place_placeholder_character;
use crate::ecs::systems::place_window_sprites::place_window_sprites;
use crate::ecs::systems::pose_characters::pose_characters;
use crate::ecs::systems::publish_picture::publish_picture;
use crate::ecs::systems::publish_plan::publish_plan;
use crate::ecs::systems::publish_scene_check::publish_scene_check;
use crate::ecs::systems::raw_square_lists::raw_square_lists;
use crate::ecs::systems::read_request::read_request;
use crate::ecs::systems::read_square_facts::read_square_facts;
use crate::ecs::systems::remember_seen_squares::remember_seen_squares;
use crate::ecs::systems::repaint_missing_west_doors::repaint_missing_west_doors;
use crate::ecs::systems::repaint_west_doors::repaint_west_doors;
use crate::ecs::systems::select_cuts::select_cuts;
use crate::ecs::systems::split_missing_lists::split_missing_lists;
use crate::ecs::systems::work_out_sky_light::work_out_sky_light;
use crate::frame::CanvasBudget;
use crate::sprites::SpriteLibrary;

/// Gives an app the renderer's resources and the systems that turn a request and a snapshot of the world into a picture.
///
/// The app is made for the scene thread and ticked once per picture asked for (ecs.md 12.10). The host adds the
/// [`AssetsPlugin`] first (the sprite packs are its resource), puts the request and the snapshot in, ticks, and takes the output.
pub struct RendererPlugin {
	install: PathBuf,
	budget: CanvasBudget,
}

impl RendererPlugin {
	/// The client-file tables are read from the install when the plugin is built; the sprite library is made from the packs of the assets plugin.
	pub fn open(install: &Path) -> RendererPlugin {
		RendererPlugin {
			install: install.to_owned(),
			budget: CanvasBudget::FULL,
		}
	}

	/// The side of the atlas that lasts from picture to picture.
	pub fn with_canvas_budget(
		self,
		budget: CanvasBudget,
	) -> RendererPlugin {
		RendererPlugin {
			budget,
			..self
		}
	}
}

impl Plugin for RendererPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![AssetsPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let packs =
			ctx.resources.read::<TexturePacks>().expect("the assets plugin is built first").clone();
		ctx.resources.insert(SpriteLibrary::with_packs(packs, &self.install));
		ctx.resources.insert(RenderContext::open(&self.install));
		ctx.resources.insert(CanvasAtlas::with_budget(self.budget));
		ctx.resources.insert(Snapshot::default());
		ctx.resources.insert(RenderRequest::default());
		ctx.resources.insert(PictureOutput::default());
		ctx.resources.insert(PhaseTimes::default());
		ctx.resources.insert(Gpu::default());
		ctx.resources.insert(HeldSlot::default());
		ctx.resources.insert(TreeFades::default());
		ctx.resources.insert(PlaceholderPictures::new());
		ctx.resources.insert(CharacterModels::at(self.install.clone()));
		ctx.resources.insert(PlayedBody::default());
		ctx.resources.insert(ItemModelCache::default());
		ctx.resources.insert(PlayerLight::default());
		ctx.resources.insert(ReadCasters::default());

		ctx.add_system(RenderStage::Extract, read_request);
		ctx.add_system(RenderStage::Extract, find_window_area);
		ctx.add_system(RenderStage::Extract, read_square_facts);
		ctx.add_system(RenderStage::Extract, work_out_sky_light);

		ctx.add_system(RenderStage::Plan, select_cuts);
		ctx.add_system(RenderStage::Plan, keep_cuts_in_reach);
		ctx.add_system(RenderStage::Plan, find_visible_squares);
		ctx.add_system(RenderStage::Plan, remember_seen_squares);
		ctx.add_system(RenderStage::Plan, light_the_squares);
		ctx.add_system(RenderStage::Plan, read_shadow_casters);
		ctx.add_system(RenderStage::Plan, cast_vision_shadow);
		ctx.add_system(RenderStage::Plan, find_kept_lists);
		ctx.add_system(RenderStage::Plan, split_missing_lists);
		ctx.add_system(RenderStage::Plan, load_missing_sprites);
		ctx.add_system(RenderStage::Plan, model_missing_gates);
		ctx.add_system(RenderStage::Plan, repaint_missing_west_doors);
		ctx.add_system(RenderStage::Plan, find_missing_images);
		ctx.add_system(RenderStage::Plan, keep_missing_lists);
		ctx.add_system(RenderStage::Plan, choose_squares);
		ctx.add_system(RenderStage::Plan, raw_square_lists);
		ctx.add_system(RenderStage::Plan, load_sprites);
		ctx.add_system(RenderStage::Plan, swing_doors);
		ctx.add_system(RenderStage::Plan, model_gates);
		ctx.add_system(RenderStage::Plan, repaint_west_doors);
		ctx.add_system(RenderStage::Plan, cut_walls_down);
		ctx.add_system(RenderStage::Plan, find_images);
		ctx.add_system(RenderStage::Plan, assemble_square_lists);
		ctx.add_system(RenderStage::Plan, count_squares);
		ctx.add_system(RenderStage::Plan, place_window_sprites);
		ctx.add_system(RenderStage::Plan, collect_character_models);
		ctx.add_system(RenderStage::Plan, pose_characters);
		ctx.add_system(RenderStage::Plan, place_body_footprint);
		ctx.add_system(RenderStage::Plan, place_placeholder_character);
		ctx.add_system(RenderStage::Plan, add_character_sprite);
		ctx.add_system(RenderStage::Plan, order_sprites);
		ctx.add_system(RenderStage::Plan, map_sprites);

		ctx.add_system(RenderStage::Check, compare_with_canvas).run_if(asks_about_a_canvas);
		ctx.add_system(RenderStage::Check, canvas_is_exact)
			.run_if(asks_whether_the_canvas_is_exact);

		// pzr:opt D007 the canvas steps are skipped when the picture draws nothing; every picture is byte for byte equal (render_scene, data_texturepacks)
		ctx.add_system(RenderStage::Canvas, choose_sprites_to_draw).run_if(draws_sprites);
		ctx.add_system(RenderStage::Canvas, pack_atlas).run_if(draws_sprites);
		ctx.add_system(RenderStage::Canvas, make_frame_draws).run_if(draws_sprites);
		ctx.add_system(RenderStage::Canvas, attach_vision_shadow)
			.run_if(draws_sprites)
			.after(make_frame_draws);
		ctx.add_system(RenderStage::Canvas, attach_weather).run_if(draws_sprites).after(attach_vision_shadow);
		ctx.add_system(RenderStage::Canvas, make_frame_stats).run_if(draws_sprites);
		ctx.add_system(RenderStage::Canvas, make_canvas).run_if(draws_a_canvas);
		ctx.add_system(RenderStage::Canvas, draw_with_painter).after(attach_vision_shadow).after(attach_weather);
		ctx.add_system(RenderStage::Canvas, hold_canvas);
		ctx.add_system(RenderStage::Canvas, publish_scene_check)
			.run_if(asks_whether_the_canvas_is_exact);
		ctx.add_system(RenderStage::Canvas, publish_plan);
		// the canvas is held and answered first: a view's passes may stand later in the stage than this system's registration
		ctx.add_system(RenderStage::Canvas, publish_picture).after(hold_canvas);
	}
}
