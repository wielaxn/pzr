//! The CPU half of a picture, shared by every view: the renderer's app on the scene thread, asked for one picture at a time.

use std::path::Path;
use std::sync::Arc;

use pz_assets::AssetsPlugin;
use pz_entities::{App, Plugin, Resources, Runner};

use super::description::area_camera;
use super::{RenderError, ViewDescription};
use crate::ecs::resources::atlas::CanvasAtlas;
use crate::ecs::resources::character_models::CharacterModels;
use crate::ecs::resources::context::RenderContext;
use crate::ecs::resources::gpu::{Gpu, PaintDevice};
use crate::ecs::resources::held::HeldSlot;
use crate::ecs::resources::played_body::PlayedBody;
use crate::ecs::resources::player_light::PlayerLight;
use crate::ecs::resources::read_casters::ReadCasters;
use crate::ecs::resources::tree_fades::TreeFades;
use crate::ecs::{
	PictureOutput, RenderRequest, RenderStage, RendererPlugin, SharedWorld, Snapshot,
};
use crate::frame::{
	CanvasBudget, CanvasChange, CutawayPlan, DepthReferences, Frame, FrameStats, MappedFrame,
	PictureMap, WorldRect,
};
use crate::gpu::GpuContext;
use crate::lighting::{LightRate, LiveClimate};
use crate::projection::Camera;
use crate::floor_items::FloorItem;
use pz_world::{ObjectHighlight, ObjectSwing};
use crate::rules::RenderRules;
use crate::scene::{ExtraTile, SceneObject, Shot};
use crate::sprites::SpriteLibrary;
use crate::types::body_to_draw::BodyToDraw;
use crate::types::canvas::{ExactPicture, HeldCanvas};
use crate::types::picture_request::{PictureKind, PictureRequest, SeenBefore};
use crate::types::picture_result::{PaintedCanvas, PictureResult};
use crate::types::vision_casters::VisionCasters;
use crate::view::WorldPainter;
use crate::world::trees::fade::TreeClock;
use crate::world::{ModelledSight, OpenDoors, RenderWorld, SightSource};

/// The renderer's app and the way a program asks it for a picture: put the request and the world in, tick once, take the result.
/// Holds what does not change from picture to picture: the client-file tables, the sprite library, the squares kept and the atlas.
pub struct FrameMaker {
	runner: Runner,
	/// What a harness adds to the pictures of views: the objects and tiles of a scene file's shot (see [`FrameMaker::set_scene_of_views`]).
	scene_of_views: Option<SceneOfViews>,
	/// The climate of the game being played, which its pictures are lit by (see [`FrameMaker::set_live_climate`]).
	live_climate: Option<LiveClimate>,
	/// The items lying on the squares of the game being played, which its pictures draw (see [`FrameMaker::set_floor_items`]).
	floor_items: Arc<Vec<FloorItem>>,
	/// The doors of the game being played that are swinging (see [`FrameMaker::set_object_swings`]).
	object_swings: Arc<Vec<ObjectSwing>>,
	/// The objects of the game being played that scripts hold highlighted (see [`FrameMaker::set_object_highlights`]).
	object_highlights: Arc<Vec<ObjectHighlight>>,
}

/// The objects and tiles a harness puts in the pictures of views.
struct SceneOfViews {
	objects: Vec<SceneObject>,
	tiles: Vec<ExtraTile>,
}

impl FrameMaker {
	/// Reads the tile tables and opens the sprite packs of an install. Canvases are drawn through a [`WorldPainter`] given with
	/// [`FrameMaker::give_gpu`].
	pub fn open(install: &Path) -> FrameMaker {
		let mut app = App::new(&RenderStage::ALL);
		app.add_plugin(AssetsPlugin::open(install));
		app.add_plugin(RendererPlugin::open(install));
		FrameMaker {
			runner: app.finish().expect("the renderer's systems form a valid plan"),
			scene_of_views: None,
			live_climate: None,
			floor_items: Arc::default(),
			object_swings: Arc::default(),
			object_highlights: Arc::default(),
		}
	}

