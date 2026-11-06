//! The CPU half of a picture, shared by every view: the squares of a world, the tile tables of the install and the sprite images,
//! made into a [`Frame`].

use std::path::Path;

use pz_world::WorldView;

use super::description::area_camera;
use super::{RenderError, ViewDescription};
use crate::frame::{
	AtlasPacker, CanvasBudget, CanvasChange, CanvasSettings, DepthReferences, Frame, FrameStats,
	MappedFrame, PictureMap, WorldRect, build_frame, build_mapped_frame, change_mapped_frame,
	map_picture,
};
use crate::projection::Camera;
use crate::rules::RenderRules;
use crate::scene::Shot;
use crate::sprites::SpriteLibrary;
use crate::world::{
	ModelledSight, OpenDoors, RenderTables, RenderWorld, SightSource, SquareFactsCache,
};

/// Makes frames. Holds what does not change from picture to picture: the client-file tables, the sprite library and the rules.
pub struct FrameMaker {
	tables: RenderTables,
	library: SpriteLibrary,
	/// The cut-away facts of squares kept from picture to picture (used when no door is drawn open).
	facts: SquareFactsCache,
	/// The persistent atlas the client's frames put their sprites in.
	atlas: AtlasPacker,
	/// Which stock quirks the pictures reproduce (`RenderRules::default()` is the faithful profile).
	pub rules: RenderRules,
}

impl FrameMaker {
	/// Reads the tile tables and opens the sprite packs of an install.
	pub fn open(install: &Path) -> FrameMaker {
		FrameMaker {
			tables: RenderTables::open(install),
			library: SpriteLibrary::open(install),
			facts: SquareFactsCache::default(),
			atlas: AtlasPacker::new(CanvasBudget::FULL.atlas_side, CanvasBudget::FULL.atlas_side),
			rules: RenderRules::default(),
		}
	}

	/// Problems met while opening the sprite packs.
	pub fn problems(&self) -> &[String] {
		&self.library.problems
	}

	/// The frame of a description over a world, with every door closed as the map holds them. The cut-away facts of squares are kept
	/// from picture to picture, so a camera that pans reads only the squares that came into view.
	pub fn make(
		&mut self,
		view: &ViewDescription,
		world: &dyn WorldView,
	) -> Result<(Frame, FrameStats), RenderError> {
		let shot = Shot::for_view(view);
		let render_world = RenderWorld::new(world, &self.tables).with_facts_cache(&self.facts);
		build_frame(
			&shot,
			&view.projection_camera(),
			&render_world,
			&mut self.library,
			&ModelledSight,
			&self.rules,
		)
		.map_err(|e| RenderError(e.to_string()))
	}

	/// The sprites a picture of `view` would hold, placed and in order, without drawing anything: what a cached world picture is
	/// compared with to tell whether it can stand in for the picture of this camera.
	pub fn map_of(&mut self, view: &ViewDescription, world: &dyn WorldView) -> PictureMap {
		let shot = Shot::for_view(view);
		let render_world = RenderWorld::new(world, &self.tables).with_facts_cache(&self.facts);
		map_picture(
			&shot,
			&view.projection_camera(),
			&render_world,
			&mut self.library,
			&ModelledSight,
			&self.rules,
		)
	}

	/// The sprites a picture of `area` of the world (a rectangle of any size and place, the window's or a canvas's) would hold, as the
	/// player of `view` sees it. The sprites of a crop must not depend on `area`.
	pub fn map_of_area(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &dyn WorldView,
	) -> PictureMap {
		let shot = Shot::for_view(view);
		let render_world = RenderWorld::new(world, &self.tables).with_facts_cache(&self.facts);
		map_picture(
			&shot,
			&area_camera(&area),
			&render_world,
			&mut self.library,
			&ModelledSight,
			&self.rules,
		)
	}

	/// The same as [`FrameMaker::map_of`] with nothing kept from earlier pictures: every square is read and every line of sight worked
	/// out afresh. The reference the kept squares and the on-demand sight are checked against.
	pub fn map_of_from_scratch(
		&mut self,
		view: &ViewDescription,
		world: &dyn WorldView,
	) -> PictureMap {
		let shot = Shot::for_view(view);
		let render_world = RenderWorld::new(world, &self.tables);
		map_picture(
			&shot,
			&view.projection_camera(),
			&render_world,
			&mut self.library,
			&ModelledSight,
			&self.rules,
		)
	}

	/// A frame for a rectangle of the world picture larger than the view's window (the client's canvas), as seen by the player of
	/// `view`. The frame's sprites go in the persistent atlas, so frames must be drawn in the order they are made.
	pub fn make_canvas(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &dyn WorldView,
		references: Option<DepthReferences>,
	) -> Result<MappedFrame, RenderError> {
		let shot = Shot::for_view(view);
		let render_world = RenderWorld::new(world, &self.tables).with_facts_cache(&self.facts);
		build_mapped_frame(
			&shot,
			&area_camera(&area),
			&render_world,
			&mut self.library,
			&ModelledSight,
			&self.rules,
			CanvasSettings {
				atlas: &mut self.atlas,
				references,
			},
		)
		.map_err(|e| RenderError(e.to_string()))
	}

	/// How the canvas that holds `previous` (a rectangle of the world, `area`) becomes the picture of the player of `view`: which part
	/// changed and the sprites that meet it. The sprites go in the persistent atlas, so the redraw must be painted in the order it was made.
	pub fn change_canvas(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
		world: &dyn WorldView,
		previous: &PictureMap,
	) -> Result<CanvasChange, RenderError> {
		let shot = Shot::for_view(view);
		let render_world = RenderWorld::new(world, &self.tables).with_facts_cache(&self.facts);
		change_mapped_frame(
			&shot,
			&area_camera(&area),
			&render_world,
			&mut self.library,
			&ModelledSight,
			&self.rules,
			&mut self.atlas,
			previous,
		)
		.map_err(|e| RenderError(e.to_string()))
	}

	/// Gives the persistent atlas the side `budget` allows. Before the first canvas: the atlas starts empty.
	pub fn set_canvas_budget(&mut self, budget: CanvasBudget) {
		self.atlas = AtlasPacker::new(budget.atlas_side, budget.atlas_side);
	}

	/// Forgets the places of the persistent atlas: for a frame made with [`FrameMaker::make_canvas`] that will not be drawn, whose new
	/// sprites would otherwise count as uploaded.
	pub fn restart_atlas(&mut self) {
		self.atlas.start_over();
	}

	/// The frame of a scene file's shot: the harness path, with the doors a golden run had open and a sight source of its choice.
	/// Every square is read afresh, as the parity checks need.
	pub fn make_for_shot(
		&mut self,
		shot: &Shot,
		camera: &Camera,
		world: &dyn WorldView,
		open_doors: &OpenDoors,
		sight: &dyn SightSource,
	) -> Result<(Frame, FrameStats), RenderError> {
		let render_world = RenderWorld::new(world, &self.tables).with_open_doors(open_doors);
		build_frame(
			shot,
			camera,
			&render_world,
			&mut self.library,
			sight,
			&self.rules,
		)
		.map_err(|e| RenderError(e.to_string()))
	}

	/// The world as the renderer reads it, for the squares file of the harness.
	pub fn render_world<'a>(
		&'a self,
		world: &'a dyn WorldView,
		open_doors: &'a OpenDoors,
	) -> RenderWorld<'a> {
		RenderWorld::new(world, &self.tables).with_open_doors(open_doors)
	}
}
