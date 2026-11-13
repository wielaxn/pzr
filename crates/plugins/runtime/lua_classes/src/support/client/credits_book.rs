//! The credits the credits screen lists: groups of roles, each role with its names, in the order the screen shows them.
//!
//! The lists are game interface data that the install holds only inside the game's own code, so the client reads them from a local file
//! that `tools/gen_credits/gen_credits.py` writes from the stock's answers (`.local/credits/credits.tsv`, never committed). A missing file is
//! the empty list: the credits screen then shows only its heading. The titles are translation keys the Lua turns into text.

use std::ops::Range;
use std::path::Path;

/// Where the file is, below the repository root.
pub const DEFAULT_CREDITS_FILE: &str = ".local/credits/credits.tsv";

const GROUP_LINE: &str = "group";
const ROLE_LINE: &str = "role";
const NAME_LINE: &str = "name";

/// One group of roles (a team, a studio) with an optional logo picture.
struct Group {
	title: String,
	logo: Option<String>,
	ordinal: usize,
	roles: Range<usize>,
}

/// One role with the people who hold it.
struct Role {
	title: String,
	ordinal: usize,
	names: Range<usize>,
}

/// The three levels of the credits, stored flat: a group names the range of its roles, a role the range of its names.
#[derive(Default)]
pub struct CreditsBook {
	groups: Vec<Group>,
	roles: Vec<Role>,
	names: Vec<String>,
}

impl CreditsBook {
	/// The book a file holds; a missing or unreadable file gives the empty book.
	// pzr:dev D216 the credits lists are read from a local file written from the stock's answers; the original holds them in its own code
	pub fn read_file_or_empty(path: &Path) -> CreditsBook {
		std::fs::read_to_string(path).map(|text| CreditsBook::parse(&text)).unwrap_or_default()
	}

	/// The lines are `group<TAB>title<TAB>logo<TAB>ordinal` (logo empty for none), `role<TAB>title<TAB>ordinal` and `name<TAB>name`; a role belongs to the
	/// group above it and a name to the role above it. The ordinal is the position among the constants of the game's enum, which is not the order the
	/// screen lists them in; a line without one takes its position in the file. Lines that fit no level are skipped.
	pub fn parse(text: &str) -> CreditsBook {
		let mut book = CreditsBook::default();
		for line in text.lines() {
			let mut fields = line.split('\t');
			match (fields.next(), fields.next()) {
				(Some(GROUP_LINE), Some(title)) => {
					let (logo, ordinal) = (fields.next(), fields.next());
					book.start_group(title, logo, ordinal);
				}
				(Some(ROLE_LINE), Some(title)) => book.start_role(title, fields.next()),
				(Some(NAME_LINE), Some(name)) => book.add_name(name),
				_ => {}
			}
		}
		book
	}

	fn start_group(
		&mut self,
		title: &str,
		logo: Option<&str>,
		ordinal: Option<&str>,
	) {
		let at = self.roles.len();
		let position = self.groups.len();
		self.groups.push(Group {
			title: title.to_owned(),
			logo: logo.filter(|logo| !logo.is_empty()).map(str::to_owned),
			ordinal: ordinal.and_then(|text| text.parse().ok()).unwrap_or(position),
			roles: at..at,
		});
	}

	fn start_role(
		&mut self,
		title: &str,
		ordinal: Option<&str>,
	) {
		let Some(group) = self.groups.last_mut() else {
			return;
		};
		let at = self.names.len();
		let position = self.roles.len();
		self.roles.push(Role {
			title: title.to_owned(),
			ordinal: ordinal.and_then(|text| text.parse().ok()).unwrap_or(position),
			names: at..at,
		});
		group.roles.end = self.roles.len();
	}

	fn add_name(
		&mut self,
		name: &str,
	) {
		let Some(role) = self.roles.last_mut() else {
			return;
		};
		self.names.push(name.to_owned());
		role.names.end = self.names.len();
	}

	pub fn group_count(&self) -> usize {
		self.groups.len()
	}

