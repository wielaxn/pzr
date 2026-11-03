//! The `Name=value` file reader shared by the server options, the client options, the saved sandbox presets and
//! the old zombie file. spec: data.options.server.001 I2.

/// What a file holds once read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IniFile {
    /// The text after the version word's `=`, when the file has that line.
    pub version: Option<String>,
    /// The `key`, `value` pairs in file order (keys exactly as written).
    pub entries: Vec<(String, String)>,
}

/// A line with an empty key makes the whole read fail (I2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyKey;

/// Characters at or below the space count as blank when trimming a line.
fn trim_line(line: &str) -> &str {
    line.trim_matches(|c: char| c <= ' ')
}

/// I2: reads the lines of a file. `version_word` is the key of the version line (`Version`, or `version` for the
/// client options).
pub fn read_ini(text: &str, version_word: &str) -> Result<IniFile, EmptyKey> {
    let mut file = IniFile::default();
    for raw in text.split('\n') {
        let line = trim_line(raw);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.is_empty() {
            return Err(EmptyKey);
        }
        if key == version_word {
            file.version = Some(value.to_owned());
        } else {
            file.entries.push((key.to_owned(), value.to_owned()));
        }
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_trimmed_as_a_whole_and_cut_at_the_first_equals() {
        let file = read_ini(
            "  PVP =false \r\n# c\n\nno equals\na=b=c\nChatStreams=\nPw=  spaced pw\n",
            "Version",
        )
        .unwrap();
        assert_eq!(
            file.entries,
            vec![
                ("PVP ".to_owned(), "false".to_owned()),
                ("a".to_owned(), "b=c".to_owned()),
                ("ChatStreams".to_owned(), String::new()),
                ("Pw".to_owned(), "  spaced pw".to_owned()),
            ]
        );
    }

    #[test]
    fn the_version_line_is_not_an_entry_and_is_case_sensitive() {
        let file = read_ini("Version=6\nversion=2\n", "Version").unwrap();
        assert_eq!(file.version.as_deref(), Some("6"));
        assert_eq!(file.entries, vec![("version".to_owned(), "2".to_owned())]);
    }

    #[test]
    fn an_empty_key_fails_the_whole_read() {
        assert_eq!(read_ini("A=1\n=3\n", "Version"), Err(EmptyKey));
    }
}