	/// Like [`FrameMaker::open`], with the plugin of a view whose passes are systems of the canvas stage (it depends on
	/// [`RendererPlugin`]).
	pub fn open_with(
		install: &Path,
		view: impl Plugin,
	) -> FrameMaker {
		let mut app = App::new(&RenderStage::ALL);
		app.add_plugin(AssetsPlugin::open(install));
		app.add_plugin(RendererPlugin::open(install));
		app.add_plugin(view);
		FrameMaker {
			runner: app.finish().expect("the renderer's systems form a valid plan"),
			scene_of_views: None,
			live_climate: None,
			floor_items: Arc::default(),
			object_swings: Arc::default(),
			object_highlights: Arc::default(),
		}
	}

	/// The harness's hook: the pictures of views (the canvas path) also show the objects and tiles of `shot`, as the stock scene placed them, so a
	/// scene file's character can be drawn through the same systems as the client's. Not for a client.
	pub fn set_scene_of_views(
		&mut self,
		shot: Option<&Shot>,
	) {
		self.scene_of_views = shot.map(|shot| SceneOfViews {
			objects: shot.objects.clone(),
			tiles: shot.extra_tiles.clone(),
		});
	}

	/// The climate of the game being played: the pictures made from now on take their sky light from it, where without one they are lit as a clear
	/// noon. `None` puts that back. For a client that plays a game, not for a harness.
	pub fn set_live_climate(
		&mut self,
		climate: Option<LiveClimate>,
	) {
		self.live_climate = climate;
	}

	/// The items lying on the squares of the game being played: the pictures made from now on draw them on their squares, after what the square
	/// holds. For a client that plays a game, not for a harness (a scene file places its own).
	pub fn set_floor_items(
		&mut self,
		items: Arc<Vec<FloorItem>>,
	) {
		self.floor_items = items;
	}

	/// The doors and gates of the game being played that are in the middle of their swing: the pictures made from now on draw each from its model at the
	/// time of its clip. For a client that plays a game, not for a harness.
	pub fn set_object_swings(
		&mut self,
		swings: Arc<Vec<ObjectSwing>>,
	) {
		self.object_swings = swings;
	}

	/// The objects of the game being played that scripts hold highlighted: the pictures made from now on draw each tinted with its highlight colour. For a
	/// client that plays a game, not for a harness.
	pub fn set_object_highlights(
		&mut self,
		highlights: Arc<Vec<ObjectHighlight>>,
	) {
		self.object_highlights = highlights;
	}

	/// Problems met while opening the sprite packs.
	pub fn problems(&self) -> Vec<String> {
		let library = self
			.runner
			.resources
			.read::<SpriteLibrary>()
			.expect("the renderer plugin inserts the library");
		library.problems.clone()
	}

	/// Tells the renderer how the played character's body stands: its sex, its pose from the animation plugin and the angle it faces. Without a
	/// call the body is the male one in its bind pose facing the view's facing.
	pub fn set_played_body(
		&mut self,
		body: PlayedBody,
	) {
		self.runner
			.resources
			.write::<TreeFades>()
			.expect("the renderer plugin inserts the tree fades")
			.aiming = body.aiming;
		*self
			.runner
			.resources
			.write::<PlayedBody>()
			.expect("the renderer plugin inserts the played body") = body;
	}

	/// Whether the pictures leave the played character's 3D body out because the host draws it when it shows a picture. The host asks before the
	/// next picture is made; a picture made with the other answer holds the body or not accordingly.
	pub fn leave_body_to_the_host(
		&mut self,
		left: bool,
	) {
		self.runner
			.resources
			.write::<CharacterModels>()
			.expect("the renderer plugin inserts the character models")
			.left_to_the_host = left;
	}

	/// The body the last picture built (without a pose, at the place that picture put it): its meshes, skeleton and footprint, for the host that draws
	/// the body itself. `None` when the last picture drew no 3D body.
	pub fn body_template(&self) -> Option<BodyToDraw> {
		self.runner
			.resources
			.read::<CharacterModels>()
			.expect("the renderer plugin inserts the character models")
			.template
			.clone()
	}

