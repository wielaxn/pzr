//! Server cases of the options probe (spec server-options.md).

use pz_data::options::ServerOptions;
use pz_data::options::server_start::{
    ServerArgs, default_spawn_points_text, default_spawn_regions_text,
};

use super::{Case, Context, text_map};
use crate::json;

/// The server name the oracle runner uses; it prefixes the spawn files (F2).
const ORACLE_SERVER_NAME: &str = "pzr_oracle";

pub fn run(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let variant = case.kind.split_once(':').map_or("", |(_, v)| v);
    match variant {
        "table" => Ok(table_fields()),
        "file" => file_case(case, context),
        "spawn_files" => Ok(vec![
            (
                "regions".to_owned(),
                json::string(&default_spawn_regions_text(ORACLE_SERVER_NAME)),
            ),
            (
                "points".to_owned(),
                json::string(&default_spawn_points_text()),
            ),
        ]),
        other => Err(format!("unknown server case {other}")),
    }
}

fn table_fields() -> Vec<(String, String)> {
    let options = ServerOptions::new();
    let rows: Vec<String> = options
        .options()
        .defs()
        .iter()
        .map(|def| {
            json::object(&[
                ("name".to_owned(), json::string(&def.name)),
                ("type".to_owned(), json::string(def.kind.table_name())),
                ("default".to_owned(), json::string(&def.default.text())),
                ("min".to_owned(), def.min.to_string()),
                ("max".to_owned(), def.max.to_string()),
                ("values".to_owned(), def.num_values.to_string()),
            ])
        })
        .collect();
    vec![
        ("table".to_owned(), json::array(&rows)),
        ("public".to_owned(), json::array(&public_names(&options))),
    ]
}

fn public_names(options: &ServerOptions) -> Vec<String> {
    options
        .public_option_names()
        .iter()
        .map(|n| json::string(n))
        .collect()
}

/// The inputs are read in order (the runner's header lines, then the test file); the flags go on top.
fn file_case(case: &Case, context: &Context) -> Result<Vec<(String, String)>, String> {
    let mut options = ServerOptions::new();
    let ok = options.load_ini_text(&context.joined(case)?);
    let flags = ServerArgs::parse(&case.args).map_err(|e| format!("{e:?}"))?;
    flags.apply_to(&mut options);
    let values: Vec<(String, String)> = options
        .options()
        .defs()
        .iter()
        .zip(options.options().values())
        .map(|(def, value)| (def.name.clone(), value.text()))
        .collect();
    Ok(vec![
        ("ok".to_owned(), ok.to_string()),
        ("values".to_owned(), text_map(&values)),
        ("written".to_owned(), json::string(&options.to_ini_text())),
    ])
}
