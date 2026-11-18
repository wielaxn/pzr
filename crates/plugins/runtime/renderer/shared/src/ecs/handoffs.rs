//! The values the systems of one picture hand to each other (ecs.md 17.2). Each is made by one system and read by the systems after it;
//! none survives the picture.

use std::collections::BTreeSet;
use std::sync::Mutex;

use pz_entities::Handoff;

use crate::frame::{
	AtlasPacking, CutawayPlan, DrawOrder, Entry, Frame, FrameStats, LevelTiles, MissingShapes,
	PictureMap, PlacedSprite, PlainGrid, PlainWanted, RawSquare, SquareList, WorldRect,
};
use crate::types::body_to_draw::BodyToDraw;
use crate::types::canvas::CanvasJob;
use crate::types::picture_setup::PictureSetup;
use crate::types::posed_body::PosedBody;
use crate::view::RenderError;
use crate::world::Area;
use crate::world::SquareSprites;
use crate::world::cutaway::{CutSelection, Place, SquareMap};
use std::sync::Arc;

macro_rules! value_handoff {
	($(#[$doc:meta])* $name:ident, $item:ty) => {
		$(#[$doc])*
		#[derive(Default)]
		pub struct $name(pub Option<$item>);

		impl Handoff for $name {
			fn clear(&mut self) {
				self.0 = None;
			}
		}

		impl $name {
			/// The value; a system reads it only after the system that makes it has run.
			pub fn value(&self) -> &$item {
				self.0.as_ref().expect("the system that makes this value has run")
			}
		}
	};
}

macro_rules! list_handoff {
	($(#[$doc:meta])* $name:ident, $item:ty) => {
		$(#[$doc])*
		#[derive(Default)]
		pub struct $name(pub Vec<$item>);

		impl Handoff for $name {
			fn clear(&mut self) {
				self.0.clear();
			}
		}
	};
}

/// A value that is moved on exactly once, by the one system that finishes the picture. It sits in a cell because a handoff is shared with
/// readers (the scheduler has no take-mode input yet, ecs.md 17.2).
macro_rules! moved_handoff {
	($(#[$doc:meta])* $name:ident, $item:ty) => {
		$(#[$doc])*
		#[derive(Default)]
		pub struct $name(pub Mutex<Option<$item>>);

		impl Handoff for $name {
			fn clear(&mut self) {
				*self.0.get_mut().expect("nothing else holds the cell") = None;
			}
		}

		impl $name {
			/// Moves the value out. Panics when the system that makes it has not run or the value was taken already.
			pub fn take(&self) -> $item {
				self.0.lock().expect("one system takes it").take().expect("the value is made once and taken once")
			}

			/// Puts the value in.
			pub fn put(
				&self,
				value: $item,
			) {
				*self.0.lock().expect("one system makes it") = Some(value);
			}

			/// Reads the value. Panics when the system that makes it has not run.
			pub fn with<R>(
				&self,
				read: impl FnOnce(&$item) -> R,
			) -> R {
				let guard = self.0.lock().expect("one system at a time reads it");
				read(guard.as_ref().expect("the system that makes this value has run"))
			}

			/// Whether the value has been made and not yet taken.
			pub fn is_made(&self) -> bool {
				self.0.lock().expect("one system at a time").is_some()
			}
		}
	};
}

value_handoff!(
	/// The window, the camera of the world picture and the player.
	Setup,
	PictureSetup
);

value_handoff!(
	/// The sky of the picture: the light of an open square and the grey of the sprites that force the ambient (`lighting-sky.md`).
	SkyLight,
	crate::lighting::sky::SkyColours
);

value_handoff!(
	/// The rectangle of squares that can show in the window.
	WindowArea,
	Area
);

value_handoff!(
	/// What the cut-away rules need to know of each square in reach.
	SquareFacts,
	Arc<SquareMap>
);

value_handoff!(
	/// The cut flags and the collapsed buildings the rules chose, before the chunks outside the window are left out.
	ChosenCuts,
	CutSelection
);

value_handoff!(
	/// The cut-away walls of the picture, shared with the run's statistics.
	Cutaway,
	Arc<CutawayPlan>
);

value_handoff!(
	/// What each sprite of the picture is multiplied by: the light grids of its levels (`lighting-grid.md`, `lighting-draw.md`).
	PictureLights,
	std::sync::Arc<crate::lighting::SquareLights>
);

value_handoff!(
	/// The vision polygon of the picture, when it is drawn (`vision-darkening.md` VD7).
	VisionShadowMade,
	std::sync::Arc<crate::lighting::vision_shadow::VisionShadow>
);

list_handoff!(
	/// The squares of each level the picture draws, those in the window that the level plan and the collapsed buildings do not hide.
	VisibleTiles,
	LevelTiles
);

/// The kept plain lists of every level of the picture; none when the world keeps nothing or the scene adds tiles of its own.
#[derive(Default)]
pub struct KeptGrids(pub Option<Vec<PlainGrid>>);

impl Handoff for KeptGrids {
	fn clear(&mut self) {
		self.0 = None;
	}
}

moved_handoff!(
	/// The kept plain list of every square of the window, and the chunk levels whose lists are not kept yet; none is made when the world keeps
	/// no lists.
	WantedLists,
	PlainWanted
);

moved_handoff!(
	/// What each square of the picture is made of, in drawing order: its kept plain list, or the contents a list is made from.
	SquareEntries,
	Vec<(DrawOrder, Place, Entry)>
);

moved_handoff!(
	/// The sprites of the squares that are made for this picture, by name, in drawing order.
	RawSquares,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw lists of the made squares once the images of their sprites are loaded.
	SquaresLoaded,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw lists of the made squares once the doors and gates in the middle of a swing show their model at the time of the clip.
	DoorsSwung,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw lists of the made squares once the gates the stock draws from a model show the model's picture.
	GatesModelled,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw lists of the made squares once the plain closed west doors are repainted from their skin.
	DoorsRepainted,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw lists of the made squares once the cut walls are replaced by their cut-down versions.
	WallsCut,
	Vec<RawSquare>
);

moved_handoff!(
	/// The made lists with their images found, in the same order.
	FinishedSquares,
	Vec<SquareSprites>
);

moved_handoff!(
	/// The grids of the plain lists and the shape of each chunk level that was not kept, while the raw lists of those chunks are finished.
	MissingChunks,
	MissingShapes
);

moved_handoff!(
	/// The raw plain lists of the chunk levels that were not kept, in the order of their chunks.
	MissingRaws,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw plain lists of the missing chunks once the images of their sprites are loaded.
	MissingLoaded,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw plain lists of the missing chunks once the gates the stock draws from a model show the model's picture.
	MissingGatesModelled,
	Vec<RawSquare>
);

moved_handoff!(
	/// The raw plain lists of the missing chunks once the plain closed west doors are repainted from their skin.
	MissingDoorsRepainted,
	Vec<RawSquare>
);

moved_handoff!(
	/// The plain lists of the missing chunks with their images found, in the order of their chunks.
	MissingFinished,
	Vec<SquareSprites>
);

list_handoff!(
	/// The sprites of every square the picture draws, in drawing order.
	SquareLists,
	SquareList
);

moved_handoff!(
	/// The sprites of the squares placed in the window, in square order, before the character's sprite joins them.
	TileSprites,
	PlacedSprites
);

/// The placeholder character's sprite, when the picture draws one.
#[derive(Default)]
pub struct PlaceholderCharacter(pub Option<PlacedSprite>);

impl Handoff for PlaceholderCharacter {
	fn clear(&mut self) {
		self.0 = None;
	}
}

list_handoff!(
	/// The bodies of 3D character models the picture draws, with the place of their feet; empty when the picture draws none (the rule is off, no
	/// character is played, or the model cannot be read).
	CharacterBodies,
	BodyToDraw
);

list_handoff!(
	/// The bodies once they have their pose: what the 3D pass of the view draws after the world pass.
	PosedBodies,
	PosedBody
);

/// The invisible sprite that stands for the 3D body in the picture's map, when the picture draws a body.
#[derive(Default)]
pub struct BodyFootprintSprite(pub Option<PlacedSprite>);

impl Handoff for BodyFootprintSprite {
	fn clear(&mut self) {
		self.0 = None;
	}
}

/// The sprites placed in the window, in square order, and the names of the sprites that have no image. The character's sprite, when there
/// is one, is the last.
#[derive(Default)]
pub struct PlacedSprites {
	pub sprites: Vec<PlacedSprite>,
	pub missing: BTreeSet<String>,
}

impl Handoff for PlacedSprites {
	fn clear(&mut self) {
		self.sprites.clear();
		self.missing.clear();
	}
}

list_handoff!(
	/// The places in [`PlacedSprites`] of the sprites, in drawing order.
	SpriteOrder,
	usize
);

/// What was counted of the squares, for the run's manifest.
#[derive(Default)]
pub struct PictureFacts {
	pub squares: usize,
	pub objects_drawn: usize,
}

impl Handoff for PictureFacts {
	fn clear(&mut self) {
		*self = PictureFacts::default();
	}
}

moved_handoff!(
	/// The sprites of the picture as they lie in the world: what a picture of this camera would hold. Readers borrow it with `with`; the
	/// system that publishes the picture moves it out.
	SpriteMap,
	PictureMap
);

/// What the canvas needs to be drawn again.
#[derive(Default, Clone, PartialEq)]
pub enum Verdict {
	/// No canvas was asked about: the whole picture is drawn.
	#[default]
	DrawEverything,
	/// The canvas already holds the picture.
	Unchanged,
	/// Draw the sprites that meet this part of the world.
	Redraw(WorldRect),
	/// The picture cannot be had by redrawing a part: draw it whole.
	DrawWhole,
	/// The canvas would not agree with the exact picture of the window: it is not drawn.
	Disagrees,
}

/// The canvas's verdict on the picture.
#[derive(Default)]
pub struct CanvasVerdict(pub Verdict);

impl Handoff for CanvasVerdict {
	fn clear(&mut self) {
		self.0 = Verdict::DrawEverything;
	}
}

list_handoff!(
	/// The places in [`PlacedSprites`] of the sprites to draw, in drawing order: all of them, or those that meet the part of the canvas that changed.
	SpritesToDraw,
	usize
);

moved_handoff!(
	/// The sprites' places in the atlas, and the atlas or the part of it that is new.
	AtlasPlaced,
	AtlasPacking
);

moved_handoff!(
	/// The draws of the picture.
	DrawnFrame,
	Frame
);

value_handoff!(
	/// What building the frame found, for the run's manifest.
	Stats,
	FrameStats
);

/// Whether the held canvas holds exactly the sprites of the picture of the window's camera.
#[derive(Default)]
pub struct SceneVerdict(pub bool);

impl Handoff for SceneVerdict {
	fn clear(&mut self) {
		self.0 = false;
	}
}

moved_handoff!(
	/// The texture of the canvas the picture is drawn into, and what the world pass does to it. Readers borrow it with `with`; the system
	/// that holds the canvas moves it out.
	CanvasToDraw,
	CanvasJob
);

value_handoff!(
	/// How drawing the canvas went.
	CanvasDrawn,
	Result<(), RenderError>
);
