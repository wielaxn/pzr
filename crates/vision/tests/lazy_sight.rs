//! The sight answered square by square gives, for every square asked, the flags the eager field holds (`could_see_field` and
//! `apply_view`): on thousands of random viewers in random built-up worlds, every square of the area, asked in a shuffled order.

use pz_core::LocalPlayerId;
use pz_vision::{
	ConeState, DiagonalTest, LazyBlock, LazySight, LineOptions, LookDirection, SightBlock,
	SightField, SightSquares, ViewShape, ViewerState, VisionTunables, could_see_field,
};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::{FlatWorld, ObjectKind, SquareArea, SquarePos};

const SIDE: i32 = 30;
const WORLDS: u64 = 12;
const VIEWERS_PER_WORLD: u64 = 40;

/// A small deterministic generator, so a failure names the world and the viewer that reproduce it.
struct Dice(u64);

impl Dice {
	fn next(&mut self) -> u64 {
		self.0 = self
			.0
			.wrapping_mul(6364136223846793005)
			.wrapping_add(1442695040888963407);
		self.0 >> 33
	}

	fn below(&mut self, limit: u64) -> u64 {
		self.next() % limit
	}

	fn chance(&mut self, percent: u64) -> bool {
		self.below(100) < percent
	}
}

fn catalog() -> pz_world::TileCatalog {
	flat_catalog(&[
		("grass", &[], &[]),
		("wall_n", &["collideN", "cutN"], &["WallN"]),
		("wall_w", &["collideW", "cutW"], &["WallW"]),
		("block", &["solid"], &[]),
		("glass", &["solid", "trans"], &[]),
		("door_n", &["doorN", "attachedN"], &[]),
		("door_w", &["doorW", "attachedW"], &[]),
		("door_open_n", &["doorN", "attachedN", "open"], &[]),
		("door_glass_w", &["doorW", "attachedW"], &["doorTrans"]),
		("window_n", &["windowN"], &["WindowN"]),
		("curtain_closed_n", &["attachedN"], &["IsClosedState"]),
		("curtain_closed_e", &["attachedE"], &["IsClosedState"]),
	])
}

fn objects_of_a_random_square(dice: &mut Dice) -> Vec<FlatObject> {
	let mut objects = vec![FlatObject::plain("grass")];
	let special = |sprite: &str, kind| FlatObject::of_kind(sprite, kind);
	if dice.chance(5) {
		objects.push(FlatObject::plain("wall_n"));
	}
	if dice.chance(5) {
		objects.push(FlatObject::plain("wall_w"));
	}
	if dice.chance(2) {
		objects.push(FlatObject::plain("block"));
	}
	if dice.chance(1) {
		objects.push(FlatObject::plain("glass"));
	}
	if dice.chance(4) {
		let door = ["door_n", "door_w", "door_open_n", "door_glass_w"][dice.below(4) as usize];
		objects.push(special(door, ObjectKind::Door));
	}
	if dice.chance(4) {
		objects.push(special("window_n", ObjectKind::Window));
	}
	if dice.chance(3) {
		let curtain = ["curtain_closed_n", "curtain_closed_e"][dice.below(2) as usize];
		objects.push(special(curtain, ObjectKind::Curtain));
	}
	objects
}

/// A built-up world: walls, doors, windows, curtains and blocks scattered over a field with a few squares missing.
fn random_world(seed: u64) -> FlatWorld {
	let mut dice = Dice(seed);
	let mut world = FlatWorld::new(catalog());
	for y in 0..SIDE {
		for x in 0..SIDE {
			if dice.chance(3) {
				continue;
			}
			world = world.with_square((x, y, 0), &objects_of_a_random_square(&mut dice));
		}
	}
	world
}

fn random_viewer(dice: &mut Dice) -> ViewerState {
	let at = SquarePos::new(
		dice.below(SIDE as u64) as i32,
		dice.below(SIDE as u64) as i32,
		0,
	);
	let mut viewer = ViewerState::on_foot(LocalPlayerId::FIRST, at);
	viewer.position.x = f64::from(at.x) + (dice.below(1000) as f64) / 1000.0;
	viewer.position.y = f64::from(at.y) + (dice.below(1000) as f64) / 1000.0;
	viewer.look = LookDirection::from_compass_degrees(dice.below(360) as f64);
	viewer
}

fn options_of(dice: &mut Dice) -> LineOptions {
	LineOptions {
		ignore_doors: dice.chance(25),
		diagonal: if dice.chance(25) {
			DiagonalTest::TargetSideOnly
		} else {
			DiagonalTest::BothSides
		},
	}
}

fn eager_field(
	block: &SightBlock,
	area: SquareArea,
	viewer: &ViewerState,
	shape: &ViewShape,
	tunables: &VisionTunables,
	options: LineOptions,
) -> SightField {
	let mut field = could_see_field(block, viewer.square(), area, options);
	field.apply_view(viewer, shape, &tunables.cone);
	field
}

