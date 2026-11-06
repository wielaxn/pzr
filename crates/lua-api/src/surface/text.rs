//! The surface file: one record per line, tab-separated fields, comma-separated lists. The generator
//! (`tools/gen_lua_api/gen_lua_api.py`) writes it; the format is described there.

use std::path::Path;

use super::{
	ClassEntry, ClassTableEntry, ConstantEntry, FiredEvent, FunctionOrigin, GlobalFunctionEntry,
	Member, MemberKind, ShapeEntry, SignatureEntry, SurfaceError, SurfaceList,
};

const MAGIC: &str = "pz-lua-api surface v1";

impl SurfaceList {
	/// Reads a surface file.
	pub fn read_file(path: &Path) -> Result<SurfaceList, SurfaceError> {
		let text = std::fs::read_to_string(path).map_err(|error| SurfaceError {
			line: 0,
			message: format!("{}: {error}", path.display()),
		})?;
		SurfaceList::parse(&text)
	}

	/// Reads the surface file at `path` when it exists, and the empty list otherwise. The error is for a file that
	/// exists and cannot be read.
	pub fn read_file_or_empty(path: &Path) -> Result<SurfaceList, SurfaceError> {
		if path.is_file() {
			SurfaceList::read_file(path)
		} else {
			Ok(SurfaceList::default())
		}
	}

	/// Reads the text of a surface file.
	pub fn parse(text: &str) -> Result<SurfaceList, SurfaceError> {
		let mut lines = text.lines();
		if lines.next() != Some(MAGIC) {
			return Err(SurfaceError {
				line: 1,
				message: format!("expected the first line to be \"{MAGIC}\""),
			});
		}
		let mut list = SurfaceList::default();
		for (index, line) in lines.enumerate() {
			if line.is_empty() || line.starts_with('#') {
				continue;
			}
			read_record(&mut list, line).map_err(|message| SurfaceError {
				line: index + 2,
				message,
			})?;
		}
		Ok(list)
	}

	/// The text of a surface file for this list (what `parse` reads back).
	pub fn to_text(&self) -> String {
		let mut out = format!("{MAGIC}\n");
		for class in &self.classes {
			out += &record(&[
				"class",
				&class.long_name,
				&class.index_type,
				&class.meta_keys.join(","),
				&class.global_names.join(","),
				&class.methods.join(","),
			]);
		}
		for table in &self.class_tables {
			let members: Vec<String> = table
				.members
				.iter()
				.map(|m| format!("{}:{}", m.name, m.kind.word()))
				.collect();
			out += &record(&["table", &table.path, &table.class, &members.join(",")]);
		}
		for function in &self.global_functions {
			out += &record(&["function", &function.name, &function.origin.word()]);
		}
		for event in &self.events {
			out += &record(&["event", event]);
		}
		for callback in &self.callbacks {
			out += &record(&["callback", callback]);
		}
		for sig in &self.signatures {
			out += &record(&[
				"signature",
				&sig.class,
				if sig.is_static { "1" } else { "0" },
				&sig.returns,
				&sig.name,
				&sig.params.join(","),
			]);
		}
		for constant in &self.constants {
			out += &record(&[
				"constant",
				&constant.path,
				&constant.member,
				&constant.class,
				&constant.text,
			]);
		}
		for shape in &self.shapes {
			let members: Vec<String> = shape
				.members
				.iter()
				.map(|m| format!("{}:{}", m.name, m.kind.word()))
				.collect();
			out += &record(&["shape", &shape.path, &members.join(",")]);
		}
		for event in &self.start_events {
			out += &record(&[
				"fired",
				&event.position.to_string(),
				&event.name,
				&event.arg_types.join(","),
			]);
		}
		out
	}
}

fn record(fields: &[&str]) -> String {
	fields.join("\t") + "\n"
}

fn list(field: &str) -> Vec<String> {
	if field.is_empty() {
		Vec::new()
	} else {
		field.split(',').map(str::to_string).collect()
	}
}

fn read_record(into: &mut SurfaceList, line: &str) -> Result<(), String> {
	let fields: Vec<&str> = line.split('\t').collect();
	let want = |count: usize| {
		if fields.len() == count {
			Ok(())
		} else {
			Err(format!(
				"a {} record has {} fields, expected {count}",
				fields[0],
				fields.len()
			))
		}
	};
	match fields[0] {
		"class" => {
			want(6)?;
			into.classes.push(ClassEntry {
				long_name: fields[1].to_string(),
				index_type: fields[2].to_string(),
				meta_keys: list(fields[3]),
				global_names: list(fields[4]),
				methods: list(fields[5]),
			});
		}
		"table" => {
			want(4)?;
			into.class_tables.push(ClassTableEntry {
				path: fields[1].to_string(),
				class: fields[2].to_string(),
				members: list(fields[3])
					.iter()
					.map(|text| read_member(text))
					.collect::<Result<_, _>>()?,
			});
		}
		"function" => {
			want(3)?;
			let origin = FunctionOrigin::from_word(fields[2])
				.ok_or_else(|| format!("unknown function origin {:?}", fields[2]))?;
			into.global_functions.push(GlobalFunctionEntry {
				name: fields[1].to_string(),
				origin,
			});
		}
		"event" => {
			want(2)?;
			into.events.push(fields[1].to_string());
		}
		"callback" => {
			want(2)?;
			into.callbacks.push(fields[1].to_string());
		}
		"signature" => {
			want(6)?;
			into.signatures.push(SignatureEntry {
				class: fields[1].to_string(),
				is_static: fields[2] == "1",
				returns: fields[3].to_string(),
				name: fields[4].to_string(),
				params: list(fields[5]),
			});
		}
		"constant" => {
			want(5)?;
			into.constants.push(ConstantEntry {
				path: fields[1].to_string(),
				member: fields[2].to_string(),
				class: fields[3].to_string(),
				text: fields[4].to_string(),
			});
		}
		"shape" => {
			want(3)?;
			into.shapes.push(ShapeEntry {
				path: fields[1].to_string(),
				members: list(fields[2])
					.iter()
					.map(|text| read_member(text))
					.collect::<Result<_, _>>()?,
			});
		}
		"fired" => {
			want(4)?;
			into.start_events.push(FiredEvent {
				position: fields[1]
					.parse()
					.map_err(|_| format!("bad event position {:?}", fields[1]))?,
				name: fields[2].to_string(),
				arg_types: list(fields[3]),
			});
		}
		other => return Err(format!("unknown record kind {other:?}")),
	}
	Ok(())
}

fn read_member(text: &str) -> Result<Member, String> {
	let (name, word) = text
		.rsplit_once(':')
		.ok_or_else(|| format!("member {text:?} has no kind"))?;
	let kind = MemberKind::from_word(word)
		.ok_or_else(|| format!("member {name:?} has the unknown kind {word:?}"))?;
	Ok(Member {
		name: name.to_string(),
		kind,
	})
}
