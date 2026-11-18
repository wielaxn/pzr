//! How the objects of a square look on a picture with cut-away walls: the alpha the rules give them and the mask that cuts a wall
//! down (spec `spec/render/cutaway.md` C9 to C13).

use super::cutaway_plan::CutawayPlan;
use crate::sprites::{MaskBlock, MaskPart, MaskPick, MaskRow};
use crate::world::cutaway::mask_choice::{Neighbourhood, north_block, post_block, west_block};
use crate::world::cutaway::{BuildingRect, Place, Player};
use crate::world::{Edge, ObjectLook, ObjectRole, ObjectSprites, Opening};

/// C11: the target alpha of a cut door that can be seen, and of one that cannot.
const DOOR_ALPHA_SEEN: f32 = 0.4;
/// How strongly a garage door seen on a cut square covers what is behind it: two pictures of the door at the door's alpha, one over the other.
/// fitted: the door box of `r_cutstore_in_s` (RMSE 5.4 to 3.4) and of the gate scene `r_gate_map_10824_9409` (7.1 to 3.6) at the best of 0.55, 0.65, 0.75;
/// held out: the garage scenes of `gar-2` (door box of `r_gar_d_n1_lit` RMSE 10.2 to 2.7).
const GARAGE_DOOR_ALPHA_SEEN: f32 = 1.0 - (1.0 - DOOR_ALPHA_SEEN) * (1.0 - DOOR_ALPHA_SEEN);
const DOOR_ALPHA_UNSEEN: f32 = 0.0;
/// objects.md D9: how strongly an open door is drawn (measured 0.47 to 0.75, mean 0.59).
const OPEN_DOOR_ALPHA: f32 = 0.6;
/// C12: a cut window's target alpha runs from this near the player... to the lowest value 0.1 at 5 squares and more.
const WINDOW_ALPHA_LOWEST: f32 = 0.1;
const WINDOW_ALPHA_SPAN: f32 = 0.65;
const WINDOW_DISTANCE_SQUARED_LIMIT: f64 = 25.0;
/// C13: the target alpha of other objects on a cut square that the player can see, and cannot.
const OTHER_ALPHA_SEEN: f32 = 0.25;
const OTHER_ALPHA_UNSEEN: f32 = 0.0;
/// C18: the outline of the hole of a cut wall piece that the player can see into is drawn at most this strongly: a door's always, a
/// window's when the window itself is nearly see-through (the outline takes what the window leaves, twice over).
const OUTLINE_ALPHA_MOST: f32 = 0.35;
const OUTLINE_ALPHA_WINDOW_SLOPE: f32 = 2.0;
/// CO-L5: the alpha of a roof piece that overhangs beside a collapsed building (the same for the roof edges of the older rule below), and
/// how far round its rectangle the pieces of the tile-type rule reach.
const ROOF_OVERHANG_ALPHA: f32 = 0.05;
const ROOF_OVERHANG_REACH: i32 = 1;
/// The roof edges of the older rule (profile `clean`): the gutter and eave sprites of the `roofs_accents_` sheets, on any level, this far
/// round the rectangle of a collapsed building.
const COLLAPSE_REACH: i32 = 2;
const ROOF_EDGE_SHEET_PREFIX: &str = "roofs_accents_";
/// The frame columns the two mask blocks cover (C9): a corner piece is cut by the west block on its left part and the north block on its
/// right part.
const FRAME_WIDTH: i32 = 128;
const CORNER_SPLIT_COLUMN: i32 = 63;

/// The squares whose look reads the cut flags of a square, as offsets from it. Every object reads the flags of its own square; a corner post
/// also those of the squares west and north of it (C21), and a curtain those of its window's square, east or south of it (C23). The mask
/// blocks read neighbours' flags only to shape a wall that is itself cut. So a flag changes the look of its own square, of the squares east
/// and south of it (their posts) and of the squares west and north of it (their curtains).
pub(super) const FLAG_READERS: [(i32, i32); 5] = [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)];

