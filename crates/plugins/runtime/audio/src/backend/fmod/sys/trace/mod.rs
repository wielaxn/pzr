//! The trace writer at the FMOD call layer: every call of the table, with its arguments and answers, as `pzr-audio-trace/1` lines
//! (docs/dev/tool-formats.md, section 6). It sees what the stock client's call-trace shim sees, so parity is a comparison of two files.
//!
//! On only when a program asks for it (a file named in the settings or in `PZR_AUDIO_TRACE_FILE`); with it off a call costs one
//! branch. The writer lives with the function table, on the audio thread: it is neither shared nor locked.

mod arg;
mod call;
mod value;

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub use arg::TraceArg;
pub use call::FmodFn;
pub use value::{Kind, Value};

use super::types::{FmodResult, ParameterId, RESULT_OK};

/// The format the lines are written in.
pub const TRACE_FORMAT: &str = "pzr-audio-trace/1";

/// The producer name of our side's traces (the stock's is `stock`).
const PRODUCER: &str = "pzr";

/// The one thread our traces name: the audio thread.
const AUDIO_THREAD: u32 = 1;

/// The function that ends an audio frame.
const UPDATE_FUNCTION: &str = "FMOD_Studio_System_Update";

/// Decimals of a fraction in a line (docs/dev/tool-formats.md, section 0).
const FRACTION_DECIMALS: usize = 6;

/// The clock a call is stamped with: the moment it started.
#[derive(Debug, Clone, Copy)]
pub struct CallStart {
	instant: Instant,
	unix_ms: u64,
}

/// Writes the lines of one run.
// pzr:ext D232 the call trace of the FMOD calls; the stock writes none, the harness compares the two sides' traces
pub struct Tracer {
	state: RefCell<State>,
}

struct State {
	out: Box<dyn Write + Send>,
	started: Instant,
	labels: HashMap<(Kind, usize), u32>,
	label_counts: HashMap<Kind, u32>,
	names: HashMap<usize, String>,
	parameter_names: HashMap<(u32, u32), String>,
	next_call_name: Option<String>,
	calls: u64,
	updates: u64,
	errors: u64,
	broken: bool,
}

fn unix_ms() -> u64 {
	SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}

/// A fraction as the trace writes it: fixed notation, six decimals, trailing zeros removed.
pub fn fraction(value: f32) -> String {
	if !value.is_finite() {
		return "null".to_owned();
	}
	let text = format!("{value:.FRACTION_DECIMALS$}");
	let trimmed = text.trim_end_matches('0').trim_end_matches('.');
	match trimmed {
		"" | "-0" => "0".to_owned(),
		other => other.to_owned(),
	}
}

fn quoted(text: &str) -> String {
	serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_owned())
}

impl Tracer {
	/// A tracer that writes to `out`, with the header line already written.
	pub fn to_writer(
		out: Box<dyn Write + Send>,
		functions: usize,
	) -> Tracer {
		let tracer = Tracer {
			state: RefCell::new(State {
				out,
				started: Instant::now(),
				labels: HashMap::new(),
				label_counts: HashMap::new(),
				names: HashMap::new(),
				parameter_names: HashMap::new(),
				next_call_name: None,
				calls: 0,
				updates: 0,
				errors: 0,
				broken: false,
			}),
		};
		tracer.write_header(functions);
		tracer
	}

	/// A tracer that writes the file at `path`, replacing it.
	pub fn to_file(
		path: &Path,
		functions: usize,
	) -> std::io::Result<Tracer> {
		let file = std::fs::File::create(path)?;
		Ok(Tracer::to_writer(Box::new(std::io::BufWriter::new(file)), functions))
	}

	fn write_header(
		&self,
		functions: usize,
	) {
		let line = format!(
			"{{\"k\":\"header\",\"format\":\"{TRACE_FORMAT}\",\"producer\":\"{PRODUCER}\",\"tool\":\"pz-audio\",\"tool_version\":1,\"pid\":{},\"start_unix_ms\":{},\"functions_intercepted\":{functions}}}",
			std::process::id(),
			unix_ms(),
		);
		let mut state = self.state.borrow_mut();
		state.put(&line);
		let thread = format!(
			"{{\"k\":\"thread\",\"th\":{AUDIO_THREAD},\"tid\":{},\"name\":\"pz-audio\"}}",
			std::process::id()
		);
		state.put(&thread);
	}

	/// Names the next call recorded: for a call that is given no text of its own to name it by (a bank loaded from memory is named by its file).
	pub fn name_next_call(
		&self,
		name: &str,
	) {
		self.state.borrow_mut().next_call_name = Some(name.to_owned());
	}

	/// The moment a call starts.
	pub fn begin(&self) -> CallStart {
		CallStart {
			instant: Instant::now(),
			unix_ms: unix_ms(),
		}
	}

