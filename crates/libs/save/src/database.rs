//! The two databases of a single-player world: `players.db` (the played character) and `vehicles.db`, SQLite files with the stock's tables
//! (spec save.db.players.001, save.db.vehicles.001, D1 and D4). The blobs are the records of [`crate::player`] and [`crate::vehicle`].

use std::path::Path;

use rusqlite::{Connection, params};

/// The save version written in the `worldversion` column.
pub const WORLD_VERSION: i64 = 251;
/// The `localPlayers` row of the one local character.
pub const LOCAL_PLAYER_ID: i64 = 1;
/// A chunk is this many squares along a side: the `wx` and `wy` columns count chunks.
const CHUNK_SIDE: f64 = 8.0;

const PLAYERS_TABLES: [&str; 3] = [
	"CREATE TABLE localPlayers (id   INTEGER PRIMARY KEY NOT NULL,name STRING,wx    INTEGER,wy    INTEGER,x    FLOAT,y    FLOAT,z    FLOAT,worldversion    INTEGER,data BLOB,isDead BOOLEAN)",
	"CREATE TABLE networkPlayers (id   INTEGER PRIMARY KEY NOT NULL,world TEXT,username TEXT,playerIndex   INTEGER,name STRING,steamid STRING,x    FLOAT,y    FLOAT,z    FLOAT,worldversion    INTEGER,data BLOB,isDead BOOLEAN,splitUsername STRING)",
	"CREATE INDEX inpusername ON networkPlayers (username)",
];
const VEHICLES_TABLES: [&str; 3] = [
	"CREATE TABLE vehicles (id   INTEGER PRIMARY KEY NOT NULL,wx    INTEGER,wy    INTEGER,x    FLOAT,y    FLOAT,inMeta BOOLEAN NULL DEFAULT FALSE,worldversion    INTEGER,data BLOB)",
	"CREATE INDEX ivwx ON vehicles (wx)",
	"CREATE INDEX ivwy ON vehicles (wy)",
];

/// One row of `localPlayers`.
#[derive(Debug, Clone, PartialEq)]
pub struct LocalPlayerRow {
	pub id: i64,
	/// "forename surname".
	pub name: String,
	/// Position in squares.
	pub x: f32,
	pub y: f32,
	pub z: f32,
	/// The player record (D5 to D16).
	pub data: Vec<u8>,
	pub is_dead: bool,
}

impl LocalPlayerRow {
	/// The chunk the row's position is in (the `wx` and `wy` columns).
	pub fn chunk(&self) -> (i64, i64) {
		(
			(f64::from(self.x) / CHUNK_SIDE).floor() as i64,
			(f64::from(self.y) / CHUNK_SIDE).floor() as i64,
		)
	}
}

/// What went wrong with a database file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseError(pub String);

impl From<rusqlite::Error> for DatabaseError {
	fn from(error: rusqlite::Error) -> Self {
		DatabaseError(error.to_string())
	}
}

/// Writes `players.db` with the local players given (the file is made again, as the stock's tables).
pub fn write_players_db(
	path: &Path,
	local: &[LocalPlayerRow],
) -> Result<(), DatabaseError> {
	let connection = fresh_database(path, &PLAYERS_TABLES)?;
	for row in local {
		let (wx, wy) = row.chunk();
		connection.execute(
			"INSERT INTO localPlayers (id, name, wx, wy, x, y, z, worldversion, data, isDead) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
			params![row.id, row.name, wx, wy, row.x, row.y, row.z, WORLD_VERSION, row.data, row.is_dead],
		)?;
	}
	Ok(())
}

/// Writes a `vehicles.db` with no vehicle.
pub fn write_empty_vehicles_db(path: &Path) -> Result<(), DatabaseError> {
	fresh_database(path, &VEHICLES_TABLES).map(|_| ())
}

/// The `localPlayers` rows of a `players.db`, in id order; none when the file is missing.
pub fn read_local_players(path: &Path) -> Result<Vec<LocalPlayerRow>, DatabaseError> {
	if !path.is_file() {
		return Ok(Vec::new());
	}
	let connection = Connection::open(path)?;
	let mut statement = connection
		.prepare("SELECT id, name, x, y, z, data, isDead FROM localPlayers ORDER BY id")?;
	let rows = statement.query_map([], |row| {
		Ok(LocalPlayerRow {
			id: row.get(0)?,
			name: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
			x: row.get(2)?,
			y: row.get(3)?,
			z: row.get(4)?,
			data: row.get::<_, Option<Vec<u8>>>(5)?.unwrap_or_default(),
			is_dead: row.get::<_, Option<bool>>(6)?.unwrap_or(false),
		})
	})?;
	rows.collect::<Result<Vec<_>, _>>().map_err(DatabaseError::from)
}

/// A new database file with the tables given: an existing file is removed first, so a save never keeps rows of an older one.
fn fresh_database(
	path: &Path,
	tables: &[&str],
) -> Result<Connection, DatabaseError> {
	let _ = std::fs::remove_file(path);
	let connection = Connection::open(path)?;
	for statement in tables {
		connection.execute(statement, [])?;
	}
	Ok(connection)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn scratch(name: &str) -> std::path::PathBuf {
		let folder = std::env::temp_dir().join(format!("pz-save-db-{}-{name}", std::process::id()));
		let _ = std::fs::remove_dir_all(&folder);
		std::fs::create_dir_all(&folder).expect("a scratch folder");
		folder
	}

	#[test]
	fn a_local_player_row_comes_back_with_its_chunk() {
		let folder = scratch("players");
		let path = folder.join("players.db");
		let row = LocalPlayerRow {
			id: LOCAL_PLAYER_ID,
			name: "Latonia Agnew".to_owned(),
			x: 10997.5,
			y: 9699.5,
			z: 0.0,
			data: vec![1, 2, 3, 4],
			is_dead: false,
		};
		assert_eq!(row.chunk(), (1374, 1212));
		write_players_db(&path, std::slice::from_ref(&row)).unwrap();
		assert_eq!(read_local_players(&path).unwrap(), vec![row]);
		write_empty_vehicles_db(&folder.join("vehicles.db")).unwrap();
		assert!(read_local_players(&folder.join("none.db")).unwrap().is_empty());
		let _ = std::fs::remove_dir_all(folder);
	}
}
