//! `meta.json` of an offscreen run: who ran, on what, and what was left out.

use std::path::Path;
use std::time::Duration;

use pz_core::local_config::repo_root;
use pz_render_shared::sidecar::PRODUCER;
use pz_render_shared::world::{WorldMap, WorldView};
use pz_render_vanilla::GpuContext;
use serde_json::{Value, json};

use crate::options::Options;
use crate::shot_run::ShotOutcome;

/// What the renderer does not do yet, for every shot (the sidecars name the scene features that were asked for).
const KNOWN_LIMITS: [&str; 8] = [
	"light is full for squares in the field of view and zero elsewhere (no gradient, no edge squares)",
	"the field of view is the open-air cone and circle (spec visibility F1); walls do not block it",
	"walls of the player's room are not cut away (visibility B2) and roofs of the player's building are not faded",
	"windows, doors and fading objects are drawn opaque in the one pass (draw-order A1 to A3)",
	"sprites without a depth picture are placed on the ground plane of their tile (open question R-flat)",
	"sprites with a frame other than 128 by 256 (jumbo trees) have no depth picture",
	"characters, floor items, shadows and particles are not drawn; weather (rain, snow, cloud, row fog, the indoors mask, snow on the ground) is drawn only when a scene sets its climate channels",
	"camera climate numbers are fixed noon values, not from a climate simulation",
];

/// The run description written next to the pictures.
pub struct Manifest(Value);

impl Manifest {
	pub fn new(
		options: &Options,
		context: &GpuContext,
		world: &WorldMap,
		library_problems: &[String],
		outcomes: &[ShotOutcome],
		elapsed: Duration,
	) -> Manifest {
		let shots: Vec<Value> = outcomes.iter().map(shot_entry).collect();
		let mut problems: Vec<String> = library_problems.to_vec();
		problems.extend(world.problems().iter().take(20).cloned());
		Manifest(json!({
			"format": "pzr-render-run/1",
			"producer": PRODUCER,
			"run_id": options.run_id,
			"build_id": pinned_value("steam_build_id"),
			"jar_sha256": pinned_jar_sha256(),
			"command_line": options.command_line,
			"profile": options.profile,
			"resolution": format!("{}x{}", options.size.0, options.size.1),
			"adapter": {"name": context.adapter_name, "backend": context.backend, "software": context.software},
			"seconds": elapsed.as_secs_f64(),
			"shots": shots,
			"known_limits": KNOWN_LIMITS,
			"load_problems": problems,
		}))
	}

	pub fn write(
		&self,
		folder: &Path,
	) -> Result<(), String> {
		let text = serde_json::to_string_pretty(&self.0).map_err(|e| e.to_string())?;
		std::fs::write(folder.join("meta.json"), text + "\n").map_err(|e| e.to_string())
	}
}

fn shot_entry(outcome: &ShotOutcome) -> Value {
	match &outcome.result {
		Ok(r) => json!({
			"shot": outcome.shot_name, "ok": r.checks_ok, "seconds": r.seconds, "sprites": r.stats.sprites_drawn,
			"squares": r.stats.squares, "missing_sprites": r.stats.missing_sprites,
			"atlas": [r.stats.atlas_size.0, r.stats.atlas_size.1], "unsupported": r.unsupported,
			"partly_covered_pixels": r.seams.partly_covered_pixels,
			"lamp_glow_pixels": r.seams.lamp_glow_pixels,
			"lamp_glow_under_upper_level_pixels": r.seams.lamp_glow_under_upper_level_pixels,
		}),
		Err(e) => json!({"shot": outcome.shot_name, "ok": false, "error": e}),
	}
}

fn pinned_lock() -> Value {
	std::fs::read_to_string(repo_root().join("research-lock.json"))
		.ok()
		.and_then(|text| serde_json::from_str(&text).ok())
		.unwrap_or(Value::Null)
}

fn pinned_value(key: &str) -> Value {
	pinned_lock()[key].clone()
}

/// The pinned jar's hash from `research-lock.json` (empty when the file cannot be read).
pub fn pinned_jar_sha256() -> String {
	pinned_lock()["jar"]["sha256"].as_str().unwrap_or_default().to_owned()
}
