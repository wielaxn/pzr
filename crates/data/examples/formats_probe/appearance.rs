//! Probe `appearance`: runs the cases of `tools/parity/data_appearance/cases.tsv` through the engine's appearance
//! readers and the dressing and hair draws, and writes one JSON line per case (format:
//! `tools/parity/data_appearance/README.md`).

#[path = "appearance/dress.rs"]
mod dress;
#[path = "appearance/hair.rs"]
mod hair;
#[path = "appearance/lines.rs"]
mod lines;
#[path = "appearance/tables.rs"]
mod tables;
#[path = "appearance/world.rs"]
mod world;

use std::collections::HashMap;
use std::path::PathBuf;

use crate::{dump, json, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_appearance.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_appearance/cases.tsv";
const CASES_FLAG: &str = "--cases";
const MODS_FLAG: &str = "--mods-dir";
/// Changes every draw (a robustness check of the statistical comparisons); the default is fixed.
const SEED_FLAG: &str = "--seed";
/// Where `tests/oracle/appearance/build_mods.py` writes the invented mods.
const DEFAULT_MODS_DIR: &str = ".local/scratch/appearance_mods";
/// Where the golden explore runs are.
const GOLDEN_FOLDER: &str = ".local/golden/explore";
const TABLES_KIND: &str = "tables";

/// One row of the cases file.
struct Case {
    id: String,
    kind: String,
    mods: Vec<String>,
    /// Kind-specific cells: for `dress` the outfit, the sex (`female` or `male`) and the count; for `hair` and
    /// `colour` the outfit and the count; for `tables` the golden run that holds the tables.
    cells: Vec<String>,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG, MODS_FLAG, SEED_FLAG])?;
    let root = pz_probe_kit::config::repo_root();
    let cases_path = options
        .extra
        .get(CASES_FLAG)
        .map_or(DEFAULT_CASES, String::as_str);
    let mods_dir = root.join(
        options
            .extra
            .get(MODS_FLAG)
            .map_or(DEFAULT_MODS_DIR, String::as_str),
    );
    let seed: u64 = match options.extra.get(SEED_FLAG) {
        Some(text) => text
            .parse()
            .map_err(|_| format!("{SEED_FLAG} needs a number"))?,
        None => 0,
    };
    let cases = read_cases(&root.join(cases_path))?;
    let tables_case = cases
        .iter()
        .find(|c| c.kind == TABLES_KIND)
        .ok_or("the cases file has no tables row")?;
    let tables = tables::read_tables(&root.join(GOLDEN_FOLDER).join(&tables_case.cells[0]))?;
    let mut worlds: HashMap<String, world::World> = HashMap::new();
    let mut out = Vec::new();
    for case in cases.iter().filter(|c| c.kind != TABLES_KIND) {
        let key = case.mods.join(";");
        if !worlds.contains_key(&key) {
            let mods: Vec<(String, PathBuf)> = case
                .mods
                .iter()
                .map(|m| (m.clone(), mods_dir.join(m)))
                .collect();
            worlds.insert(key.clone(), world::World::load(&options.install, &mods)?);
        }
        out.push(
            run_case(case, &worlds[&key], &tables, &options.install, seed)
                .unwrap_or_else(|e| error_line(case, &e)),
        );
    }
    dump::write_lines(&options.output, out.iter().map(String::as_str))?;
    eprintln!(
        "probe appearance: {} cases written to {}",
        out.len(),
        options.output.display()
    );
    Ok(())
}

fn run_case(
    case: &Case,
    world: &world::World,
    tables: &tables::Tables,
    install: &std::path::Path,
    seed: u64,
) -> Result<String, String> {
    let cell = |index: usize| {
        case.cells
            .get(index)
            .map(String::as_str)
            .ok_or("missing cell".to_owned())
    };
    let count = |index: usize| -> Result<usize, String> {
        cell(index)?.parse().map_err(|_| "bad count".to_owned())
    };
    match case.kind.as_str() {
        "lines" => {
            let texts: Vec<String> = lines::dump_lines(world)
                .iter()
                .map(|l| json::string(l))
                .collect();
            Ok(json::object(&[
                ("case".to_owned(), json::string(&case.id)),
                ("kind".to_owned(), json::string("lines")),
                ("lines".to_owned(), json::array(&texts)),
            ]))
        }
        "decal_files" => Ok(decal_files(&case.id, world, install)),
        "dress" => Ok(dress::run(
            world,
            tables,
            seed,
            &case.id,
            cell(0)?,
            cell(1)? == "female",
            count(2)?,
        )),
        "hair" => Ok(hair::draws(
            world,
            tables,
            seed,
            &case.id,
            cell(0)?,
            count(1)?,
        )),
        "colour" => Ok(hair::colours(
            world,
            tables,
            seed,
            &case.id,
            cell(0)?,
            count(1)?,
        )),
        other => Err(format!("unknown case kind {other}")),
    }
}

fn error_line(case: &Case, message: &str) -> String {
    json::object(&[
        ("case".to_owned(), json::string(&case.id)),
        ("probe_error".to_owned(), json::string(message)),
    ])
}

/// Tab separated: id, kind, mods (`;` separated or `-`), then the kind's cells. Cells hold JSON strings for
/// outfit names so that empty and blank names survive.
fn read_cases(path: &std::path::Path) -> Result<Vec<Case>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut cases = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let [id, kind, mods, rest @ ..] = cells.as_slice() else {
            return Err(format!("bad cases line: {line}"));
        };
        cases.push(Case {
            id: (*id).to_owned(),
            kind: (*kind).to_owned(),
            mods: mods
                .split(';')
                .filter(|m| !m.is_empty() && *m != "-")
                .map(str::to_owned)
                .collect(),
            cells: rest.iter().map(|c| unquote(c)).collect(),
        });
    }
    Ok(cases)
}

/// A cell written as `"text"` is the text inside the quotes (so that blank text can be written); others as is.
fn unquote(cell: &str) -> String {
    cell.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(cell)
        .to_owned()
}

/// D5: every decal file of the install, read: texture, rectangle and whether it is usable.
fn decal_files(case_id: &str, world: &world::World, install: &std::path::Path) -> String {
    let folder = install.join(pz_data::appearance::decals::DECAL_FOLDER);
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| {
                    entry
                        .file_name()
                        .to_str()?
                        .strip_suffix(".xml")
                        .map(str::to_owned)
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let lines: Vec<String> = names
        .iter()
        .map(
            |name| match pz_data::appearance::data::read_decal_file(&world.sources, name) {
                Some(file) => json::string(&format!(
                    "{name}\t{}\t{}\t{}\t{}\t{}\t{}",
                    file.texture,
                    file.x,
                    file.y,
                    file.width,
                    file.height,
                    file.is_usable()
                )),
                None => json::string(&format!("{name}\tunreadable")),
            },
        )
        .collect();
    json::object(&[
        ("case".to_owned(), json::string(case_id)),
        ("kind".to_owned(), json::string("decal_files")),
        ("lines".to_owned(), json::array(&lines)),
    ])
}
