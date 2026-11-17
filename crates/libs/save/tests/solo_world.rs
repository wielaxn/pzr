//! The top-level files of a stock single-player world (`.local/golden/save-solo/sv1`, taken from a stock client run; skipped when absent): the codecs
//! of `solo_files` read them, and the files they write have the stock's sizes where the layout is complete.

use std::path::PathBuf;

use pz_save::world::{ClockRecord, MapVersionFile, WorldGenerationFile};

fn world() -> Option<PathBuf> {
	let root = pz_probe_kit::config::repo_root();
	let folder = root.join(".local/golden/save-solo/sv1");
	folder.is_dir().then_some(folder)
}

#[test]
fn the_stock_solo_files_decode_and_the_fixed_ones_re_encode_to_the_same_bytes() {
	let Some(world) = world() else {
		eprintln!("skipped: no stock solo world under .local/golden/save-solo");
		return;
	};
	let ver = std::fs::read(world.join("map_ver.bin")).unwrap();
	let maps = MapVersionFile::decode(&ver).unwrap();
	assert!(maps.maps.starts_with("Echo Creek"));
	assert_eq!(maps.encode().unwrap(), ver);
	let generation = std::fs::read(world.join("map_worldgen.bin")).unwrap();
	let decoded = WorldGenerationFile::decode(&generation).unwrap();
	assert_eq!(decoded.cell_offsets, [-250, -250, 250, 250]);
	assert_eq!(decoded.encode().unwrap(), generation);
	let clock = ClockRecord::decode(&std::fs::read(world.join("map_t.bin")).unwrap()).unwrap();
	assert_eq!((clock.day, clock.month, clock.year), (8, 6, 1993));
	assert!((9.0..10.0).contains(&clock.time_of_day));
	for (name, bytes) in pz_save::world::EMPTY_SOLO_FILES {
		let stock = std::fs::read(world.join(name)).unwrap();
		assert_eq!(stock, bytes, "{name}");
	}
}

/// The `.schema` of a database as the `sqlite3` command line tool prints it; none when the tool is not installed.
fn schema_of(path: &std::path::Path) -> Option<String> {
	let output = std::process::Command::new("sqlite3").arg(path).arg(".schema").output().ok()?;
	output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[test]
fn the_databases_we_write_have_the_stocks_tables_and_the_row_reads_with_the_command_line_tool() {
	let Some(world) = world() else {
		eprintln!("skipped: no stock solo world under .local/golden/save-solo");
		return;
	};
	let folder = std::env::temp_dir().join(format!("pz-solo-db-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).unwrap();
	let row = pz_save::database::LocalPlayerRow {
		id: pz_save::database::LOCAL_PLAYER_ID,
		name: "Latonia Agnew".to_owned(),
		x: 10997.5,
		y: 9699.5,
		z: 0.0,
		data: vec![1, 2, 3],
		is_dead: false,
	};
	pz_save::database::write_players_db(&folder.join("players.db"), &[row]).unwrap();
	pz_save::database::write_empty_vehicles_db(&folder.join("vehicles.db")).unwrap();
	for name in ["players.db", "vehicles.db"] {
		let (Some(stock), Some(ours)) = (schema_of(&world.join(name)), schema_of(&folder.join(name))) else {
			eprintln!("skipped: no sqlite3 tool");
			return;
		};
		assert_eq!(ours, stock, "{name}: the tables are the stock's");
	}
	let output = std::process::Command::new("sqlite3")
		.arg(folder.join("players.db"))
		.arg("select id, name, wx, wy, x, y, z, worldversion, length(data), isDead from localPlayers")
		.output()
		.unwrap();
	assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "1|Latonia Agnew|1374|1212|10997.5|9699.5|0.0|251|3|0");
	let _ = std::fs::remove_dir_all(folder);
}
