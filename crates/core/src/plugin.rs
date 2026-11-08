//! Partial Rust port of the author's own engine (C++).
//!
//! Plugins: a named group of systems and resources that registers itself into the stages of an app. Each
//! plugin's systems in a stage form that plugin's own graph (ecs.md 19); the planner joins the graphs.

use std::any::{TypeId, type_name, type_name_of_val};
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use hecs::World;

use crate::graph::{NodeDesc, PlanError};
use crate::resources::{AnySlot, Handoff, Ids, Resources};
use crate::system::{ErasedSystem, ExclusiveSystem, IntoSystem};

/// Decides whether a system or a stage runs this tick. Evaluated once, at the start of the stage, so the
/// answer cannot depend on which system ran first.
pub type Condition = Box<dyn Fn(&Resources) -> bool + Send + Sync>;

/// One stage of a tick: a small `Copy` value with a position number, such as a variant of an enum. The list an app
/// is made with (`App::new`) says in which order the stages run; the number only tells the stages apart, so it
/// must differ between the stages of one app.
pub trait Stage: Copy + fmt::Debug + 'static {
	fn index(self) -> usize;
}

/// A stage that is just a number: for tests, benchmarks and generated schedules. A game names its stages with an
/// enum instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StageId(pub usize);

impl Stage for StageId {
	fn index(self) -> usize {
		self.0
	}
}

/// The last `count` path segments of a type name, without generic arguments: `a::b::Name<c::D>` with 2 gives
/// `b::Name`.
pub(crate) fn last_segments(
	path: &'static str,
	count: usize,
) -> &'static str {
	let base = path.find('<').map_or(path, |at| &path[..at]);
	let start = base.rmatch_indices("::").nth(count - 1).map_or(0, |(at, _)| at + 2);
	&base[start..]
}

/// The identity of a plugin: its type. The name shown in plans and errors is the type's name trimmed to its last
/// two path segments (`movement::MovementPlugin`), so a plugin never needs to spell its own name.
#[derive(Clone, Copy, Debug)]
pub struct PluginKey {
	id: TypeId,
	instance: u32,
	name: &'static str,
}

impl PluginKey {
	/// The key of the plugin type `P`.
	pub fn of<P: ?Sized + 'static>() -> Self {
		Self::numbered::<P>(0)
	}

	/// The key of one of many instances of the generated plugin type `P` (a test or benchmark that builds a hundred
	/// plugins from one struct). Instance 0 is the key `of::<P>()` gives. Game plugins are one type each and never
	/// need this.
	pub fn numbered<P: ?Sized + 'static>(instance: u32) -> Self {
		Self {
			id: TypeId::of::<P>(),
			instance,
			name: last_segments(type_name::<P>(), 2),
		}
	}

	/// What the plugin's systems are prefixed with in their qualified names: the type name without its module and
	/// a trailing `Plugin`, in snake case (`MovementPlugin` gives `movement`).
	pub fn scope(&self) -> String {
		let type_only = last_segments(self.name, 1);
		let stem = type_only.strip_suffix("Plugin").filter(|s| !s.is_empty()).unwrap_or(type_only);
		let mut scope = snake_case(stem);
		if self.instance != 0 {
			scope.push_str(&format!("#{}", self.instance));
		}
		scope
	}
}

fn snake_case(camel: &str) -> String {
	let mut snake = String::with_capacity(camel.len() + 4);
	for (at, letter) in camel.char_indices() {
		if letter.is_uppercase() && at > 0 {
			snake.push('_');
		}
		snake.extend(letter.to_lowercase());
	}
	snake
}

impl PartialEq for PluginKey {
	fn eq(
		&self,
		other: &Self,
	) -> bool {
		self.id == other.id && self.instance == other.instance
	}
}

impl Eq for PluginKey {}

impl Hash for PluginKey {
	fn hash<H: Hasher>(
		&self,
		state: &mut H,
	) {
		self.id.hash(state);
		self.instance.hash(state);
	}
}

impl fmt::Display for PluginKey {
	fn fmt(
		&self,
		out: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		out.write_str(self.name)?;
		if self.instance != 0 {
			write!(out, "#{}", self.instance)?;
		}
		Ok(())
	}
}

/// `deps![A, B]`: the keys of the plugin types that must be added and are built before this one. A plugin type
/// that does not exist is a compile error.
#[macro_export]
macro_rules! deps {
	($($plugin:ty),* $(,)?) => {
		vec![$($crate::PluginKey::of::<$plugin>()),*]
	};
}

