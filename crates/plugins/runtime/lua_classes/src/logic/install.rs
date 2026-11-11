//! Installing a [`SurfaceList`] into a VM: every class with its method table and class table, the global
//! functions the engine provides, and the `Events` table.
//!
//! Every name is a placeholder (`stubs`) until a hand-written implementation replaces it. Constant values are not in
//! the list, so number, text and boolean constants get a placeholder value (0, empty text, false) and the constants
//! that are Java values (userdata) a placeholder object that prints as its name or as a zero.

use std::collections::{HashMap, HashSet};

use pz_lua::{ClassDef, ClassId, Constant, Lua, LuaError, MethodDef, Value};

use crate::logic::oddities::apply_metatable_oddities;
use crate::logic::packages::place_package_tables;
use crate::logic::stubs::{
	PlaceholderStyle, kept_placeholder_in, placeholder_constructor, placeholder_method_in,
};
use crate::logic::surface::{
	ClassEntry, ClassTableEntry, ConstantEntry, FunctionOrigin, Member, MemberKind, SignatureEntry,
	SurfaceList,
};

/// Method names that belong to the metatable machinery, not to the class (the string and vector entries list them).
const METATABLE_NAME_PREFIX: &str = "__";
/// Every object answers this itself (spec M6); the placeholder must not replace it.
const GET_CLASS: &str = "getClass";
/// The constructor entry and the class value of a class table.
const CONSTRUCTOR: &str = "new";
const CLASS_VALUE: &str = "class";

/// A class the VM now knows.
#[derive(Clone, Debug)]
pub struct InstalledClass {
	pub id: ClassId,
	pub long_name: String,
	/// The name the class was registered under (its primary global name, or the long name when it has none).
	pub lua_name: String,
}

/// What [`install_surface`] put into the VM.
#[derive(Clone, Debug, Default)]
pub struct Installed {
	pub classes: Vec<InstalledClass>,
	/// The engine global functions registered, with the origin the list gave them.
	pub global_functions: Vec<(String, FunctionOrigin)>,
	pub event_count: usize,
	/// Nested class tables whose outer table could not be found.
	pub unplaced_nested_tables: usize,
}

impl Installed {
	/// The long name of the class with the given id.
	pub fn long_name_of(
		&self,
		id: ClassId,
	) -> Option<&str> {
		self.classes.iter().find(|c| c.id == id).map(|c| c.long_name.as_str())
	}
}

/// Signatures by (declaring class, static, method name).
struct SignatureIndex<'a> {
	by_key: HashMap<(String, bool, String), Vec<&'a SignatureEntry>>,
}

impl<'a> SignatureIndex<'a> {
	fn new(surface: &'a SurfaceList) -> Self {
		let mut by_key: HashMap<(String, bool, String), Vec<&SignatureEntry>> = HashMap::new();
		for sig in &surface.signatures {
			by_key
				.entry((sig.class.clone(), sig.is_static, sig.name.clone()))
				.or_default()
				.push(sig);
		}
		SignatureIndex {
			by_key,
		}
	}

	fn of(
		&self,
		class: &str,
		is_static: bool,
		name: &str,
	) -> &[&'a SignatureEntry] {
		self.by_key
			.get(&(class.to_string(), is_static, name.to_string()))
			.map_or(&[], Vec::as_slice)
	}
}

/// The class tables of the list by the class they belong to.
fn tables_by_class(surface: &SurfaceList) -> HashMap<&str, Vec<&ClassTableEntry>> {
	let mut by_class: HashMap<&str, Vec<&ClassTableEntry>> = HashMap::new();
	for table in &surface.class_tables {
		by_class.entry(&table.class).or_default().push(table);
	}
	by_class
}

/// The name a class is registered under: the global name equal to its simple name if it has one, else the first
/// global name; a class without a global is registered under its long name so it cannot clash with one.
fn registered_name(entry: &ClassEntry) -> String {
	let simple = entry.long_name.rsplit('.').next().unwrap_or_default();
	entry
		.global_names
		.iter()
		.find(|name| name.as_str() == simple)
		.or_else(|| entry.global_names.first())
		.cloned()
		.unwrap_or_else(|| entry.long_name.clone())
}

/// The table that describes a class: its global one, or a nested one when it has no global.
fn main_table<'a>(tables: &[&'a ClassTableEntry]) -> Option<&'a ClassTableEntry> {
	tables.iter().find(|t| !t.is_nested()).or_else(|| tables.first()).copied()
}

