//! The world's sandbox save, `map_sand.bin`. spec: data.options.sandbox.001 F7.
//!
//! Big endian: `SAND`, the save format number, the sandbox version, the option count, then name and value texts
//! for each option, then the name of the world preset. A text is a 16-bit length and its bytes.

use super::SANDBOX_FORMAT_VERSION;
use super::SandboxOptions;
use super::upgrade::upgrade_value;

const MAGIC: &[u8; 4] = b"SAND";
/// The save format number stored in the file (F7).
const SAVE_FORMAT_NUMBER: i32 = 251;

/// Why a save could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFileError {
    NotASandboxSave,
    Truncated,
}

impl SandboxOptions {
    /// F7: the bytes of `map_sand.bin` for the current values and the world preset name.
    pub fn to_save_bytes(&self, preset_name: &str) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend(SAVE_FORMAT_NUMBER.to_be_bytes());
        out.extend((SANDBOX_FORMAT_VERSION as i32).to_be_bytes());
        out.extend((self.options().len() as i32).to_be_bytes());
        for (name, value) in self.value_texts() {
            push_text(&mut out, &name);
            push_text(&mut out, &value);
        }
        push_text(&mut out, preset_name);
        out
    }

    /// F7: applies the values of a save onto the current options, with the version upgrades of the stored
    /// version. Returns the stored world preset name.
    pub fn load_save_bytes(&mut self, bytes: &[u8]) -> Result<String, SaveFileError> {
        let mut reader = Reader { bytes, at: 0 };
        if reader.take(MAGIC.len())? != MAGIC {
            return Err(SaveFileError::NotASandboxSave);
        }
        let _format = reader.int()?;
        let version = i64::from(reader.int()?);
        let count = reader.int()?;
        for _ in 0..count.max(0) {
            let name = reader.text()?;
            let value = reader.text()?;
            let value = upgrade_value(version, &name, &value);
            let _ = self.set_text(&name, &value);
        }
        reader.text()
    }
}

fn push_text(out: &mut Vec<u8>, text: &str) {
    let bytes = text.as_bytes();
    let length = u16::try_from(bytes.len()).unwrap_or(u16::MAX);
    out.extend(length.to_be_bytes());
    out.extend(&bytes[..usize::from(length)]);
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], SaveFileError> {
        let end = self.at.checked_add(count).ok_or(SaveFileError::Truncated)?;
        let slice = self
            .bytes
            .get(self.at..end)
            .ok_or(SaveFileError::Truncated)?;
        self.at = end;
        Ok(slice)
    }

    fn int(&mut self) -> Result<i32, SaveFileError> {
        let bytes: [u8; 4] = self
            .take(4)?
            .try_into()
            .map_err(|_| SaveFileError::Truncated)?;
        Ok(i32::from_be_bytes(bytes))
    }

    fn text(&mut self) -> Result<String, SaveFileError> {
        let length: [u8; 2] = self
            .take(2)?
            .try_into()
            .map_err(|_| SaveFileError::Truncated)?;
        let bytes = self.take(usize::from(u16::from_be_bytes(length)))?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_round_trips_values_and_preset_name() {
        let mut options = SandboxOptions::new();
        options.set_text("Zombies", "2").unwrap();
        let bytes = options.to_save_bytes("Apocalypse");
        assert_eq!(&bytes[..4], b"SAND");
        assert_eq!(&bytes[4..8], &251i32.to_be_bytes());
        let mut loaded = SandboxOptions::new();
        let preset = loaded.load_save_bytes(&bytes).unwrap();
        assert_eq!(preset, "Apocalypse");
        assert_eq!(loaded.value_texts(), options.value_texts());
    }

    #[test]
    fn damaged_saves_are_errors_not_panics() {
        let mut options = SandboxOptions::new();
        assert_eq!(
            options.load_save_bytes(b"NOPE"),
            Err(SaveFileError::NotASandboxSave)
        );
        let good = SandboxOptions::new().to_save_bytes("X");
        for cut in [0, 3, 10, 40, good.len() - 1] {
            assert!(options.load_save_bytes(&good[..cut]).is_err(), "cut {cut}");
        }
    }
}