	/// Writes one finished call.
	pub fn record(
		&self,
		function: &str,
		start: CallStart,
		result: FmodResult,
		inputs: &[Value],
		outputs: &[Value],
	) {
		let microseconds = start.instant.elapsed().as_micros();
		let mut state = self.state.borrow_mut();
		let name =
			state.name_for(inputs, outputs, function).or_else(|| state.next_call_name.take());
		let parameter = state.parameter_for(inputs);
		let shown_inputs: Vec<String> = inputs
			.iter()
			.enumerate()
			.map(|(position, value)| state.json_named(function, Role::Input, position, value))
			.collect();
		let shown_outputs: Vec<String> = if result == RESULT_OK {
			outputs
				.iter()
				.enumerate()
				.map(|(position, value)| state.json_named(function, Role::Output, position, value))
				.collect()
		} else {
			Vec::new()
		};
		let since_start = start.instant.duration_since(state.started).as_micros();
		let mut line = format!(
			"{{\"k\":\"call\",\"n\":{},\"t\":{since_start},\"ms\":{},\"fr\":{},\"th\":{AUDIO_THREAD},\"fn\":\"{function}\",\"a\":[{}]",
			state.calls,
			start.unix_ms,
			state.updates,
			shown_inputs.join(","),
		);
		if !shown_outputs.is_empty() {
			line.push_str(&format!(",\"o\":[{}]", shown_outputs.join(",")));
		}
		if let Some(name) = name {
			line.push_str(&format!(",\"name\":{}", quoted(&name)));
		}
		if let Some(parameter) = parameter {
			line.push_str(&format!(",\"param\":{}", quoted(&parameter)));
		}
		line.push_str(&format!(",\"r\":{result},\"us\":{microseconds}}}"));
		state.put(&line);
		state.calls += 1;
		if result != RESULT_OK {
			state.errors += 1;
		}
		if function == UPDATE_FUNCTION {
			state.updates += 1;
			state.flush();
		}
	}

	/// Writes a scenario step: the host's own time and game frame, in order with the calls around it.
	pub fn mark(
		&self,
		name: &str,
		unix_ms: u64,
		game_frame: u64,
	) {
		let line = format!(
			"{{\"k\":\"mark\",\"name\":{},\"ms\":{unix_ms},\"gf\":{game_frame}}}",
			quoted(name)
		);
		let mut state = self.state.borrow_mut();
		state.put(&line);
		state.flush();
	}

	/// Writes what the writer learned about the run: the output type asked for and read back, the library version.
	pub fn info_output(
		&self,
		output_name: &str,
		output_type: i32,
		version: &str,
		build: u32,
	) {
		let at = unix_ms();
		let mut state = self.state.borrow_mut();
		let since_start = state.started.elapsed().as_micros();
		let forced = format!(
			"{{\"k\":\"info\",\"t\":{since_start},\"ms\":{at},\"what\":\"output_forced\",\"output\":{},\"result\":0,\"fmod_version\":{},\"fmod_build\":{build}}}",
			quoted(output_name),
			quoted(version),
		);
		let read_back = format!(
			"{{\"k\":\"info\",\"t\":{since_start},\"ms\":{at},\"what\":\"output_type\",\"output\":{output_type}}}"
		);
		state.put(&forced);
		state.put(&read_back);
	}

	/// Writes the last line and flushes. Written once; later calls do nothing more than flush.
	pub fn finish(&self) {
		let mut state = self.state.borrow_mut();
		let since_start = state.started.elapsed().as_micros();
		let line = format!(
			"{{\"k\":\"end\",\"t\":{since_start},\"calls\":{},\"updates\":{},\"errors\":{}}}",
			state.calls, state.updates, state.errors
		);
		state.put(&line);
		state.flush();
	}
}

impl State {
	fn put(
		&mut self,
		line: &str,
	) {
		if self.broken {
			return;
		}
		if writeln!(self.out, "{line}").is_err() {
			self.broken = true;
		}
	}

	fn flush(&mut self) {
		if !self.broken && self.out.flush().is_err() {
			self.broken = true;
		}
	}

	/// The label of an object: its kind's word and the count of that kind's objects in order of first appearance.
	fn label(
		&mut self,
		kind: Kind,
		address: usize,
	) -> String {
		let next = self.label_counts.entry(kind).or_insert(0);
		let number = *self.labels.entry((kind, address)).or_insert_with(|| {
			*next += 1;
			*next
		});
		format!("{}#{number}", kind.word())
	}

	/// An argument or output as a line writes it: an enum of FMOD by its name where the trace names it, else as `json` does.
	fn json_named(
		&mut self,
		function: &str,
		role: Role,
		position: usize,
		value: &Value,
	) -> String {
		if let (Value::Int(number), Some(names)) = (value, enum_names(function, role, position))
			&& let Some(name) = usize::try_from(*number).ok().and_then(|at| names.get(at))
		{
			return quoted(name);
		}
		self.json(value)
	}

