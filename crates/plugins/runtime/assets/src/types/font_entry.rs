/// One font of a language's font list: the name the interface gives it and the files that make it (spec/ui/fonts-and-text.md F4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontEntry {
	/// The `UIFont` name (`Small`, `MainMenu1`, ...).
	pub name: String,
	/// The description file's name.
	pub fnt: String,
	/// The page image's name, when the list gives one.
	pub img: Option<String>,
}