/// Every square of the area and a little beyond it, in a shuffled order.
fn squares_to_ask(area: SquareArea, dice: &mut Dice) -> Vec<(i32, i32)> {
	let mut squares: Vec<(i32, i32)> = (area.low.1 - 2..area.high.1 + 2)
		.flat_map(|y| (area.low.0 - 2..area.high.0 + 2).map(move |x| (x, y)))
		.collect();
	for index in (1..squares.len()).rev() {
		squares.swap(index, dice.below(index as u64 + 1) as usize);
	}
	squares
}

/// How many squares were could-see, can-see and hidden among the asked squares of a comparison.
#[derive(Default)]
struct Tally {
	could_see: usize,
	can_see: usize,
	hidden: usize,
}

fn assert_same_flags<B: SightSquares>(
	lazy: &LazySight<B>,
	eager: &SightField,
	asks: &[(i32, i32)],
	context: &str,
	tally: &mut Tally,
) {
	for &(x, y) in asks {
		tally.could_see += usize::from(eager.could_see(x, y));
		tally.can_see += usize::from(eager.can_see(x, y));
		tally.hidden += usize::from(!eager.could_see(x, y));
		assert_eq!(
			lazy.could_see(x, y),
			eager.could_see(x, y),
			"could see ({x}, {y}): {context}"
		);
		assert_eq!(
			lazy.can_see(x, y),
			eager.can_see(x, y),
			"can see ({x}, {y}): {context}"
		);
	}
}

#[test]
fn every_square_asked_has_the_flags_of_the_eager_field_on_random_viewers_in_random_worlds() {
	let tunables = VisionTunables::default();
	let area = SquareArea::new((2, 3), (SIDE - 1, SIDE - 2));
	let (mut compared, mut tally) = (0, Tally::default());
	for world_seed in 0..WORLDS {
		let world = random_world(world_seed + 1);
		let block = SightBlock::read(&world, area, 0..=0);
		let mut dice = Dice(1000 + world_seed);
		for viewer_number in 0..VIEWERS_PER_WORLD {
			let viewer = random_viewer(&mut dice);
			let options = options_of(&mut dice);
			let mut cone = ConeState::default();
			cone.settle(&viewer, &tunables.cone);
			let shape = ViewShape::of(&viewer, &cone, &tunables);
			let eager = eager_field(&block, area, &viewer, &shape, &tunables, options);
			let asks = squares_to_ask(area, &mut dice);
			let context = format!(
				"world {world_seed}, viewer {viewer_number} at {:?}",
				viewer.square()
			);

			let over_block = LazySight::new(&block, viewer.square(), area, options).with_view(
				&viewer,
				&shape,
				&tunables.cone,
			);
			assert_same_flags(&over_block, &eager, &asks, &context, &mut tally);

			let lazy_block = LazyBlock::new(&world, area, 0..=0);
			let over_lazy_block = LazySight::new(&lazy_block, viewer.square(), area, options)
				.with_view(&viewer, &shape, &tunables.cone);
			assert_same_flags(&over_lazy_block, &eager, &asks, &context, &mut tally);
			compared += asks.len();
		}
	}
	assert!(compared > 100_000, "compared {compared} squares");
	// The worlds hide a good share of the squares and the cone shows only some of the rest: the comparison is not between empty flags.
	assert!(
		tally.hidden * 10 > compared
			&& tally.can_see * 10 > compared
			&& tally.could_see > tally.can_see,
		"compared {compared}: {} could see, {} can see, {} hidden",
		tally.could_see,
		tally.can_see,
		tally.hidden
	);
}

#[test]
fn a_viewer_without_a_field_of_view_has_could_see_flags_and_no_can_see_flags() {
	let area = SquareArea::new((0, 0), (SIDE, SIDE));
	let world = random_world(77);
	let block = SightBlock::read(&world, area, 0..=0);
	let viewer = SquarePos::new(15, 15, 0);
	let eager = could_see_field(&block, viewer, area, LineOptions::default());
	let lazy = LazySight::new(&block, viewer, area, LineOptions::default());
	for y in -1..=SIDE {
		for x in -1..=SIDE {
			assert_eq!(lazy.could_see(x, y), eager.could_see(x, y), "({x}, {y})");
			assert!(!lazy.can_see(x, y));
		}
	}
}

#[test]
fn the_squares_a_lazy_block_reads_are_the_squares_a_block_read_up_front_holds() {
	let area = SquareArea::new((4, 4), (SIDE - 3, SIDE - 3));
	let world = random_world(5);
	let block = SightBlock::read(&world, area, 0..=0);
	let lazy = LazyBlock::new(&world, area, 0..=0);
	for y in 0..SIDE + 2 {
		for x in 0..SIDE + 2 {
			let pos = SquarePos::new(x, y, 0);
			assert_eq!(lazy.square(pos), block.square(pos), "{pos:?}");
		}
	}
}
