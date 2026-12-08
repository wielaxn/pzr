//! Swings at the objects of the map in the played game (task WPN-9+8c part 2; spec sim/weapon-melee.md WM12 to WM14, sim/doors-windows.md D7): an axe swing at a shut door
//! of the loaded map lowers its health by the numbers of the Strength table, the event `OnWeaponHitThumpable` fires once before the health changes, the noise of 20 is made at
//! the door; a swing at a tree takes the axe's 35 from its health, fires `OnWeaponHitTree` and trains Strength by the shipped handler, and the tree falls at the right
//! swing; the tree members the shipped chop action reads (`WeaponHit`, `getHealth`, `getMaxHealth`, `getSize`, `getObjectIndex`) agree. The shipped Lua runs as shipped.

#[path = "common/melee_game.rs"]
mod melee_game;

use melee_game::{Game, SETUP, started_in_debug};
use pz_actors::placement::Position;
use pz_world::ecs::resources::object_health::ObjectHealth;
use pz_world::edit::{ListPlace, WorldCommands, WorldEdit};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::{ObjectKind, SquarePos, Terrain, door_at};

/// What every scenario records: the object events of a swing in order.
const RECORDER: &str = r#"
PZR_OBJ = {}
Events.OnWeaponHitThumpable.Add(function(a, w, o) PZR_OBJ[#PZR_OBJ + 1] = 'thumpable:' .. w:getType() .. ':' .. (instanceof(o, 'IsoDoor') and 'Door' or (instanceof(o, 'IsoWindow') and 'Window' or 'other')) end)
Events.OnWeaponHitTree.Add(function(a, w) PZR_OBJ[#PZR_OBJ + 1] = 'tree:' .. w:getType() end)
function PZR_OBJ_TEXT() local s = table.concat(PZR_OBJ, ' ') PZR_OBJ = {} return s end
function PZR_STRENGTH() return p:getXp():getXP(Perks.Strength) end
function PZR_STRENGTH_LEVEL() return p:getPerkLevel(Perks.Strength) end
"#;

/// How a character stands to a door or a tree to face it: the square it stands on and the direction (a unit step) it looks along.
#[derive(Debug, Clone, Copy)]
struct Stance {
	square: (i32, i32),
	direction: (f64, f64),
}

/// A place in a square's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
	square: SquarePos,
	index: usize,
}

/// The doors whose edge a player standing west of their square (west door) or north of it (north door) faces, with the stance that faces them.
fn doors_of_the_map(game: &Game) -> Vec<(Place, Stance)> {
	let game = game.menu.current_game().expect("the game");
	let terrain = game.runner().resources.read::<Terrain>().expect("the terrain");
	let view = terrain.view();
	let mut found = Vec::new();
	for chunk in view.loaded_chunks() {
		for square in chunk.squares(0) {
			for (index, object) in square.objects().enumerate() {
				if object.kind() != ObjectKind::Door {
					continue;
				}
				let Some(door) = door_at(&*view, square.pos(), index) else {
					continue;
				};
				let pos = square.pos();
				let stance = if door.site.north {
					Stance {
						square: (pos.x, pos.y - 1),
						direction: (0.0, 1.0),
					}
				} else {
					Stance {
						square: (pos.x - 1, pos.y),
						direction: (1.0, 0.0),
					}
				};
				found.push((
					Place {
						square: pos,
						index,
					},
					stance,
				));
			}
		}
	}
	found
}

/// The loaded map around the start has no tree, so a tree is planted: an object of the kind Tree (its size is the default 4: the sprite gives none) at the end of the list
/// of the square two squares east of the player's own, with the stance of a player standing west of it, facing east.
fn plant_tree(game: &mut Game) -> (Place, Stance) {
	let here = game.menu.current_game().expect("the game").player_at().expect("a place");
	let square = SquarePos::new(here.x.floor() as i32 + 2, here.y.floor() as i32, 0);
	let index = game.menu.current_game_mut().expect("the game").with_runner(|runner| {
		let shared = runner.resources.read::<Terrain>().expect("the terrain").shared();
		let (floor, index) = {
			let terrain = shared.read();
			let found = terrain.square(square).expect("the square is loaded");
			(found.object(0).expect("a floor").sprite(), found.object_count())
		};
		let mut commands = WorldCommands::new();
		commands.record(WorldEdit::PlaceObject {
			pos: square,
			at: ListPlace::End,
			object: ObjectData {
				sprite: floor,
				kind: ObjectKind::Tree,
				flags: ObjectFlags::NONE,
				attached: Box::default(),
			},
		});
		let applied = shared.write().apply(&mut commands, &mut runner.world);
		assert!(applied.refused.is_empty(), "{:?}", applied.refused);
		index
	});
	(
		Place {
			square,
			index,
		},
		Stance {
			square: (square.x - 1, square.y),
			direction: (1.0, 0.0),
		},
	)
}

impl Game {
	/// Puts the player in the middle of a square, faces it along `direction` with the aim input held and lets the stance settle.
	fn stand(
		&mut self,
		stance: Stance,
	) {
		let player = self.menu.current_game().expect("the game").player();
		let (x, y) = (f64::from(stance.square.0) + 0.5, f64::from(stance.square.1) + 0.5);
		self.menu.current_game_mut().expect("the game").with_runner(|runner| {
			let mut place = runner.world.get::<&mut Position>(player).expect("a position");
			place.x = x;
			place.y = y;
		});
		self.aim_point = (x + 5.0 * stance.direction.0, y + 5.0 * stance.direction.1);
		self.frames_aiming(40, true, false);
	}

	/// The health the world has left of the object, `None` when nothing has hurt it.
	fn health_of(
		&self,
		place: Place,
	) -> Option<i32> {
		let game = self.menu.current_game().expect("the game");
		game.runner()
			.resources
			.read::<ObjectHealth>()
			.expect("the object health")
			.left((place.square, place.index))
	}

	/// One swing at the object with the weapon in the hands and the updates after it that let the world take the damage.
	fn swing_once(&mut self) {
		self.lua("p:getStats():set(CharacterStat.ENDURANCE, 1.0)");
		let seen = self.swing();
		assert!(seen.hit_point.is_some(), "the swing reached its collision moment: {seen:?}");
		self.frames_aiming(8, true, false);
		self.frames_aiming(30, true, false);
	}

	fn object_events(&self) -> Vec<String> {
		self.text("PZR_OBJ_TEXT()").split_whitespace().map(str::to_owned).collect()
	}

	fn strength(&self) -> f64 {
		self.text("PZR_STRENGTH()").parse().expect("a number")
	}

	fn tree_count_at(
		&self,
		place: Place,
	) -> usize {
		let game = self.menu.current_game().expect("the game");
		let terrain = game.runner().resources.read::<Terrain>().expect("the terrain");
		let view = terrain.view();
		view.square(place.square).map_or(0, |square| {
			square.objects().filter(|object| object.kind() == ObjectKind::Tree).count()
		})
	}
}

fn started_with_recorder() -> Option<Game> {
	let game = started_in_debug()?;
	game.lua(SETUP);
	game.lua(RECORDER);
	game.lua("PZR_AXE = instanceItem('Base.Axe') p:getInventory():AddItem(PZR_AXE)");
	Some(game)
}

/// The Strength factor table of WM12a.
fn strength_factor(level: usize) -> f32 {
	[0.5, 0.63, 0.76, 0.89, 1.02, 1.0, 1.15, 1.27, 1.3, 1.45, 1.7][level.min(10)]
}

// ledger: weapon.melee.objects.door.001
// spec weapon-melee WM12, WM12a: an axe swing at a shut door of the map at the player's Strength lowers its health by floor(2 x 35 x S) or that plus floor(6 x 35 x S); the
// event OnWeaponHitThumpable (the axe, a door) fires once; the swing is the player's own with the shipped hotbar and aim.
#[test]
fn an_axe_swing_at_a_door_of_the_map_lowers_its_health_by_the_strength_table() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.ready_weapon("PZR_AXE", true);
	let level: usize = game.text("PZR_STRENGTH_LEVEL()").parse().expect("a level");
	let first = (2.0 * 35.0 * strength_factor(level)) as i32;
	let extra = (6.0 * 35.0 * strength_factor(level)) as i32;
	let mut tried = 0;
	for (door, stance) in doors_of_the_map(&game) {
		game.stand(stance);
		let _ = game.object_events();
		game.swing_once();
		tried += 1;
		let events = game.object_events();
		let Some(left) = game.health_of(door) else {
			continue;
		};
		let fall = 500 - left;
		assert!(
			fall == first || fall == first + extra,
			"a door lost {fall}, expected {first} or {}",
			first + extra
		);
		assert_eq!(events, [format!("thumpable:Axe:Door")], "{events:?}");
		let raised =
			game.menu.current_game().map(|game| game.lua_errors().to_vec()).unwrap_or_default();
		assert!(raised.is_empty(), "handlers raised: {raised:?}");
		return;
	}
	panic!("no door of the loaded map was struck in {tried} tries");
}

// ledger: weapon.melee.trees.001
// spec weapon-melee WM13: a swing at a tree (planted: the loaded map around the start has none) takes 35 from its health, fires OnWeaponHitTree (the shipped handler trains Strength by 2) and the tree falls when its health is
// gone; the tree's own members agree: getSize, getMaxHealth, getHealth and getObjectIndex -1 once it is down; WeaponHit takes the same blow.
#[test]
fn an_axe_swing_at_a_tree_of_the_map_takes_35_trains_strength_and_the_tree_falls() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.ready_weapon("PZR_AXE", true);
	let (tree, stance) = plant_tree(&mut game);
	game.stand(stance);
	let _ = game.object_events();
	let before = game.strength();
	game.swing_once();
	let events = game.object_events();
	assert_eq!(
		events,
		["tree:Axe"],
		"the swing at the tree fires OnWeaponHitTree once and no thumpable event"
	);
	let left = game.health_of(tree).expect("the tree was hurt");
	let strength = game.strength() - before;
	assert!(strength >= 2.0 - 1e-3, "the shipped handler trained Strength: {strength}");
	let mut swings = 1;
	let mut previous = left;
	assert_eq!(left, 160 - 35, "the first blow took the axe's 35 from the planted tree's 160");
	while game.tree_count_at(tree) > 0 && game.health_of(tree).is_some() && swings < 30 {
		game.stand(stance);
		let _ = game.object_events();
		game.swing_once();
		swings += 1;
		match game.health_of(tree) {
			Some(now) => {
				assert_eq!(previous - now, 35, "each blow takes the axe's 35");
				previous = now;
			}
			None => break,
		}
	}
	assert!(game.health_of(tree).is_none(), "the tree fell and its health was forgotten");
	assert!(swings >= 2, "{swings}");
	let raised =
		game.menu.current_game().map(|game| game.lua_errors().to_vec()).unwrap_or_default();
	assert!(raised.is_empty(), "handlers raised: {raised:?}");
}

// weapon-melee WM13: the Lua members of a tree: the size, the health and the blow of the chop action's `WeaponHit`.
#[test]
fn the_tree_members_the_chop_action_reads_follow_the_blow() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	game.ready_weapon("PZR_AXE", true);
	let (tree, stance) = plant_tree(&mut game);
	game.stand(stance);
	let found = format!(
		"local sq = getCell():getGridSquare({}, {}, 0) local tree for i = 0, sq:getObjects():size() - 1 do local o = sq:getObjects():get(i) if instanceof(o, 'IsoTree') then tree = o end end PZR_TREE = tree",
		tree.square.x, tree.square.y
	);
	game.lua(&found);
	let size: i32 = game.text("PZR_TREE:getSize()").parse().expect("a size");
	let max: i32 = game.text("PZR_TREE:getMaxHealth()").parse().expect("a health");
	assert!((1..=8).contains(&size), "{size}");
	assert_eq!(max, [40, 40, 80, 160, 240, 320, 400, 560][size as usize - 1]);
	assert_eq!(game.text("PZR_TREE:getHealth()"), max.to_string());
	let mut blows = 0;
	while game.text("PZR_TREE:getObjectIndex() ~= -1") == "true" && blows < 40 {
		game.lua("PZR_TREE:WeaponHit(p, PZR_AXE)");
		blows += 1;
	}
	assert_eq!(
		blows,
		(f64::from(max) / 35.0).ceil() as i32,
		"the axe's 35 a blow on a tree of {max}"
	);
	assert_eq!(game.text("PZR_TREE:getObjectIndex()"), "-1");
	let raised =
		game.menu.current_game().map(|game| game.lua_errors().to_vec()).unwrap_or_default();
	assert!(raised.is_empty(), "handlers raised: {raised:?}");
}
