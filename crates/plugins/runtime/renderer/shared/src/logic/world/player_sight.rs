//! What the player could see and can see over an area, worked out by `pz-vision` (spec `spec/render/vision.md` V5 to V7, V10 to V12,
//! V15 to V19, V35): the one implementation the cut-away flags, fog of war and the server share. The flags cover the player's level and the
//! level above and below him.
//!
//! The renderer's part is to describe the player (where, which way, the default stats of a scene without them) and to show the doors
//! a golden run had open, which the map does not hold. A world that keeps its squares between pictures (the window's) answers sight
//! square by square when the rules ask; any other world works out the flags of the whole area at once, as the harness listings need.

use std::ops::RangeInclusive;

use pz_vision::{
	ConeState, EdgeObjectKind, LazySight, LineOptions, LookDirection, SightBlock, SightField,
	SightSquare, SightSquares, ViewPoint, ViewShape, ViewerState, VisionTunables,
	could_see_field_on, near_circle_radius,
};
use pz_world::{Level, SquareArea, SquarePos};

use super::RenderWorld;
use super::cutaway::{LEVELS_SEEN_ACROSS, Place, Player, SightAnswers};
use super::cutaway_map::Area;
use super::sight_cache::{CachedSightBlock, CachedSightLevels};

/// The could-see and can-see flags of the squares of an area on the player's level and on the level above and below it.
pub struct PlayerSight {
	/// The flags of each level the sight covers, lowest first.
	levels: Vec<(Level, Flags)>,
}

enum Flags {
	/// Every square of the area, worked out at once.
	Everywhere(SightField),
	/// Each square when first asked.
	OnDemand(Box<LazySight<CachedSightLevels>>),
}

