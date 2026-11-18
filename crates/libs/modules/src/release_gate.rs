//! The release gate (spec/mods/pzr-layout.md PM2.9, task PZR-MODS-3): the validator over every module folder that ships. The build of a release
//! fails on a refused module and on any warning of a shipped module.

use std::path::Path;

use crate::loader::discover;

/// The problems found in the module folders below `modules_root`, one line each; empty when every module is accepted and none has a warning.
/// A folder that is not a module (no `module.toml`, a name that is not a namespace) is a problem too: nothing but modules ships.
pub fn check_shipped_modules(modules_root: &Path) -> Vec<String> {
	let discovery = discover(modules_root);
	let mut problems: Vec<String> = discovery.ignored.clone();
	for found in &discovery.found {
		match &found.module {
			Err(refusal) => problems.push(format!("{}: refused: {refusal}", found.namespace)),
			Ok(module) => {
				for warning in &module.warnings {
					problems.push(format!("{}: warning: {warning}", found.namespace));
				}
			}
		}
	}
	problems
}