/// A hand-written class over its placeholders: what the list knows of the class that the hand-written class does
/// not implement stays a placeholder.
struct Overlay<'a> {
	/// The hand-written class.
	class: &'a ClassDef,
	/// The instance method names implemented by the classes it inherits from.
	inherited: &'a HashSet<String>,
}

/// The text a placeholder constant prints as until the list gives its real value: the name for an object (an enum
/// value prints its name), a zero for a number of another type (spec V12, V13).
fn placeholder_value_text(member: &Member) -> String {
	match member.kind {
		MemberKind::UserdataInt => "0".to_string(),
		MemberKind::UserdataDecimal => "0.0".to_string(),
		_ => member.name.clone(),
	}
}

/// The class description: placeholder methods, statics, constructor and constants, with the hand-written class (if
/// any) over them.
fn class_definition(
	entry: &ClassEntry,
	tables: &[&ClassTableEntry],
	signatures: &SignatureIndex<'_>,
	overlay: Option<&Overlay<'_>>,
	style: &PlaceholderStyle,
) -> ClassDef {
	let name = registered_name(entry);
	let label = |member: &str| format!("{name}.{member}");
	let own_methods = |wanted: &str| {
		overlay.is_some_and(|o| {
			o.class.methods.iter().any(|m| m.name == wanted) || o.inherited.contains(wanted)
		})
	};
	let own_statics =
		|wanted: &str| overlay.is_some_and(|o| o.class.statics.iter().any(|m| m.name == wanted));
	let own_constants =
		|wanted: &str| overlay.is_some_and(|o| o.class.constants.iter().any(|(n, _)| n == wanted));
	let mut def = ClassDef::new(&name, &entry.long_name);
	def.answers_get_class = entry.methods.iter().any(|m| m == GET_CLASS);
	for method in &entry.methods {
		if method.starts_with(METATABLE_NAME_PREFIX) || method == GET_CLASS || own_methods(method) {
			continue;
		}
		let known = signatures.of(&entry.long_name, false, method);
		def.methods.push(placeholder_method_in(style, &label(method), method, known));
	}
	// A class reached through a global is described by its global table; one reached only as a nested class, by that.
	for member in main_table(tables).map_or(&[][..], |t| t.members.as_slice()) {
		match member.kind {
			MemberKind::Function if member.name == CONSTRUCTOR => {
				if overlay.is_none_or(|o| o.class.constructors.is_empty()) {
					def.constructors.push(placeholder_constructor(&label(CONSTRUCTOR)));
				}
			}
			MemberKind::Function if own_statics(&member.name) => {}
			MemberKind::Function => {
				let known = signatures.of(&entry.long_name, true, &member.name);
				def.statics.push(placeholder_method_in(
					style,
					&label(&member.name),
					&member.name,
					known,
				));
			}
			MemberKind::Number | MemberKind::Text | MemberKind::Boolean
				if own_constants(&member.name) => {}
			MemberKind::Number => def.constants.push((member.name.clone(), Constant::Number(0.0))),
			MemberKind::Text => {
				def.constants.push((member.name.clone(), Constant::Text(String::new())))
			}
			MemberKind::Boolean => def.constants.push((member.name.clone(), Constant::Bool(false))),
			// Plain tables and nested class tables are added after registration.
			MemberKind::Table | MemberKind::ClassTable => {}
			MemberKind::Userdata if member.name == CLASS_VALUE => {}
			// Java values need every class to exist; `place_java_values` sets them afterwards.
			MemberKind::Userdata | MemberKind::UserdataInt | MemberKind::UserdataDecimal => {}
		}
	}
	if let Some(overlay) = overlay {
		put_hand_written_over(&mut def, entry, overlay, signatures, style);
	}
	def
}

