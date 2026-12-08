//! Prints what the finder returns on this machine, read only: whether it runs under Wine or Proton and the host user, the Steam roots
//! and libraries, the install found in both spellings, its build and branch, and the verdict against the pinned build. Starts nothing
//! and writes nothing.
//!
//!     cargo run -p pz-install-finder --example install_check

use pz_install_finder::{
	DiskFiles, DriveFolder, Environment, FileView, PINNED, SupportTable, VerifyContext,
	find_steam_install, report, verify_steam_folder,
};

fn main() {
	let view = DiskFiles;
	let environment = Environment::current_on(&view);
	println!("{}", report::describe_machine(&environment));
	if environment.wine.is_under_wine() {
		println!("{}", describe_drives(&view));
	}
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
	if let Some(install) = &search.install {
		let folder =
			report::describe_spellings(&view, &environment, "install folder", &install.folder);
		println!("{folder}");
	}
}

/// The host folders of the drives `C:` and `Z:` as Wine answers (what the path conversion of a `C:` text relies on).
fn describe_drives(view: &dyn FileView) -> String {
	['c', 'z']
		.iter()
		.map(|letter| match view.drive_folder(*letter) {
			DriveFolder::Folder(folder) => format!("drive {letter}: is the host folder {folder}"),
			DriveFolder::NotMapped => format!("drive {letter}: is not mapped"),
			DriveFolder::Unknown => format!("drive {letter}: cannot be asked"),
		})
		.collect::<Vec<_>>()
		.join("\n")
}