/// The look of one object on a square.
pub fn look_of(
	object: &ObjectSprites,
	square_objects: &[ObjectSprites],
	place: Place,
	plan: &CutawayPlan,
	player: &Player,
) -> ObjectLook {
	let flags = plan.flags.of(place.0, place.1, place.2);
	// pzr:quirk Q226 faithful.render.cutout.roofs overhanging roof pieces of the tile types B, M and T beside a collapsed building fade to 0.05 on the camera's level
	if plan.roof_overhangs_by_tile_type
		&& object.roof_overhang
		&& roof_overhang_fades_at(place, plan)
	{
		return ObjectLook {
			alpha: ROOF_OVERHANG_ALPHA,
			cut: None,
			outline: None,
		};
	}
	match object.role {
		ObjectRole::Wall {
			north,
			west,
			drawn_whole,
			opening,
		} => {
			if drawn_whole {
				return ObjectLook::plain();
			}
			let hole = opening.filter(|_| is_first_opening_of_its_edge(object, square_objects));
			if let Some(ghost) = garage_door_ghost(hole, north, west, flags, place, plan) {
				return ghost;
			}
			let walls = WallToCut {
				north,
				west,
				hole,
				flags,
				place,
			};
			cut_look(wall_parts(&walls, plan, square_objects, player))
		}
		ObjectRole::CornerPost if post_is_cut(place, flags, plan) => {
			let near = neighbourhood(plan, place.2);
			let block = post_block(&near, (place.0, place.1));
			cut_look(Some(vec![(Some(MaskPick::plain(block)), (0, FRAME_WIDTH))]))
		}
		ObjectRole::Door(edge) if flags & edge_bit(edge) != 0 => ObjectLook {
			alpha: door_alpha(edge, place, plan),
			cut: None,
			outline: None,
		},
		ObjectRole::OpenGarageDoor {
			edge,
			opening,
		} if flags & edge_bit(edge) != 0 => open_garage_door_look(edge, opening, place, plan),
		ObjectRole::Door(edge) if object.door_open => ObjectLook {
			alpha: open_door_alpha(edge, place, plan),
			cut: None,
			outline: None,
		},
		ObjectRole::Window(edge) if flags & edge_bit(edge) != 0 => ObjectLook {
			alpha: window_alpha(place, player),
			cut: None,
			outline: None,
		},
		ObjectRole::Curtain {
			edge,
			window_square,
		} => ObjectLook {
			alpha: curtain_alpha(edge, window_square, place, plan, player),
			cut: None,
			outline: None,
		},
		ObjectRole::Other
			if !plan.roof_overhangs_by_tile_type
				&& is_roof_edge_of_a_collapsed_building(object, place, plan) =>
		{
			ObjectLook {
				alpha: ROOF_OVERHANG_ALPHA,
				cut: None,
				outline: None,
			}
		}
		ObjectRole::Other => ObjectLook {
			alpha: other_alpha(place, flags, plan, player),
			cut: None,
			outline: None,
		},
		_ => ObjectLook::plain(),
	}
}

/// C11, C17: a garage door on a cut square that the player could see into is not cut down to a band: it is drawn whole at the alpha of a
/// cut door, with the outline of its doorway drawn over it (the mask row of the garage doors, at the alpha of a door's outline, C18), and nothing of
/// the wall's band remains under it. Unseen, it is cut like any wall (the band and its posts).
// pzr:dev D574 a seen garage door is drawn whole at an alpha fitted to the stock's pictures (its own rule is not known) with the outline of its doorway over it at full strength
fn garage_door_ghost(
	hole: Option<Opening>,
	north: bool,
	west: bool,
	flags: u8,
	place: Place,
	plan: &CutawayPlan,
) -> Option<ObjectLook> {
	let door = hole.filter(|opening| opening.is_garage_door())?;
	let edge = if north {
		Edge::North
	} else {
		Edge::West
	};
	let on_a_cut_edge = (north && flags & edge_bit(Edge::North) != 0)
		|| (west && flags & edge_bit(Edge::West) != 0);
	(on_a_cut_edge && could_see_through(edge, place, plan)).then(|| ObjectLook {
		alpha: GARAGE_DOOR_ALPHA_SEEN,
		cut: None,
		outline: Some(garage_door_outline(door, north)),
	})
}

