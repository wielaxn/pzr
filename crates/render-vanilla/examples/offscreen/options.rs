//! The command line of the offscreen example.

use std::path::{Path, PathBuf};

use pz_render_vanilla::AdapterPreference;

const CONFIG_FILE: &str = ".local/config.toml";
const DEFAULT_SIZE: (u32, u32) = (1280, 720);
const SCENES_FOLDER: &str = "tools/oracle/screen_scenes";
const RENDERS_FOLDER: &str = ".local/renders";

/// What the command line asked for.
pub struct Options {
    pub scenes: Vec<PathBuf>,
    pub out: PathBuf,
    pub size: (u32, u32),
    pub install: PathBuf,
    pub adapter: AdapterPreference,
    pub run_id: String,
    pub only: Option<String>,
    pub command_line: Vec<String>,
}

impl Options {
    pub fn parse(args: &[String]) -> Result<Options, String> {
        let mut scenes = Vec::new();
        let mut out = None;
        let mut size = DEFAULT_SIZE;
        let mut install = None;
        let mut adapter = AdapterPreference::Automatic;
        let mut run_id = None;
        let mut only = None;
        let mut rest = args.iter();
        while let Some(flag) = rest.next() {
            if flag == "--software" {
                adapter = AdapterPreference::SoftwareOnly;
                continue;
            }
            let value = rest.next().ok_or(format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--scene" => scenes.push(scene_path(value)),
                "--scene-list" => scenes.extend(scene_list(value)?),
                "--out" => out = Some(PathBuf::from(value)),
                "--size" => size = parse_size(value)?,
                "--install" => install = Some(PathBuf::from(value)),
                "--run-id" => run_id = Some(value.clone()),
                "--only" => only = Some(value.clone()),
                other => return Err(format!("unknown option {other}")),
            }
        }
        let run_id = run_id.unwrap_or_else(default_run_id);
        Ok(Options {
            scenes,
            out: out.unwrap_or_else(|| repo_root().join(RENDERS_FOLDER).join(&run_id)),
            size,
            install: match install {
                Some(path) => path,
                None => oracle_install()?,
            },
            adapter,
            run_id,
            only,
            command_line: args.to_vec(),
        })
    }

    /// Whether a shot passes the `--only` filter.
    pub fn wants(&self, shot_name: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|text| shot_name.contains(text.as_str()))
    }
}

/// A bare name is a file of the committed scene folder; anything else is a path.
fn scene_path(value: &str) -> PathBuf {
    if value.contains('/') || value.ends_with(".json") {
        return PathBuf::from(value);
    }
    repo_root()
        .join(SCENES_FOLDER)
        .join(format!("{value}.json"))
}

/// A text file with one scene name or path per line; blank lines and lines starting with `#` are skipped.
fn scene_list(path: &str) -> Result<Vec<PathBuf>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(scene_path)
        .collect())
}

fn parse_size(text: &str) -> Result<(u32, u32), String> {
    let (width, height) = text.split_once('x').ok_or("--size is WIDTHxHEIGHT")?;
    let number = |t: &str| t.parse::<u32>().map_err(|_| format!("bad size {text:?}"));
    Ok((number(width)?, number(height)?))
}

fn default_run_id() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!("offscreen-{seconds}")
}

/// The repository root: two levels above this crate's manifest.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The `oracle` path of the `[install]` table of `.local/config.toml` (simple `key = "value"` lines only).
fn oracle_install() -> Result<PathBuf, String> {
    let path = repo_root().join(CONFIG_FILE);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut in_install = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_install = line == "[install]";
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if in_install && key.trim() == "oracle" {
            return Ok(PathBuf::from(value.trim().trim_matches('"')));
        }
    }
    Err(format!(
        "{} has no [install] oracle = \"...\"; give --install DIR",
        path.display()
    ))
}
