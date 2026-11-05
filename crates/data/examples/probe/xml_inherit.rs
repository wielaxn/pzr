//! Probe `xml-inherit`: every XML file of some folders read with `x_include` and `x_extends` resolved, for harness
//! `xml_inherit` (format in `tools/parity/xml_inherit/README.md`; rules: spec `spec/data/anim-sets.md` X1 to X5).
//!
//! ```text
//! probe xml-inherit [--install DIR] [--out FILE] [--cases DIR]
//! ```
//!
//! The folders are the install's `media/AnimSets` and `media/actiongroups`, and every folder inside `--cases`.

use std::path::{Path, PathBuf};

use pz_data::animsets::{InheritError, XmlTree};
use pz_data::xml::Element;
use pz_probe_kit::json;

use crate::dump::write_lines;
use crate::options;

const DEFAULT_OUTPUT: &str = ".local/engine/xml_inherit.jsonl";
const INSTALL_TREES: [(&str, &str); 2] = [
	("animsets", "media/AnimSets"),
	("actiongroups", "media/actiongroups"),
];

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &["--cases"])?;
	let mut trees: Vec<(String, PathBuf)> = INSTALL_TREES
		.iter()
		.map(|(name, folder)| ((*name).to_owned(), options.install.join(folder)))
		.collect();
	if let Some(cases) = options.extra.get("--cases") {
		trees.extend(case_folders(Path::new(cases))?);
	}
	let mut lines = Vec::new();
	for (name, folder) in &trees {
		lines.extend(tree_lines(name, folder)?);
	}
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe xml-inherit: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

fn case_folders(cases: &Path) -> Result<Vec<(String, PathBuf)>, String> {
	let mut folders = Vec::new();
	for entry in std::fs::read_dir(cases).map_err(|e| format!("{}: {e}", cases.display()))? {
		let path = entry.map_err(|e| e.to_string())?.path();
		if path.is_dir() {
			let name = path.file_name().unwrap_or_default().to_string_lossy();
			folders.push((format!("cases/{name}"), path));
		}
	}
	folders.sort();
	Ok(folders)
}

fn tree_lines(name: &str, folder: &Path) -> Result<Vec<String>, String> {
	let tree = XmlTree::read_folder(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
	let mut files: Vec<&String> = tree
		.files
		.keys()
		.chain(tree.unreadable.iter().map(|u| &u.0))
		.collect();
	files.sort();
	Ok(files
		.into_iter()
		.map(|file| file_line(name, file, tree.resolve(file)))
		.collect())
}

fn file_line(tree: &str, file: &str, result: Result<Element, InheritError>) -> String {
	let mut fields = vec![
		("tree".to_owned(), json::string(tree)),
		("file".to_owned(), json::string(file)),
	];
	match result {
		Ok(root) => fields.push(("root".to_owned(), element_json(&root))),
		Err(error) => fields.push(("error".to_owned(), json::string(&error_kind(&error)))),
	}
	json::object(&fields)
}

fn error_kind(error: &InheritError) -> String {
	match error {
		InheritError::Missing(_) => "missing",
		InheritError::Unreadable(_) => "unreadable",
		InheritError::Cycle(_) => "cycle",
	}
	.to_owned()
}

/// `[tag, [[name, value], ...], text, [children]]`; the text of an element with children is left out.
fn element_json(element: &Element) -> String {
	let attributes: Vec<String> = element
		.attributes
		.iter()
		.map(|(k, v)| json::array(&[json::string(k), json::string(v)]))
		.collect();
	let children: Vec<String> = element.children.iter().map(element_json).collect();
	let text = if element.children.is_empty() {
		element.text.trim()
	} else {
		""
	};
	json::array(&[
		json::string(&element.tag),
		json::array(&attributes),
		json::string(text),
		json::array(&children),
	])
}
