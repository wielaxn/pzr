//! Offscreen render mode of the vanilla view: reads scene files (docs/dev/tool-formats.md, section 1) and writes
//! `<shot>.png`, `<shot>.json` (the sidecar) and `meta.json` into an output folder. No window is opened.
//!
//! ```text
//! vanilla_offscreen --scene NAME_OR_PATH [--scene ...] [--scene-list FILE] [--out DIR] [--size 1280x720] [--install DIR]
//!                   [--software] [--run-id ID] [--only TEXT]
//! ```
//!
//! `NAME` is a file of `tools/oracle/screen_scenes/`; anything with a `/` or a `.json` ending is a path;
//! `--scene-list` reads one such name per line. `--only`
//! keeps the shots whose name contains the text. Exit status 0 only when every shot wrote its files and every
//! check of its sidecar passed.

mod manifest;
mod options;
mod shot_run;

use std::process::ExitCode;
use std::time::Instant;

use pz_render_shared::scene::SceneFile;
use pz_render_shared::sprites::SpriteLibrary;
use pz_render_shared::world::WorldSource;
use pz_render_vanilla::{GpuContext, TileRenderer};

use manifest::Manifest;
use options::Options;
use shot_run::ShotOutcome;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Options::parse(&args).and_then(run) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("vanilla_offscreen: {message}");
            ExitCode::from(2)
        }
    }
}

/// Renders every shot; true when all of them passed.
fn run(options: Options) -> Result<bool, String> {
    let started = Instant::now();
    let scenes = load_scenes(&options)?;
    std::fs::create_dir_all(&options.out)
        .map_err(|e| format!("cannot create {}: {e}", options.out.display()))?;
    let context = GpuContext::open(options.adapter).map_err(|e| e.to_string())?;
    eprintln!(
        "adapter: {} ({}){}",
        context.adapter_name,
        context.backend,
        if context.software { ", software" } else { "" }
    );
    let load_started = Instant::now();
    let mut world = WorldSource::open(&options.install)?;
    let mut library = SpriteLibrary::open(&options.install);
    eprintln!(
        "world and packs loaded in {:.1} s",
        load_started.elapsed().as_secs_f64()
    );
    let renderer = TileRenderer::new(&context);
    let mut outcomes: Vec<ShotOutcome> = Vec::new();
    for scene in &scenes {
        for shot in scene.shots().iter().filter(|s| options.wants(&s.shot_name)) {
            let outcome =
                shot_run::render_shot(shot, &options, &mut world, &mut library, &renderer);
            eprintln!("{}", outcome.summary());
            outcomes.push(outcome);
        }
    }
    let manifest = Manifest::new(
        &options,
        &context,
        &world,
        &library,
        &outcomes,
        started.elapsed(),
    );
    manifest.write(&options.out)?;
    let passed = outcomes.iter().filter(|o| o.passed()).count();
    eprintln!(
        "{passed} of {} shots passed; output in {}",
        outcomes.len(),
        options.out.display()
    );
    Ok(passed == outcomes.len() && !outcomes.is_empty())
}

fn load_scenes(options: &Options) -> Result<Vec<SceneFile>, String> {
    if options.scenes.is_empty() {
        return Err("give at least one --scene".to_owned());
    }
    options
        .scenes
        .iter()
        .map(|path| SceneFile::from_path(path).map_err(|e| e.to_string()))
        .collect()
}