	/// Gives the trees the clock of the frame about to be drawn (tree-fade.md TF8): the frame's number, which counts drawn frames, and the
	/// game's 30-frame multiplier. Without a call the pictures show the settled fade, as the harness needs.
	pub fn set_tree_clock(
		&mut self,
		frame: u64,
		multiplier: f32,
	) {
		let mut fades = self
			.runner
			.resources
			.write::<TreeFades>()
			.expect("the renderer plugin inserts the tree fades");
		fades.clock = Some(TreeClock {
			frame,
			multiplier,
		});
	}

	/// Whether a tree drawn in the frame last given to [`FrameMaker::set_tree_clock`] is still fading: the host should draw another frame
	/// even when nothing else changed.
	pub fn trees_are_fading(&self) -> bool {
		let fades = self
			.runner
			.resources
			.read::<TreeFades>()
			.expect("the renderer plugin inserts the tree fades");
		fades.clock.is_some_and(|clock| fades.states.any_fading_in(clock.frame))
	}

	/// The fade value of the most faded tree drawn in the frame last given to [`FrameMaker::set_tree_clock`], for a trace of the fade.
	pub fn tree_probe(&self) -> Option<f32> {
		let fades = self
			.runner
			.resources
			.read::<TreeFades>()
			.expect("the renderer plugin inserts the tree fades");
		fades.states.most_faded_in(fades.clock?.frame)
	}

	/// Whether the last picture left squares the player can see unmarked until one renewal of the light has passed: the host should draw the same
	/// camera again after that, even when nothing else changed.
	pub fn seen_squares_await_marking(&self) -> bool {
		self.runner
			.resources
			.read::<PlayerLight>()
			.expect("the renderer plugin inserts the player's light")
			.marking_waits
	}

	/// Tells the renderer how often the stock renews the light, the client option `lightFPS` (the engine keeps it between 1 and 120 a second): a
	/// picture made between two renewals reads the last grids (`lighting-grid.md` LG10).
	pub fn set_light_fps(
		&mut self,
		updates_per_second: u32,
	) {
		let mut light = self
			.runner
			.resources
			.write::<PlayerLight>()
			.expect("the renderer plugin inserts the player's light");
		light.rate = LightRate::new(updates_per_second);
		light.rate_is_given = true;
	}

	/// Tells the renderer how dark the vision polygon is, the client option `viewConeOpacity` (0 to 5 steps of black).
	pub fn set_view_cone_opacity(
		&mut self,
		steps: u32,
	) {
		self.runner
			.resources
			.write::<PlayerLight>()
			.expect("the renderer plugin inserts the player's light")
			.view_cone_opacity = steps as f32;
	}

	/// What blocks the character's sight around the picture last planned, for the host to cast the vision polygon of each pass from
	/// ([`polygon_for_view`](crate::lighting::vision_shadow::polygon_for_view)); `None` when that picture draws no polygon.
	pub fn vision_casters(&self) -> Option<Arc<VisionCasters>> {
		self.runner
			.resources
			.read::<ReadCasters>()
			.expect("the renderer plugin inserts the casters")
			.0
			.clone()
	}

	/// The rules the pictures are made under.
	pub fn rules(&self) -> RenderRules {
		self.runner
			.resources
			.read::<RenderContext>()
			.expect("the renderer plugin inserts the context")
			.rules
	}

	/// Which stock quirks the pictures reproduce (`RenderRules::default()` is the faithful profile).
	pub fn set_rules(
		&mut self,
		rules: RenderRules,
	) {
		self.runner
			.resources
			.write::<RenderContext>()
			.expect("the renderer plugin inserts the context")
			.rules = rules;
	}

