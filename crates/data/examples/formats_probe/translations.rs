//! Probe `translations`: runs the cases of `tools/parity/data_translations/cases.tsv` through the engine's
//! translator and writes the lines the oracle's probes printed (format: `tools/parity/data_translations/README.md`).

#[path = "translations/ops.rs"]
mod ops;

use std::path::{Path, PathBuf};

use pz_data::translations::language::{Language, read_language_json, sorted_languages};
use pz_data::translations::translator::TranslationSources;

use crate::{dump, json, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_translations.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_translations/cases.tsv";
const CASES_FLAG: &str = "--cases";
/// Where the game's translation folders are, below the install root.
const GAME_TRANSLATE: &str = "media/lua/shared/Translate";
/// Where a mod keeps translation files, below its `common` or version folder.
const MOD_TRANSLATE: &str = "media/lua/shared/Translate";
const MOD_FOLDERS: [&str; 2] = ["common", "42"];

/// One row of the cases file.
pub struct Case {
    pub id: String,
    pub kind: String,
    /// Repository-relative folders of the mods active in the case, in order.
    pub mods: Vec<String>,
    /// The file the case reads: a golden run to replay, or a query script.
    pub input: String,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG])?;
    let cases_path = options
        .extra
        .get(CASES_FLAG)
        .map_or(DEFAULT_CASES.to_owned(), Clone::clone);
    let root = pz_probe_kit::config::repo_root();
    let cases = read_cases(&root.join(cases_path))?;
    let world = World::new(&root, &options.install)?;
    let mut lines = Vec::new();
    for case in &cases {
        let output =
            ops::run_case(case, &world).unwrap_or_else(|e| vec![format!("PROBE ERROR {e}")]);
        let texts: Vec<String> = output.iter().map(|l| json::string(l)).collect();
        lines.push(json::object(&[
            ("case".to_owned(), json::string(&case.id)),
            ("lines".to_owned(), json::array(&texts)),
        ]));
    }
    dump::write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe translations: {} cases written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

/// The folders the cases read.
pub struct World {
    pub root: PathBuf,
    pub game_root: PathBuf,
    pub languages: Vec<Language>,
}

impl World {
    fn new(root: &Path, install: &Path) -> Result<World, String> {
        let game_root = install.join(GAME_TRANSLATE);
        let languages = read_languages(&game_root)?;
        Ok(World {
            root: root.to_owned(),
            game_root,
            languages,
        })
    }

    /// The sources for a case: the game's folder and the translation folders of its mods.
    pub fn sources(&self, mods: &[String]) -> TranslationSources {
        let mut mod_roots = Vec::new();
        for folder in mods {
            for sub in MOD_FOLDERS {
                mod_roots.push(self.root.join(folder).join(sub).join(MOD_TRANSLATE));
            }
        }
        TranslationSources {
            game_root: self.game_root.clone(),
            mod_roots,
        }
    }
}

fn read_languages(game_root: &Path) -> Result<Vec<Language>, String> {
    let entries =
        std::fs::read_dir(game_root).map_err(|e| format!("{}: {e}", game_root.display()))?;
    let mut languages = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Ok(bytes) = std::fs::read(entry.path().join("language.json"))
            && let Some(language) = read_language_json(&name, &String::from_utf8_lossy(&bytes))
        {
            languages.push(language);
        }
    }
    Ok(sorted_languages(languages))
}

fn read_cases(path: &Path) -> Result<Vec<Case>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut cases = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let [id, kind, mods, input, ..] = cells.as_slice() else {
            return Err(format!("bad cases line: {line}"));
        };
        cases.push(Case {
            id: (*id).to_owned(),
            kind: (*kind).to_owned(),
            mods: mods
                .split(';')
                .filter(|m| !m.is_empty())
                .map(str::to_owned)
                .collect(),
            input: (*input).to_owned(),
        });
    }
    Ok(cases)
}