/// A leaf of a garage door that stands open on a cut square, seen: a ghost at the alpha of a shut garage door's ghost with the outline of its doorway over it;
/// unseen it fades away like a cut door. Measured on the open door of garage A (`r_gar_a_d0`, `_lit_d0`, `_n_d0`: the door box 20.9, 22.3, 14.6 before, 17.6, 18.9,
/// 14.6 after, RMSE percent), where the stock draws the frame of the open door as a ghost; a ghost at a cut door's 0.4 was further off (18.9, 20.3, 16.6).
// pzr:dev D574 an open garage door's leaf on a cut square is a ghost at the shut garage door's alpha with the outline of its doorway over it (fitted to the stock's pictures, not a known rule)
fn open_garage_door_look(
	edge: Edge,
	opening: Opening,
	place: Place,
	plan: &CutawayPlan,
) -> ObjectLook {
	let seen = could_see_through(edge, place, plan);
	let outline = seen.then(|| garage_door_outline(opening, edge == Edge::North));
	ObjectLook {
		alpha: if seen {
			GARAGE_DOOR_ALPHA_SEEN
		} else {
			DOOR_ALPHA_UNSEEN
		},
		cut: None,
		outline,
	}
}

/// The outline of a garage door's doorway over one piece of it: the block of its position, from the mask's garage door row, at an outline's alpha.
fn garage_door_outline(
	door: Opening,
	north: bool,
) -> Vec<MaskPart> {
	vec![(
		Some(MaskPick::around_a_hole(
			garage_door_block(door, north),
			MaskRow::GarageDoor,
			OUTLINE_ALPHA_MOST,
		)),
		(0, FRAME_WIDTH),
	)]
}

/// The block of the garage door row of the mask picture that outlines one piece of a door.
fn garage_door_block(
	door: Opening,
	north: bool,
) -> MaskBlock {
	match (door, north) {
		(Opening::GarageDoorMiddle, true) => MaskBlock::GarageNorthMiddle,
		(Opening::GarageDoorRight, true) => MaskBlock::GarageNorthRight,
		(_, true) => MaskBlock::GarageNorthLeft,
		(Opening::GarageDoorMiddle, false) => MaskBlock::GarageWestMiddle,
		(Opening::GarageDoorRight, false) => MaskBlock::GarageWestRight,
		(_, false) => MaskBlock::GarageWestLeft,
	}
}

/// C17: only the first piece of a square with a hole in it gets the mask rows of the hole; a second one is cut like any wall.
fn is_first_opening_of_its_edge(
	object: &ObjectSprites,
	square_objects: &[ObjectSprites],
) -> bool {
	square_objects
		.iter()
		.find(|o| {
			matches!(
				o.role,
				ObjectRole::Wall {
					opening: Some(_),
					..
				}
			)
		})
		.is_some_and(|first| std::ptr::eq(first, object))
}

/// C21: a corner post is cut where a cut wall ends at it: the west neighbour's north wall is cut, the north neighbour's west wall is
/// cut, or its own square has its west wall cut.
fn post_is_cut(
	place: Place,
	own_flags: u8,
	plan: &CutawayPlan,
) -> bool {
	let west_neighbour = plan.flags.of(place.0 - 1, place.1, place.2);
	let north_neighbour = plan.flags.of(place.0, place.1 - 1, place.2);
	west_neighbour & edge_bit(Edge::North) != 0
		|| north_neighbour & edge_bit(Edge::West) != 0
		|| own_flags & edge_bit(Edge::West) != 0
}

/// The older rule: a roof edge of a collapsed building, the gutter and eave sprites along its walls.
fn is_roof_edge_of_a_collapsed_building(
	object: &ObjectSprites,
	place: Place,
	plan: &CutawayPlan,
) -> bool {
	is_roof_edge_sprite(&object.shown) && in_roof_edge_reach(place, &plan.collapsed)
}

/// Whether a sprite is a gutter or an eave of the roof-edge sheets.
pub(super) fn is_roof_edge_sprite(sprite_name: &str) -> bool {
	sprite_name.starts_with(ROOF_EDGE_SHEET_PREFIX)
}

