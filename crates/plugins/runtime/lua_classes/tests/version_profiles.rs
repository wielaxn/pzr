//! Version profiles over an invented class set and list (the game's names are never needed): a rename makes the profile's name callable
//! and hides the base's, a hidden class has no table, a moved class sits in its new package, a replaced method and a shim answer as the
//! profile says, and the base set with no profile is unchanged. One test goes through the real sim API (`SimApi::under_profile`).

use std::cell::RefCell;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{
	ClassDef, HOST_OBJECT_KIND, HandleBits, Lua, LuaOptions, MethodDef, Overload, Return,
};
use pz_lua_classes::logic::install::install_surface_with;
use pz_lua_classes::profile::class_edit::{ApiSet, edit_set};
use pz_lua_classes::profile::surface_edit::edit_surface;
use pz_lua_classes::profile::{Change, Profile};
use pz_lua_classes::sim_api::{CellLayout, Host, OptionBook, SimApi, SimInputs};
use pz_lua_classes::{Installed, SurfaceList};

/// A box with a hand-written `size`, a listed `weight` that has no hand-written method, a twin class, and a global function.
const LIST: &str = "pz-lua-api surface v1
class\tdemo.Box\ttable\t__index\tBox\tgetClass,size,weight
class\tdemo.Twin\ttable\t__index\tTwin\ttwice
table\tBox\tdemo.Box\tclass:userdata,new:function,make:function
table\tTwin\tdemo.Twin\tclass:userdata
shape\tdemo\tBox:classtable,Twin:classtable
function\tcountBoxes\tjava
function\tmix\tjava
signature\tdemo.Box\t0\tint\tweight\tint
";

fn host() -> Rc<Host> {
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	Host::new(world, empty_inputs())
}

fn empty_inputs() -> SimInputs {
	SimInputs {
		options: OptionBook::default(),
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	}
}

fn answer(
	name: &str,
	value: i64,
) -> MethodDef {
	MethodDef::single(name, Overload::new(&[], "int", move |_| Ok(Return::Int(value))))
}

fn box_class() -> ClassDef {
	let mut class = ClassDef::new("Box", "demo.Box");
	class.constructors.push(Overload::new(&[], "Box", |_| {
		Ok(Return::Object {
			bits: HandleBits {
				raw: 1,
				kind: HOST_OBJECT_KIND,
			},
			class: "Box".to_string(),
		})
	}));
	class.methods.push(answer("size", 3));
	class
}

fn twin_class() -> ClassDef {
	ClassDef::new("Twin", "demo.Twin")
}

fn base_set() -> ApiSet {
	ApiSet {
		classes: vec![box_class(), twin_class()],
		functions: vec![answer("countBoxes", 7)],
	}
}

fn profile(changes: Vec<Change>) -> Profile {
	Profile::new(42_024, changes)
}

/// The invented API as the profile sees it, installed into a fresh VM.
fn install(profile: &Profile) -> (Lua, Installed) {
	let host = host();
	let mut set = base_set();
	edit_set(&mut set, profile, &host);
	let mut surface = SurfaceList::parse(LIST).unwrap();
	edit_surface(&mut surface, profile);
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let installed = install_surface_with(&lua, &surface, &set.classes).unwrap();
	for function in &set.functions {
		lua.register_global_function(function.clone()).unwrap();
	}
	(lua, installed)
}

fn text(
	lua: &Lua,
	chunk: &str,
) -> String {
	lua.eval(chunk, "=t").unwrap()[0].as_text().unwrap()
}

/// Whether the call `code` runs without an error.
fn works(
	lua: &Lua,
	code: &str,
) -> bool {
	lua.eval(&format!("return pcall(function() {code} end)"), "=t").unwrap()[0].as_bool().unwrap()
}

/// The names of the method table of a class, sorted, as one text.
fn method_names(
	lua: &Lua,
	class: &str,
) -> String {
	text(
		lua,
		&format!(
			"local t = {{}} for k in pairs(__classmetatables[{class}.class].__index) do t[#t+1] = k end \
			 table.sort(t) return table.concat(t, ',')"
		),
	)
}

#[test]
fn the_base_with_no_change_is_the_base() {
	let (lua, installed) = install(&profile(Vec::new()));
	assert_eq!(installed.classes.len(), 2);
	assert_eq!(method_names(&lua, "Box"), "getClass,size,weight");
	assert!(works(&lua, "local b = Box.new() assert(b:size() == 3)"));
	let mut untouched = SurfaceList::parse(LIST).unwrap();
	edit_surface(&mut untouched, &profile(Vec::new()));
	assert_eq!(untouched, SurfaceList::parse(LIST).unwrap());
}