	fn json(
		&mut self,
		value: &Value,
	) -> String {
		match value {
			Value::Int(number) => number.to_string(),
			Value::Float(number) => fraction(*number),
			Value::Text(text) => quoted(text),
			Value::Handle(kind, address) => quoted(&self.label(*kind, *address)),
			Value::Vector(vector) => vector_text([vector.x, vector.y, vector.z]),
			Value::Attributes(attributes) => format!(
				"{{\"pos\":{},\"vel\":{},\"fwd\":{},\"up\":{}}}",
				vector_text([attributes.position.x, attributes.position.y, attributes.position.z]),
				vector_text([attributes.velocity.x, attributes.velocity.y, attributes.velocity.z]),
				vector_text([attributes.forward.x, attributes.forward.y, attributes.forward.z]),
				vector_text([attributes.up.x, attributes.up.y, attributes.up.z]),
			),
			Value::ParameterId(id) => format!("[{},{}]", id.data1, id.data2),
			Value::Guid(guid) => {
				quoted(&format!("{:08x}-{:04x}-{:04x}", guid.data1, guid.data2, guid.data3))
			}
			Value::Description(name, _) => quoted(name),
			Value::Pointer => "\"ptr\"".to_owned(),
			Value::Null => "null".to_owned(),
		}
	}

	/// The name a call is about: the text it was given, else the learned name of the first object it was given. Also learns what the
	/// call teaches: the path of an object it looked up or asked for, the name of a parameter it described.
	fn name_for(
		&mut self,
		inputs: &[Value],
		outputs: &[Value],
		function: &str,
	) -> Option<String> {
		self.learn(inputs, outputs, function);
		let text = inputs.iter().find_map(|value| match value {
			Value::Text(text) => Some(text.clone()),
			_ => None,
		});
		text.or_else(|| {
			inputs.iter().find_map(|value| match value {
				Value::Handle(_, address) => self.names.get(address).cloned(),
				_ => None,
			})
		})
	}

	fn learn(
		&mut self,
		inputs: &[Value],
		outputs: &[Value],
		function: &str,
	) {
		let first_input_handle = inputs.iter().find_map(|value| match value {
			Value::Handle(_, address) => Some(*address),
			_ => None,
		});
		let first_output_handle = outputs.iter().find_map(|value| match value {
			Value::Handle(_, address) => Some(*address),
			_ => None,
		});
		let given_text = inputs.iter().find_map(|value| match value {
			Value::Text(text) => Some(text.clone()),
			_ => None,
		});
		let written_text = outputs.iter().find_map(|value| match value {
			Value::Text(text) => Some(text.clone()),
			_ => None,
		});
		let looks_up =
			["_GetEvent", "_GetVCA", "_GetBus"].iter().any(|ending| function.ends_with(ending));
		if let (true, Some(handle), Some(path)) = (looks_up, first_output_handle, &given_text) {
			self.names.insert(handle, path.clone());
		}
		if function.ends_with("_GetPath")
			&& let (Some(handle), Some(path)) = (first_input_handle, written_text)
		{
			self.names.insert(handle, path);
		}
		if function.ends_with("_CreateChannelGroup")
			&& let (Some(group), Some(name)) = (first_output_handle, &given_text)
		{
			self.names.insert(group, name.clone());
		}
		if function.ends_with("_CreateInstance") {
			let described = first_input_handle.and_then(|handle| self.names.get(&handle).cloned());
			if let (Some(instance), Some(path)) = (first_output_handle, described) {
				self.names.insert(instance, path);
			}
		}
		for value in outputs {
			if let Value::Description(name, id) = value {
				self.parameter_names.insert((id.data1, id.data2), name.clone());
			}
		}
	}

	fn parameter_for(
		&self,
		inputs: &[Value],
	) -> Option<String> {
		inputs.iter().find_map(|value| match value {
			Value::ParameterId(ParameterId {
				data1,
				data2,
			}) => self.parameter_names.get(&(*data1, *data2)).cloned(),
			_ => None,
		})
	}
}

/// Whether a value is an argument the call read or an output it wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
	Input,
	Output,
}

/// The names of the values of an enum the trace names (the stock's shim names them the same way); none for other values.
fn enum_names(
	function: &str,
	role: Role,
	position: usize,
) -> Option<&'static [&'static str]> {
	match (function, role, position) {
		("FMOD_Studio_EventInstance_Stop", Role::Input, 1) => Some(&["ALLOWFADEOUT", "IMMEDIATE"]),
		("FMOD_Studio_EventInstance_GetPlaybackState", Role::Output, 0) => {
			Some(&["PLAYING", "SUSTAINING", "STOPPED", "STARTING", "STOPPING"])
		}
		_ => None,
	}
}

fn vector_text(parts: [f32; 3]) -> String {
	format!("[{},{},{}]", fraction(parts[0]), fraction(parts[1]), fraction(parts[2]))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn fractions_are_fixed_notation_with_trailing_zeros_removed() {
		assert_eq!(fraction(1.0), "1");
		assert_eq!(fraction(0.3), "0.3");
		assert_eq!(fraction(-0.0), "0");
		assert_eq!(fraction(0.123_456_7), "0.123457");
		assert_eq!(fraction(10770.5), "10770.5");
		assert_eq!(fraction(f32::NAN), "null");
	}
}