/// Adds the hand-written members to the placeholder description. A hand-written method keeps a placeholder for each
/// signature of the list it does not cover, so a call that fits only that signature still reads "not implemented".
fn put_hand_written_over(
	def: &mut ClassDef,
	entry: &ClassEntry,
	overlay: &Overlay<'_>,
	signatures: &SignatureIndex<'_>,
	style: &PlaceholderStyle,
) {
	let own = overlay.class;
	let name = &def.name;
	for method in &own.methods {
		let known = signatures.of(&entry.long_name, false, &method.name);
		def.methods.push(completed(method, known, &format!("{name}.{}", method.name), style));
	}
	for method in &own.statics {
		let known = signatures.of(&entry.long_name, true, &method.name);
		def.statics.push(completed(method, known, &format!("{name}.{}", method.name), style));
	}
	if !own.constructors.is_empty() {
		def.constructors = own.constructors.clone();
	}
	def.constants.extend(own.constants.iter().cloned());
	def.parent = own.parent.clone();
	def.describe = own.describe.clone();
}

/// The method with a placeholder overload added for each listed signature none of its overloads has.
fn completed(
	method: &MethodDef,
	known: &[&SignatureEntry],
	label: &str,
	style: &PlaceholderStyle,
) -> MethodDef {
	let mut method = method.clone();
	let has = |sig: &SignatureEntry| {
		method.overloads.iter().any(|overload| {
			let shown: Vec<String> = overload.params.iter().map(|p| p.ty.display()).collect();
			shown == sig.params
		})
	};
	let uncovered: Vec<&SignatureEntry> = known.iter().copied().filter(|sig| !has(sig)).collect();
	if !uncovered.is_empty() {
		method
			.overloads
			.extend(kept_placeholder_in(style, label, &method.name, &uncovered).overloads);
	}
	method
}

/// Makes the class's table reachable under exactly the global names the list gives it: removes the one
/// `register_class` made for a class that has none, and adds the aliases. Adds the plain tables the class table holds.
fn publish_class_table(
	lua: &Lua,
	entry: &ClassEntry,
	name: &str,
	tables: &[&ClassTableEntry],
) -> Result<Value, LuaError> {
	let globals = lua.globals();
	let table = globals.get_str(name)?;
	if entry.global_names.is_empty() {
		globals.set_str(name, &Value::Nil)?;
	}
	for alias in entry.global_names.iter().filter(|g| g.as_str() != name) {
		globals.set_str(alias, &table)?;
	}
	if let (Value::Table(class_table), Some(listed)) = (&table, main_table(tables)) {
		for member in listed.members.iter().filter(|m| m.kind == MemberKind::Table) {
			class_table.set_str(&member.name, &Value::Table(lua.create_table()))?;
		}
	}
	Ok(table)
}

/// Puts each nested class table into its outer table, shallowest first. Returns how many had no outer table.
fn place_nested_tables(
	lua: &Lua,
	surface: &SurfaceList,
	tables_of_class: &HashMap<String, Value>,
) -> Result<usize, LuaError> {
	let mut nested: Vec<&ClassTableEntry> =
		surface.class_tables.iter().filter(|t| t.is_nested()).collect();
	nested.sort_by_key(|t| t.path.matches('.').count());
	let mut unplaced = 0;
	for entry in nested {
		let Some(table) = tables_of_class.get(&entry.class) else {
			unplaced += 1;
			continue;
		};
		let (outer_path, inner) = entry.path.rsplit_once('.').unwrap_or_default();
		match find_table(lua, outer_path)? {
			Some(outer) => outer.set_str(inner, table)?,
			None => unplaced += 1,
		}
	}
	Ok(unplaced)
}

/// Sets the constants that are Java values (enum values and numbers of types other than double, spec V12, V13) into
/// their class tables. A value the list describes gets the class and the text it prints as; one it does not gets no
/// methods and a placeholder text. A member the table already holds (a hand-written constant) stays.
fn place_java_values(
	lua: &Lua,
	surface: &SurfaceList,
	installed: &Installed,
) -> Result<(), LuaError> {
	let described: HashMap<(&str, &str), &ConstantEntry> =
		surface.constants.iter().map(|c| ((c.path.as_str(), c.member.as_str()), c)).collect();
	let registered: HashMap<&str, &str> =
		installed.classes.iter().map(|c| (c.long_name.as_str(), c.lua_name.as_str())).collect();
	for entry in &surface.class_tables {
		let Some(table) = find_table(lua, &entry.path)? else {
			continue;
		};
		for member in entry.members.iter().filter(|m| m.kind.is_java_value()) {
			if member.name == CLASS_VALUE || !table.get_str(&member.name)?.is_nil() {
				continue;
			}
			let known = described.get(&(entry.path.as_str(), member.name.as_str()));
			let (class, text) = match known {
				Some(c) => (registered.get(c.class.as_str()).copied(), c.text.clone()),
				None => (None, placeholder_value_text(member)),
			};
			table.set_str(&member.name, &lua.java_value(class, &text)?)?;
		}
	}
	Ok(())
}

