//! The host the sim API classes run against: the world, the table of Lua objects, the option values, and the small
//! pieces of state the Lua-visible clock and cell keep.
//!
//! **World access.** The world is lent to Lua calls as an `Rc<RefCell<CharacterHost>>` ([`SharedWorld`]). The Lua functions
//! are `'static` closures held by the VM, so they cannot borrow a world from the caller's stack; a shared cell is the
//! plain way to give them the world, and one call borrows it only for the length of that call. The tick loop of the
//! embedding borrows the same cell between Lua calls (never inside one, because no API function calls back into Lua),
//! so the borrows never overlap: a call that finds the world already borrowed reports an exception instead of
//! panicking. `pz-sim` itself knows nothing of this: it keeps owning its entities and takes no Lua types.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::fmt::Display;
use std::rc::{Rc, Weak};

use pz_actors::headless::CharacterHost;
use pz_actors::placement::Position;
use pz_data_characters::character_definitions::CharacterDefinition;
use pz_lua::{Exception, HandleBits, Return};
use pz_world::ecs::resources::object_health::ObjectHealth;
use pz_world::{SharedObjectSwings, SharedTerrain};

use super::accept_functions::AcceptFunctions;
use super::attached_book::{AttachedBook, SharedAttachedBook};
use super::client::{ClientState, SharedClient};
use super::container_lists::ContainerLists;
use super::container_places::ContainerPlaces;
use super::item_mod_data::ItemModData;
use super::key_doors::KeyDoors;
use super::location_book::{LocationBook, SharedLocationBook};
use super::location_constants::LocationConstants;
use super::loot::cache::LootCache;
use super::object_book::ObjectBook;
use super::object_highlights::ObjectHighlights;
use super::options::{OptionBook, OptionStore};
use super::random_seed::FIXED_RANDOM_SEED;
use super::sound::SoundHost;
use super::survivor_names::SurvivorNames;
use super::target::{API_OBJECT_KIND, ObjectTable, Target};
use super::timed_actions::book::TimedActionBook;
use crate::support::handles::character_of;

/// The world as the Lua side shares it with the simulation.
pub type SharedWorld = Rc<RefCell<CharacterHost>>;

/// Where the rooms of the stub cell are. Every other square of the loaded area is outdoors ground.
#[derive(Clone, Copy, Debug)]
pub struct CellLayout {
	/// The lowest corner of the room, inclusive.
	pub room_from: (i32, i32),
	/// The highest corner of the room, inclusive.
	pub room_to: (i32, i32),
}

impl CellLayout {
	/// Whether the square at `x`, `y` is inside the room.
	pub fn is_in_room(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		(self.room_from.0..=self.room_to.0).contains(&x)
			&& (self.room_from.1..=self.room_to.1).contains(&y)
	}
}

/// What a host is made from besides the world.
pub struct SimInputs {
	/// The sandbox and server options Lua can read and write.
	pub options: OptionBook,
	/// The profession definitions `CharacterProfessionDefinition.getProfessions` lists (the client's boot reads them from the install).
	pub professions: Vec<CharacterDefinition>,
	/// The stub cell `getCell()` returns.
	pub cell: CellLayout,
}

/// The pieces the sim API classes share.
pub struct Host {
	world: SharedWorld,
	objects: RefCell<ObjectTable>,
	options: RefCell<OptionStore>,
	cell: CellLayout,
	positions: RefCell<HashMap<Target, [f64; 3]>>,
	zombies_made: Cell<u32>,
	locations: RefCell<Vec<String>>,
	multiplier_factor: Cell<f32>,
	/// A script changed the climate since the simulation last took its changes.
	climate_changed: Cell<bool>,
	random: RefCell<SplitMix>,
	sound: Rc<SoundHost>,
	location_book: SharedLocationBook,
	attached_book: SharedAttachedBook,
	location_constants: LocationConstants,
	client: SharedClient,
	item_mod_data: ItemModData,
	container_places: ContainerPlaces,
	object_book: ObjectBook,
	object_highlights: ObjectHighlights,
	key_doors: KeyDoors,
	container_lists: ContainerLists,
	survivor_names: SurvivorNames,
	character_mod_data: RefCell<HashMap<pz_entities::hecs::Entity, pz_lua::Table>>,
	timed_actions: RefCell<TimedActionBook>,
	terrain: RefCell<Option<SharedTerrain>>,
	/// The doors the game has swinging, once a game gave them (a toggle the Lua makes starts a swing).
	swings: RefCell<Option<SharedObjectSwings>>,
	/// The health the game's objects have left, shared with the game's stages: a tree blow of the chop action takes from it.
	object_health: RefCell<Option<ObjectHealth>>,
	loot: LootCache,
	accept_functions: AcceptFunctions,
	me: Weak<Host>,
}