#[test]
fn a_renamed_method_answers_to_the_profiles_name_and_not_the_base_name() {
	let rename = Change::RenameMethod {
		class: "demo.Box",
		base: "size",
		profile: "count",
	};
	let (lua, _) = install(&profile(vec![rename]));
	assert!(works(&lua, "local b = Box.new() assert(b:count() == 3)"));
	assert!(!works(&lua, "Box.new():size()"));
	assert_eq!(method_names(&lua, "Box"), "count,getClass,weight");
}

#[test]
fn a_renamed_method_that_has_only_a_placeholder_is_renamed_in_the_list() {
	let rename = Change::RenameMethod {
		class: "demo.Box",
		base: "weight",
		profile: "mass",
	};
	let (lua, _) = install(&profile(vec![rename]));
	assert_eq!(method_names(&lua, "Box"), "getClass,mass,size");
	assert!(!works(&lua, "Box.new():weight(1)"));
}

#[test]
fn a_hidden_method_is_gone_from_the_class_and_the_list() {
	let hide = Change::HideMethod {
		class: "demo.Box",
		name: "weight",
	};
	let (lua, _) = install(&profile(vec![hide]));
	assert_eq!(method_names(&lua, "Box"), "getClass,size");
}

#[test]
fn a_hidden_class_has_no_table_and_no_entry() {
	let hide = Change::HideClass {
		class: "demo.Twin",
	};
	let (lua, installed) = install(&profile(vec![hide]));
	assert_eq!(text(&lua, "return type(Twin)"), "nil");
	assert_eq!(text(&lua, "return type(demo.Twin)"), "nil");
	assert_eq!(text(&lua, "return type(demo.Box)"), "table");
	assert_eq!(installed.classes.len(), 1);
}

#[test]
fn a_moved_class_has_the_new_long_name_and_sits_in_the_new_package() {
	let moved = Change::MoveClass {
		class: "demo.Box",
		profile_package: "demo.crates",
	};
	let (lua, installed) = install(&profile(vec![moved]));
	assert!(installed.classes.iter().any(|c| c.long_name == "demo.crates.Box"));
	assert!(!installed.classes.iter().any(|c| c.long_name == "demo.Box"));
	assert_eq!(text(&lua, "return tostring(demo.crates.Box == Box)"), "true");
	assert_eq!(text(&lua, "return type(demo.Box)"), "nil");
	assert!(works(&lua, "assert(Box.new():size() == 3)"));
}

#[test]
fn a_replaced_method_and_a_shimmed_class_answer_as_the_profile_says() {
	let replace = Change::ReplaceMethod {
		class: "demo.Box",
		name: "size",
		with: |_| answer("size", 9),
	};
	let shim = Change::ShimClass {
		class: "demo.Twin",
		with: |_| {
			let mut class = ClassDef::new("Twin", "demo.Twin");
			class.methods.push(answer("twice", 2));
			class
		},
	};
	let (lua, _) = install(&profile(vec![replace, shim]));
	assert!(works(&lua, "assert(Box.new():size() == 9)"));
	assert_eq!(method_names(&lua, "Twin"), "twice");
}

#[test]
fn a_global_function_is_renamed_or_hidden() {
	let changes = vec![
		Change::RenameGlobal {
			base: "countBoxes",
			profile: "boxCount",
		},
		Change::HideGlobal {
			name: "mix",
		},
	];
	let (lua, _) = install(&profile(changes));
	assert_eq!(
		text(&lua, "return type(boxCount) .. type(countBoxes) .. type(mix)"),
		"functionnilnil"
	);
	assert!(works(&lua, "assert(boxCount() == 7)"));
}

#[test]
fn a_move_listed_first_does_not_hide_the_class_from_the_other_entries() {
	let changes = vec![
		Change::MoveClass {
			class: "demo.Box",
			profile_package: "demo.crates",
		},
		Change::RenameMethod {
			class: "demo.Box",
			base: "size",
			profile: "count",
		},
	];
	let (lua, _) = install(&profile(changes));
	assert!(works(&lua, "assert(Box.new():count() == 3)"));
}

#[test]
fn the_real_sim_api_under_a_profile_renames_a_real_method_and_the_base_api_keeps_it() {
	let world = || Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let rename = Change::RenameMethod {
		class: "java.util.ArrayList",
		base: "size",
		profile: "length",
	};
	let under = SimApi::under_profile(world(), empty_inputs(), profile(vec![rename]));
	let lua = Lua::new(LuaOptions::default()).unwrap();
	under.install(&lua, &SurfaceList::default()).unwrap();
	assert!(works(&lua, "local l = ArrayList.new() l:add('a') assert(l:length() == 1)"));
	assert!(!works(&lua, "ArrayList.new():size()"));

	let base = SimApi::new(world(), empty_inputs());
	let lua = Lua::new(LuaOptions::default()).unwrap();
	base.install(&lua, &SurfaceList::default()).unwrap();
	assert!(works(&lua, "local l = ArrayList.new() l:add('a') assert(l:size() == 1)"));
	assert!(!works(&lua, "ArrayList.new():length()"));
}