/// The table at a dotted path from the globals, if every step is a table.
fn find_table(
	lua: &Lua,
	path: &str,
) -> Result<Option<pz_lua::Table>, LuaError> {
	let mut current = lua.globals();
	for step in path.split('.') {
		match current.get_str(step)? {
			Value::Table(next) => current = next,
			_ => return Ok(None),
		}
	}
	Ok(Some(current))
}

fn install_global_functions(
	lua: &Lua,
	surface: &SurfaceList,
	installed: &mut Installed,
	style: &PlaceholderStyle,
) -> Result<(), LuaError> {
	for function in &surface.global_functions {
		match function.origin {
			// The client keeps the functions the VM already has (its `instanceof`); the dedicated server's list replaces them.
			FunctionOrigin::Engine | FunctionOrigin::EngineOverloaded
				if matches!(style, PlaceholderStyle::NotYet(_))
					&& matches!(lua.globals().get_str(&function.name)?, Value::Function(_)) => {}
			FunctionOrigin::Engine | FunctionOrigin::EngineOverloaded => {
				let method = placeholder_method_in(style, &function.name, &function.name, &[]);
				lua.register_global_function(method)?;
				installed.global_functions.push((function.name.clone(), function.origin.clone()));
			}
			FunctionOrigin::Library(_) => {
				install_missing_library_function(lua, &function.name, style)?
			}
			FunctionOrigin::ShippedLua => {}
		}
	}
	Ok(())
}

/// The VM's own library has most of the names the list marks as library functions. For one it lacks, a placeholder
/// keeps the name visible (spec/lua-api/surface.md, G1: 23 library functions); the behaviour is the library's, not
/// written yet.
fn install_missing_library_function(
	lua: &Lua,
	name: &str,
	style: &PlaceholderStyle,
) -> Result<(), LuaError> {
	if lua.globals().get_str(name)?.is_nil() {
		lua.register_global_function(placeholder_method_in(style, name, name, &[]))?;
	}
	Ok(())
}

/// The functions every event table carries that Lua code calls (`Events.OnTick.Add(f)`). Their behaviour belongs to the
/// event registry (backlog HB-02); until then they are placeholders, so that files which only register handlers load.
const EVENT_FUNCTIONS: [&str; 2] = ["Add", "Remove"];

/// `Events`: one table per event name, holding the placeholder functions of [`EVENT_FUNCTIONS`]. Registration and
/// firing belong to the event registry (backlog HB-02).
fn install_events(
	lua: &Lua,
	surface: &SurfaceList,
) -> Result<usize, LuaError> {
	let events = lua.create_table();
	for name in &surface.events {
		let event = lua.create_table();
		for function in EVENT_FUNCTIONS {
			let label = format!("Events.{name}.{function}");
			event.set_str(
				function,
				&placeholder_function_value(lua, &label, &PlaceholderStyle::Failing)?,
			)?;
		}
		events.set_str(name, &Value::Table(event))?;
	}
	lua.globals().set_str("Events", &Value::Table(events))?;
	Ok(surface.events.len())
}

/// A placeholder function as a value, without leaving a global behind: it is registered under its label (which no Lua
/// code can name by accident) and taken out again.
pub(crate) fn placeholder_function_value(
	lua: &Lua,
	label: &str,
	style: &PlaceholderStyle,
) -> Result<Value, LuaError> {
	lua.register_global_function(placeholder_method_in(style, label, label, &[]))?;
	let globals = lua.globals();
	let function = globals.get_str(label)?;
	globals.set_str(label, &Value::Nil)?;
	Ok(function)
}

/// The inherited instance method names of each hand-written class: the names its parents implement.
fn inherited_names(classes: &[ClassDef]) -> HashMap<&str, HashSet<String>> {
	let by_name: HashMap<&str, &ClassDef> = classes.iter().map(|c| (c.name.as_str(), c)).collect();
	let mut inherited = HashMap::new();
	for class in classes {
		let mut names = HashSet::new();
		let mut parent = class.parent.as_deref();
		while let Some(parent_class) = parent.and_then(|p| by_name.get(p)) {
			names.extend(parent_class.methods.iter().map(|m| m.name.clone()));
			parent = parent_class.parent.as_deref();
		}
		inherited.insert(class.name.as_str(), names);
	}
	inherited
}

