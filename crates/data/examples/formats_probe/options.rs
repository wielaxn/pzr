//! Probe `options`: runs the cases of `tools/parity/data_options/cases.tsv` through the engine's option readers
//! and writes one JSON line per case (format: `tools/parity/data_options/README.md`).

#[path = "options/client_cases.rs"]
mod client_cases;
#[path = "options/sandbox_cases.rs"]
mod sandbox_cases;
#[path = "options/server_cases.rs"]
mod server_cases;

use std::path::{Path, PathBuf};

use crate::{dump, json, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_options.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_options/cases.tsv";
/// An input path starting with this is below the install root.
const INSTALL_PREFIX: &str = "install:";
const CASES_FLAG: &str = "--cases";

/// One row of the cases file.
pub struct Case {
    pub id: String,
    pub kind: String,
    /// The input files, repository relative, in the order they are joined.
    pub inputs: Vec<String>,
    /// Start-up flags, for the cases that run the server's argument reader.
    pub args: Vec<String>,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG])?;
    let cases_path = options
        .extra
        .get(CASES_FLAG)
        .map_or(DEFAULT_CASES.to_owned(), Clone::clone);
    let root = pz_probe_kit::config::repo_root();
    let cases = read_cases(&root.join(cases_path))?;
    let context = Context {
        root,
        install: options.install.clone(),
    };
    let mut lines = Vec::new();
    for case in &cases {
        lines.push(run_case(case, &context).unwrap_or_else(|e| error_line(case, &e)));
    }
    dump::write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe options: {} cases written to {}",
        lines.len(),
        options.output.display()
    );
    Ok(())
}

/// Where inputs live.
pub struct Context {
    pub root: PathBuf,
    pub install: PathBuf,
}

impl Context {
    /// The text of a repository-relative file.
    pub fn text(&self, relative: &str) -> Result<String, String> {
        match relative.strip_prefix(INSTALL_PREFIX) {
            Some(install_relative) => read_text(&self.install.join(install_relative)),
            None => read_text(&self.root.join(relative)),
        }
    }

    /// The bytes of a repository-relative file.
    pub fn bytes(&self, relative: &str) -> Result<Vec<u8>, String> {
        let path = self.root.join(relative);
        std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    }

    /// The texts of the case's input files joined in order.
    pub fn joined(&self, case: &Case) -> Result<String, String> {
        let parts: Result<Vec<String>, String> = case.inputs.iter().map(|p| self.text(p)).collect();
        Ok(parts?.join(""))
    }
}

fn read_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn read_cases(path: &Path) -> Result<Vec<Case>, String> {
    let text = read_text(path)?;
    let mut cases = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let [id, kind, inputs, ..] = cells.as_slice() else {
            return Err(format!("bad cases line: {line}"));
        };
        cases.push(Case {
            id: (*id).to_owned(),
            kind: (*kind).to_owned(),
            inputs: inputs
                .split(';')
                .filter(|p| !p.is_empty() && *p != "-")
                .map(str::to_owned)
                .collect(),
            args: cells.get(3).map_or(Vec::new(), |a| {
                a.split_whitespace().map(str::to_owned).collect()
            }),
        });
    }
    Ok(cases)
}

fn run_case(case: &Case, context: &Context) -> Result<String, String> {
    let body = match case
        .kind
        .split_once(':')
        .map_or(case.kind.as_str(), |(group, _)| group)
    {
        "sandbox" => sandbox_cases::run(case, context)?,
        "server" => server_cases::run(case, context)?,
        "client" => client_cases::run(case, context)?,
        other => return Err(format!("unknown case kind {other}")),
    };
    let mut fields = vec![
        ("case".to_owned(), json::string(&case.id)),
        ("kind".to_owned(), json::string(&case.kind)),
    ];
    fields.extend(body);
    Ok(json::object(&fields))
}

fn error_line(case: &Case, message: &str) -> String {
    json::object(&[
        ("case".to_owned(), json::string(&case.id)),
        ("kind".to_owned(), json::string(&case.kind)),
        ("probe_error".to_owned(), json::string(message)),
    ])
}

/// `{"name": "text", ...}` in the given order.
pub fn text_map(pairs: &[(String, String)]) -> String {
    let fields: Vec<(String, String)> = pairs
        .iter()
        .map(|(name, text)| (name.clone(), json::string(text)))
        .collect();
    json::object(&fields)
}
