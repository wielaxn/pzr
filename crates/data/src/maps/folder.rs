//! One map folder: its `map.info`, its cells (the header files it holds, C5), the legacy cells it has (W2), and
//! reading its cell files from disk or, for tests, from memory.

use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use super::MapFileError;
use super::grid::{
    CellPos, HEADER_PREFIX, HEADER_SUFFIX, cell_of_file_name, cell_of_legacy_cell,
    header_file_name, squares_file_name,
};
use super::header::{CellHeader, read_cell_header};
use super::info::{MapInfo, read_map_info};
use super::squares::{
    CHUNK_TABLE_BYTES, ChunkSquares, ChunkTable, read_chunk_squares, read_chunk_table,
};
use crate::DataError;

/// I1: the description file of a map folder.
pub const MAP_INFO_FILE: &str = "map.info";

/// Where a folder's files come from.
#[derive(Debug, Clone)]
enum FolderFiles {
    /// D2: a folder the `Map` setting names that does not exist.
    Missing,
    Disk(PathBuf),
    /// Invented files by name, for tests.
    Memory(BTreeMap<String, Vec<u8>>),
}

/// A map folder of the `Map` setting.
#[derive(Debug, Clone)]
pub struct MapFolder {
    pub name: String,
    /// `None` when the folder has no `map.info` (or does not exist).
    pub info: Option<MapInfo>,
    /// C5: the cells of the header files it holds, sorted.
    pub cells: Vec<CellPos>,
    cell_set: HashSet<CellPos>,
    files: FolderFiles,
}

impl MapFolder {
    /// D2: a folder that does not exist: no cells.
    pub fn missing(name: &str) -> MapFolder {
        MapFolder::with_files(name, None, Vec::new(), FolderFiles::Missing)
    }

    /// Reads a folder's `map.info` and lists its header files.
    pub fn open(name: &str, path: &Path) -> Result<MapFolder, DataError> {
        let io = |source| DataError::Io {
            path: path.to_owned(),
            source,
        };
        let mut cells = Vec::new();
        for entry in std::fs::read_dir(path).map_err(io)? {
            let file_name = entry.map_err(io)?.file_name();
            if let Some(cell) = file_name
                .to_str()
                .and_then(|n| cell_of_file_name(n, HEADER_PREFIX, HEADER_SUFFIX))
            {
                cells.push(cell);
            }
        }
        let info = std::fs::read(path.join(MAP_INFO_FILE))
            .ok()
            .map(|bytes| read_map_info(&String::from_utf8_lossy(&bytes)));
        Ok(MapFolder::with_files(
            name,
            info,
            cells,
            FolderFiles::Disk(path.to_owned()),
        ))
    }

    /// A folder made of invented files (name to bytes); its cells are its header files.
    pub fn from_memory(name: &str, files: BTreeMap<String, Vec<u8>>) -> MapFolder {
        let cells = files
            .keys()
            .filter_map(|n| cell_of_file_name(n, HEADER_PREFIX, HEADER_SUFFIX))
            .collect();
        let info = files
            .get(MAP_INFO_FILE)
            .map(|bytes| read_map_info(&String::from_utf8_lossy(bytes)));
        MapFolder::with_files(name, info, cells, FolderFiles::Memory(files))
    }

    fn with_files(
        name: &str,
        info: Option<MapInfo>,
        mut cells: Vec<CellPos>,
        files: FolderFiles,
    ) -> MapFolder {
        cells.sort_unstable();
        cells.dedup();
        MapFolder {
            name: name.to_owned(),
            info,
            cell_set: cells.iter().copied().collect(),
            cells,
            files,
        }
    }

    pub fn has_cell(&self, cell: CellPos) -> bool {
        self.cell_set.contains(&cell)
    }

    /// W2: the folder has legacy cell (ax, ay) when it holds the cell its corner starts in and the cell one
    /// further in x and y.
    pub fn has_legacy_cell(&self, ax: i32, ay: i32) -> bool {
        let corner = (cell_of_legacy_cell(ax), cell_of_legacy_cell(ay));
        self.has_cell(corner) && self.has_cell((corner.0 + 1, corner.1 + 1))
    }

    /// P8: a folder without `fixed2x=true` is an old-format map.
    pub fn is_old_format(&self) -> bool {
        !self.info.as_ref().is_some_and(|i| i.fixed_2x)
    }