/// How many hand-written ancestors a class has: parents register before their children.
fn depth_of(
	name: &str,
	by_name: &HashMap<&str, &ClassDef>,
) -> usize {
	let mut depth = 0;
	let mut current = by_name.get(name).and_then(|c| c.parent.as_deref());
	while let Some(parent) = current {
		depth += 1;
		current = by_name.get(parent).and_then(|c| c.parent.as_deref());
	}
	depth
}

/// One class to register: a class of the list (with a hand-written class over it, maybe) or a hand-written class the
/// list does not have.
enum Work<'a> {
	Listed(&'a ClassEntry),
	Unlisted(&'a ClassDef),
}

/// Installs every class, global function and event of `surface` into `lua`.
pub fn install_surface(
	lua: &Lua,
	surface: &SurfaceList,
) -> Result<Installed, LuaError> {
	install_surface_with(lua, surface, &[])
}

/// Installs `surface` as [`install_surface`] does, with hand-written classes over it. A class of the list that has a
/// hand-written class of the same registered name gets the hand-written members and keeps a placeholder for every
/// other name of the list; a hand-written class the list does not have is installed as it is. Classes register
/// parents first.
pub fn install_surface_with(
	lua: &Lua,
	surface: &SurfaceList,
	hand_written: &[ClassDef],
) -> Result<Installed, LuaError> {
	install_surface_in(lua, surface, hand_written, &PlaceholderStyle::Failing)
}

/// Installs `surface` as [`install_surface_with`] does, with the placeholders behaving as `style` says.
pub fn install_surface_in(
	lua: &Lua,
	surface: &SurfaceList,
	hand_written: &[ClassDef],
	style: &PlaceholderStyle,
) -> Result<Installed, LuaError> {
	let signatures = SignatureIndex::new(surface);
	let tables = tables_by_class(surface);
	let by_name: HashMap<&str, &ClassDef> =
		hand_written.iter().map(|c| (c.name.as_str(), c)).collect();
	let inherited = inherited_names(hand_written);
	let mut installed = Installed::default();
	let mut table_of_class: HashMap<String, Value> = HashMap::new();
	let mut work: Vec<(usize, Work<'_>)> = Vec::new();
	for entry in &surface.classes {
		let depth = depth_of(&registered_name(entry), &by_name);
		work.push((depth, Work::Listed(entry)));
	}
	let listed: HashSet<String> = surface.classes.iter().map(registered_name).collect();
	for class in hand_written.iter().filter(|c| !listed.contains(&c.name)) {
		work.push((depth_of(&class.name, &by_name), Work::Unlisted(class)));
	}
	work.sort_by_key(|(depth, _)| *depth);
	for (_, item) in work {
		match item {
			Work::Listed(entry) => {
				let listed_tables =
					tables.get(entry.long_name.as_str()).map_or(&[][..], Vec::as_slice);
				let name = registered_name(entry);
				let overlay = by_name.get(name.as_str()).map(|class| Overlay {
					class,
					inherited: &inherited[name.as_str()],
				});
				let def =
					class_definition(entry, listed_tables, &signatures, overlay.as_ref(), style);
				let name = def.name.clone();
				let id = lua.register_class(def)?;
				let table = publish_class_table(lua, entry, &name, listed_tables)?;
				table_of_class.insert(entry.long_name.clone(), table);
				installed.classes.push(InstalledClass {
					id,
					long_name: entry.long_name.clone(),
					lua_name: name,
				});
			}
			Work::Unlisted(class) => {
				let id = lua.register_class(class.clone())?;
				installed.classes.push(InstalledClass {
					id,
					long_name: class.long_name.clone(),
					lua_name: class.name.clone(),
				});
			}
		}
	}
	installed.unplaced_nested_tables = place_nested_tables(lua, surface, &table_of_class)?;
	place_java_values(lua, surface, &installed)?;
	place_package_tables(lua, surface, &table_of_class, style)?;
	apply_metatable_oddities(lua, surface, &installed)?;
	install_global_functions(lua, surface, &mut installed, style)?;
	installed.event_count = install_events(lua, surface)?;
	Ok(installed)
}
