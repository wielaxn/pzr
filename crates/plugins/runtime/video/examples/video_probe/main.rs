//! Plays a video of the install through the loader and reports what it did (task VID1; the harness `tests/oracle/ui/video_check.py` runs it).
//!
//!     video_probe LIBRARY dump VIDEO OUT_DIR WIDTHxHEIGHT FRAME...   writes OUT_DIR/f<FRAME>.rgba for each frame index (counted from 0)
//!     video_probe LIBRARY cost VIDEO FRAMES                          shows FRAMES frames in order and prints the time each took
//!     video_probe LIBRARY open VIDEO                                 prints the file's numbers, or that it did not open
//!     video_probe LIBRARY hold VIDEO SECONDS                         plays by the clock for SECONDS (for the audio and thread watch)

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pz_video::{VideoClip, VideoSupport};

fn main() {
	let arguments: Vec<String> = std::env::args().skip(1).collect();
	if arguments.len() < 3 {
		eprintln!("usage: video_probe LIBRARY dump|cost|open|hold VIDEO ...");
		std::process::exit(2);
	}
	let support = match VideoSupport::start(Path::new(&arguments[0])) {
		Ok(support) => support,
		Err(unavailable) => {
			println!("{unavailable}");
			return;
		}
	};
	let video = PathBuf::from(&arguments[2]);
	match arguments[1].as_str() {
		"open" => open(&support, &video),
		"dump" => dump(&support, &video, &arguments[3..]),
		"cost" => cost(&support, &video, arguments[3].parse().expect("frame count")),
		"hold" => hold(&support, &video, arguments[3].parse().expect("seconds")),
		other => eprintln!("unknown command {other}"),
	}
}

fn clip_of(
	support: &VideoSupport,
	video: &Path,
	view: Option<(u32, u32)>,
) -> Option<VideoClip> {
	let info = pz_video::logic::container_header::read_container_header(video)?;
	support.open(video, view.unwrap_or((info.width, info.height)))
}

fn open(
	support: &VideoSupport,
	video: &Path,
) {
	match clip_of(support, video, None) {
		Some(clip) => println!("opened {:?} identity {:?}", clip.info(), support.identity()),
		None => println!("did not open"),
	}
}

fn wait_for_frame(
	clip: &VideoClip,
	index: u32,
) {
	let started = Instant::now();
	while clip.current_frame().frame_number != index + 1 {
		assert!(started.elapsed() < Duration::from_secs(20), "frame {index} did not arrive");
		std::thread::sleep(Duration::from_micros(100));
	}
}

fn dump(
	support: &VideoSupport,
	video: &Path,
	rest: &[String],
) {
	let out = PathBuf::from(&rest[0]);
	let (width, height) = rest[1].split_once('x').expect("WIDTHxHEIGHT");
	let view = (width.parse().expect("width"), height.parse().expect("height"));
	let clip = clip_of(support, video, Some(view)).expect("the video opens");
	for frame in &rest[2..] {
		let index: u32 = frame.parse().expect("frame index");
		clip.show_frame(index);
		wait_for_frame(&clip, index);
		std::fs::write(out.join(format!("f{index}.rgba")), clip.current_frame().pixels.as_slice())
			.expect("write frame");
	}
	println!("dumped {} frames of {}x{}", rest.len() - 2, view.0, view.1);
}

fn cost(
	support: &VideoSupport,
	video: &Path,
	frames: u32,
) {
	let clip = clip_of(support, video, None).expect("the video opens");
	let mut milliseconds = Vec::new();
	for index in 0..frames {
		let started = Instant::now();
		clip.show_frame(index % clip.info().frame_count);
		wait_for_frame(&clip, index % clip.info().frame_count);
		milliseconds.push(started.elapsed().as_secs_f64() * 1000.0);
	}
	milliseconds.sort_by(|a, b| a.total_cmp(b));
	let mean = milliseconds.iter().sum::<f64>() / milliseconds.len() as f64;
	let p99 = milliseconds[milliseconds.len() * 99 / 100];
	println!(
		"cost: {frames} frames, mean {mean:.3} ms, p99 {p99:.3} ms, max {:.3} ms",
		milliseconds[milliseconds.len() - 1]
	);
}

fn hold(
	support: &VideoSupport,
	video: &Path,
	seconds: f64,
) {
	let clip = clip_of(support, video, None).expect("the video opens");
	let started = Instant::now();
	while started.elapsed().as_secs_f64() < seconds {
		clip.tick(started.elapsed().as_secs_f64());
		std::thread::sleep(Duration::from_millis(16));
	}
	println!("held; last frame {}", clip.current_frame().frame_number);
}