/// A group of systems, resources and setup. The app builds plugins after their dependencies. A plugin is its
/// type: it is added once, and a name is never written out.
pub trait Plugin: 'static {
	/// The identity of this plugin. Do not override it, apart from generated plugins (`PluginKey::numbered`).
	fn key(&self) -> PluginKey {
		PluginKey::of::<Self>()
	}

	/// Plugins that must be added and are built (and ordered) before this one; see [`deps!`].
	fn dependencies(&self) -> Vec<PluginKey> {
		Vec::new()
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	);
}

/// One registered system with the ordering it asked for.
pub(crate) struct Entry {
	pub(crate) system: Box<dyn ErasedSystem>,
	/// The name shown in plans and errors: the plugin's scope and the system's name (`movement::fall`).
	pub(crate) name: String,
	/// Handoffs the system takes beyond those its parameters name (an exclusive system's `takes`).
	extra_consumes: Vec<u32>,
	pub(crate) condition: Option<Condition>,
	/// Run only when some handoff the system takes is non-empty (`skip_if_empty`).
	pub(crate) skip_if_empty: bool,
	pub(crate) sets: Vec<u32>,
	before: Vec<u32>,
	after: Vec<u32>,
	/// The type of the function the system was made from, which `after`, `before` and `replaces` name.
	pub(crate) function: Option<TypeId>,
	/// The functions whose systems this one replaces.
	pub(crate) replaces: Vec<Replaced>,
	/// Registered by a mod plugin (added after `App::begin_mods`).
	pub(crate) is_mod: bool,
	/// Its place in the order of the vanilla systems alone, or the place of the vanilla system it replaces (see `vanilla.rs`).
	pub(crate) vanilla_slot: Option<u32>,
}

/// A function whose systems another system replaces.
#[derive(Clone, Copy)]
pub(crate) struct Replaced {
	pub(crate) function: TypeId,
	/// The function's name, for errors.
	pub(crate) name: &'static str,
}

/// Both conditions must hold; none means always.
pub(crate) fn both_conditions(
	first: Option<Condition>,
	second: Option<Condition>,
) -> Option<Condition> {
	match (first, second) {
		(Some(a), Some(b)) => Some(Box::new(move |resources| a(resources) && b(resources))),
		(a, b) => a.or(b),
	}
}

impl Entry {
	/// The slots whose emptiness decides whether the system runs; none when it always runs.
	pub(crate) fn skip_inputs(
		&self,
		ids: &Ids,
		resources: &Resources,
	) -> Result<Vec<Arc<dyn AnySlot>>, PlanError> {
		if !self.skip_if_empty {
			return Ok(Vec::new());
		}
		let io = self.system.io();
		let slots: Vec<Arc<dyn AnySlot>> = io
			.consumes
			.iter()
			.chain(&self.extra_consumes)
			.filter_map(|&channel| ids.handoff_type(channel))
			.filter_map(|type_id| resources.slot_of(type_id))
			.collect();
		if slots.is_empty() {
			return Err(PlanError::SkipWithoutInput {
				system: self.name.clone(),
			});
		}
		Ok(slots)
	}

	pub(crate) fn desc(&self) -> NodeDesc {
		let io = self.system.io();
		let mut consumes = io.consumes.clone();
		consumes.extend(&self.extra_consumes);
		NodeDesc {
			name: self.name.clone(),
			access: self.system.access().clone(),
			sets: self.sets.clone(),
			before: self.before.clone(),
			after: self.after.clone(),
			consumes,
			produces: io.produces.clone(),
			is_mod: self.is_mod,
			vanilla_slot: self.vanilla_slot,
		}
	}
}

/// The identity of an ordering set: a marker type, or the type of a system function (the set of that one system).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SetKey(TypeId);

impl SetKey {
	pub(crate) fn of<L: ?Sized + 'static>() -> Self {
		Self(TypeId::of::<L>())
	}
}

/// The planner works with the numbers of sets; this hands them out per key.
#[derive(Default)]
pub(crate) struct SetIds {
	ids: HashMap<SetKey, u32>,
}

impl SetIds {
	fn id(
		&mut self,
		key: SetKey,
	) -> u32 {
		let next = self.ids.len() as u32;
		*self.ids.entry(key).or_insert(next)
	}
}

/// What a plugin sees while it builds.
pub struct PluginCtx<'a> {
	pub world: &'a mut World,
	pub resources: &'a mut Resources,
	pub(crate) plugin: PluginKey,
	/// The plugin was added after `App::begin_mods`, so its systems are mod systems.
	pub(crate) is_mod: bool,
	pub(crate) ids: &'a mut Ids,
	pub(crate) sets: &'a mut SetIds,
	pub(crate) stages: &'a [usize],
	/// This plugin's systems, by stage.
	pub(crate) entries: &'a mut Vec<Vec<Entry>>,
	pub(crate) errors: &'a mut Vec<PlanError>,
}

