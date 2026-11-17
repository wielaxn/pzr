//! The handles of the built-in font (spec/ui/debug-framework.md FB3, D902). The font is ours and not a value of the stock's `UIFont` enumeration,
//! so its handles are objects of a class of their own, `PzrFont`, made a child of `UIFont`: every text call that takes a `UIFont` takes one, and the
//! text of a handle is the name the font book knows the font by. The class exists only in a VM whose framework was loaded (the global `PzrFont` is
//! not in a normal client).

use pz_assets::{BUILTIN_FONT_NAMES, BUILTIN_SCALES};
use pz_lua::{ClassDef, Constant, Lua, LuaError};

/// The class of the stock's font values.
const STOCK_FONT_CLASS: &str = "UIFont";
const STOCK_FONT_LONG_NAME: &str = "zombie.ui.UIFont";
/// The class of the built-in font's handles.
pub const BUILTIN_FONT_CLASS: &str = "PzrFont";
const BUILTIN_FONT_LONG_NAME: &str = "pzr.ui.PzrFont";

/// The name of the handle constant of a scale (`Builtin1` for the first).
fn constant_name(scale: u32) -> String {
	format!("Builtin{scale}")
}

/// Registers the class of the built-in font's handles with one constant for each scale (`PzrFont.Builtin1`, `.Builtin2`, `.Builtin3`). A VM that has no
/// `UIFont` class (no list of the install's classes was installed) gets a bare one to be the parent. Does nothing when the class is already there.
// pzr:ext D902 the handles of the built-in font are objects of a class of ours, a child of the stock's font class, so every call that takes a stock font value takes one
pub fn install_builtin_font_handles(lua: &Lua) -> Result<(), LuaError> {
	if lua.class_id(BUILTIN_FONT_CLASS).is_some() {
		return Ok(());
	}
	if lua.class_id(STOCK_FONT_CLASS).is_none() {
		lua.register_class(ClassDef::new(STOCK_FONT_CLASS, STOCK_FONT_LONG_NAME))?;
	}
	let mut class = ClassDef::new(BUILTIN_FONT_CLASS, BUILTIN_FONT_LONG_NAME);
	class.parent = Some(STOCK_FONT_CLASS.to_string());
	for (scale, name) in BUILTIN_SCALES.iter().zip(BUILTIN_FONT_NAMES) {
		class.constants.push((
			constant_name(*scale),
			Constant::JavaValue {
				class: Some(BUILTIN_FONT_CLASS.to_string()),
				text: name.to_string(),
			},
		));
	}
	lua.register_class(class)?;
	Ok(())
}
