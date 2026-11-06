//! Server cases of the options probe (spec server-options.md).

use pz_data_options::ServerOptions;
use pz_data_options::server_start::{
	ServerArgs, default_spawn_points_text, default_spawn_regions_text,
};

use super::{Case, Context, text_map};
use crate::Json;

/// The server name the oracle runner uses; it prefixes the spawn files (F2).
const ORACLE_SERVER_NAME: &str = "pzr_oracle";

pub fn run(case: &Case, context: &Context) -> Result<Vec<(String, Json)>, String> {
	let variant = case.kind.split_once(':').map_or("", |(_, v)| v);
	match variant {
		"table" => Ok(table_fields()),
		"file" => file_case(case, context),
		"spawn_files" => Ok(vec![
			(
				"regions".to_owned(),
				Json::text(default_spawn_regions_text(ORACLE_SERVER_NAME)),
			),
			("points".to_owned(), Json::text(default_spawn_points_text())),
		]),
		other => Err(format!("unknown server case {other}")),
	}
}

fn table_fields() -> Vec<(String, Json)> {
	let options = ServerOptions::new();
	let rows: Vec<Json> = options
		.options()
		.defs()
		.iter()
		.map(|def| {
			Json::object([
				("name".to_owned(), Json::text(&def.name)),
				("type".to_owned(), Json::text(def.kind.table_name())),
				("default".to_owned(), Json::text(def.default.text())),
				("min".to_owned(), Json::from(def.min)),
				("max".to_owned(), Json::from(def.max)),
				("values".to_owned(), def.num_values.into()),
			])
		})
		.collect();
	vec![
		("table".to_owned(), Json::array(rows)),
		("public".to_owned(), public_names(&options)),
	]
}

fn public_names(options: &ServerOptions) -> Json {
	Json::texts(options.public_option_names().iter())
}

/// The inputs are read in order (the runner's header lines, then the test file); the flags go on top.
fn file_case(case: &Case, context: &Context) -> Result<Vec<(String, Json)>, String> {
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
		("ok".to_owned(), ok.into()),
		("values".to_owned(), text_map(&values)),
		("written".to_owned(), Json::text(options.to_ini_text())),
	])
}