/// Adds ordering to the system just registered. Does nothing when the registration failed.
pub struct SystemBuilder<'a> {
	entry: Option<&'a mut Entry>,
	sets: &'a mut SetIds,
	ids: &'a mut Ids,
	resources: &'a mut Resources,
	plugin: PluginKey,
}

impl SystemBuilder<'_> {
	/// Names the system, instead of the name of its function: for a closure, or for one function registered twice.
	/// The name is shown with the plugin's scope in front, and is unique within the plugin.
	pub fn named(
		mut self,
		name: &str,
	) -> Self {
		if let Some(entry) = self.entry.as_mut() {
			entry.name = qualified_name(&self.plugin, name);
		}
		self
	}

	/// The system also takes the handoff `T`: it runs after the producer and may read the value with
	/// `Resources::handoff`. For an exclusive system, which has no parameters to say so.
	pub fn takes<T: Handoff>(mut self) -> Self {
		let channel = self.ids.handoff_channel::<T>();
		self.resources.slot::<T>();
		if let Some(entry) = self.entry.as_mut() {
			entry.extra_consumes.push(channel);
		}
		self
	}

	/// The system runs only in ticks where `condition` is true at the start of its stage.
	pub fn run_if(
		mut self,
		condition: impl Fn(&Resources) -> bool + Send + Sync + 'static,
	) -> Self {
		if let Some(entry) = self.entry.as_mut() {
			entry.condition = Some(Box::new(condition));
		}
		self
	}

	/// The system is skipped in a tick where every handoff it takes (`In<T>` parameters and `takes`) is empty, and runs
	/// when any of them is not. The author promises that a run with all inputs empty changes nothing: no resource, no
	/// component, no command, and an empty output. A skipped system leaves its output empty, so the systems that take
	/// it are skipped in turn when they say so. Unlike `run_if`, this is decided when the system's turn comes, after
	/// its producers ran. A system that takes no handoff cannot be registered this way (`PlanError::SkipWithoutInput`).
	pub fn skip_if_empty(mut self) -> Self {
		if let Some(entry) = self.entry.as_mut() {
			entry.skip_if_empty = true;
		}
		self
	}

	/// The system is a member of the set `L`, a marker type: `in_set::<Late>()`.
	pub fn in_set<L: 'static>(self) -> Self {
		self.in_set_key(SetKey::of::<L>())
	}

	/// The system runs before every member of the set `L`.
	pub fn before_set<L: 'static>(self) -> Self {
		self.before_set_key(SetKey::of::<L>())
	}

	/// The system runs after every member of the set `L`.
	pub fn after_set<L: 'static>(self) -> Self {
		self.after_set_key(SetKey::of::<L>())
	}

	/// The system runs after the system registered from `system`, a function item (every function has a type of its
	/// own). Nothing is ordered if no such system is registered.
	pub fn after<F: 'static>(
		self,
		_system: F,
	) -> Self {
		self.after_set_key(SetKey::of::<F>())
	}

	// pzr:ext D023 a plugin can name a system it replaces, and the replacement takes over its ordering and conditions
	/// The system takes the place of the systems registered from `system`, a function item: they are removed from
	/// the plan, wherever they were registered (also by a plugin built later, and every instance of the function).
	/// Systems ordered `after` or `before` the replaced function are ordered against this one instead; the replaced
	/// systems' set memberships and run conditions pass to this system (its own are kept, and both conditions must
	/// hold). Their own `before_set` and `after_set` do not pass. It is resolved when the app is finished: two systems
	/// replacing one function, a function nobody registered, a replacement in another stage than the replaced system
	/// and a ring of replacements are plan errors. Only a function item can be replaced; a closure has no name to give
	/// here.
	pub fn replaces<F: 'static>(
		mut self,
		_system: F,
	) -> Self {
		if let Some(entry) = self.entry.as_mut() {
			entry.replaces.push(Replaced {
				function: TypeId::of::<F>(),
				name: last_segments(type_name::<F>(), 1),
			});
		}
		self
	}

	/// The system runs before the system registered from `system`; see [`SystemBuilder::after`].
	pub fn before<F: 'static>(
		self,
		_system: F,
	) -> Self {
		self.before_set_key(SetKey::of::<F>())
	}

	pub(crate) fn in_set_key(
		mut self,
		key: SetKey,
	) -> Self {
		let id = self.sets.id(key);
		if let Some(entry) = self.entry.as_mut() {
			entry.sets.push(id);
		}
		self
	}

	pub(crate) fn before_set_key(
		mut self,
		key: SetKey,
	) -> Self {
		let id = self.sets.id(key);
		if let Some(entry) = self.entry.as_mut() {
			entry.before.push(id);
		}
		self
	}

	pub(crate) fn after_set_key(
		mut self,
		key: SetKey,
	) -> Self {
		let id = self.sets.id(key);
		if let Some(entry) = self.entry.as_mut() {
			entry.after.push(id);
		}
		self
	}
}