/// The factor `GameTime.setMultiplier` holds until a script sets it.
const DEFAULT_MULTIPLIER_FACTOR: f32 = 1.0;

/// A small generator for the engine's own `ZombRand` draws.
struct SplitMix(u64);

impl SplitMix {
	fn next_u64(&mut self) -> u64 {
		self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
		let mut z = self.0;
		z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
		z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
		z ^ (z >> 31)
	}
}

/// An engine failure as the bridge reports it (the call is logged and returns no values).
pub fn fail(error: impl Display) -> Exception {
	Exception(error.to_string())
}

impl Host {
	pub fn new(
		world: SharedWorld,
		inputs: SimInputs,
	) -> Rc<Host> {
		let client = ClientState::shared();
		client.definitions.borrow_mut().use_professions(inputs.professions);
		let sound = Rc::new(SoundHost::silent());
		let following = sound.clone();
		client
			.option_followers
			.borrow_mut()
			.push(Rc::new(move |key, value| following.follow_option(key, value)));
		Rc::new_cyclic(|me| {
			client.sim_host.replace(me.clone());
			Host {
				me: me.clone(),
				world,
				objects: RefCell::new(ObjectTable::default()),
				options: RefCell::new(OptionStore::new(inputs.options)),
				cell: inputs.cell,
				positions: RefCell::new(HashMap::new()),
				zombies_made: Cell::new(0),
				locations: RefCell::new(Vec::new()),
				multiplier_factor: Cell::new(DEFAULT_MULTIPLIER_FACTOR),
				climate_changed: Cell::new(false),
				random: RefCell::new(SplitMix(FIXED_RANDOM_SEED)),
				sound,
				location_book: LocationBook::shared(),
				attached_book: AttachedBook::shared(),
				location_constants: LocationConstants::default(),
				client,
				item_mod_data: ItemModData::default(),
				container_places: ContainerPlaces::default(),
				object_book: ObjectBook::default(),
				object_highlights: ObjectHighlights::default(),
				key_doors: KeyDoors::default(),
				container_lists: ContainerLists::default(),
				survivor_names: SurvivorNames::default(),
				character_mod_data: RefCell::default(),
				timed_actions: RefCell::default(),
				terrain: RefCell::new(None),
				swings: RefCell::new(None),
				object_health: RefCell::new(None),
				loot: LootCache::default(),
				accept_functions: AcceptFunctions::default(),
			}
		})
	}

	/// Gives the Lua's squares the map of the game: from now on a square exists where the map has one and holds the map's objects. Without a
	/// map the squares are the cell's stand-ins (open ground).
	pub fn set_terrain(
		&self,
		terrain: SharedTerrain,
	) {
		self.terrain.replace(Some(terrain));
	}

	/// Takes the map away (the game ended): the squares are stand-ins again.
	pub fn clear_terrain(&self) {
		self.terrain.replace(None);
	}

	/// The map of the game, when it has been given.
	pub fn terrain(&self) -> Option<SharedTerrain> {
		self.terrain.borrow().clone()
	}

	/// Gives the Lua the list of the doors the game has swinging: a toggle the Lua makes starts a swing in it.
	pub fn set_swings(
		&self,
		swings: SharedObjectSwings,
	) {
		self.swings.replace(Some(swings));
	}

	/// Takes the list away (the game ended).
	pub fn clear_swings(&self) {
		self.swings.replace(None);
	}

	/// The doors swinging in the game, when the game has given the list.
	pub fn swings(&self) -> Option<SharedObjectSwings> {
		self.swings.borrow().clone()
	}

	/// Gives the Lua the health of the game's objects.
	pub fn set_object_health(
		&self,
		health: ObjectHealth,
	) {
		self.object_health.replace(Some(health));
	}

	/// The health the game's objects have left, when the game has given it.
	pub fn object_health(&self) -> Option<ObjectHealth> {
		self.object_health.borrow().clone()
	}

	/// The accept functions of containers, looked up by name at their first use.
	pub fn accept_functions(&self) -> &AcceptFunctions {
		&self.accept_functions
	}

