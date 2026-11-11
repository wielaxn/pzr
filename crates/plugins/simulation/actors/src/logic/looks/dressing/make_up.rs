//! The make-up the shipped Lua defines (`MakeUpDefinitions.makeup`): a name, a category and the item that is worn for it. spec: render.models.materials.001
//! MM20, MM30.

/// One make-up of the shipped table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MakeUpDefinition {
	/// The name the table gives it (`LipsRed`).
	pub name: String,
	/// The category of the table (`FullFace`, `Eyes`, `EyesShadow`, `Lips`).
	pub category: String,
	/// The full type of the item that is worn (`Base.MakeUp_LipsRed`).
	pub item: String,
}

/// The names of the definitions, in the table's order, as a comma separated text.
pub fn names_text(definitions: &[MakeUpDefinition]) -> String {
	let names: Vec<&str> = definitions.iter().map(|definition| definition.name.as_str()).collect();
	names.join(", ")
}

/// The definition with the name, compared exactly.
pub fn find_make_up<'a>(
	definitions: &'a [MakeUpDefinition],
	name: &str,
) -> Option<&'a MakeUpDefinition> {
	definitions.iter().find(|definition| definition.name == name)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn definition(name: &str) -> MakeUpDefinition {
		MakeUpDefinition {
			name: name.to_owned(),
			category: "Lips".to_owned(),
			item: format!("Base.MakeUp_{name}"),
		}
	}

	#[test]
	fn a_name_finds_its_definition_and_the_names_are_listed_in_order() {
		let all = [definition("LipsRed"), definition("LipsBlue")];
		assert_eq!(
			find_make_up(&all, "LipsBlue").map(|d| d.item.as_str()),
			Some("Base.MakeUp_LipsBlue")
		);
		assert!(find_make_up(&all, "lipsred").is_none());
		assert_eq!(names_text(&all), "LipsRed, LipsBlue");
	}
}
