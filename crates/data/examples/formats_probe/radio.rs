//! Probe `radio`: builds the radio world of the cases in `tools/parity/data_radio/cases.tsv` and writes the lines of
//! the oracle's radio dump (format: `tools/parity/data_radio/README.md`).

use std::path::{Path, PathBuf};

use pz_core::WorldRng;
use pz_data::radio::{
    RadioChannel, RadioSource, RadioWorld, build_radio_world, mod_radio_files, radio_files_below,
};
use pz_data::translations::language::{DEFAULT_LANGUAGE, language_stack};
use pz_data::translations::translator::{TranslationSources, Translator};

use crate::{dump, json, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_radio.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_radio/cases.tsv";
const CASES_FLAG: &str = "--cases";
const GAME_RADIO: &str = "media/radio";
const GAME_TRANSLATE: &str = "media/lua/shared/Translate";
const MOD_TRANSLATE: &str = "media/lua/shared/Translate";
const MOD_FOLDERS: [&str; 2] = ["common", "42"];
const SEED_FLAG: &str = "--seed";
/// How many times the distribution cases build the world.
const DRAW_RUNS: u64 = 40;

struct Case {
    id: String,
    kind: String,
    mods: Vec<String>,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG, SEED_FLAG])?;
    let root = pz_probe_kit::config::repo_root();
    let cases_path = options
        .extra
        .get(CASES_FLAG)
        .map_or(DEFAULT_CASES.to_owned(), Clone::clone);
    let seed = options
        .extra
        .get(SEED_FLAG)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let cases = read_cases(&root.join(cases_path))?;
    let mut lines = Vec::new();
    for case in &cases {
        let texts = run_case(case, &root, &options.install, seed)
            .unwrap_or_else(|e| vec![format!("PROBE ERROR {e}")]);
        let encoded: Vec<String> = texts.iter().map(|l| json::string(l)).collect();
        lines.push(json::object(&[
            ("case".to_owned(), json::string(&case.id)),
            ("lines".to_owned(), json::array(&encoded)),
        ]));
    }
    dump::write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe radio: {} cases written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

fn read_cases(path: &Path) -> Result<Vec<Case>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut cases = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let [id, kind, mods, ..] = cells.as_slice() else {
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
        });
    }
    Ok(cases)
}

fn run_case(case: &Case, root: &Path, install: &Path, seed: u64) -> Result<Vec<String>, String> {
    let translator = english_translator(root, install, &case.mods);
    let line_text = |id: &str| {
        let key = format!("{}{id}", pz_data::radio::reader::LINE_TEXT_KEY_PREFIX);
        translator.get_text(&key, &[]).unwrap_or(key)
    };
    let sources = radio_sources(root, install, &case.mods)?;
    match case.kind.as_str() {
        "dump" => {
            let world = build_radio_world(&sources, &line_text, &mut WorldRng::from_seed(seed))
                .unwrap_or_default();
            Ok(dump_lines(&world))
        }
        "refetch" => {
            let world = build_radio_world(&sources, &line_text, &mut WorldRng::from_seed(seed))
                .unwrap_or_default();
            Ok(refetch_lines(&world))
        }
        "draws" => Ok(draw_lines(&sources, &line_text, seed)),
        other => Err(format!("unknown case kind {other}")),
    }
}

/// The English translator with the case's mods applied (the radio set-up runs after the mods are active).
fn english_translator(root: &Path, install: &Path, mods: &[String]) -> Translator {
    let mut mod_roots = Vec::new();
    for folder in mods {
        for sub in MOD_FOLDERS {
            mod_roots.push(root.join(folder).join(sub).join(MOD_TRANSLATE));
        }
    }
    let sources = TranslationSources {
        game_root: install.join(GAME_TRANSLATE),
        mod_roots,
    };
    Translator::load(&sources, &language_stack(&[], DEFAULT_LANGUAGE), None).0
}

/// The game's files, then each mod's in the order of the hash rule.
fn radio_sources(root: &Path, install: &Path, mods: &[String]) -> Result<Vec<RadioSource>, String> {
    let mut sources = Vec::new();
    let game = install
        .join(GAME_RADIO)
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    let game_base = game.ok_or("install path has no media folder")?;
    for (_, path) in radio_files_below(&game_base) {
        sources.push(read_source(&path, true)?);
    }
    for folder in mods {
        let base: PathBuf = root.join(folder);
        for path in mod_radio_files(&base.join(MOD_FOLDERS[0]), &base.join(MOD_FOLDERS[1])) {
            sources.push(read_source(&path, false)?);
        }
    }
    Ok(sources)
}

fn read_source(path: &Path, vanilla: bool) -> Result<RadioSource, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(RadioSource {
        text: String::from_utf8_lossy(&bytes).into_owned(),
        vanilla,
    })
}

