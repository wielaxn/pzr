//! Probe `misc`: the profanity check, workshop tags, bullet tracer files and sprite padding settings, for the cases of
//! `tools/parity/data_misc_formats/cases.tsv` (format: `tools/parity/data_misc_formats/README.md`).

use std::path::Path;

use pz_data::misc_formats::sprite_padding::{
    SpritePadding, default_sprite_padding, read_sprite_padding,
};
use pz_data::misc_formats::tracer::read_tracer_effect;
use pz_data::misc_formats::workshop_tags::read_workshop_tags;
use pz_data::profanity::ProfanityFilter;

use crate::{dump, json, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_misc_formats.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_misc_formats/cases.tsv";
const CASES_FLAG: &str = "--cases";
const PROFANITY_LOCALES: &str = "media/profanity/locales";
const TRACER_FOLDER: &str = "media/effects";

pub fn run(args: &[String]) -> Result<(), String> {
    let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG])?;
    let root = pz_probe_kit::config::repo_root();
    let cases_path = options
        .extra
        .get(CASES_FLAG)
        .map_or(DEFAULT_CASES.to_owned(), Clone::clone);
    let text = read(&root.join(cases_path))?;
    let mut lines = Vec::new();
    for row in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = row.split('\t').collect();
        let [id, kind, input, ..] = cells.as_slice() else {
            return Err(format!("bad cases line: {row}"));
        };
        let rows = run_case(kind, input, &root, &options.install)
            .unwrap_or_else(|e| vec![format!("PROBE ERROR {e}")]);
        let encoded: Vec<String> = rows.iter().map(|r| json::string(r)).collect();
        lines.push(json::object(&[
            ("case".to_owned(), json::string(id)),
            ("lines".to_owned(), json::array(&encoded)),
        ]));
    }
    dump::write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe misc: {} cases written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn run_case(kind: &str, input: &str, root: &Path, install: &Path) -> Result<Vec<String>, String> {
    match kind {
        "profanity_index" | "profanity_text" => profanity(kind, input, root, install),
        "workshop_tags" => {
            let tags = read_workshop_tags(&read(&install.join("media/WorkshopTags.txt"))?);
            Ok(vec![format!("TAGS {} {}", tags.len(), tags.join("|"))])
        }
        "tracer" => tracer(install),
        "sprite_padding" => sprite_padding(install),
        other => Err(format!("unknown case kind {other}")),
    }
}

/// `input` is `<tests file>[;<black list override>]`; tests are JSON strings, one per line.
fn profanity(kind: &str, input: &str, root: &Path, install: &Path) -> Result<Vec<String>, String> {
    let (tests_path, black_override) = input
        .split_once(';')
        .map_or((input, None), |(a, b)| (a, Some(b)));
    let lists = install.join(PROFANITY_LOCALES);
    let black = match black_override {
        Some(path) => read(&root.join(path))?,
        None => read(&lists.join("blacklist_EN.txt"))?,
    };
    let filter = ProfanityFilter::from_lists(
        &black,
        &read(&lists.join("blacklist_contains_EN.txt"))?,
        &read(&lists.join("whitelist_EN.txt"))?,
    );
    let tests = read(&root.join(tests_path))?;
    let mut out = Vec::new();
    for (index, line) in tests.lines().enumerate() {
        let text =
            decode_json_string(line).ok_or_else(|| format!("bad test line {}", index + 1))?;
        let label = if kind == "profanity_index" {
            (index + 1).to_string()
        } else {
            text.clone()
        };
        let message = filter.server_name_message(&text);
        out.push(format!(
            "{label}\t{}\t{}",
            filter.is_flagged(&text),
            message.unwrap_or_else(|| "nil".to_owned())
        ));
    }
    Ok(out)
}

/// A JSON string literal (as Python's `json.dumps` writes it) to its text.
fn decode_json_string(literal: &str) -> Option<String> {
    let inner = literal.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut units: Vec<u16> = Vec::new();
    let mut chars = inner.chars();
    let flush = |units: &mut Vec<u16>, out: &mut String| {
        out.push_str(&String::from_utf16_lossy(units));
        units.clear();
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            flush(&mut units, &mut out);
            out.push(c);
            continue;
        }
        match chars.next()? {
            'u' => {
                let code: String = chars.by_ref().take(4).collect();
                units.push(u16::from_str_radix(&code, 16).ok()?);
            }
            other => {
                flush(&mut units, &mut out);
                out.push(match other {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    c => c,
                });
            }
        }
    }
    flush(&mut units, &mut out);
    Some(out)
}

/// One line per stock tracer file: the file name and the 24 numbers.
fn tracer(install: &Path) -> Result<Vec<String>, String> {
    let folder = install.join(TRACER_FOLDER);
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("bullet_tracer_effect_"))
        .collect();
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let effect = read_tracer_effect(&read(&folder.join(&name))?);
        let numbers: Vec<String> = effect.values.iter().map(|v| format!("{v:?}")).collect();
        out.push(format!("T\t{name}\t{}", numbers.join(" ")));
    }
    Ok(out)
}

fn sprite_padding(install: &Path) -> Result<Vec<String>, String> {
    let stock = read_sprite_padding(&read(&install.join("media/SpritePaddingSettings.xml"))?);
    Ok(vec![
        format!("stock\t{}", padding_text(&stock)),
        format!("defaults\t{}", padding_text(&default_sprite_padding())),
        format!("broken\t{}", padding_text(&read_sprite_padding("<broken"))),
    ])
}

fn padding_text(p: &SpritePadding) -> String {
    let mut parts = Vec::new();
    for (a, b) in p.iso {
        parts.push(format!("{a:?} {b:?}"));
    }
    for (a, b, c, d) in p.floor.into_iter().chain(p.attached) {
        parts.push(format!("{a:?} {b:?} {c:?} {d:?}"));
    }
    parts.join(" | ")
}
