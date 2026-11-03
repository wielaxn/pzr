//! The install files and world settings the item dump needs besides the scripts
//! (spec item-derived-properties.md "Inputs").

use std::path::{Path, PathBuf};

use pz_data::tables::{ClothingTable, FILE_GUID_TABLE_PATH, ITEM_NAME_TABLE_PATH, ItemNameTable};

use crate::dump::read_install_text;
/// The sandbox option read for D15.
const DISCOMFORT_FACTOR_OPTION: &str = "DiscomfortFactor";

/// Lookup tables of the install and the world's settings.
pub struct ItemInputs {
    pub names: ItemNameTable,
    pub clothing: ClothingTable,
    pub discomfort_factor: f64,
    /// Where the factor came from, for the probe's message.
    pub discomfort_source: String,
}

/// Reads the name table and the clothing table from the install, and the discomfort factor: given directly, or
/// read from a sandbox settings file. One of the two is required, so the factor is never a hidden input.
pub fn read_inputs(
    install: &Path,
    sandbox_vars: Option<PathBuf>,
    discomfort_factor: Option<&str>,
) -> Result<ItemInputs, String> {
    let names = ItemNameTable::from_json(&read_install_text(install, ITEM_NAME_TABLE_PATH)?);
    let clothing =
        ClothingTable::from_base_game_xml(&read_install_text(install, FILE_GUID_TABLE_PATH)?);
    let (discomfort_factor, discomfort_source) = match (discomfort_factor, sandbox_vars) {
        (Some(text), _) => (
            text.parse()
                .map_err(|_| format!("--discomfort-factor {text} is not a number"))?,
            "given".to_owned(),
        ),
        (None, Some(path)) => (factor_from_sandbox_file(&path)?, path.display().to_string()),
        (None, None) => return Err("give --discomfort-factor F or --sandbox-vars FILE".to_owned()),
    };
    Ok(ItemInputs {
        names,
        clothing,
        discomfort_factor,
        discomfort_source,
    })
}

fn factor_from_sandbox_file(path: &Path) -> Result<f64, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    sandbox_option(&String::from_utf8_lossy(&bytes), DISCOMFORT_FACTOR_OPTION)
        .ok_or_else(|| format!("{} has no {DISCOMFORT_FACTOR_OPTION}", path.display()))
}

/// The number on a `Name = value,` line of a sandbox settings file. Only reads that line shape; the file is never
/// run as Lua.
fn sandbox_option(text: &str, name: &str) -> Option<f64> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == name).then(|| value.trim().trim_end_matches(',').trim().parse().ok())?
    })
}
