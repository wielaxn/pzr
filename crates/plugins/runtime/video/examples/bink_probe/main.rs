//! The black-box probe of the install's Bink runtime (task VID1, spec/ui/video.md "black-box measurements").
//!
//! Looks up only the seven public names of the spec's call table (`dlopen` and `dlsym`), runs a small script of calls on one of the install's
//! own videos and prints what each call answered. A copy writes its buffer to a file so a test can compare the pixels with an ffmpeg decode
//! of the same frame. Nothing else of the library is read: no symbol listing, no disassembly, no bytes.
//!
//!     bink_probe LIBRARY OUT_DIR COMMAND...
//!
//! Commands (each prints one line `command: result`):
//!   settrack            `BinkSetSoundTrack(0, NULL)`
//!   open PATH FLAGS     `BinkOpen`, the handle number to use is the order of opens (0, 1, ...); FLAGS in hex
//!   use N               makes handle N the current one
//!   info                the first seven u32 of the block the handle points to
//!   do                  `BinkDoFrame`
//!   next                `BinkNextFrame`
//!   goto FRAME FLAGS    `BinkGoto`
//!   copy NAME key=value ... `BinkCopyToBuffer`; keys: flags (hex), pitch (bytes, negative allowed), destheight, destx, desty, rows (buffer rows)
//!   close               `BinkClose` of the current handle
//!   sleep MS            waits, for the audio stream watch
//!   threads             the process's thread count and whether an OpenAL library is mapped
//!   bench N COPY        N frames of `do`, then (COPY = 1) a copy with surface 4, then `next`; prints mean, p99 and max milliseconds per frame
#![allow(unsafe_code)]

use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};

use pz_video::sys::RawFunctions;

const FIELD_COUNT: usize = 7;
const CANARY: u8 = 0xA5;
const GUARD_ROWS: usize = 4;
const BYTES_PER_PIXEL: usize = 4;

struct Probe {
	functions: RawFunctions,
	out_dir: PathBuf,
	handles: Vec<*mut c_void>,
	current: usize,
}

fn main() {
	let arguments: Vec<String> = std::env::args().skip(1).collect();
	if arguments.len() < 3 {
		eprintln!("usage: bink_probe LIBRARY OUT_DIR COMMAND...");
		std::process::exit(2);
	}
	let functions = match RawFunctions::open_library(Path::new(&arguments[0])) {
		Ok(functions) => functions,
		Err(error) => {
			println!("load: failed: {error}");
			return;
		}
	};
	println!("load: ok");
	let mut probe = Probe {
		functions,
		out_dir: PathBuf::from(&arguments[1]),
		handles: Vec::new(),
		current: 0,
	};
	let mut words = arguments[2..].iter().peekable();
	while let Some(command) = words.next() {
		probe.run_command(command, &mut words);
	}
}

fn hex(text: &str) -> u32 {
	u32::from_str_radix(text.trim_start_matches("0x"), 16).expect("hex number")
}

fn number(text: &str) -> i64 {
	text.parse().expect("number")
}

impl Probe {
	fn handle(&self) -> *mut c_void {
		self.handles[self.current]
	}

