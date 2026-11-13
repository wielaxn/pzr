//! The forenames and surnames the shipped Lua registers at boot (`SurvivorFactory.addMaleForename`, `addFemaleForename`, `addSurname`), the lists the
//! creation functions of ID cards, rings and business cards draw from (spec: sim/item-oncreate.md Inputs, OC15). A name registered twice stands twice.

use std::cell::RefCell;

/// The three lists of names, in registration order.
#[derive(Default)]
pub struct SurvivorNames {
	male: RefCell<Vec<String>>,
	female: RefCell<Vec<String>>,
	surnames: RefCell<Vec<String>>,
}

impl SurvivorNames {
	/// `SurvivorFactory.addMaleForename`.
	pub fn add_male_forename(
		&self,
		name: &str,
	) {
		self.male.borrow_mut().push(name.to_owned());
	}

	/// `SurvivorFactory.addFemaleForename`.
	pub fn add_female_forename(
		&self,
		name: &str,
	) {
		self.female.borrow_mut().push(name.to_owned());
	}

	/// `SurvivorFactory.addSurname`.
	pub fn add_surname(
		&self,
		name: &str,
	) {
		self.surnames.borrow_mut().push(name.to_owned());
	}

	/// How many male forenames are registered.
	pub fn male_count(&self) -> usize {
		self.male.borrow().len()
	}

	/// How many female forenames are registered.
	pub fn female_count(&self) -> usize {
		self.female.borrow().len()
	}

	/// How many surnames are registered.
	pub fn surname_count(&self) -> usize {
		self.surnames.borrow().len()
	}

	/// The male forename at a position of the list.
	pub fn male_at(
		&self,
		at: usize,
	) -> Option<String> {
		self.male.borrow().get(at).cloned()
	}

	/// The female forename at a position of the list.
	pub fn female_at(
		&self,
		at: usize,
	) -> Option<String> {
		self.female.borrow().get(at).cloned()
	}

	/// The surname at a position of the list.
	pub fn surname_at(
		&self,
		at: usize,
	) -> Option<String> {
		self.surnames.borrow().get(at).cloned()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_name_registered_twice_stands_twice() {
		let names = SurvivorNames::default();
		names.add_surname("Smith");
		names.add_surname("Smith");
		assert_eq!(names.surname_count(), 2);
		assert_eq!(names.surname_at(1).as_deref(), Some("Smith"));
	}

	#[test]
	fn the_lists_are_kept_apart() {
		let names = SurvivorNames::default();
		names.add_male_forename("Aaron");
		names.add_female_forename("Abbie");
		assert_eq!((names.male_count(), names.female_count(), names.surname_count()), (1, 1, 0));
		assert_eq!(names.female_at(0).as_deref(), Some("Abbie"));
		assert_eq!(names.male_at(5), None);
	}
}
