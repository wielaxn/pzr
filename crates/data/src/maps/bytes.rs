//! A little-endian reader over the bytes of a map cell file (spec map-files.md, the header and squares tables).
//! Every read checks the remaining length, so a truncated or garbage file gives `None`, never a panic.

/// Line feed and carriage return around a text (header "Little-endian. ... A text is ...").
const LINE_FEED: u8 = b'\n';
const CARRIAGE_RETURN: u8 = b'\r';

/// A cursor over a byte slice.
#[derive(Debug, Clone)]
pub(crate) struct ByteReader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> ByteReader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> ByteReader<'a> {
        ByteReader { bytes, at: 0 }
    }

    pub(crate) fn position(&self) -> usize {
        self.at
    }

    pub(crate) fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }

    /// The next `count` bytes, or `None` when the file ends first.
    pub(crate) fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(count)?;
        let slice = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    /// The next bytes when they equal `expected` (consumed), else nothing is consumed.
    pub(crate) fn skip_if(&mut self, expected: &[u8]) -> bool {
        let found = self.bytes.get(self.at..self.at + expected.len()) == Some(expected);
        if found {
            self.at += expected.len();
        }
        found
    }

    /// A 32-bit signed little-endian number.
    pub(crate) fn number(&mut self) -> Option<i32> {
        let bytes = self.take(4)?;
        Some(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// A number used as a count: `None` when negative or when even one byte per item cannot follow.
    pub(crate) fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(self.number()?).ok()?;
        (count <= self.remaining()).then_some(count)
    }

    /// The bytes up to the next line feed as UTF-8 (invalid sequences replaced), one carriage return before the
    /// line feed dropped. `None` when no line feed follows.
    pub(crate) fn text(&mut self) -> Option<String> {
        let rest = &self.bytes[self.at..];
        let end = rest.iter().position(|&b| b == LINE_FEED)?;
        let mut line = &rest[..end];
        if line.last() == Some(&CARRIAGE_RETURN) {
            line = &line[..line.len() - 1];
        }
        self.at += end + 1;
        Some(String::from_utf8_lossy(line).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_end_at_a_line_feed_and_drop_one_carriage_return() {
        let mut reader = ByteReader::new(b"ab\r\ncd\nef");
        assert_eq!(reader.text().as_deref(), Some("ab"));
        assert_eq!(reader.text().as_deref(), Some("cd"));
        assert_eq!(reader.text(), None);
    }

    #[test]
    fn short_input_gives_nothing() {
        let mut reader = ByteReader::new(&[1, 0, 0]);
        assert_eq!(reader.number(), None);
        let mut reader = ByteReader::new(&[255, 255, 255, 127]);
        assert_eq!(reader.count(), None);
        let mut reader = ByteReader::new(&[2, 0, 0, 0, 9]);
        assert_eq!(reader.count(), None);
    }
}