	/// The frame of a description over a world, with every door closed as the map holds them. The cut-away facts of squares are kept
	/// from picture to picture, so a camera that pans reads only the squares that came into view.
	pub fn make(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
	) -> Result<(Frame, FrameStats), RenderError> {
		let request = kept_picture(view, view.projection_camera(), PictureKind::Frame);
		match self.picture(world, request) {
			PictureResult::Frame(made) => Ok(*made),
			other => Err(unexpected(other)),
		}
	}

	/// The sprites a picture of `view` would hold, placed and in order, without drawing anything: what a cached world picture is
	/// compared with to tell whether it can stand in for the picture of this camera.
	pub fn map_of(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
	) -> PictureMap {
		self.map(world, kept_picture(view, view.projection_camera(), PictureKind::Map))
	}

	/// The cut-away plan of the picture of `view`, with the squares and the sight kept from picture to picture as the window keeps them.
	pub fn plan_of(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
	) -> Arc<CutawayPlan> {
		self.plan(world, kept_picture(view, view.projection_camera(), PictureKind::Plan))
	}

	/// The same as [`FrameMaker::plan_of`] with nothing kept: every square is read and every line of sight worked out afresh.
	pub fn plan_of_from_scratch(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
	) -> Arc<CutawayPlan> {
		let mut request = kept_picture(view, view.projection_camera(), PictureKind::Plan);
		request.keeps_squares = false;
		self.plan(world, request)
	}

	/// The sprites a picture of `area` of the world (a rectangle of any size and place, the window's or a canvas's) would hold, as the
	/// player of `view` sees it. The sprites of a crop must not depend on `area`.
	pub fn map_of_area(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &SharedWorld,
	) -> PictureMap {
		self.map(world, kept_picture(view, area_camera(&area), PictureKind::Map))
	}

	/// The same as [`FrameMaker::map_of`] with nothing kept from earlier pictures: every square is read and every line of sight worked
	/// out afresh. The reference the kept squares and the on-demand sight are checked against.
	pub fn map_of_from_scratch(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
	) -> PictureMap {
		let mut request = kept_picture(view, view.projection_camera(), PictureKind::Map);
		request.keeps_squares = false;
		self.map(world, request)
	}

	/// A frame for a rectangle of the world picture larger than the view's window (the client's canvas), as seen by the player of
	/// `view`. The frame's sprites go in the persistent atlas, so frames must be drawn in the order they are made.
	pub fn make_canvas(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &SharedWorld,
		references: Option<DepthReferences>,
	) -> Result<MappedFrame, RenderError> {
		let request = kept_picture(
			view,
			area_camera(&area),
			PictureKind::Canvas {
				references,
				must_match: None,
			},
		);
		match self.picture(world, request) {
			PictureResult::Canvas(made) => Ok(*made),
			other => Err(unexpected(other)),
		}
	}

	/// How the canvas that holds `previous` (a rectangle of the world, `area`) becomes the picture of the player of `view`: which part
	/// changed and the sprites that meet it. The sprites go in the persistent atlas, so the redraw must be painted in the order it was made.
	pub fn change_canvas(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &SharedWorld,
		previous: &Arc<PictureMap>,
	) -> Result<CanvasChange, RenderError> {
		let request = kept_picture(
			view,
			area_camera(&area),
			PictureKind::Change {
				previous: previous.clone(),
				must_match: None,
			},
		);
		match self.picture(world, request) {
			PictureResult::Change(change) => Ok(change),
			other => Err(unexpected(other)),
		}
	}

	/// Gives the app the GPU: from then on the canvases it is asked for are drawn on it and held ([`FrameMaker::check_canvas`],
	/// [`FrameMaker::paint_canvas`], [`FrameMaker::repaint_canvas`]). The painter is for a view that draws through one; a view whose
	/// passes are systems of the app (opened with [`FrameMaker::open_with`]) gives none.
	pub fn give_gpu(
		&mut self,
		context: GpuContext,
		painter: Option<Arc<dyn WorldPainter>>,
	) {
		self.runner
			.resources
			.write::<Gpu>()
			.expect("the renderer plugin inserts the GPU slot")
			.device = Some(PaintDevice {
			context,
			painter,
		});
	}

