//! The texture pack container: pages, their named sub-textures and their PNG images (spec texture-packs.md C1 to
//! C6).

use std::fmt;

/// The four bytes a versioned pack starts with (C2).
const MAGIC: &[u8; 4] = b"PZPK";
/// The only version accepted after the magic (C2).
const SUPPORTED_VERSION: i32 = 1;
/// C5: the bytes that end a page image in a version 0 pack.
const VERSION_0_IMAGE_END: [u8; 4] = [0xEF, 0xBE, 0xAD, 0xDE];

/// A named rectangle on a page (C4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubTexture {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub frame_width: i32,
    pub frame_height: i32,
}

/// One page: its sub-textures and the bytes of its PNG image (C3, C5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackPage {
    pub name: String,
    /// The stored alpha number; non-zero means the page has transparency.
    pub alpha: i32,
    pub sub_textures: Vec<SubTexture>,
    pub png: Vec<u8>,
}

/// Why a pack cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackError {
    UnsupportedVersion(i32),
    /// A count or length below 0, beyond the file, or an end of file inside a page.
    Truncated {
        at: usize,
    },
    /// Bytes are left after the last page (C6).
    TrailingBytes {
        at: usize,
    },
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackError::UnsupportedVersion(v) => write!(f, "unsupported texture pack version {v}"),
            PackError::Truncated { at } => {
                write!(f, "texture pack ends or is malformed at byte {at}")
            }
            PackError::TrailingBytes { at } => {
                write!(f, "texture pack has bytes after its last page, at {at}")
            }
        }
    }
}

impl std::error::Error for PackError {}

/// Reads a texture pack. Never panics.
pub fn read_texture_pack(bytes: &[u8]) -> Result<Vec<PackPage>, PackError> {
    let mut reader = Reader { bytes, at: 0 };
    let version = if bytes.starts_with(MAGIC) {
        reader.at = MAGIC.len();
        let version = reader.number()?;
        if version != SUPPORTED_VERSION {
            return Err(PackError::UnsupportedVersion(version));
        }
        version
    } else {
        0
    };
    let page_count = reader.count()?;
    let mut pages = Vec::new();
    for _ in 0..page_count {
        pages.push(read_page(&mut reader, version)?);
    }
    if reader.at != bytes.len() {
        return Err(PackError::TrailingBytes { at: reader.at });
    }
    Ok(pages)
}

fn read_page(reader: &mut Reader<'_>, version: i32) -> Result<PackPage, PackError> {
    let name = reader.text()?;
    let count = reader.count()?;
    let alpha = reader.number()?;
    let mut sub_textures = Vec::new();
    for _ in 0..count {
        sub_textures.push(read_sub_texture(reader)?);
    }
    let png = if version == 0 {
        reader.until_marker()?
    } else {
        reader.sized_bytes()?
    };
    Ok(PackPage {
        name,
        alpha,
        sub_textures,
        png,
    })
}

fn read_sub_texture(reader: &mut Reader<'_>) -> Result<SubTexture, PackError> {
    let name = reader.text()?;
    let mut n = [0i32; 8];
    for value in &mut n {
        *value = reader.number()?;
    }
    let [
        x,
        y,
        width,
        height,
        offset_x,
        offset_y,
        frame_width,
        frame_height,
    ] = n;
    Ok(SubTexture {
        name,
        x,
        y,
        width,
        height,
        offset_x,
        offset_y,
        frame_width,
        frame_height,
    })
}

struct Reader<'b> {
    bytes: &'b [u8],
    at: usize,
}

impl<'b> Reader<'b> {
    fn truncated(&self) -> PackError {
        PackError::Truncated { at: self.at }
    }

    fn take(&mut self, count: usize) -> Result<&'b [u8], PackError> {
        let end = self.at.checked_add(count).ok_or(self.truncated())?;
        let slice = self.bytes.get(self.at..end).ok_or(self.truncated())?;
        self.at = end;
        Ok(slice)
    }

    /// C1: a 32-bit signed little-endian number.
    fn number(&mut self) -> Result<i32, PackError> {
        let bytes: [u8; 4] = self.take(4)?.try_into().map_err(|_| self.truncated())?;
        Ok(i32::from_le_bytes(bytes))
    }

    fn count(&mut self) -> Result<usize, PackError> {
        usize::try_from(self.number()?).map_err(|_| self.truncated())
    }

    /// C1: a length and that many Latin-1 bytes.
    fn text(&mut self) -> Result<String, PackError> {
        let length = self.count()?;
        Ok(self.take(length)?.iter().map(|&b| char::from(b)).collect())
    }

    /// C5, version 1.
    fn sized_bytes(&mut self) -> Result<Vec<u8>, PackError> {
        let length = self.count()?;
        Ok(self.take(length)?.to_vec())
    }

    /// C5, version 0: bytes up to the end marker, which is skipped.
    fn until_marker(&mut self) -> Result<Vec<u8>, PackError> {
        let rest = self.bytes.get(self.at..).ok_or(self.truncated())?;
        let end = rest
            .windows(4)
            .position(|w| w == VERSION_0_IMAGE_END)
            .ok_or(self.truncated())?;
        let image = rest[..end].to_vec();
        self.at += end + VERSION_0_IMAGE_END.len();
        Ok(image)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An invented version 1 pack with one page.
    pub fn pack_bytes(page: &str, subs: &[(&str, [i32; 8])], png: &[u8]) -> Vec<u8> {
        let mut out = b"PZPK".to_vec();
        let text = |out: &mut Vec<u8>, t: &str| {
            out.extend((t.len() as i32).to_le_bytes());
            out.extend(t.bytes());
        };
        out.extend(1i32.to_le_bytes());
        out.extend(1i32.to_le_bytes());
        text(&mut out, page);
        out.extend((subs.len() as i32).to_le_bytes());
        out.extend(1i32.to_le_bytes());
        for (name, numbers) in subs {
            text(&mut out, name);
            numbers.iter().for_each(|n| out.extend(n.to_le_bytes()));
        }
        out.extend((png.len() as i32).to_le_bytes());
        out.extend(png);
        out
    }

    #[test]
    fn reads_pages_and_sub_textures() {
        let bytes = pack_bytes("page", &[("tile_0", [1, 2, 3, 4, 5, 6, 7, 8])], b"img");
        let pages = read_texture_pack(&bytes).unwrap();
        assert_eq!(pages[0].name, "page");
        assert_eq!(pages[0].sub_textures[0].frame_height, 8);
        assert_eq!(pages[0].png, b"img");
    }

    #[test]
    fn malformed_packs_are_errors_not_panics() {
        let bytes = pack_bytes("page", &[("tile_0", [1, 2, 3, 4, 5, 6, 7, 8])], b"img");
        for end in 0..bytes.len() {
            assert!(read_texture_pack(&bytes[..end]).is_err(), "{end}");
        }
        let mut extra = bytes.clone();
        extra.push(0);
        assert_eq!(
            read_texture_pack(&extra),
            Err(PackError::TrailingBytes { at: bytes.len() })
        );
    }
}
