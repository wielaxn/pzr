//! Command-line options shared by the probes: install folder, output file, enabled mods, plus per-probe flags.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::config;

/// The options every probe takes.
pub struct ProbeOptions {
    pub install: PathBuf,
    pub output: PathBuf,
    /// The enabled mods given with `--mod ID=MOD_FOLDER`, in order: id and folder.
    pub mods: Vec<(String, PathBuf)>,
    /// Add to the output file instead of replacing it (`--append`, no value): lets several probes of different
    /// crates write one harness dump.
    pub append: bool,
    /// Values of the probe's own flags, by flag.
    pub extra: HashMap<String, String>,
}

impl ProbeOptions {
    /// The folders of the enabled mods, in order.
    pub fn mod_folders(&self) -> Vec<PathBuf> {
        self.mods.iter().map(|(_, folder)| folder.clone()).collect()
    }
}

const APPEND_FLAG: &str = "--append";

/// Reads `--install DIR`, `--out FILE`, `--append`, `--mod ID=MOD_FOLDER` (repeatable) and the given extra flags,
/// each with one value. Without `--install` the oracle install of `.local/config.toml` is used.
pub fn parse(
    args: &[String],
    default_output: &str,
    extra_flags: &[&str],
) -> Result<ProbeOptions, String> {
    let mut install = None;
    let mut output = config::repo_root().join(default_output);
    let mut mods = Vec::new();
    let mut append = false;
    let mut extra = HashMap::new();
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        if flag == APPEND_FLAG {
            append = true;
            continue;
        }
        let value = rest
            .next()
            .cloned()
            .ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--install" => install = Some(PathBuf::from(value)),
            "--out" => output = PathBuf::from(value),
            "--mod" => mods.push(mod_folder(&value)?),
            other if extra_flags.contains(&other) => {
                extra.insert(other.to_owned(), value);
            }
            other => return Err(format!("unknown option {other}")),
        }
    }
    let install = match install {
        Some(path) => path,
        None => config::oracle_install()?,
    };
    Ok(ProbeOptions {
        install,
        output,
        mods,
        append,
        extra,
    })
}

/// `ID=MOD_FOLDER`: the folder that holds the mod's `common/` and `42/` folders.
fn mod_folder(text: &str) -> Result<(String, PathBuf), String> {
    let (id, folder) = text.split_once('=').ok_or("--mod takes ID=MOD_FOLDER")?;
    Ok((id.to_owned(), PathBuf::from(folder)))
}
