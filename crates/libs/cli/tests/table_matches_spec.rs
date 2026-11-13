//! The coverage test (spec CL57 (2)): the Rust table and the rows of `spec/ui/command-line-args.tsv` with a fate `stock` or `stock-noop`
//! are the same set of spellings for each program, so a spelling in one and not the other fails.

use std::collections::BTreeSet;
use std::path::PathBuf;

use pz_cli::table::{EXTENSION_WORDS, STOCK_WORDS, stock_words};
use pz_cli::{Effect, Program};

struct Row {
	program: String,
	spelling: String,
	fate: String,
}

fn spec_rows() -> Vec<Row> {
	let path =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../spec/ui/command-line-args.tsv");
	let text =
		std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()));
	let mut lines = text.lines();
	let header: Vec<&str> = lines.next().expect("a header").split('\t').collect();
	let column = |name: &str| {
		header
			.iter()
			.position(|cell| *cell == name)
			.expect("a column")
	};
	let (program, spelling, fate) = (column("program"), column("spelling"), column("fate"));
	lines
		.map(|line| {
			let cells: Vec<&str> = line.split('\t').collect();
			Row {
				program: cells[program].to_owned(),
				spelling: cells[spelling].to_owned(),
				fate: cells[fate].to_owned(),
			}
		})
		.collect()
}

fn is_stock_fate(fate: &str) -> bool {
	fate.starts_with("stock")
}

fn spec_spellings(program: &str) -> BTreeSet<String> {
	spec_rows()
		.into_iter()
		.filter(|row| is_stock_fate(&row.fate))
		.filter(|row| row.program.split('+').any(|name| name == program))
		.map(|row| row.spelling)
		.collect()
}

fn table_spellings(program: Program) -> BTreeSet<String> {
	stock_words(program)
		.map(|word| word.spelling.to_owned())
		.collect()
}

#[test]
fn the_client_table_is_the_spec_table() {
	assert_eq!(table_spellings(Program::Client), spec_spellings("client"));
}

#[test]
fn the_server_table_is_the_spec_table() {
	assert_eq!(table_spellings(Program::Server), spec_spellings("server"));
}

#[test]
fn no_spelling_stands_twice_for_one_program() {
	for program in [Program::Client, Program::Server] {
		let all: Vec<&str> = stock_words(program).map(|word| word.spelling).collect();
		assert_eq!(all.len(), table_spellings(program).len(), "{program:?}");
	}
}

#[test]
fn the_counts_are_the_specs_counts() {
	assert_eq!(stock_words(Program::Client).count(), 19);
	assert_eq!(stock_words(Program::Server).count(), 21);
	assert_eq!(STOCK_WORDS.len(), 33);
}

#[test]
fn a_silent_word_is_a_stock_noop_row_and_an_applied_word_a_stock_row() {
	let rows = spec_rows();
	for word in STOCK_WORDS {
		let row = rows
			.iter()
			.find(|row| row.spelling == word.spelling)
			.expect("a row");
		match word.effect {
			Effect::Silent => assert!(row.fate.starts_with("stock-noop"), "{}", word.spelling),
			Effect::Applied(_) => {
				assert!(
					row.fate.starts_with("stock") && !row.fate.starts_with("stock-noop"),
					"{}",
					word.spelling
				)
			}
			Effect::NotImplemented => {}
		}
	}
}

#[test]
fn the_only_extension_is_the_servers_debug_word() {
	let spellings: Vec<(&str, Program)> = EXTENSION_WORDS
		.iter()
		.map(|word| {
			(
				word.spelling,
				if word.programs.includes(Program::Server) {
					Program::Server
				} else {
					Program::Client
				},
			)
		})
		.collect();
	assert_eq!(spellings, [("-debug", Program::Server)]);
	assert!(!table_spellings(Program::Server).contains("-debug"));
}