	pub fn role_count(&self) -> usize {
		self.roles.len()
	}

	pub fn group_title(
		&self,
		group: usize,
	) -> Option<&str> {
		self.groups.get(group).map(|g| g.title.as_str())
	}

	pub fn group_ordinal(
		&self,
		group: usize,
	) -> Option<usize> {
		self.groups.get(group).map(|g| g.ordinal)
	}

	pub fn group_logo(
		&self,
		group: usize,
	) -> Option<&str> {
		self.groups.get(group)?.logo.as_deref()
	}

	/// The positions of the roles of a group, in order.
	pub fn group_roles(
		&self,
		group: usize,
	) -> Range<usize> {
		self.groups.get(group).map_or(0..0, |g| g.roles.clone())
	}

	pub fn role_title(
		&self,
		role: usize,
	) -> Option<&str> {
		self.roles.get(role).map(|r| r.title.as_str())
	}

	pub fn role_ordinal(
		&self,
		role: usize,
	) -> Option<usize> {
		self.roles.get(role).map(|r| r.ordinal)
	}

	/// The positions of the names of a role, in order.
	pub fn role_names(
		&self,
		role: usize,
	) -> Range<usize> {
		self.roles.get(role).map_or(0..0, |r| r.names.clone())
	}

	pub fn name(
		&self,
		name: usize,
	) -> Option<&str> {
		self.names.get(name).map(String::as_str)
	}
}

/// The name of the constant a title key stands for: the part after the last dot in capitals (`credits_role.art_director` is `ART_DIRECTOR`).
pub fn constant_name(title: &str) -> String {
	title.rsplit('.').next().unwrap_or(title).to_ascii_uppercase()
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE: &str = "group\tteam.one\t\t0\nrole\trole.a\t1\nname\tAda\nname\tBo\nrole\trole.b\t0\nname\tCy\ngroup\tteam.two\tmedia/logo.png\t1\nrole\trole.c\t2\nname\tDi\n";

	#[test]
	fn the_levels_follow_the_order_of_the_file() {
		let book = CreditsBook::parse(SAMPLE);
		assert_eq!(book.group_count(), 2);
		assert_eq!(book.group_roles(0), 0..2);
		assert_eq!(book.group_roles(1), 2..3);
		assert_eq!(book.role_names(0), 0..2);
		assert_eq!(book.role_names(1), 2..3);
		assert_eq!(book.name(1), Some("Bo"));
	}

	#[test]
	fn the_ordinal_is_the_one_in_the_file_or_the_position() {
		let book = CreditsBook::parse(SAMPLE);
		assert_eq!(
			[book.role_ordinal(0), book.role_ordinal(1), book.role_ordinal(2)],
			[Some(1), Some(0), Some(2)]
		);
		let bare = CreditsBook::parse("group\tg\t\nrole\ta\nrole\tb\n");
		assert_eq!([bare.role_ordinal(0), bare.role_ordinal(1)], [Some(0), Some(1)]);
	}

	#[test]
	fn an_empty_logo_is_no_logo() {
		let book = CreditsBook::parse(SAMPLE);
		assert_eq!(book.group_logo(0), None);
		assert_eq!(book.group_logo(1), Some("media/logo.png"));
	}

	#[test]
	fn a_constant_is_named_after_the_end_of_its_title() {
		assert_eq!(constant_name("credits_role.art_director"), "ART_DIRECTOR");
		assert_eq!(constant_name("plain"), "PLAIN");
	}

	#[test]
	fn a_missing_file_is_the_empty_book() {
		let book = CreditsBook::read_file_or_empty(Path::new("/nonexistent/credits.tsv"));
		assert_eq!(book.group_count(), 0);
	}

	#[test]
	fn lines_that_fit_no_level_are_skipped() {
		let book = CreditsBook::parse("role\tstray\nname\tstray\nnoise\n");
		assert_eq!(book.group_count(), 0);
		assert_eq!(book.name(0), None);
	}
}
