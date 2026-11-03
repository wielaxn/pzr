//! Probe `mods`: reads the invented mod sets of `tools/parity/data_mods/cases.tsv` and writes the rows the oracle's mod
//! probe printed (format: `tools/parity/data_mods/README.md`).

use std::collections::HashMap;
use std::path::Path;

use pz_data::mods::lua_order::{SERVER_PASSES, lua_files_for_pass};
use pz_data::mods::world::{ModFolder, ModWorld};

use crate::{dump, json, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_mods.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_mods/cases.tsv";
const CASES_FLAG: &str = "--cases";
/// The file the set generator leaves in the mods folder: the `Mods=` list after the oracle's own mod.
const ORDER_FILE: &str = "order.txt";
/// The mod the oracle runner always puts first; it is not part of the sets.
const ORACLE_MOD: &str = "pzr_oracle";

pub fn run(args: &[String]) -> Result<(), String> {
    let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG])?;
    let root = pz_probe_kit::config::repo_root();
    let cases_path = options
        .extra
        .get(CASES_FLAG)
        .map_or(DEFAULT_CASES.to_owned(), Clone::clone);
    let text = std::fs::read_to_string(root.join(cases_path)).map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    for row in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = row.split('\t').collect();
        let [id, mods_dir, prefer, ..] = cells.as_slice() else {
            return Err(format!("bad cases line: {row}"));
        };
        let rows = case_rows(&root.join(mods_dir), prefer)
            .unwrap_or_else(|e| vec![format!("PROBE ERROR {e}")]);
        let encoded: Vec<String> = rows.iter().map(|r| json::string(r)).collect();
        lines.push(json::object(&[
            ("case".to_owned(), json::string(id)),
            ("lines".to_owned(), json::array(&encoded)),
        ]));
    }
    dump::write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe mods: {} cases written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

/// `id=dir,id=dir`: the folder the operating system listed first for a repeated id.
fn parse_prefer(text: &str) -> HashMap<String, String> {
    text.split(',')
        .filter_map(|pair| pair.split_once('='))
        .map(|(id, dir)| (id.to_owned(), dir.to_owned()))
        .collect()
}

fn case_rows(mods_dir: &Path, prefer: &str) -> Result<Vec<String>, String> {
    let world = ModWorld::scan(mods_dir, &parse_prefer(prefer));
    let mut rows: Vec<String> = world
        .folders
        .iter()
        .filter(|f| f.directory != ORACLE_MOD)
        .map(|f| folder_row(&world, f))
        .collect();
    rows.sort();
    let order = std::fs::read_to_string(mods_dir.join(ORDER_FILE))
        .map_err(|e| format!("{ORDER_FILE}: {e}"))?;
    let requested = ModWorld::parse_mods_option(&order.replace(',', ";"));
    let enabled = world.enabled_list(&requested);
    rows.push(format!("ACTIVE {}", enabled.join(",")));
    rows.push(format!("LOG {}", lua_log(&world, &enabled).join(",")));
    Ok(rows)
}

/// The row the oracle's probe prints for a folder.
fn folder_row(world: &ModWorld, folder: &ModFolder) -> String {
    let Some(info) = &folder.info else {
        return format!("DIR {} -> nil", folder.directory);
    };
    let dir = &folder.directory;
    let list = |value: &Option<Vec<String>>| match value {
        None => "nil".to_owned(),
        Some(items) => items
            .iter()
            .map(|i| format!("[{i}]"))
            .collect::<Vec<_>>()
            .join(","),
    };
    let posters: Vec<String> = info.posters.iter().map(|p| format!("{dir}/{p}")).collect();
    let icon = if info.icon.is_empty() {
        String::new()
    } else {
        format!("{dir}/{}", info.icon)
    };
    let bound =
        |b: &Option<pz_data::mods::VersionBound>| b.as_ref().map_or("nil".to_owned(), |b| b.text());
    let available = world.info_is_available(info);
    format!(
        "MOD {dir} | id=[{}] name=[{}] desc=[{}] | author=[{}] modversion=[{}] url=[{}] category=[{}] icon=[{icon}] | posters={} | require={} incompatible={} after={} before={} | available={available} vmin={} vmax={} | packs={} tiledefs={} | commonDir={dir}/common versionDir={dir}/{} source=Mods workshop=[]",
        info.id,
        info.name,
        info.description,
        info.author,
        info.mod_version,
        info.url,
        info.category,
        posters.join(","),
        list(&info.require),
        list(&info.incompatible),
        list(&info.load_after),
        list(&info.load_before),
        bound(&info.version_min),
        bound(&info.version_max),
        info.pack_count,
        info.tile_def_count,
        folder.version_folder
    )
}

/// The markers (the quoted texts) of the Lua files of the enabled mods, shared pass first, then server.
fn lua_log(world: &ModWorld, enabled: &[String]) -> Vec<String> {
    let folders: Vec<&ModFolder> = enabled.iter().filter_map(|id| world.by_id(id)).collect();
    let mut log = Vec::new();
    for pass in SERVER_PASSES {
        for run in lua_files_for_pass(&[], &folders, pass) {
            let text = std::fs::read_to_string(&run.file).unwrap_or_default();
            log.extend(quoted_texts(&text));
        }
    }
    log
}

fn quoted_texts(text: &str) -> Vec<String> {
    let pieces: Vec<&str> = text.split('"').collect();
    (1..pieces.len())
        .step_by(2)
        .filter(|&at| at + 1 < pieces.len())
        .map(|at| pieces[at].to_owned())
        .collect()
}