	fn run_command<'a>(
		&mut self,
		command: &str,
		words: &mut std::iter::Peekable<impl Iterator<Item = &'a String>>,
	) {
		match command {
			"settrack" => {
				// SAFETY: the documented call with no tracks and a null list.
				unsafe { (self.functions.set_sound_track)(0, std::ptr::null_mut()) };
				println!("settrack: done");
			}
			"open" => {
				let path = CString::new(words.next().expect("path").as_str()).expect("path text");
				let flags = hex(words.next().expect("flags"));
				let started = std::time::Instant::now();
				// SAFETY: `path` is a C string that lives past the call.
				let handle = unsafe { (self.functions.open)(path.as_ptr(), flags) };
				println!("open took {:.2} ms", started.elapsed().as_secs_f64() * 1000.0);
				self.handles.push(handle);
				self.current = self.handles.len() - 1;
				println!(
					"open: handle {} null={} flags={flags:#x}",
					self.current,
					handle.is_null()
				);
			}
			"use" => {
				self.current = number(words.next().expect("index")) as usize;
				println!("use: {}", self.current);
			}
			"info" => self.print_info(),
			"do" => {
				// SAFETY: the handle came from `BinkOpen` and is closed only by `close`.
				let result = unsafe { (self.functions.do_frame)(self.handle()) };
				println!("do: result {result}");
				self.print_info();
			}
			"next" => {
				// SAFETY: as above.
				unsafe { (self.functions.next_frame)(self.handle()) };
				println!("next: done");
				self.print_info();
			}
			"goto" => {
				let frame = number(words.next().expect("frame")) as u32;
				let flags = number(words.next().expect("flags")) as i32;
				let started = std::time::Instant::now();
				// SAFETY: as above.
				unsafe { (self.functions.goto)(self.handle(), frame, flags) };
				println!(
					"goto: {frame} flags {flags} took {:.2} ms",
					started.elapsed().as_secs_f64() * 1000.0
				);
				self.print_info();
			}
			"copy" => {
				let name = words.next().expect("name").clone();
				let mut options = Vec::new();
				while let Some(word) = words.peek() {
					if !word.contains('=') {
						break;
					}
					options.push(words.next().expect("option").clone());
				}
				self.copy(&name, &options);
			}
			"close" => {
				// SAFETY: closes the handle once; it is not used again.
				unsafe { (self.functions.close)(self.handle()) };
				println!("close: done");
			}
			"sleep" => {
				std::thread::sleep(std::time::Duration::from_millis(number(
					words.next().expect("ms"),
				) as u64));
				println!("sleep: done");
			}
			"threads" => print_process_facts(),
			"bench" => {
				let frames = number(words.next().expect("frames")) as usize;
				let with_copy = words.next().expect("copy") == "1";
				self.bench(frames, with_copy);
			}
			other => println!("unknown command {other}"),
		}
	}

	fn fields(&self) -> [u32; FIELD_COUNT] {
		let block = self.handle().cast::<u32>();
		let mut fields = [0u32; FIELD_COUNT];
		for (index, field) in fields.iter_mut().enumerate() {
			// SAFETY: the information block starts with seven `u32` fields (spec/ui/video.md VD4 step 3); the handle is open.
			*field = unsafe { block.add(index).read() };
		}
		fields
	}

	fn print_info(&self) {
		if self.handle().is_null() {
			println!("info: null handle");
			return;
		}
		println!(
			"info: {:?}  (width, height, frames, frame, last decoded, rate numerator, rate divisor)",
			self.fields()
		);
	}

	fn bench(
		&self,
		frames: usize,
		with_copy: bool,
	) {
		let (width, height) = (self.fields()[0] as usize, self.fields()[1] as usize);
		let pitch = (width * BYTES_PER_PIXEL) as i32;
		let mut buffer = vec![0u8; width * height * BYTES_PER_PIXEL];
		let mut milliseconds = Vec::with_capacity(frames);
		let mut nonzero_results = 0usize;
		for _ in 0..frames {
			let started = std::time::Instant::now();
			// SAFETY: the handle is open; the buffer holds the whole frame at the pitch given.
			unsafe {
				nonzero_results += usize::from((self.functions.do_frame)(self.handle()) != 0);
				if with_copy {
					nonzero_results += usize::from(
						(self.functions.copy_to_buffer)(
							self.handle(),
							buffer.as_mut_ptr().cast(),
							pitch,
							height as u32,
							0,
							0,
							4,
						) != 0,
					);
				}
				(self.functions.next_frame)(self.handle());
			}
			milliseconds.push(started.elapsed().as_secs_f64() * 1000.0);
		}
		milliseconds.sort_by(|a, b| a.total_cmp(b));
		let mean = milliseconds.iter().sum::<f64>() / frames as f64;
		let p99 = milliseconds[(frames * 99 / 100).min(frames - 1)];
		println!(
			"bench: {frames} frames, copy {with_copy}: mean {mean:.3} ms, p99 {p99:.3} ms, max {:.3} ms; calls that answered non-zero: {nonzero_results}",
			milliseconds[frames - 1]
		);
	}

	fn copy(
		&self,
		name: &str,
		options: &[String],
	) {
		let (width, height) = (self.fields()[0] as usize, self.fields()[1] as usize);
		let mut flags = 0u32;
		let mut pitch = (width * BYTES_PER_PIXEL) as i32;
		let (mut destheight, mut destx, mut desty, mut rows) = (height as u32, 0u32, 0u32, height);
		for option in options {
			let (key, value) = option.split_once('=').expect("key=value");
			match key {
				"flags" => flags = hex(value),
				"pitch" => pitch = number(value) as i32,
				"destheight" => destheight = number(value) as u32,
				"destx" => destx = number(value) as u32,
				"desty" => desty = number(value) as u32,
				"rows" => rows = number(value) as usize,
				other => panic!("unknown copy option {other}"),
			}
		}
		let row_bytes = pitch.unsigned_abs() as usize;
		let total_rows = rows + 2 * GUARD_ROWS;
		let mut buffer = vec![CANARY; total_rows * row_bytes];
		let first_row = if pitch < 0 {
			GUARD_ROWS + rows - 1
		} else {
			GUARD_ROWS
		};
		// SAFETY: the destination points into `buffer`, which has guard rows on both sides; the library is told the pitch and the height.
		let result = unsafe {
			let destination = buffer.as_mut_ptr().add(first_row * row_bytes).cast::<c_void>();
			(self.functions.copy_to_buffer)(
				self.handle(),
				destination,
				pitch,
				destheight,
				destx,
				desty,
				flags,
			)
		};
		let touched = rows_touched(&buffer, row_bytes);
		println!(
			"copy {name}: result {result} flags {flags:#x} pitch {pitch} destheight {destheight} dest {destx},{desty} rows {rows}; rows touched {touched:?}; file {name}.raw ({total_rows} rows of {row_bytes} bytes, guard {GUARD_ROWS} rows)"
		);
		std::fs::write(self.out_dir.join(format!("{name}.raw")), &buffer).expect("write buffer");
	}
}

/// The first and last buffer row (guard rows included) that no longer hold only the canary, and how many rows changed.
fn rows_touched(
	buffer: &[u8],
	row_bytes: usize,
) -> (Option<usize>, Option<usize>, usize) {
	let changed: Vec<usize> = buffer
		.chunks(row_bytes)
		.enumerate()
		.filter(|(_, row)| row.iter().any(|byte| *byte != CANARY))
		.map(|(index, _)| index)
		.collect();
	(changed.first().copied(), changed.last().copied(), changed.len())
}

fn print_process_facts() {
	let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
	let threads = status.lines().find(|line| line.starts_with("Threads:")).unwrap_or("Threads: ?");
	let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
	let audio_libraries: Vec<&str> = ["libopenal", "libpulse", "libasound", "libpipewire"]
		.into_iter()
		.filter(|name| maps.contains(name))
		.collect();
	println!("threads: {threads}; audio libraries mapped {audio_libraries:?}");
}