/// The older rule: whether a square lies within [`COLLAPSE_REACH`] squares of a collapsed building's rectangle.
pub(super) fn in_roof_edge_reach(
	place: Place,
	collapsed: &[BuildingRect],
) -> bool {
	collapsed.iter().any(|&(x, y, w, h)| {
		(x - COLLAPSE_REACH..x + w + COLLAPSE_REACH).contains(&place.0)
			&& (y - COLLAPSE_REACH..y + h + COLLAPSE_REACH).contains(&place.1)
	})
}

/// Whether the squares' roof pieces can fade on this square under the rule the plan holds: the kept list of a square the rule reaches is
/// made again for the picture.
pub(super) fn roof_pieces_fade_at(
	place: Place,
	plan: &CutawayPlan,
) -> bool {
	if plan.roof_overhangs_by_tile_type {
		roof_overhang_fades_at(place, plan)
	} else {
		in_roof_edge_reach(place, &plan.collapsed)
	}
}

/// CO-L5: whether the roof pieces that overhang fade on this square: it is on the camera's level, belongs to no building, and lies inside
/// the rectangle of a collapsed building grown by [`ROOF_OVERHANG_REACH`] squares on every side. No other level, and no square of a
/// building (a roof room's own roof), fades.
pub(super) fn roof_overhang_fades_at(
	place: Place,
	plan: &CutawayPlan,
) -> bool {
	place.2 == plan.level
		&& plan.squares.building_of(place.0, place.1, place.2).is_none()
		&& in_overhang_reach(place, &plan.collapsed)
}

fn in_overhang_reach(
	place: Place,
	collapsed: &[BuildingRect],
) -> bool {
	collapsed.iter().any(|&(x, y, w, h)| {
		(x - ROOF_OVERHANG_REACH..x + w + ROOF_OVERHANG_REACH).contains(&place.0)
			&& (y - ROOF_OVERHANG_REACH..y + h + ROOF_OVERHANG_REACH).contains(&place.1)
	})
}

fn cut_look(cut: Option<Vec<MaskPart>>) -> ObjectLook {
	ObjectLook {
		alpha: 1.0,
		cut,
		outline: None,
	}
}

fn neighbourhood(
	plan: &CutawayPlan,
	level: i32,
) -> Neighbourhood<'_> {
	Neighbourhood {
		map: &plan.squares,
		flags: &plan.flags,
		level,
	}
}

fn edge_bit(edge: Edge) -> u8 {
	match edge {
		Edge::North => 1,
		Edge::West => 2,
	}
}

/// A wall piece on a square, with what decides how it is cut.
struct WallToCut {
	north: bool,
	west: bool,
	/// The hole of a window or a door the piece gets the special mask rows for (C17).
	hole: Option<Opening>,
	flags: u8,
	place: Place,
}

/// C9, C17: the mask parts of a wall piece: a north piece with its north wall cut, a west piece with its west wall cut, a corner piece each
/// half by its own wall.
fn wall_parts(
	wall: &WallToCut,
	plan: &CutawayPlan,
	square_objects: &[ObjectSprites],
	player: &Player,
) -> Option<Vec<MaskPart>> {
	let near = neighbourhood(plan, wall.place.2);
	let at = (wall.place.0, wall.place.1);
	let north_cut = wall.north && wall.flags & edge_bit(Edge::North) != 0;
	let west_cut = wall.west && wall.flags & edge_bit(Edge::West) != 0;
	let pick = |block: MaskBlock, edge: Edge| {
		pick_around_a_hole(block, edge, wall, plan, square_objects, player)
	};
	match (wall.north, wall.west) {
		(true, true) => {
			if !north_cut && !west_cut {
				return None;
			}
			let left = west_cut.then(|| MaskPick::plain(west_block(&near, at)));
			let right = north_cut.then(|| MaskPick::plain(north_block(&near, at)));
			Some(vec![
				(left, (0, CORNER_SPLIT_COLUMN)),
				(right, (CORNER_SPLIT_COLUMN, FRAME_WIDTH)),
			])
		}
		(true, false) if north_cut => {
			Some(vec![(Some(pick(north_block(&near, at), Edge::North)), (0, FRAME_WIDTH))])
		}
		(false, true) if west_cut => {
			Some(vec![(Some(pick(west_block(&near, at), Edge::West)), (0, FRAME_WIDTH))])
		}
		_ => None,
	}
}

