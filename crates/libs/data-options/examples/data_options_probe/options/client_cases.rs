//! Client option cases of the options probe (spec client-options.md).

use pz_data_options::ClientOptions;
use pz_data_options::client::ClientKind;

use super::{Case, Context};
use crate::Json;

/// The language of the machine the oracle ran on (`user.language`); it shows in files that lack `language`.
const SYSTEM_LANGUAGE: &str = "en";

pub fn run(case: &Case, context: &Context) -> Result<Vec<(String, Json)>, String> {
	let variant = case.kind.split_once(':').map_or("", |(_, v)| v);
	match variant {
		"table" => Ok(table_fields()),
		"file" => {
			let mut options = ClientOptions::new();
			let ok = options.read_ini_text(&context.joined(case)?, SYSTEM_LANGUAGE);
			Ok(vec![
				("ok".to_owned(), ok.into()),
				("written".to_owned(), Json::text(options.to_ini_text())),
			])
		}
		"fresh" => Ok(vec![(
			"written".to_owned(),
			Json::text(ClientOptions::fresh_file_text(SYSTEM_LANGUAGE)),
		)]),
		other => Err(format!("unknown client case {other}")),
	}
}

fn table_fields() -> Vec<(String, Json)> {
	let rows: Vec<Json> = ClientOptions::new()
		.defs()
		.iter()
		.map(|def| {
			let (kind, min, max, allowed) = describe(&def.kind);
			Json::object([
				("name".to_owned(), Json::text(&def.name)),
				("type".to_owned(), Json::text(kind)),
				("default".to_owned(), Json::text(&def.default)),
				("min".to_owned(), Json::text(&min)),
				("max".to_owned(), Json::text(&max)),
				("allowed".to_owned(), Json::text(&allowed)),
				(
					"index".to_owned(),
					def.list_index.map_or(Json::Null, Json::from),
				),
			])
		})
		.collect();
	vec![("table".to_owned(), Json::array(rows))]
}

fn describe(kind: &ClientKind) -> (&'static str, String, String, String) {
	match kind {
		ClientKind::Boolean => ("boolean", String::new(), String::new(), String::new()),
		ClientKind::Integer { min, max } => {
			("integer", min.to_string(), max.to_string(), String::new())
		}
		ClientKind::Double { min, max } => {
			("double", min.to_string(), max.to_string(), String::new())
		}
		ClientKind::Text { allowed } => ("string", String::new(), String::new(), allowed.join("|")),
		_ => ("array", String::new(), String::new(), String::new()),
	}
}
