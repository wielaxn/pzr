//! Sandbox cases of the options probe (spec sandbox-options.md).

use pz_data::options::mod_options::read_mod_option_file;
use pz_data::options::sandbox::files::PresetConstants;
use pz_data::options::{OptionDef, SandboxOptions};

use super::{Case, Context, text_map};
use crate::json;

pub fn run(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let variant = case.kind.split_once(':').map_or("", |(_, v)| v);
    match variant {
        "table" => Ok(table_fields()),
        "file" => file_case(case, context),
        "preset" => preset_case(case, context),
        "saved_preset" => saved_preset_case(case, context),
        "zombies" => zombies_case(case, context),
        "mod" => mod_case(case, context),
        "save_write" => save_write_case(case, context),
        "world" => world_case(case, context),
        other => Err(format!("unknown sandbox case {other}")),
    }
}

fn table_fields() -> Vec<(String, String)> {
    let options = SandboxOptions::new();
    vec![(
        "table".to_owned(),
        json::array(&option_rows(options.options().defs())),
    )]
}

fn option_rows(defs: &[OptionDef]) -> Vec<String> {
    defs.iter().map(option_row).collect()
}

fn option_row(def: &OptionDef) -> String {
    let nullable = |text: Option<&String>| text.map_or("null".to_owned(), |t| json::string(t));
    json::object(&[
        ("name".to_owned(), json::string(&def.name)),
        ("type".to_owned(), json::string(def.kind.table_name())),
        ("table".to_owned(), nullable(def.table.as_ref())),
        ("short".to_owned(), json::string(&def.short_name)),
        ("default".to_owned(), json::string(&def.default.text())),
        ("min".to_owned(), def.min.to_string()),
        ("max".to_owned(), def.max.to_string()),
        ("values".to_owned(), def.num_values.to_string()),
        ("page".to_owned(), nullable(def.page.as_ref())),
        ("custom".to_owned(), def.custom.to_string()),
        ("name_key".to_owned(), json::string(&def.name_key)),
        ("value_key".to_owned(), json::string(&def.value_key)),
    ])
}

fn values_field(options: &SandboxOptions) -> (String, String) {
    ("values".to_owned(), text_map(&options.value_texts()))
}

fn ok_field(ok: bool) -> (String, String) {
    ("ok".to_owned(), ok.to_string())
}

fn file_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let text = context.joined(case)?;
    let mut options = SandboxOptions::new();
    let outcome = options.load_server_file(&text);
    let mut fields = vec![ok_field(outcome.is_ok()), values_field(&options)];
    if outcome.is_ok() {
        fields.push((
            "written".to_owned(),
            json::string(&options.to_server_file_text()),
        ));
    }
    Ok(fields)
}

fn preset_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let [preset, defines] = case.inputs.as_slice() else {
        return Err("preset case needs the preset file and the constants file".to_owned());
    };
    let constants = PresetConstants::from_defines_text(&context.text(defines)?);
    let mut options = SandboxOptions::new();
    let outcome = options.load_preset_file(&context.text(preset)?, &constants);
    Ok(vec![ok_field(outcome.is_ok()), values_field(&options)])
}

fn saved_preset_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let mut options = SandboxOptions::new();
    let ok = options.load_saved_preset(&context.joined(case)?);
    let mut fields = vec![ok_field(ok), values_field(&options)];
    fields.push((
        "written".to_owned(),
        json::string(&options.to_saved_preset_text()),
    ));
    Ok(fields)
}

/// Inputs: an optional server file, then the old zombie file.
fn zombies_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let mut options = SandboxOptions::new();
    let (zombies, before) = case
        .inputs
        .split_last()
        .ok_or("zombies case needs a file")?;
    if let Some(file) = before.first() {
        let _ = options.load_server_file(&context.text(file)?);
    }
    options.apply_zombies_file(&context.text(zombies)?);
    Ok(vec![ok_field(true), values_field(&options)])
}

fn mod_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let text = context.joined(case)?;
    let Ok(file) = read_mod_option_file(&text) else {
        return Ok(vec![
            ok_field(false),
            ("options".to_owned(), "[]".to_owned()),
        ]);
    };
    let mut options = SandboxOptions::new();
    options.add_mod_options(file);
    let stock = SandboxOptions::new().options().len();
    let rows = option_rows(&options.options().defs()[stock..]);
    Ok(vec![
        ok_field(true),
        ("count".to_owned(), options.options().len().to_string()),
        ("options".to_owned(), json::array(&rows)),
    ])
}

/// The bytes the save would hold for the options a server file gives, as hex.
fn save_write_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let mut options = SandboxOptions::new();
    let _ = options.load_server_file(&context.joined(case)?);
    let bytes = options.to_save_bytes("Apocalypse");
    Ok(vec![("hex".to_owned(), json::string(&hex(&bytes)))])
}

/// Inputs: an optional server file, then a save file. The save wins (F7).
fn world_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let mut options = SandboxOptions::new();
    let (save, before) = case.inputs.split_last().ok_or("world case needs a save")?;
    if let Some(file) = before.first() {
        let _ = options.load_server_file(&context.text(file)?);
    }
    let preset = options.load_save_bytes(&context.bytes(save)?);
    Ok(vec![
        ok_field(preset.is_ok()),
        values_field(&options),
        (
            "preset".to_owned(),
            json::string(&preset.unwrap_or_default()),
        ),
    ])
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
