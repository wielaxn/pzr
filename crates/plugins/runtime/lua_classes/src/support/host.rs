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
use std::rc::Rc;

use pz_actors::headless::CharacterHost;
use pz_data_characters::character_definitions::CharacterDefinition;
use pz_lua::{Exception, HandleBits, Return};

use super::client::{ClientState, SharedClient};
use super::location_book::{LocationBook, SharedLocationBook};
use super::options::{OptionBook, OptionStore};
use super::sound::SoundHost;
use super::target::{API_OBJECT_KIND, ObjectTable, Target};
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
	random: RefCell<SplitMix>,
	sound: SoundHost,
	location_book: SharedLocationBook,
	client: SharedClient,
}

/// The seed of the generator behind `ZombRand` when no script overrides it. The Java generators cannot be pinned
/// (spec oracle-capabilities O2), so any fixed start will do.
const RANDOM_SEED: u64 = 0x5eed_c0ff_ee00_0001;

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
		Rc::new(Host {
			world,
			objects: RefCell::new(ObjectTable::default()),
			options: RefCell::new(OptionStore::new(inputs.options)),
			cell: inputs.cell,
			positions: RefCell::new(HashMap::new()),
			zombies_made: Cell::new(0),
			locations: RefCell::new(Vec::new()),
			multiplier_factor: Cell::new(DEFAULT_MULTIPLIER_FACTOR),
			random: RefCell::new(SplitMix(RANDOM_SEED)),
			sound: SoundHost::silent(),
			location_book: LocationBook::shared(),
			client,
		})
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

	/// The position of a character or zombie object (x, y, z).
	pub fn position(
		&self,
		target: Target,
	) -> [f64; 3] {
		self.positions.borrow().get(&target).copied().unwrap_or_default()
	}

	pub fn set_position(
		&self,
		target: Target,
		position: [f64; 3],
	) {
		self.positions.borrow_mut().insert(target, position);
	}

	/// The next zombie object number.
	pub fn next_zombie(&self) -> u32 {
		let number = self.zombies_made.get();
		self.zombies_made.set(number + 1);
		number
	}

	/// The factor of the update multiplier a script set (`GameTime.setMultiplier`).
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

	/// The class name of the Lua object that stands for `target`.
	pub fn class_of(
		&self,
		world: &CharacterHost,
		target: Target,
	) -> &'static str {
		match target {
			Target::Player(_) => "IsoPlayer",
			Target::Zombie(_) => "IsoZombie",
			Target::Item(id) => super::item_calls::item_class(world.items().item(id)),
			Target::Container(_) => "ItemContainer",
			Target::ItemList(_) => "ArrayList",
			Target::Tank(_) => "FluidContainer",
			Target::Fluid(_) => "Fluid",
			Target::Stats(_) => "Stats",
			Target::Moodles(_) => "Moodles",
			Target::Experience(_) => "XP",
			Target::Traits(_) => "CharacterTraits",
			Target::Descriptor(_) | Target::SurvivorDescription => "SurvivorDesc",
			Target::BodyDamage(_) => "BodyDamage",
			Target::BodyPart(..) => "BodyPart",
			Target::Enum(value) => value.class.class_name(),
			Target::GameTime => "GameTime",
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
			Target::Profession(_) => "CharacterProfessionDefinition",
			Target::TraitDefinition(_) => "CharacterTraitDefinition",
			Target::ProfessionType(_) => "CharacterProfession",
			Target::Location(_) => "ItemBodyLocation",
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
