//! Voice styles. spec: data.voice.styles.001 V1 to V4.

use super::merge::{append_all, merge_into};
use super::reading::{children_named, int_field, last_text};
use super::text_order::equal_ignoring_case;
use crate::xml::{Element, parse_xml};

/// Where the voice styles are, below a source's root (F1).
pub const VOICE_STYLES_PATH: &str = "media/voiceStyles/voiceStyles.xml";
const VOICE_STYLES_ROOT: &str = "voiceStyles";
/// V1: the body type of a style that names none.
const DEFAULT_BODY_TYPE: i32 = 1;

/// V1: one voice style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceStyle {
    pub name: String,
    pub prefix: String,
    pub voice_type: i32,
    pub body_type_default: i32,
}

impl VoiceStyle {
    /// V2: the style every list starts with: no name, no prefix, not valid.
    pub fn none() -> VoiceStyle {
        VoiceStyle {
            name: String::new(),
            prefix: String::new(),
            voice_type: 0,
            body_type_default: DEFAULT_BODY_TYPE,
        }
    }

    /// V1: reads one `style` element.
    pub fn read(element: &Element) -> VoiceStyle {
        VoiceStyle {
            name: last_text(element, "name").unwrap_or_default().to_owned(),
            prefix: last_text(element, "prefix").unwrap_or_default().to_owned(),
            voice_type: int_field(element, "voiceType", 0),
            body_type_default: int_field(element, "bodyTypeDefault", DEFAULT_BODY_TYPE),
        }
    }

    /// V1: valid when the prefix is not blank.
    pub fn is_valid(&self) -> bool {
        !self.prefix.trim().is_empty()
    }
}

/// The voice styles: the extra first style, then the styles of the files.
#[derive(Debug, Clone)]
pub struct VoiceStyles {
    styles: Vec<VoiceStyle>,
}

impl Default for VoiceStyles {
    fn default() -> VoiceStyles {
        VoiceStyles {
            styles: vec![VoiceStyle::none()],
        }
    }
}

/// One voice styles file; `None` when it is not a voice styles file (X7).
pub fn read_voice_styles_file(text: &str) -> Option<Vec<VoiceStyle>> {
    let root = parse_xml(text).ok()?;
    if root.tag != VOICE_STYLES_ROOT {
        return None;
    }
    Some(
        children_named(&root, "style")
            .map(VoiceStyle::read)
            .collect(),
    )
}

impl VoiceStyles {
    /// The game's own styles, kept as written.
    pub fn add_game_styles(&mut self, styles: Vec<VoiceStyle>) {
        append_all(&mut self.styles, styles);
    }

    /// V3, L3: a mod's style replaces the first style with the same prefix (ignoring case), or is appended.
    pub fn add_mod_styles(&mut self, styles: Vec<VoiceStyle>) {
        merge_into(&mut self.styles, styles, |existing, incoming| {
            equal_ignoring_case(&existing.prefix, &incoming.prefix)
        });
    }

    pub fn styles(&self) -> &[VoiceStyle] {
        &self.styles
    }

    /// V2: `FindStyle`: the first style with the prefix, ignoring case.
    pub fn find(&self, prefix: &str) -> Option<&VoiceStyle> {
        self.styles
            .iter()
            .find(|style| equal_ignoring_case(&style.prefix, prefix))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn styles(xml: &str) -> Vec<VoiceStyle> {
        read_voice_styles_file(xml).unwrap()
    }

    #[test]
    fn defaults_and_a_bad_body_type() {
        let read = styles(
            "<voiceStyles><style><name>A</name><prefix>P</prefix></style>\
             <style><name>B</name><prefix>Q</prefix><voiceType>2</voiceType><bodyTypeDefault>abc</bodyTypeDefault></style></voiceStyles>",
        );
        assert_eq!((read[0].voice_type, read[0].body_type_default), (0, 1));
        assert_eq!((read[1].voice_type, read[1].body_type_default), (2, 0));
        assert!(read[0].is_valid());
        assert!(!VoiceStyle::none().is_valid());
    }

    #[test]
    fn a_mod_voice_replaces_the_first_style_with_its_prefix_and_new_prefixes_are_appended() {
        let mut voices = VoiceStyles::default();
        voices.add_game_styles(styles(
            "<voiceStyles><style><name>Bob</name><prefix>VoiceMale</prefix></style>\
             <style><name>Dan</name><prefix>VoiceMale</prefix></style></voiceStyles>",
        ));
        voices.add_mod_styles(styles(
            "<voiceStyles><style><name>X</name><prefix>voicemale</prefix></style>\
             <style><name>Y</name><prefix>ZzVoice</prefix></style><style><name>Z</name><prefix>ZZVOICE</prefix></style>\
             <style><name>NoPrefix</name></style></voiceStyles>",
        ));
        let names: Vec<&str> = voices.styles().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["NoPrefix", "X", "Dan", "Z"]);
        assert_eq!(voices.find("VOICEMALE").unwrap().name, "X");
        assert_eq!(voices.find("").unwrap().name, "NoPrefix");
        assert!(voices.find("none").is_none());
    }

    #[test]
    fn foreign_or_broken_files_are_not_voice_files() {
        assert!(read_voice_styles_file("<voicestyles/>").is_none());
        assert!(read_voice_styles_file("<voiceStyles><style>").is_none());
    }
}