/// C17: a piece with a hole in it, while the player could see the hole (the piece's square or the square beyond it could be seen), takes its
/// mask from the row of the hole, with the outline of the hole drawn at the alpha of C18. Otherwise the ordinary band.
fn pick_around_a_hole(
	block: MaskBlock,
	edge: Edge,
	wall: &WallToCut,
	plan: &CutawayPlan,
	square_objects: &[ObjectSprites],
	player: &Player,
) -> MaskPick {
	let Some(hole) = wall.hole else {
		return MaskPick::plain(block);
	};
	if !could_see_through(edge, wall.place, plan) {
		return MaskPick::plain(block);
	}
	let Some(row) = mask_row_of(hole) else {
		return MaskPick::plain(block);
	};
	let outline_alpha = if hole.is_window() {
		window_outline_alpha(edge, wall.place, square_objects, player)
	} else {
		OUTLINE_ALPHA_MOST
	};
	MaskPick::around_a_hole(block, row, outline_alpha)
}

/// The row of the mask file for a hole; a garage door has none here (it is drawn whole when seen, with its outline over it, see [`garage_door_ghost`]).
fn mask_row_of(hole: Opening) -> Option<MaskRow> {
	Some(match hole {
		Opening::Window => MaskRow::Window,
		Opening::DoubleWindowLeft => MaskRow::DoubleWindowLeft,
		Opening::DoubleWindowRight => MaskRow::DoubleWindowRight,
		Opening::Door => MaskRow::Door,
		Opening::DoubleDoorLeft => MaskRow::DoubleDoorLeft,
		Opening::DoubleDoorRight => MaskRow::DoubleDoorRight,
		Opening::GarageDoorLeft | Opening::GarageDoorMiddle | Opening::GarageDoorRight => {
			return None;
		}
	})
}

/// C18: the outline of a window's hole is drawn with what the window itself leaves: `1 - 2 t` for the window's alpha `t`, between 0 and
/// 0.35; a piece with no window object on its square is drawn at 0.35.
fn window_outline_alpha(
	edge: Edge,
	place: Place,
	square_objects: &[ObjectSprites],
	player: &Player,
) -> f32 {
	let has_window = square_objects.iter().any(|o| o.role == ObjectRole::Window(edge));
	if !has_window {
		return OUTLINE_ALPHA_MOST;
	}
	let window = window_alpha(place, player);
	(1.0 - OUTLINE_ALPHA_WINDOW_SLOPE * window).clamp(0.0, OUTLINE_ALPHA_MOST)
}

/// C11, C18: the square or the square beyond its wall could be seen by the player.
fn could_see_through(
	edge: Edge,
	place: Place,
	plan: &CutawayPlan,
) -> bool {
	let beyond = match edge {
		Edge::North => (place.0, place.1 - 1, place.2),
		Edge::West => (place.0 - 1, place.1, place.2),
	};
	let could_see = |at: Place| plan.squares.could_see(at.0, at.1, at.2);
	could_see(place) || could_see(beyond)
}

/// C11: 0.4 when the square or the square beyond its wall could be seen, else 0.
fn door_alpha(
	edge: Edge,
	place: Place,
	plan: &CutawayPlan,
) -> f32 {
	if could_see_through(edge, place, plan) {
		DOOR_ALPHA_SEEN
	} else {
		DOOR_ALPHA_UNSEEN
	}
}

/// objects.md D9, C11: an open door that is not cut is drawn at about 0.6 while the player can see its square (or the one beyond its wall),
/// and whole when he cannot.
fn open_door_alpha(
	edge: Edge,
	place: Place,
	plan: &CutawayPlan,
) -> f32 {
	if could_see_through(edge, place, plan) {
		OPEN_DOOR_ALPHA
	} else {
		1.0
	}
}

/// C12: from 0.75 beside the window to 0.1 five squares away.
fn window_alpha(
	place: Place,
	player: &Player,
) -> f32 {
	let (dx, dy) = (f64::from(place.0) + 0.5 - player.x, f64::from(place.1) + 0.5 - player.y);
	let nearness = 1.0
		- (dx * dx + dy * dy).min(WINDOW_DISTANCE_SQUARED_LIMIT) / WINDOW_DISTANCE_SQUARED_LIMIT;
	(WINDOW_ALPHA_LOWEST + WINDOW_ALPHA_SPAN * nearness as f32).max(WINDOW_ALPHA_LOWEST)
}

