//! The loader on the install's own files (spec/ui/video.md): needs the game install named in `.local/config.toml` and its `natives/libBink2x64.so`;
//! each test returns at once on a machine that has none.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pz_core::local_config::oracle_install;
use pz_video::{VideoClip, VideoSupport, VideoUnavailable, library_path};

fn install() -> Option<PathBuf> {
	let install = oracle_install().ok()?;
	library_path(&install).is_file().then_some(install)
}

fn wait_for_frame(
	clip: &VideoClip,
	frame_number: u32,
) {
	let started = Instant::now();
	while clip.current_frame().frame_number != frame_number {
		assert!(started.elapsed() < Duration::from_secs(20), "frame {frame_number} did not arrive");
		std::thread::sleep(Duration::from_micros(200));
	}
}

fn open(
	support: &VideoSupport,
	install: &Path,
	name: &str,
	view: (u32, u32),
) -> VideoClip {
	support.open(&install.join("media/videos").join(name), view).expect("the video opens")
}

#[test]
fn the_title_video_shows_the_frame_asked_for_and_wraps_at_its_end() {
	let Some(install) = install() else {
		return;
	};
	let support = VideoSupport::start(&library_path(&install)).expect("the runtime loads");
	let clip = open(&support, &install, "title_screen_background.bik", (1920, 1080));
	assert_eq!(clip.info().frame_count, 1800);
	assert_eq!(clip.current_frame().frame_number, 0);
	clip.show_frame(0);
	wait_for_frame(&clip, 1);
	let first = clip.current_frame();
	assert_eq!(first.pixels.len(), 1920 * 1080 * 4);
	assert!(first.pixels.chunks(4).all(|pixel| pixel[3] == 255), "every pixel is opaque");
	clip.show_frame(1799);
	wait_for_frame(&clip, 1800);
	clip.show_frame(0);
	wait_for_frame(&clip, 1);
	assert!(clip.current_frame().revision > first.revision);
}

#[test]
fn the_clock_gives_the_frame_of_a_draw() {
	let Some(install) = install() else {
		return;
	};
	let support = VideoSupport::start(&library_path(&install)).expect("the runtime loads");
	let clip = open(&support, &install, "Apocalypse.bik", (1920, 658));
	clip.tick(10.0);
	wait_for_frame(&clip, 1);
	clip.tick(10.5);
	wait_for_frame(&clip, 15);
	clip.tick(11.0);
	wait_for_frame(&clip, 30);
}

#[test]
fn the_view_is_the_top_left_of_the_frame() {
	let Some(install) = install() else {
		return;
	};
	let support = VideoSupport::start(&library_path(&install)).expect("the runtime loads");
	let whole = open(&support, &install, "Apocalypse.bik", (1920, 672));
	let cut = open(&support, &install, "Apocalypse.bik", (1920, 658));
	let narrow = open(&support, &install, "Apocalypse.bik", (1000, 658));
	for clip in [&whole, &cut, &narrow] {
		clip.show_frame(40);
		wait_for_frame(clip, 41);
	}
	let (whole, cut, narrow) = (whole.current_frame(), cut.current_frame(), narrow.current_frame());
	assert_eq!(cut.pixels.len(), 1920 * 658 * 4);
	assert_eq!(cut.pixels[..], whole.pixels[..1920 * 658 * 4]);
	assert_eq!(narrow.pixels.len(), 1000 * 658 * 4);
	assert_eq!(narrow.pixels[..1000 * 4], whole.pixels[..1000 * 4]);
	assert_eq!(narrow.pixels[1000 * 4..2 * 1000 * 4], whole.pixels[1920 * 4..1920 * 4 + 1000 * 4]);
}

#[test]
fn a_closed_clip_drops_its_picture_and_ignores_requests() {
	let Some(install) = install() else {
		return;
	};
	let support = VideoSupport::start(&library_path(&install)).expect("the runtime loads");
	let clip = open(&support, &install, "Apocalypse.bik", (1920, 658));
	clip.show_frame(3);
	wait_for_frame(&clip, 4);
	clip.close();
	assert!(clip.is_closed());
	assert!(clip.current_frame().pixels.is_empty());
	clip.show_frame(5);
	clip.settle();
	assert!(clip.current_frame().pixels.is_empty());
}

#[test]
fn files_that_are_not_videos_do_not_open() {
	let Some(install) = install() else {
		return;
	};
	let support = VideoSupport::start(&library_path(&install)).expect("the runtime loads");
	let videos = install.join("media/videos");
	assert!(support.open(&videos.join("missing.bik"), (10, 10)).is_none());
	assert!(support.open(&videos.join("CDDA.bik.png"), (10, 10)).is_none());
	assert!(support.is_available());
}

#[test]
fn the_bink_2_file_plays_too() {
	let Some(install) = install() else {
		return;
	};
	let support = VideoSupport::start(&library_path(&install)).expect("the runtime loads");
	let clip = open(&support, &install, "guide_combat_2.bk2", (1920, 1080));
	clip.show_frame(3);
	wait_for_frame(&clip, 4);
	assert!(clip.current_frame().pixels.iter().any(|byte| *byte > 16));
}

#[test]
fn a_missing_library_turns_video_off_with_a_reason() {
	match VideoSupport::start(Path::new("/nowhere/libBink2x64.so")) {
		Err(VideoUnavailable::LibraryMissing(path)) => assert!(path.contains("libBink2x64.so")),
		other => panic!("expected a missing library, got {:?}", other.map(|_| ())),
	}
}
