//! Prints what the finder returns on this machine, read only: the Steam roots and libraries, the install found, its build and
//! branch, and the verdict against the pinned build. Starts nothing and writes nothing.
//!
//!     cargo run -p pz-install-finder --example install_check

use pz_install_finder::{
	DiskFiles, Environment, PINNED, SupportTable, VerifyContext, find_steam_install, report,
	verify_steam_folder,
};

fn main() {
	let view = DiskFiles;
	let environment = Environment::current();
	let search = find_steam_install(&view, &environment, PINNED.app_id);
	let table = SupportTable::pinned_only(&PINNED);
	let context = VerifyContext {
		view: &view,
		pin: PINNED,
		table: &table,
	};
	let verification = search
		.install
		.as_ref()
		.map(|install| verify_steam_folder(&context, &install.folder, &install.record, None));
	println!("{}", report::describe(&search, verification.as_ref()));
}
