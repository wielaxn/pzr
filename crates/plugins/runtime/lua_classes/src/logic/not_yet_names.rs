//! The names of the client API that later interface steps own, and what each answers with until that step is built.
//!
//! A name of the API list answers with the neutral value of its declared type when it has a signature; one with no signature (every
//! global function, some statics) is listed here with the type it returns. Each entry also says which step owns the name, which is how a
//! boot report tells a name nobody owns from one that waits for its step. The steps are those of docs/plans/agent-queue.md, "User interface".

/// A name that waits for a later interface step.
#[derive(Clone, Copy, Debug)]
pub struct NotYetName {
	/// `Class.method` for a method or a static, the bare name for a global function.
	pub label: &'static str,
	/// What it answers with: `list`, `table`, `text`, `int`, `float`, `boolean`, or `nothing`.
	pub answers: &'static str,
	/// The step that builds it.
	pub step: &'static str,
}

const U1: &str = "U1 element tree and frame";
const U3: &str = "U3 textures, fonts and text";
const U6: &str = "U6 game states and character creation";

/// The names with no declared return type that the boot to the main menu calls, with the step that owns them.
pub const CLIENT_NOT_YET: &[NotYetName] = &[
	NotYetName {
		label: "getLatestSave",
		answers: "table",
		step: U6,
	},
	NotYetName {
		label: "Hook.Attack.Add",
		answers: "nothing",
		step: U6,
	},
	NotYetName {
		label: "Hook.ContextualAction.Add",
		answers: "nothing",
		step: U6,
	},
	NotYetName {
		label: "IsoPlayer.getPlayers",
		answers: "list",
		step: U6,
	},
	NotYetName {
		label: "getAllHairStyles",
		answers: "list",
		step: U6,
	},
	NotYetName {
		label: "getAllBeardStyles",
		answers: "list",
		step: U6,
	},
	NotYetName {
		label: "getAllVoiceStyles",
		answers: "list",
		step: U6,
	},
	NotYetName {
		label: "UIWorldMapV3.getDataCount",
		answers: "int",
		step: U6,
	},
	NotYetName {
		label: "UIWorldMapV3.getImagesCount",
		answers: "int",
		step: U6,
	},
	NotYetName {
		label: "TextManager.MeasureStringX",
		answers: "int",
		step: U3,
	},
	NotYetName {
		label: "UIElement.onResize",
		answers: "nothing",
		step: U1,
	},
];

/// The entry for a label, if the list has one.
pub fn not_yet_name(label: &str) -> Option<&'static NotYetName> {
	CLIENT_NOT_YET.iter().find(|name| name.label == label)
}

/// The declared type a not-yet answer corresponds to, in the terms of the API list.
pub fn declared_type(answers: &str) -> &'static str {
	match answers {
		"list" => "ArrayList",
		"table" => "KahluaTable",
		"text" => "String",
		"int" => "int",
		"float" => "float",
		"boolean" => "boolean",
		_ => "void",
	}
}
