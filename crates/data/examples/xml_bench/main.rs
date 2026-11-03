//! Benchmark and comparison of the in-house XML reader against quick-xml, roxmltree and xmlparser on the install's
//! files (docs/plans/spikes/xml-crates.md). The candidates are dev-dependencies only.
//!
//! `cargo run --release -p pz-data --example xml_bench -- <install> <bench|equal|fuzz|cases|deep|slow>`
//! Pin it to one idle core for timings: `taskset -c 5 ...`.

mod adapters;
mod checks;

use std::path::{Path, PathBuf};
use std::time::Instant;

use adapters::{READERS, tokenize_only};

const REPETITIONS: usize = 7;
const PASSES_PER_REPETITION: usize = 5;
/// The folders the engine reads today (spec data.animsets.format.001, data.actiongroups.format.001).
const ENGINE_FOLDERS: [&str; 2] = ["media/AnimSets", "media/actiongroups"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let install = PathBuf::from(args.first().map_or(".local/oracle-install", String::as_str));
    match args.get(1).map(String::as_str) {
        Some("bench") => bench(&engine_files(&install)),
        Some("equal") => checks::equality(&engine_files(&install), &other_files(&install)),
        Some("fuzz") => checks::fuzz(&engine_files(&install)),
        Some("cases") => checks::cases(),
        Some("slow") => checks::slow_inputs(),
        Some("deep") => checks::deep_children(),
        Some("deep-child") => checks::deep_child(&args[2], args[3].parse().unwrap_or(0)),
        _ => eprintln!("usage: xml_bench <install> <bench|equal|fuzz|cases|deep|slow>"),
    }
}

/// The text of every `.xml` file below a folder, read like `XmlTree::read_folder` does.
fn read_xml_files(root: &Path, skip: &[PathBuf]) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for path in entries.flatten().map(|e| e.path()) {
            if skip.contains(&path) {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("xml"))
            {
                let text =
                    String::from_utf8_lossy(&std::fs::read(&path).unwrap_or_default()).into_owned();
                files.push((path.display().to_string(), text));
            }
        }
    }
    files.sort();
    files
}

fn engine_files(install: &Path) -> Vec<(String, String)> {
    ENGINE_FOLDERS
        .iter()
        .flat_map(|f| read_xml_files(&install.join(f), &[]))
        .collect()
}

/// Every other XML file under `media` (items, clothing, maps, ...), which the engine does not read yet.
fn other_files(install: &Path) -> Vec<(String, String)> {
    let skip: Vec<PathBuf> = ENGINE_FOLDERS.iter().map(|f| install.join(f)).collect();
    read_xml_files(&install.join("media"), &skip)
}

fn median(sorted: &[f64]) -> f64 {
    sorted[sorted.len() / 2]
}

fn bench(files: &[(String, String)]) {
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let bytes: usize = files.iter().map(|(_, t)| t.len()).sum();
    println!("load average at start: {}", load.trim());
    println!("{} files, {:.2} MB", files.len(), bytes as f64 / 1e6);

    let one_pass = |name: &str, read: adapters::Reader| -> f64 {
        let start = Instant::now();
        for (_, text) in files {
            let _ = std::hint::black_box(if name == "tokenize" {
                Err(String::new())
            } else {
                read(text)
            });
        }
        start.elapsed().as_secs_f64() * 1e3
    };
    let mut times: Vec<Vec<f64>> = vec![Vec::new(); READERS.len()];
    let mut raw: Vec<Vec<f64>> = vec![Vec::new(); READERS.len()];
    for (_, read) in READERS {
        one_pass("", read); // warm up
    }
    for _ in 0..REPETITIONS {
        for (i, (name, read)) in READERS.iter().enumerate() {
            let total: f64 = (0..PASSES_PER_REPETITION)
                .map(|_| one_pass(name, *read))
                .sum();
            times[i].push(total / PASSES_PER_REPETITION as f64);
            let start = Instant::now();
            for _ in 0..PASSES_PER_REPETITION {
                for (_, text) in files {
                    std::hint::black_box(tokenize_only(name, text));
                }
            }
            raw[i].push(start.elapsed().as_secs_f64() * 1e3 / PASSES_PER_REPETITION as f64);
        }
    }
    println!(
        "\nwhole-set parse into Element trees, ms per pass (median, min, max over {REPETITIONS} repetitions of {PASSES_PER_REPETITION} passes)"
    );
    let baseline = sorted(&times[0]);
    for (i, (name, _)) in READERS.iter().enumerate() {
        let s = sorted(&times[i]);
        println!(
            "  {name:<10} median {:7.2}  min {:7.2}  max {:7.2}  MB/s {:6.0}  speed vs in-house {:.2}x",
            median(&s),
            s[0],
            s[s.len() - 1],
            bytes as f64 / 1e6 / (median(&s) / 1e3),
            median(&baseline) / median(&s)
        );
    }
    println!(
        "\nthe crate alone, no Element tree built (quick-xml: events; roxmltree: its DOM; xmlparser: tokens), ms per pass"
    );
    for (i, (name, _)) in READERS.iter().enumerate().skip(1) {
        let s = sorted(&raw[i]);
        println!(
            "  {name:<10} median {:7.2}  min {:7.2}  max {:7.2}",
            median(&s),
            s[0],
            s[s.len() - 1]
        );
    }
}

fn sorted(values: &[f64]) -> Vec<f64> {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    v
}