	/// The loot tables and options the fills read.
	pub fn loot(&self) -> &LootCache {
		&self.loot
	}

	/// The engine actions of the game and the facts the action classes keep with a character.
	pub fn timed_actions(&self) -> Ref<'_, TimedActionBook> {
		self.timed_actions.borrow()
	}

	pub fn timed_actions_mut(&self) -> RefMut<'_, TimedActionBook> {
		self.timed_actions.borrow_mut()
	}

	/// The sound state the Lua sound classes run against (the silent backend until the program gives it another).
	pub fn sound(&self) -> &SoundHost {
		&self.sound
	}

	/// The state of the client's classes: the interface tree and what its classes share.
	pub fn client(&self) -> &SharedClient {
		&self.client
	}

	/// The body-location groups the Lua builds, with the objects that stand for them.
	pub fn location_book(&self) -> &SharedLocationBook {
		&self.location_book
	}

	/// The constants of the class table of body locations.
	pub fn location_constants(&self) -> &LocationConstants {
		&self.location_constants
	}

	/// The groups of attached-item locations the Lua builds, with the objects that stand for them.
	pub fn attached_book(&self) -> &SharedAttachedBook {
		&self.attached_book
	}

	/// The mod data table of an item (a new item's table starts with the defaults its script gives).
	pub fn item_mod_data(
		&self,
		lua: &pz_lua::Lua,
		item: pz_items::inventory::ItemId,
	) -> Result<pz_lua::Table, Exception> {
		let defaults = self.world()?.items().item(item).facts().default_mod_data().to_vec();
		self.item_mod_data.table_of(lua, item, &defaults)
	}

	/// The mod data table of a character: made empty on the first ask and kept with the character.
	pub fn character_mod_data(
		&self,
		lua: &pz_lua::Lua,
		character: pz_entities::hecs::Entity,
	) -> Result<pz_lua::Table, Exception> {
		let mut tables = self.character_mod_data.borrow_mut();
		if let Some(table) = tables.get(&character) {
			return Ok(table.clone());
		}
		let table = lua.create_table();
		tables.insert(character, table.clone());
		Ok(table)
	}

	/// Whether the character has the trait with this registered identifier.
	pub fn has_trait(
		&self,
		character: pz_entities::hecs::Entity,
		identifier: &str,
	) -> Result<bool, Exception> {
		let known: pz_actors::ecs::components::known_traits::KnownTraits =
			self.world()?.part(character).map_err(fail)?;
		Ok(known.has(identifier))
	}

	/// The registered identifiers of the character's traits, in order.
	pub fn known_traits(
		&self,
		character: pz_entities::hecs::Entity,
	) -> Result<Vec<String>, Exception> {
		let known: pz_actors::ecs::components::known_traits::KnownTraits =
			self.world()?.part(character).map_err(fail)?;
		Ok(known.identifiers().to_vec())
	}

	/// A handle that does not keep the host alive, for what the host's own objects hold.
	pub fn handle(&self) -> Weak<Host> {
		self.me.clone()
	}

	/// The forenames and surnames the shipped Lua registered.
	pub fn survivor_names(&self) -> &SurvivorNames {
		&self.survivor_names
	}

	/// The list objects `getItems` gives.
	pub fn container_lists(&self) -> &ContainerLists {
		&self.container_lists
	}

	/// The parents and source squares scripts gave their containers.
	pub fn container_places(&self) -> &ContainerPlaces {
		&self.container_places
	}

	/// The objects scripts made by name.
	pub fn object_book(&self) -> &ObjectBook {
		&self.object_book
	}

	/// The highlight flags and colours scripts set on objects.
	pub fn object_highlights(&self) -> &ObjectHighlights {
		&self.object_highlights
	}

	/// The doors players have highlighted with a key, and the test of the squares a player has seen.
	pub fn key_doors(&self) -> &KeyDoors {
		&self.key_doors
	}

	/// The shared world.
	pub fn shared_world(&self) -> &SharedWorld {
		&self.world
	}

	/// The world, for reading. An exception when a call is already changing it.
	pub fn world(&self) -> Result<Ref<'_, CharacterHost>, Exception> {
		self.world.try_borrow().map_err(|_| fail("the world is busy"))
	}

	/// The world, for changing.
	pub fn world_mut(&self) -> Result<RefMut<'_, CharacterHost>, Exception> {
		self.world.try_borrow_mut().map_err(|_| fail("the world is busy"))
	}

	pub fn options(&self) -> Ref<'_, OptionStore> {
		self.options.borrow()
	}

	pub fn options_mut(&self) -> RefMut<'_, OptionStore> {
		self.options.borrow_mut()
	}

	pub fn cell(&self) -> &CellLayout {
		&self.cell
	}

	/// The position of a character or zombie object (x, y, z). A character that has a place in the world stands where its `Position` says: the
	/// simulation moves it and the Lua reads it.
	pub fn position(
		&self,
		target: Target,
	) -> [f64; 3] {
		if let Target::Player(character) = target
			&& let Some(place) = self.character_place(character)
		{
			return place;
		}
		self.positions.borrow().get(&target).copied().unwrap_or_default()
	}

	pub fn set_position(
		&self,
		target: Target,
		position: [f64; 3],
	) {
		if let Target::Player(character) = target
			&& self.set_character_place(character, position)
		{
			return;
		}
		self.positions.borrow_mut().insert(target, position);
	}

	/// Where the character stands, when it has a place in the world and the world can be read now.
	fn character_place(
		&self,
		character: pz_entities::hecs::Entity,
	) -> Option<[f64; 3]> {
		let world = self.world.try_borrow().ok()?;
		let place = world.runner.world.get::<&Position>(character).ok()?;
		Some([place.x, place.y, f64::from(place.level)])
	}

	// pzr:dev D311 a player's place keeps a whole level: a z that is not whole is rounded
	/// Puts the character at `to` when it has a place in the world and the world can be changed now; whether it did.
	fn set_character_place(
		&self,
		character: pz_entities::hecs::Entity,
		to: [f64; 3],
	) -> bool {
		let Ok(world) = self.world.try_borrow() else {
			return false;
		};
		let Ok(mut place) = world.runner.world.get::<&mut Position>(character) else {
			return false;
		};
		*place = Position {
			x: to[0],
			y: to[1],
			level: to[2].round() as i32,
		};
		true
	}

	/// The next zombie object number.
	pub fn next_zombie(&self) -> u32 {
		let number = self.zombies_made.get();
		self.zombies_made.set(number + 1);
		number
	}

	/// The factor of the update multiplier a script set (`GameTime.setMultiplier`).
	/// Notes that a script changed the climate (a trigger, an admin value, a colour): the simulation takes the change at its next climate stage.
	pub fn note_climate_changed(&self) {
		self.climate_changed.set(true);
	}

	/// Whether a script changed the climate since the last call; the note is cleared.
	pub fn take_climate_changed(&self) -> bool {
		self.climate_changed.replace(false)
	}

	pub fn multiplier_factor(&self) -> f32 {
		self.multiplier_factor.get()
	}

	pub fn set_multiplier_factor(
		&self,
		factor: f32,
	) {
		self.multiplier_factor.set(factor);
	}

	/// The body location object for a location name (the same name is always the same object).
	pub fn location(
		&self,
		name: &str,
	) -> Target {
		let mut names = self.locations.borrow_mut();
		let at = match names.iter().position(|known| known == name) {
			Some(at) => at,
			None => {
				names.push(name.to_owned());
				names.len() - 1
			}
		};
		Target::Location(at as u32)
	}

	/// The name a body location object stands for.
	pub fn location_name(
		&self,
		at: u32,
	) -> String {
		self.locations.borrow()[at as usize].clone()
	}

	/// Starts the engine's own generator from `seed` (a host starts from [`FIXED_RANDOM_SEED`]; the client's start gives its own).
	pub fn seed_random(
		&self,
		seed: u64,
	) {
		self.random.replace(SplitMix(seed));
	}

	/// Where the engine's own generator stands: a host seeded with it goes on with the draws this one would make next.
	pub fn random_state(&self) -> u64 {
		self.random.borrow().0
	}

	/// The next draw of the engine's own generator, as a fraction in [0, 1).
	pub fn next_fraction(&self) -> f64 {
		(self.random.borrow_mut().next_u64() >> 11) as f64 / (1u64 << 53) as f64
	}

	/// The target a Lua object names, or `None` for a handle that names nothing alive.
	pub fn target_of(
		&self,
		bits: HandleBits,
	) -> Option<Target> {
		if bits.kind == API_OBJECT_KIND {
			return self.objects.borrow().target_of(bits);
		}
		character_of(bits).map(Target::Player)
	}

	/// The bits that name `target`.
	pub fn bits_of(
		&self,
		target: Target,
	) -> HandleBits {
		self.objects.borrow_mut().bits_of(target)
	}

	/// Retires a target: Lua objects made for it before become stale handles.
	pub fn retire(
		&self,
		target: Target,
	) {
		self.objects.borrow_mut().retire(target);
	}

	/// `target` as a value the bridge returns to Lua.
	pub fn object(
		&self,
		world: &CharacterHost,
		target: Target,
	) -> Return {
		Return::Object {
			bits: self.bits_of(target),
			class: self.class_of(world, target).to_owned(),
		}
	}

	/// Whether the entity is a zombie of the population (the Lua sees it as an `IsoZombie`).
	fn is_zombie(
		&self,
		world: &CharacterHost,
		entity: pz_entities::hecs::Entity,
	) -> bool {
		world.runner.world.get::<&pz_actors::ZombieKind>(entity).is_ok()
	}

	/// The class name of the Lua object that stands for `target`.
	pub fn class_of(
		&self,
		world: &CharacterHost,
		target: Target,
	) -> &'static str {
		match target {
			Target::Player(character) if self.is_zombie(world, character) => "IsoZombie",
			Target::Player(_) => "IsoPlayer",
			Target::Zombie(_) => "IsoZombie",
			Target::Item(id) => super::item_calls::item_class(world.items().item(id)),
			Target::Container(_) => "ItemContainer",
			Target::Tank(_) | Target::ItemFluids(_) => "FluidContainer",
			Target::ItemVisual(_) => "ItemVisual",
			Target::ClothingFile(_) => "ClothingItem",
			Target::Fluid(_) => "Fluid",
			Target::Stats(_) => "Stats",
			Target::Moodles(_) => "Moodles",
			Target::Experience(_) => "XP",
			Target::Traits(_) => "CharacterTraits",
			Target::Descriptor(_) | Target::SurvivorDescription => "SurvivorDesc",
			Target::BodyDamage(_) => "BodyDamage",
			Target::Nutrition(_) => "Nutrition",
			Target::Fitness(_) => "Fitness",
			Target::PathFinding(_) => "PathFindBehavior2",
			Target::BodyPart(..) => "BodyPart",
			Target::Enum(value) => value.class.class_name(),
			Target::GameTime => "GameTime",
			Target::TimedAction(_) => "LuaTimedActionNew",
			Target::Climate(object) => object.class_name(),
			Target::Calendar(_) | Target::WallCalendar(_) => "PZCalendar",
			Target::SandboxOptions | Target::SandboxCopy(_) => "SandboxOptions",
			Target::SandboxCopyOption(_, at) => {
				let options = self.options.borrow();
				super::option_classes::sandbox_option_class(options.sandbox.spec(at as usize).kind)
			}
			Target::ServerOptions => "ServerOptions",
			Target::SandboxOption(at) => {
				let options = self.options.borrow();
				super::option_classes::sandbox_option_class(options.sandbox.spec(at as usize).kind)
			}
			Target::ServerOption(at) => {
				let options = self.options.borrow();
				super::option_classes::server_option_class(options.server.spec(at as usize).kind)
			}
			Target::CombatConfig => "CombatConfig",
			Target::Cell => "IsoCell",
			Target::World => "IsoWorld",
			Target::Square(_) => "IsoGridSquare",
			Target::Object(object) => match self.object_book().map_place_of(object) {
				Some(place) if place.kind == pz_world::ObjectKind::Door => "IsoDoor",
				Some(place) if place.kind == pz_world::ObjectKind::Window => "IsoWindow",
				Some(place) if place.kind == pz_world::ObjectKind::Tree => "IsoTree",
				_ => "IsoObject",
			},
			Target::Profession(_) => "CharacterProfessionDefinition",
			Target::TraitDefinition(_) => "CharacterTraitDefinition",
			Target::ProfessionType(_) => "CharacterProfession",
			Target::Location(_) => "ItemBodyLocation",
			Target::WornList(_) => "WornItems",
			Target::WornEntry(..) => "WornItem",
			Target::AttachedList(_) => "AttachedItems",
			Target::AttachedEntry(..) => "AttachedItem",
			Target::WorldItem(_) => "IsoWorldInventoryObject",
			Target::DeadBody(_) => "IsoDeadBody",
			Target::SoundManager
			| Target::SoundBank
			| Target::DummySoundBank
			| Target::AmbientStreamManager
			| Target::SoundEmitter(_)
			| Target::Audio(_)
			| Target::GameSound(_) => super::sound::class_of(&self.sound, target),
		}
	}
}