impl PlayerSight {
	/// Whether the player could see the square (false on a level his sight does not cover, and outside the area).
	pub fn could_see(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> bool {
		self.flags_on(z).is_some_and(|flags| match flags {
			Flags::Everywhere(field) => field.could_see(x, y),
			Flags::OnDemand(lazy) => lazy.could_see(x, y),
		})
	}

	/// Whether the player can see the square: he could, and it is inside his field of view.
	pub fn can_see(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> bool {
		self.flags_on(z).is_some_and(|flags| match flags {
			Flags::Everywhere(field) => field.can_see(x, y),
			Flags::OnDemand(lazy) => lazy.can_see(x, y),
		})
	}

	/// Whether the flags are worked out when asked, so that asking for a few squares is cheap.
	pub fn is_on_demand(&self) -> bool {
		self.levels.iter().all(|(_, flags)| matches!(flags, Flags::OnDemand(_)))
	}

	fn flags_on(
		&self,
		level: Level,
	) -> Option<&Flags> {
		self.levels.iter().find(|(covered, _)| *covered == level).map(|(_, flags)| flags)
	}
}

impl SightAnswers for PlayerSight {
	fn could_see(
		&self,
		(x, y, z): Place,
	) -> bool {
		PlayerSight::could_see(self, x, y, z)
	}

	fn can_see(
		&self,
		(x, y, z): Place,
	) -> bool {
		PlayerSight::can_see(self, x, y, z)
	}
}

/// The levels the player's sight covers: his own and the ones next to it.
fn levels_seen(level: Level) -> RangeInclusive<Level> {
	level - LEVELS_SEEN_ACROSS..=level + LEVELS_SEEN_ACROSS
}

/// The player's sight over the squares of `area` on his level and the levels next to it. The cone is the one a player settles to after a few hundred
/// updates with the default stats (a scene file gives no stats; the game's own cone starts narrow, V17).
pub fn player_sight(
	world: &RenderWorld<'_>,
	area: Area,
	player: &Player,
) -> PlayerSight {
	let sight_area = SquareArea::new(area.low, area.high);
	let tunables = VisionTunables::default();
	let (square, viewer, shape) = seen_from(player, &tunables);
	let covered = levels_seen(player.level);
	let flags_of_level = |squares: &dyn Fn(Level) -> Flags| {
		covered.clone().map(|level| (level, squares(level))).collect()
	};
	let levels = match world.facts_cache() {
		Some(cache) => {
			let squares = cache.sights.levels(world.view(), sight_area, covered.clone());
			flags_of_level(&|level| {
				Flags::OnDemand(Box::new(on_demand_flags(
					squares.clone(),
					square,
					sight_area,
					level,
					(&viewer, &shape, &tunables),
				)))
			})
		}
		None => {
			let mut block = SightBlock::read(world.view(), sight_area, covered.clone());
			open_the_doors_the_picture_shows(&mut block, world, sight_area, covered.clone());
			flags_of_level(&|level| {
				let mut field =
					could_see_field_on(&block, square, level, sight_area, LineOptions::default());
				field.apply_view(&viewer, &shape, &tunables.cone);
				Flags::Everywhere(field)
			})
		}
	};
	PlayerSight {
		levels,
	}
}

/// The square the player's flags are worked out from, the viewer there and the field of view: those of the view the flags were last worked out from when the
/// player has one (a played game: the renewal's place, look and cone value, VS1), else his own place and facing with the cone he settles to.
fn seen_from(
	player: &Player,
	tunables: &VisionTunables,
) -> (SquarePos, ViewerState, ViewShape) {
	let own = SquarePos::new(player.x.floor() as i32, player.y.floor() as i32, player.level);
	let mut viewer = viewer_of(player, own);
	if let Some(view) = player.flagged {
		let square = SquarePos::new(
			view.position.0.floor() as i32,
			view.position.1.floor() as i32,
			player.level,
		);
		viewer.position = ViewPoint {
			x: view.position.0,
			y: view.position.1,
		};
		viewer.look = LookDirection {
			x: view.axis.0,
			y: view.axis.1,
		};
		let shape = ViewShape {
			origin: viewer.position,
			axis: viewer.look,
			cone_degrees: view.cone_degrees,
			circle_radius: near_circle_radius(&viewer, &tunables.circle),
		};
		return (square, viewer, shape);
	}
	let mut cone = ConeState::default();
	cone.settle(&viewer, &tunables.cone);
	let shape = ViewShape::of(&viewer, &cone, tunables);
	(own, viewer, shape)
}

/// The flags of one level, worked out square by square when asked.
fn on_demand_flags(
	squares: CachedSightLevels,
	square: SquarePos,
	area: SquareArea,
	level: Level,
	(viewer, shape, tunables): (&ViewerState, &ViewShape, &VisionTunables),
) -> LazySight<CachedSightLevels> {
	LazySight::new(squares, square, area, LineOptions::default()).on_level(level).with_view(
		viewer,
		shape,
		&tunables.cone,
	)
}

/// The player's field of view as the vision polygon needs it: the direction he looks in and the smallest cosine of the angle from it inside the cone
/// (the cone a player settles to with the default stats, as the flags of `player_sight` use).
pub fn player_cone(player: &Player) -> ((f64, f64), f64) {
	let square = SquarePos::new(player.x.floor() as i32, player.y.floor() as i32, player.level);
	let viewer = viewer_of(player, square);
	let tunables = VisionTunables::default();
	let mut cone = ConeState::default();
	cone.settle(&viewer, &tunables.cone);
	let shape = ViewShape::of(&viewer, &cone, &tunables);
	let threshold = pz_vision::cone_cosine_threshold(shape.cone_degrees, &tunables.cone);
	((shape.axis.x, shape.axis.y), threshold)
}

/// The squares of one level of an area as the line rules read them, for the rules that follow the sight law (the flow of light follows it):
/// the squares kept from picture to picture when the world keeps them, else read afresh with the doors the picture shows open.
pub enum LevelSightSquares {
	Kept(CachedSightBlock),
	Read(SightBlock),
}

impl SightSquares for LevelSightSquares {
	fn square(
		&self,
		pos: SquarePos,
	) -> Option<&SightSquare> {
		match self {
			LevelSightSquares::Kept(block) => block.square(pos),
			LevelSightSquares::Read(block) => block.square(pos),
		}
	}
}

/// The sight squares of `area` on `level` of a picture's world.
pub fn level_sight_squares(
	world: &RenderWorld<'_>,
	area: SquareArea,
	level: Level,
) -> LevelSightSquares {
	match world.facts_cache() {
		Some(cache) => LevelSightSquares::Kept(cache.sights.block(world.view(), area, level)),
		None => {
			let mut block = SightBlock::read(world.view(), area, level..=level);
			open_the_doors_the_picture_shows(&mut block, world, area, level..=level);
			LevelSightSquares::Read(block)
		}
	}
}

/// The player of a picture as the vision rules see him: standing where the camera looks, facing as the scene says.
fn viewer_of(
	player: &Player,
	square: SquarePos,
) -> ViewerState {
	// The only local player.
	let mut viewer = ViewerState::on_foot(Default::default(), square);
	viewer.position.x = player.x;
	viewer.position.y = player.y;
	let (x, y) = player.facing.direction();
	viewer.look = LookDirection {
		x,
		y,
	};
	viewer
}

/// The map holds every door closed; a picture made over a golden run's door states draws some of them open, and sight goes through
/// an open door (V2, V10). The doors drawn open are opened for the line rules too.
fn open_the_doors_the_picture_shows(
	block: &mut SightBlock,
	world: &RenderWorld<'_>,
	area: SquareArea,
	levels: RangeInclusive<Level>,
) {
	for pos in world.open_door_places().filter(|pos| levels.contains(&pos.z)) {
		if !area.contains(pos.x, pos.y) || !world.shows_an_open_door(pos) {
			continue;
		}
		let Some(square) = block.square(pos) else {
			continue;
		};
		let mut square: SightSquare = square.clone();
		for object in &mut square.objects {
			if let EdgeObjectKind::Door {
				glass,
				..
			} = object.kind
			{
				object.kind = EdgeObjectKind::Door {
					open: true,
					glass,
				};
			}
		}
		block.insert(square);
	}
}