/// C13, C24b: an object that is none of wall, door or window, on a square whose wall is cut, outside the player's room (room identity: a
/// player outside every room shares that no-room with the objects that stand in none).
fn other_alpha(
	place: Place,
	flags: u8,
	plan: &CutawayPlan,
	player: &Player,
) -> f32 {
	let Some(square) = plan.squares.get(place.0, place.1, place.2) else {
		return 1.0;
	};
	let walls = square.walls;
	let cut_matches = match (walls.north_wall_like, walls.west_wall_like) {
		(true, true) => flags != 0,
		(true, false) => flags & edge_bit(Edge::North) != 0,
		(false, true) => flags & edge_bit(Edge::West) != 0,
		(false, false) => false,
	};
	let players_room =
		plan.squares.room_of(player.square().0, player.square().1, player.square().2);
	if !cut_matches || square.room == players_room {
		return 1.0;
	}
	if plan.squares.can_see(place.0, place.1, place.2) {
		OTHER_ALPHA_SEEN
	} else {
		OTHER_ALPHA_UNSEEN
	}
}

/// C23: a curtain takes the alpha of the window it hangs over (on its own square, or on the square east or south of it) while that window's
/// wall is cut; otherwise it fades like any other object (C13).
fn curtain_alpha(
	edge: Edge,
	window_square: (i32, i32),
	place: Place,
	plan: &CutawayPlan,
	player: &Player,
) -> f32 {
	let window_at = (place.0 + window_square.0, place.1 + window_square.1, place.2);
	let window_flags = plan.flags.of(window_at.0, window_at.1, window_at.2);
	if window_flags & edge_bit(edge) != 0 {
		return window_alpha(window_at, player);
	}
	let own_flags = plan.flags.of(place.0, place.1, place.2);
	other_alpha(place, own_flags, plan, player)
}

#[cfg(test)]
mod tests {
	use std::sync::Arc;

	use super::*;
	use crate::scene::Facing;
	use crate::world::DrawPass;
	use crate::world::cutaway::{CutFlags, SquareFacts, SquareMap, WallPieces};

	const GARAGE_SQUARE: Place = (10, 10, 0);
	const NORTH_CUT: u8 = 1;

	fn garage_door() -> ObjectSprites {
		ObjectSprites {
			shown: "walls_garage_01_4".to_owned(),
			attached: Vec::new(),
			lamp_overlay: None,
			lift_units: 0,
			kind: None,
			pass: DrawPass::Ordinary,
			role: ObjectRole::Wall {
				north: true,
				west: false,
				drawn_whole: false,
				opening: Some(Opening::GarageDoorMiddle),
			},
			is_tree: false,
			near_fade: false,
			grid_offset: None,
			door_open: false,
			roof_overhang: false,
			ambient_lit: false,
			source_index: None,
		}
	}

	/// A row of north garage door squares on y = 10 whose north wall is cut; the player could see the squares (`seen`) or not.
	fn plan_with_cut_garage_door(seen: bool) -> CutawayPlan {
		let facts = SquareFacts {
			object_count: 1,
			walls: WallPieces {
				north_wall_like: true,
				..WallPieces::default()
			},
			..SquareFacts::default()
		};
		let mut map = SquareMap::new();
		let mut flags = CutFlags::default();
		for x in 9..12 {
			map.insert_with_sight((x, 10, 0), facts.clone(), (seen, seen));
			map.insert_with_sight((x, 9, 0), SquareFacts::default(), (seen, seen));
			flags.add((x, 10, 0), NORTH_CUT);
		}
		CutawayPlan {
			flags,
			squares: Arc::new(map),
			..CutawayPlan::default()
		}
	}

	fn player() -> Player {
		Player {
			x: 10.5,
			y: 14.5,
			level: 0,
			facing: Facing::North,
			flagged: None,
		}
	}

	fn look(plan: &CutawayPlan) -> ObjectLook {
		let door = garage_door();
		look_of(&door, std::slice::from_ref(&door), GARAGE_SQUARE, plan, &player())
	}

