//! The binary tile definition file (spec tile-definitions.md F1, F2, F8).

/// The four bytes a tile definition file starts with (F1).
const MAGIC: &[u8; 4] = b"tdef";
/// The only accepted version (F1).
const SUPPORTED_VERSION: i32 = 1;
/// F8: most tilesets per file, and most tiles per tileset (and tileset number), for file 1 and for other files.
const FIRST_FILE_LIMIT: i32 = 1024;
const OTHER_FILE_LIMIT: i32 = 512;
const FIRST_FILE_NUMBER: i32 = 1;

/// One tileset as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TilesetRecord {
    pub name: String,
    pub image: String,
    pub width: i32,
    pub height: i32,
    pub number: i32,
    /// Each tile's key and value pairs, trimmed, in file order.
    pub tiles: Vec<Vec<(String, String)>>,
}

/// What reading a file gave: the tilesets read, and whether the file stopped early (F8).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TileFile {
    pub tilesets: Vec<TilesetRecord>,
    pub stopped_early: bool,
}

/// Reads a tile definition file. `file_number` sets the limits of F8. Never panics.
pub fn read_tile_file(bytes: &[u8], file_number: i32) -> TileFile {
    let mut reader = Reader { bytes, at: 0 };
    let limit = if file_number == FIRST_FILE_NUMBER {
        FIRST_FILE_LIMIT
    } else {
        OTHER_FILE_LIMIT
    };
    let mut file = TileFile::default();
    if reader.take(MAGIC.len()) != Some(&MAGIC[..]) || reader.number() != Some(SUPPORTED_VERSION) {
        file.stopped_early = true;
        return file;
    }
    let Some(count) = reader.number().filter(|c| (0..=limit).contains(c)) else {
        file.stopped_early = true;
        return file;
    };
    for _ in 0..count {
        match read_tileset(&mut reader, limit) {
            Some(tileset) => file.tilesets.push(tileset),
            None => {
                file.stopped_early = true;
                break;
            }
        }
    }
    file
}

fn read_tileset(reader: &mut Reader<'_>, limit: i32) -> Option<TilesetRecord> {
    let name = reader.text()?;
    let image = reader.text()?;
    let (width, height) = (reader.number()?, reader.number()?);
    let number = reader.number().filter(|n| (1..=limit).contains(n))?;
    let tile_count = reader.number().filter(|c| (0..=limit).contains(c))?;
    let mut tiles = Vec::new();
    for _ in 0..tile_count {
        let pairs = reader.number().filter(|p| *p >= 0)?;
        let mut tile = Vec::new();
        for _ in 0..pairs {
            let key = reader.text()?;
            let value = reader.text()?;
            tile.push((key, value));
        }
        tiles.push(tile);
    }
    Some(TilesetRecord {
        name,
        image,
        width,
        height,
        number,
        tiles,
    })
}

struct Reader<'b> {
    bytes: &'b [u8],
    at: usize,
}

impl<'b> Reader<'b> {
    fn take(&mut self, count: usize) -> Option<&'b [u8]> {
        let end = self.at.checked_add(count)?;
        let slice = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    fn number(&mut self) -> Option<i32> {
        let bytes: [u8; 4] = self.take(4)?.try_into().ok()?;
        Some(i32::from_le_bytes(bytes))
    }

    /// F2: bytes up to the next line feed, one byte per character, trimmed; a carriage return is an error.
    fn text(&mut self) -> Option<String> {
        let rest = self.bytes.get(self.at..)?;
        let end = rest.iter().position(|&b| b == b'\n')?;
        let raw = &rest[..end];
        self.at += end + 1;
        if raw.contains(&b'\r') {
            return None;
        }
        let text: String = raw.iter().map(|&b| char::from(b)).collect();
        Some(text.trim().to_owned())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An invented file in the format of F1.
    /// A tile's pairs in an invented file.
    pub type Pairs<'a> = &'a [(&'a str, &'a str)];

    pub fn file_bytes(tilesets: &[(&str, i32, &[Pairs<'_>])]) -> Vec<u8> {
        let mut out = b"tdef".to_vec();
        out.extend(1i32.to_le_bytes());
        out.extend((tilesets.len() as i32).to_le_bytes());
        for (name, number, tiles) in tilesets {
            for text in [*name, "image"] {
                out.extend(text.bytes());
                out.push(b'\n');
            }
            for n in [tiles.len() as i32, 1, *number, tiles.len() as i32] {
                out.extend(n.to_le_bytes());
            }
            for tile in *tiles {
                out.extend((tile.len() as i32).to_le_bytes());
                for (k, v) in *tile {
                    out.extend(k.bytes());
                    out.push(b'\n');
                    out.extend(v.bytes());
                    out.push(b'\n');
                }
            }
        }
        out
    }

    #[test]
    fn reads_tilesets_and_trimmed_pairs() {
        let bytes = file_bytes(&[("set_a", 2, &[&[(" Key ", "v ")], &[]])]);
        let file = read_tile_file(&bytes, 1);
        assert!(!file.stopped_early);
        assert_eq!(
            file.tilesets[0].tiles,
            vec![vec![("Key".to_owned(), "v".to_owned())], vec![]]
        );
    }

    #[test]
    fn a_truncated_or_foreign_file_keeps_what_was_read() {
        let bytes = file_bytes(&[("a", 1, &[&[("k", "v")]]), ("b", 2, &[&[("k", "v")]])]);
        for end in 0..bytes.len() {
            let file = read_tile_file(&bytes[..end], 1);
            assert!(file.stopped_early);
            assert!(file.tilesets.len() <= 1);
        }
        assert!(read_tile_file(b"nope", 1).tilesets.is_empty());
    }
}