    /// Reads the header of one of the folder's cells.
    pub fn read_header(&self, cell: CellPos) -> Result<CellHeader, MapFileError> {
        let name = header_file_name(cell);
        let bytes = self
            .read_whole(&name)?
            .ok_or_else(|| MapFileError::new(format!("{name} is missing")))?;
        read_cell_header(&bytes, cell).map_err(|e| e.in_file(&name))
    }

    /// Whether the folder has a squares file for the cell (W3).
    pub fn has_squares(&self, cell: CellPos) -> bool {
        let name = squares_file_name(cell);
        match &self.files {
            FolderFiles::Missing => false,
            FolderFiles::Disk(path) => path.join(name).is_file(),
            FolderFiles::Memory(files) => files.contains_key(&name),
        }
    }

    /// The tiles of chunk (lx, ly) of a cell's squares file, `None` when the folder has no squares file for it.
    pub fn read_chunk(
        &self,
        cell: CellPos,
        (lx, ly): (i32, i32),
        levels: std::ops::RangeInclusive<i32>,
    ) -> Result<Option<ChunkSquares>, MapFileError> {
        let name = squares_file_name(cell);
        let in_file = |e: MapFileError| e.in_file(&name);
        let Some(length) = self.length(&name) else {
            return Ok(None);
        };
        let table_bytes = self.read_range(&name, 0, CHUNK_TABLE_BYTES)?;
        let table = read_chunk_table(&table_bytes).map_err(in_file)?;
        let start = table
            .chunk_start(lx, ly)
            .filter(|&s| s <= length)
            .ok_or_else(|| in_file(MapFileError::new("chunk offset outside the file")))?;
        self.read_chunk_at(&name, &table, start, length, levels)
            .map(Some)
            .map_err(in_file)
    }

    /// Reads up to the next chunk start first, and to the file end when that is not enough.
    fn read_chunk_at(
        &self,
        name: &str,
        table: &ChunkTable,
        start: usize,
        length: usize,
        levels: std::ops::RangeInclusive<i32>,
    ) -> Result<ChunkSquares, MapFileError> {
        let end = table.chunk_end(start, length);
        let data = self.read_range(name, start, end - start)?;
        match read_chunk_squares(&data, levels.clone()) {
            Ok(chunk) => Ok(chunk),
            Err(_) if end < length => {
                let data = self.read_range(name, start, length - start)?;
                read_chunk_squares(&data, levels)
            }
            Err(e) => Err(e),
        }
    }

    /// The whole file, `None` when it does not exist.
    pub fn read_whole(&self, name: &str) -> Result<Option<Vec<u8>>, MapFileError> {
        match &self.files {
            FolderFiles::Missing => Ok(None),
            FolderFiles::Memory(files) => Ok(files.get(name).cloned()),
            FolderFiles::Disk(path) => match std::fs::read(path.join(name)) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(MapFileError::new(format!("cannot read {name}: {e}"))),
            },
        }
    }

    fn length(&self, name: &str) -> Option<usize> {
        match &self.files {
            FolderFiles::Missing => None,
            FolderFiles::Memory(files) => files.get(name).map(Vec::len),
            FolderFiles::Disk(path) => std::fs::metadata(path.join(name))
                .ok()
                .filter(|m| m.is_file())
                .and_then(|m| usize::try_from(m.len()).ok()),
        }
    }

    /// Up to `count` bytes from `start` (fewer at the file end).
    fn read_range(&self, name: &str, start: usize, count: usize) -> Result<Vec<u8>, MapFileError> {
        let cannot = |e: std::io::Error| MapFileError::new(format!("cannot read {name}: {e}"));
        match &self.files {
            FolderFiles::Missing => Ok(Vec::new()),
            FolderFiles::Memory(files) => Ok(files
                .get(name)
                .and_then(|b| b.get(start.min(b.len())..start.saturating_add(count).min(b.len())))
                .unwrap_or_default()
                .to_vec()),
            FolderFiles::Disk(path) => {
                let mut file = std::fs::File::open(path.join(name)).map_err(cannot)?;
                file.seek(SeekFrom::Start(start as u64)).map_err(cannot)?;
                let mut bytes = Vec::with_capacity(count);
                file.take(count as u64)
                    .read_to_end(&mut bytes)
                    .map_err(cannot)?;
                Ok(bytes)
            }
        }
    }
}