	/// The app's resources: a view's plugin is given there what the program built elsewhere (the pipelines made on another thread
	/// while the world loads).
	pub fn resources(&self) -> &Resources {
		&self.runner.resources
	}

	/// The canvas the app holds, drawn last, with the map of its sprites.
	pub fn held_canvas(&self) -> Option<HeldCanvas> {
		self.runner
			.resources
			.read::<HeldSlot>()
			.expect("the renderer plugin inserts the held canvas")
			.held
			.clone()
	}

	/// The exact picture of the camera of `view` in its window, and whether the held canvas holds exactly its sprites there.
	pub fn check_canvas(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
	) -> Result<(Arc<ExactPicture>, bool), RenderError> {
		let kind = PictureKind::Scene {
			window: view.picture_area(),
		};
		match self.picture(world, kept_picture(view, view.projection_camera(), kind)) {
			PictureResult::Scene {
				exact,
				holds,
			} => Ok((exact, holds)),
			other => Err(unexpected(other)),
		}
	}

	/// Draws the held canvas again where the picture of `view` differs from it and holds the copy. `None` when that is not possible or
	/// does not give the exact picture of the window: the caller then paints a canvas whole.
	pub fn repaint_canvas(
		&mut self,
		view: &ViewDescription,
		world: &SharedWorld,
		exact: &Arc<ExactPicture>,
	) -> Option<PaintedCanvas> {
		let held = self.held_canvas()?;
		let kind = PictureKind::Change {
			previous: held.map,
			must_match: Some(exact.clone()),
		};
		match self.picture(world, kept_picture(view, area_camera(&held.canvas.area), kind)) {
			PictureResult::Painted(painted) => Some(*painted),
			PictureResult::Failed(_) => {
				self.restart_atlas();
				None
			}
			_ => None,
		}
	}

	/// Draws a canvas of `area` of the world on the GPU, holds it, and gives it the depth references of the exact picture. `None` when the
	/// canvas is larger than the window and its sprites in the window are not the exact picture's.
	pub fn paint_canvas(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &SharedWorld,
		exact: &Arc<ExactPicture>,
	) -> Result<Option<PaintedCanvas>, RenderError> {
		let kind = PictureKind::Canvas {
			references: Some(exact.map.references),
			must_match: (area != exact.window).then(|| exact.clone()),
		};
		match self.picture(world, kept_picture(view, area_camera(&area), kind)) {
			PictureResult::Painted(painted) => Ok(Some(*painted)),
			PictureResult::Disagrees => Ok(None),
			other => Err(unexpected(other)),
		}
	}

	/// Gives the persistent atlas the side `budget` allows. Before the first canvas: the atlas starts empty.
	pub fn set_canvas_budget(
		&mut self,
		budget: CanvasBudget,
	) {
		*self
			.runner
			.resources
			.write::<CanvasAtlas>()
			.expect("the renderer plugin inserts the atlas") = CanvasAtlas::with_budget(budget);
	}

	/// Forgets the places of the persistent atlas: for a frame made with [`FrameMaker::make_canvas`] that will not be drawn, whose new
	/// sprites would otherwise count as uploaded.
	pub fn restart_atlas(&mut self) {
		self.runner
			.resources
			.write::<CanvasAtlas>()
			.expect("the renderer plugin inserts the atlas")
			.0
			.start_over();
	}

	/// The frame of a scene file's shot: the harness path, with the doors a golden run had open and a sight source of its choice.
	/// Every square is read afresh, as the parity checks need.
	pub fn make_for_shot(
		&mut self,
		shot: &Shot,
		camera: &Camera,
		world: &SharedWorld,
		open_doors: &OpenDoors,
		sight: Arc<dyn SightSource + Send + Sync>,
	) -> Result<(Frame, FrameStats), RenderError> {
		self.make_for_shot_remembering(shot, camera, world, open_doors, sight, SeenBefore::Nothing)
	}