fn enc(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

/// C, N, S, X, B and L lines of every channel, like the oracle's dump.
fn dump_lines(world: &RadioWorld) -> Vec<String> {
    let mut out = vec![format!("COUNT\t{}", world.channels.len())];
    for channel in &world.channels {
        out.push(channel_line(channel));
        out.push(format!("N\t{}\t{}", channel.frequency, enc(&channel.name)));
        for script in &channel.scripts {
            let freq = channel.frequency;
            out.push(format!(
                "S\t{freq}\t{}\t{}\t{}\t{}\t{}\t{}",
                enc(&script.name),
                script.guid,
                script.loop_min,
                script.loop_max,
                script.broadcasts.len(),
                script.exit_options.len()
            ));
            for exit in &script.exit_options {
                out.push(format!(
                    "X\t{freq}\t{}\t{}\t{}\t{}",
                    enc(&script.name),
                    enc(&exit.script),
                    exit.chance,
                    exit.delay
                ));
            }
            for (index, broadcast) in script.broadcasts.iter().enumerate() {
                out.push(format!(
                    "B\t{freq}\t{}\t{}\t{}\t{}\t{}\t{}",
                    enc(&script.name),
                    index + 1,
                    broadcast.id,
                    broadcast.start_minute,
                    broadcast.end_minute,
                    broadcast.lines.len()
                ));
                if broadcast.advert_script.is_some() {
                    out.push(format!("E\t{freq}\t{}\t{}", enc(&script.name), index + 1));
                }
                for (number, line) in broadcast.lines.iter().enumerate() {
                    out.push(format!(
                        "L\t{freq}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        enc(&script.name),
                        index + 1,
                        number + 1,
                        enc(&line.text),
                        line.red,
                        line.green,
                        line.blue,
                        enc(&line.effects),
                        line.custom_air_time.is_some(),
                        line.air_time
                    ));
                }
            }
        }
    }
    out
}

fn channel_line(channel: &RadioChannel) -> String {
    format!(
        "C\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        channel.frequency,
        enc(&channel.name),
        channel.category,
        channel.is_television(),
        channel.guid,
        channel.vanilla,
        channel.current_script.as_deref().unwrap_or("<nil>"),
        channel.current_loop,
        channel.max_loops
    )
}

/// `L` lines of the first script of channel 170000, as the re-fetch probe prints them, and the channel count.
fn refetch_lines(world: &RadioWorld) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(script) = world.channel(170_000).and_then(|c| c.script("main")) {
        let mut number = 0;
        for broadcast in &script.broadcasts {
            for line in &broadcast.lines {
                number += 1;
                out.push(format!(
                    "L\t{number}\t{}\t{}\t{}",
                    enc(&line.text),
                    line.custom_air_time.is_some(),
                    g9(line.air_time)
                ));
            }
        }
    }
    out.push(format!("channels {}", world.channels.len()));
    out
}

/// `%.9g` of a 32-bit number.
fn g9(value: f32) -> String {
    let wide = f64::from(value);
    if wide == 0.0 {
        return "0".to_owned();
    }
    let exponent = wide.abs().log10().floor() as i32;
    if (-5..9).contains(&exponent) {
        let decimals = (8 - exponent).max(0) as usize;
        let text = format!("{wide:.decimals$}");
        return if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            text
        };
    }
    let text = format!("{wide:.8e}");
    let (mantissa, power) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
    let power: i32 = power.parse().unwrap_or(0);
    format!(
        "{mantissa}e{}{:02}",
        if power < 0 { '-' } else { '+' },
        power.abs()
    )
}

/// Many builds of the world for the distributions: `D\t<kind>\t<value>` per advert decision and per loop count.
fn draw_lines(
    sources: &[RadioSource],
    line_text: &dyn Fn(&str) -> String,
    seed: u64,
) -> Vec<String> {
    let mut out = Vec::new();
    for run in 0..DRAW_RUNS {
        let mut rng = WorldRng::from_seed(seed.wrapping_add(run));
        let Ok(world) = build_radio_world(sources, line_text, &mut rng) else {
            continue;
        };
        for channel in &world.channels {
            if let Some(script) = channel
                .current_script
                .as_deref()
                .and_then(|n| channel.script(n))
            {
                out.push(format!(
                    "D\tloop\t{}\t{}\t{}",
                    script.loop_min, script.loop_max, channel.max_loops
                ));
            }
            for script in &channel.scripts {
                for broadcast in broadcasts_with_advert(script) {
                    let kind = match broadcast.segment {
                        None => "none",
                        Some(s) if s.place == pz_data::radio::types::SegmentPlace::Before => {
                            "before"
                        }
                        Some(_) => "after",
                    };
                    out.push(format!("D\tadvert\t{kind}"));
                }
            }
        }
    }
    out
}

fn broadcasts_with_advert(
    script: &pz_data::radio::RadioScript,
) -> impl Iterator<Item = &pz_data::radio::Broadcast> {
    script
        .broadcasts
        .iter()
        .filter(|b| b.advert_script.is_some())
}