/// The name a system is shown by: its plugin's scope and its own name, as in `movement::fall`.
fn qualified_name(
	plugin: &PluginKey,
	system: &str,
) -> String {
	format!("{}::{system}", plugin.scope())
}

impl PluginCtx<'_> {
	/// The position of `stage` among the app's stages, in run order; an unknown stage is an error for `finish`.
	fn stage_position(
		&mut self,
		stage: impl Stage,
	) -> Option<usize> {
		let found = self.stages.iter().position(|&s| s == stage.index());
		if found.is_none() {
			self.errors.push(PlanError::UnknownStage {
				stage: format!("{stage:?}"),
			});
		}
		found
	}

	fn rejected(&mut self) -> SystemBuilder<'_> {
		SystemBuilder {
			entry: None,
			sets: self.sets,
			ids: self.ids,
			resources: self.resources,
			plugin: self.plugin,
		}
	}

	/// Registers a function as a system of `stage`, named after the function (`.named` gives another name; a
	/// closure needs one). A missing resource or stage is reported when the app is finished.
	pub fn add_system<M: 'static, F: IntoSystem<M> + 'static>(
		&mut self,
		stage: impl Stage,
		f: F,
	) -> SystemBuilder<'_> {
		let name = qualified_name(&self.plugin, last_segments(type_name_of_val(&f), 1));
		match f.into_system(&name, self.resources, self.ids) {
			Ok(system) => self.push(stage, name, system, Some(SetKey::of::<F>())),
			Err(error) => {
				self.errors.push(error);
				self.rejected()
			}
		}
	}

	/// Registers an exclusive system: it gets the whole world and the resources and runs alone in its stage. Named
	/// after the function, as `add_system` does.
	pub fn add_exclusive<F: FnMut(&mut World, &Resources) + Send + 'static>(
		&mut self,
		stage: impl Stage,
		body: F,
	) -> SystemBuilder<'_> {
		let own_name = last_segments(type_name_of_val(&body), 1);
		let name = qualified_name(&self.plugin, own_name);
		let system = Box::new(ExclusiveSystem::new(own_name, body));
		self.push(stage, name, system, Some(SetKey::of::<F>()))
	}

	/// Registers a ready-made system under its own name.
	pub fn add_boxed(
		&mut self,
		stage: impl Stage,
		system: Box<dyn ErasedSystem>,
	) -> SystemBuilder<'_> {
		let name = qualified_name(&self.plugin, system.name());
		self.push(stage, name, system, None)
	}

	/// `function_set` is the set of the one function the system was made from, which `after` and `before` order
	/// against.
	fn push(
		&mut self,
		stage: impl Stage,
		name: String,
		system: Box<dyn ErasedSystem>,
		function_set: Option<SetKey>,
	) -> SystemBuilder<'_> {
		let Some(s) = self.stage_position(stage) else {
			return self.rejected();
		};
		let sets: Vec<u32> = function_set.map(|key| self.sets.id(key)).into_iter().collect();
		let list = &mut self.entries[s];
		list.push(Entry {
			system,
			name,
			extra_consumes: Vec::new(),
			condition: None,
			skip_if_empty: false,
			sets,
			before: Vec::new(),
			after: Vec::new(),
			function: function_set.map(|key| key.0),
			replaces: Vec::new(),
			is_mod: self.is_mod,
			vanilla_slot: None,
		});
		SystemBuilder {
			entry: list.last_mut(),
			sets: self.sets,
			ids: self.ids,
			resources: self.resources,
			plugin: self.plugin,
		}
	}
}

/// The first name a plugin gave two of its systems, if any.
pub(crate) fn repeated_name(entries: &[Vec<Entry>]) -> Option<&str> {
	let mut seen = std::collections::HashSet::new();
	entries.iter().flatten().map(|entry| entry.name.as_str()).find(|name| !seen.insert(*name))
}
