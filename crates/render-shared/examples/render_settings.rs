//! `render_settings`: prints the render switches with their descriptions and what each built-in profile gives them, or explains how
//! one switch got its value (`docs/design/engine-settings.md`, "explain").
//!
//! ```text
//! cargo run -p pz-render-shared --example render_settings                      # every switch under the three profiles
//! cargo run -p pz-render-shared --example render_settings -- --profile clean   # the list for one profile
//! cargo run -p pz-render-shared --example render_settings -- --explain fix-zoom-filter [--profile NAME] [--set KEY=VALUE]
//! ```

use std::process::ExitCode;

use pz_render_shared::settings::{
	CLEAN_PROFILE, FAITHFUL_COSMETIC_PROFILE, FAITHFUL_PROFILE, ResolvedSettings,
};
use pz_render_shared::switches::{SWITCHES, resolve_render_settings};

const PROFILES: [&str; 3] = [FAITHFUL_PROFILE, FAITHFUL_COSMETIC_PROFILE, CLEAN_PROFILE];

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("render_settings: {message}");
			ExitCode::FAILURE
		}
	}
}

fn run() -> Result<(), String> {
	let mut pairs: Vec<String> = Vec::new();
	let mut explain = None;
	let mut args = std::env::args().skip(1);
	while let Some(arg) = args.next() {
		let mut value = || args.next().ok_or(format!("{arg} needs a value"));
		match arg.as_str() {
			"--profile" => pairs.push(format!("profile={}", value()?)),
			"--set" => pairs.push(value()?),
			"--explain" => explain = Some(value()?),
			other => return Err(format!("unknown option {other}")),
		}
	}
	let settings = resolve_render_settings(None, &pairs).map_err(|e| e.to_string())?;
	match explain {
		Some(slug) => print!(
			"{}",
			settings
				.explain(&slug)
				.ok_or(format!("no switch `{slug}`"))?
		),
		None if pairs.is_empty() => print_all_profiles()?,
		None => print!("{}", settings.list()),
	}
	Ok(())
}

/// One row per switch: slug, the value under each built-in profile, then the description.
fn print_all_profiles() -> Result<(), String> {
	let by_profile: Vec<ResolvedSettings> = PROFILES
		.iter()
		.map(|name| resolve_render_settings::<String>(None, &[format!("profile={name}")]))
		.collect::<Result<_, _>>()
		.map_err(|e| e.to_string())?;
	let width = SWITCHES.iter().map(|s| s.slug.len()).max().unwrap_or(0);
	println!(
		"{:<width$}  {:>8} {:>17} {:>6}  what it does",
		"switch", PROFILES[0], PROFILES[1], PROFILES[2]
	);
	for switch in SWITCHES {
		let value = |settings: &ResolvedSettings| settings.value(switch.slug).unwrap_or(false);
		println!(
			"{:<width$}  {:>8} {:>17} {:>6}  {} [{}, {}]",
			switch.slug,
			value(&by_profile[0]),
			value(&by_profile[1]),
			value(&by_profile[2]),
			switch.description,
			switch.registry_id,
			switch.namespace,
		);
	}
	Ok(())
}