	/// Like [`FrameMaker::make_for_shot`] with the memory of the squares the player has seen chosen by the caller (a recorded game's listing).
	pub fn make_for_shot_remembering(
		&mut self,
		shot: &Shot,
		camera: &Camera,
		world: &SharedWorld,
		open_doors: &OpenDoors,
		sight: Arc<dyn SightSource + Send + Sync>,
		seen_before: SeenBefore,
	) -> Result<(Frame, FrameStats), RenderError> {
		let request = PictureRequest {
			shot: shot.clone(),
			camera: *camera,
			kind: PictureKind::Frame,
			keeps_squares: false,
			open_doors: Some(open_doors.clone()),
			floor_items: Arc::default(),
			object_swings: Arc::default(),
			object_highlights: Arc::default(),
			sight,
			seen_before,
		};
		match self.picture(world, request) {
			PictureResult::Frame(made) => Ok(*made),
			other => Err(unexpected(other)),
		}
	}

	/// Runs `read` on the world as the renderer reads it, with the doors of `open_doors` drawn open: for the squares file of the harness.
	pub fn with_render_world<R>(
		&self,
		world: &SharedWorld,
		open_doors: &OpenDoors,
		read: impl FnOnce(&RenderWorld<'_>) -> R,
	) -> R {
		let context = self
			.runner
			.resources
			.read::<RenderContext>()
			.expect("the renderer plugin inserts the context");
		let world =
			world.read().expect("the host does not change the world while a picture is made");
		read(&RenderWorld::new(&*world, &context.tables).with_open_doors(open_doors))
	}

	fn plan(
		&mut self,
		world: &SharedWorld,
		request: PictureRequest,
	) -> Arc<CutawayPlan> {
		match self.picture(world, request) {
			PictureResult::Plan(plan) => plan,
			other => panic!("{}", unexpected(other)),
		}
	}

	fn map(
		&mut self,
		world: &SharedWorld,
		request: PictureRequest,
	) -> PictureMap {
		match self.picture(world, request) {
			PictureResult::Map(map) => map,
			other => panic!("{}", unexpected(other)),
		}
	}

	/// Puts the request and the world in, ticks the renderer's app once and takes the picture it made.
	fn picture(
		&mut self,
		world: &SharedWorld,
		request: PictureRequest,
	) -> PictureResult {
		let mut request = request;
		request.floor_items = self.floor_items.clone();
		request.object_swings = self.object_swings.clone();
		request.object_highlights = self.object_highlights.clone();
		if let Some(scene) = &self.scene_of_views {
			request.shot.objects = scene.objects.clone();
			request.shot.extra_tiles = scene.tiles.clone();
		}
		if let Some(climate) =
			self.live_climate.filter(|_| self.rules().fixed_hour_hundredths.is_none())
		{
			climate.apply_to(&mut request.shot);
		}
		let resources = &self.runner.resources;
		*resources.write::<Snapshot>().expect("the renderer plugin inserts the snapshot") =
			Snapshot::of(world.clone());
		resources
			.write::<RenderRequest>()
			.expect("the renderer plugin inserts the request")
			.ask(request);
		self.runner.tick();
		let made = self
			.runner
			.resources
			.write::<PictureOutput>()
			.expect("the renderer plugin inserts the output")
			.take();
		made.expect("a picture asked for is made or fails with a message")
	}
}

/// A picture of a view, with the squares kept from picture to picture and the sight the vision rules give.
fn kept_picture(
	view: &ViewDescription,
	camera: Camera,
	kind: PictureKind,
) -> PictureRequest {
	PictureRequest {
		shot: Shot::for_view(view),
		camera,
		kind,
		keeps_squares: true,
		open_doors: None,
		floor_items: Arc::default(),
		object_swings: Arc::default(),
		object_highlights: Arc::default(),
		sight: Arc::new(ModelledSight),
		seen_before: SeenBefore::Remembered,
	}
}

fn unexpected(result: PictureResult) -> RenderError {
	match result {
		PictureResult::Failed(message) => RenderError(message),
		_ => RenderError("the renderer made another kind of picture than asked for".to_owned()),
	}
}
