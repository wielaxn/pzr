//! `getVideo` and the video texture through Lua (spec/ui/video.md VD3, VD16, VD21): with no runtime, a request answers nil and one line of the log says
//! why; a name that climbs out of the video folder answers nil. The playing of real files is checked by `tests/oracle/ui/video_flow_check.py`.

#[allow(dead_code, reason = "the shared fixture also holds the helpers other tests use")]
mod support;

use support::{fixture, scratch};

fn client_with_missing_runtime(f: &support::Fixture) -> std::path::PathBuf {
	let install = scratch("video");
	f.client().install.replace(Some(install.clone()));
	f.client().video.borrow_mut().use_library(install.join("natives/missing.so"));
	install
}

#[test]
fn a_video_without_the_runtime_is_nil_and_the_log_says_why_once() {
	let f = fixture();
	let install = client_with_missing_runtime(&f);
	f.client().options.borrow_mut().change("doVideoEffects", "true").unwrap();
	assert!(f.run("return getVideo('Apocalypse.bik', 1920, 658)")[0].is_nil());
	assert!(f.run("return getVideo('Outbreak.bik', 1920, 658)")[0].is_nil());
	let lines: Vec<String> = f
		.client()
		.console
		.borrow()
		.iter()
		.filter(|line| line.contains("video is off"))
		.cloned()
		.collect();
	assert_eq!(lines.len(), 1, "{lines:?}");
	std::fs::remove_dir_all(&install).unwrap();
}

#[test]
fn a_name_that_climbs_out_of_the_video_folder_is_nil() {
	let f = fixture();
	let install = client_with_missing_runtime(&f);
	f.client().options.borrow_mut().change("doVideoEffects", "true").unwrap();
	assert!(f.run("return getVideo('../x.bik', 10, 10)")[0].is_nil());
	std::fs::remove_dir_all(&install).unwrap();
}

#[test]
fn with_the_option_off_no_video_is_asked_for() {
	let f = fixture();
	let install = client_with_missing_runtime(&f);
	f.client().options.borrow_mut().change("doVideoEffects", "false").unwrap();
	assert!(f.run("return getVideo('Apocalypse.bik', 1920, 658)")[0].is_nil());
	assert!(f.client().console.borrow().iter().all(|line| !line.contains("video is off")));
	std::fs::remove_dir_all(&install).unwrap();
}