	// spec: cutaway.md C11, C17 (garage doors)
	#[test]
	fn a_seen_garage_door_on_a_cut_square_is_drawn_whole_with_the_outline_of_its_doorway_over_it() {
		let look = look(&plan_with_cut_garage_door(true));
		assert_eq!(look.alpha, GARAGE_DOOR_ALPHA_SEEN);
		assert!(look.alpha > DOOR_ALPHA_SEEN, "two pictures of the door cover more than one");
		assert!(look.cut.is_none(), "no band under the ghost of the door");
		let outline = look.outline.expect("the outline of the doorway");
		let (pick, columns) = &outline[0];
		let pick = pick.expect("a mask");
		assert_eq!(pick.row, MaskRow::GarageDoor);
		assert_eq!(pick.block, MaskBlock::GarageNorthMiddle, "the middle piece of a door in a north wall");
		assert_eq!(pick.outline_alpha, OUTLINE_ALPHA_MOST);
		assert_eq!(*columns, (0, FRAME_WIDTH));
	}

	#[test]
	fn the_pieces_of_a_garage_door_take_their_outline_blocks_by_position_and_wall() {
		assert_eq!(garage_door_block(Opening::GarageDoorLeft, true), MaskBlock::GarageNorthLeft);
		assert_eq!(garage_door_block(Opening::GarageDoorRight, true), MaskBlock::GarageNorthRight);
		assert_eq!(garage_door_block(Opening::GarageDoorLeft, false), MaskBlock::GarageWestLeft);
		assert_eq!(garage_door_block(Opening::GarageDoorMiddle, false), MaskBlock::GarageWestMiddle);
		assert_eq!(garage_door_block(Opening::GarageDoorRight, false), MaskBlock::GarageWestRight);
	}

	#[test]
	fn an_unseen_garage_door_on_a_cut_square_is_cut_to_the_band_like_any_wall() {
		let look = look(&plan_with_cut_garage_door(false));
		assert_eq!(look.alpha, 1.0);
		assert!(look.cut.is_some());
	}

	#[test]
	fn a_garage_door_on_a_square_that_is_not_cut_stays_whole() {
		let mut plan = plan_with_cut_garage_door(true);
		plan.flags = CutFlags::default();
		let look = look(&plan);
		assert_eq!(look.alpha, 1.0);
		assert!(look.cut.is_none());
	}

	fn open_garage_leaf() -> ObjectSprites {
		ObjectSprites {
			shown: "walls_garage_01_12".to_owned(),
			role: ObjectRole::OpenGarageDoor {
				edge: Edge::North,
				opening: Opening::GarageDoorMiddle,
			},
			..garage_door()
		}
	}

	fn open_leaf_look(plan: &CutawayPlan) -> ObjectLook {
		let leaf = open_garage_leaf();
		look_of(&leaf, std::slice::from_ref(&leaf), GARAGE_SQUARE, plan, &player())
	}

	// spec: cutaway.md Terms, C8 d (the open leaves of a garage door are cut with their row); the stock's open frame is a ghost (`r_gar_a_d0`)
	#[test]
	fn an_open_garage_door_leaf_on_a_cut_square_that_the_player_could_see_through_is_a_ghost_with_the_outline_of_its_doorway() {
		let look = open_leaf_look(&plan_with_cut_garage_door(true));
		assert_eq!(look.alpha, GARAGE_DOOR_ALPHA_SEEN);
		assert!(look.cut.is_none(), "the open frame is no wall piece: no band");
		let (pick, _) = &look.outline.expect("the outline of the doorway")[0];
		assert_eq!(pick.expect("a mask").block, MaskBlock::GarageNorthMiddle);
	}

	#[test]
	fn an_open_garage_door_leaf_on_a_cut_square_that_the_player_could_not_see_through_fades_away_and_a_whole_one_stays() {
		let unseen = open_leaf_look(&plan_with_cut_garage_door(false));
		assert_eq!(unseen.alpha, DOOR_ALPHA_UNSEEN);
		assert!(unseen.outline.is_none());
		let mut plan = plan_with_cut_garage_door(true);
		plan.flags = CutFlags::default();
		assert_eq!(open_leaf_look(&plan).alpha, 1.0, "a leaf on a square that is not cut stays whole");
	}
}
