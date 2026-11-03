//! Reading one radio data file into channels, scripts, broadcasts and lines. spec: data.radio.data.001 G1 to G11.

use crate::xml::{Element, parse_xml};

use super::air_time::apply_custom_air_time;
use super::types::{
    Broadcast, CATEGORY_NAMES, ExitOption, RadioChannel, RadioFile, RadioLine, RadioScript,
};

/// Colour channels are divided by this to give a 0 to 1 colour (G9).
const COLOUR_RANGE: f64 = 255.0;
/// The text of the advert link that means "no advert" (G8, compared ignoring letter case).
const NO_ADVERT: &str = "none";
/// The largest total chance of the exit options of a script (G10).
const MOST_EXIT_CHANCE: i32 = 100;
/// The key prefix of line texts in the translation tables (G9).
pub const LINE_TEXT_KEY_PREFIX: &str = "RD_";

/// A file that is skipped with a logged failure while the others load (G1, G2, G4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFile(pub &'static str);

/// An error while building scripts: the whole radio set-up stops (G11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupError(pub String);

/// The result of reading a file.
pub type ReadResult = Result<Result<RadioFile, SkippedFile>, SetupError>;

/// Gives the text of a line id (`getText("RD_" .. id)`).
pub type LineText<'a> = &'a dyn Fn(&str) -> String;

/// Reads a radio file's text. `line_text` looks a line id up in the translations.
pub fn read_radio_file(text: &str, line_text: LineText<'_>) -> ReadResult {
    let Ok(document) = parse_xml(text) else {
        return Ok(Err(SkippedFile("not well-formed XML")));
    };
    let Some(root) = find_radio_data(&document) else {
        return Ok(Err(SkippedFile("no RadioData element")));
    };
    if let Err(skipped) = check_root_info(root) {
        return Ok(Err(skipped));
    }
    build_file(root, line_text).map(|file| file.ok_or(SkippedFile("no Channels element")))
}

/// G1: the first element called `RadioData` anywhere in the document.
fn find_radio_data(element: &Element) -> Option<&Element> {
    if element.tag == "RadioData" {
        return Some(element);
    }
    element.children.iter().find_map(find_radio_data)
}

/// G2: a file is valid when it has a `FileGUID` and a `Version` that is a whole number not below 0.
fn check_root_info(root: &Element) -> Result<(), SkippedFile> {
    let mut has_guid = false;
    let mut version = 0;
    for info in root.children.iter().filter(|c| c.tag == "RootInfo") {
        for child in &info.children {
            match child.tag.trim() {
                "FileGUID" => has_guid = true,
                "Version" => {
                    version = parse_whole(&child.text).ok_or(SkippedFile("bad Version"))?;
                }
                _ => {}
            }
        }
    }
    if has_guid && version >= 0 {
        Ok(())
    } else {
        Err(SkippedFile("no FileGUID or negative Version"))
    }
}

/// A 32-bit whole number in text, optional sign, surrounding blanks allowed.
fn parse_whole(text: &str) -> Option<i32> {
    let trimmed = text.trim();
    let digits = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    trimmed.parse().ok()
}

/// A decimal number as a 32-bit float; no limit on the size (G9).
fn parse_float(text: &str) -> Option<f32> {
    let trimmed = text.trim();
    let starts_like_number = trimmed
        .trim_start_matches(['+', '-'])
        .starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if !starts_like_number {
        return None;
    }
    trimmed
        .trim_end_matches(['f', 'F', 'd', 'D'])
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
}

fn attribute<'a>(element: &'a Element, name: &str) -> Result<&'a str, SetupError> {
    element
        .attribute(name)
        .map(str::trim)
        .ok_or_else(|| SetupError(format!("missing attribute {name}")))
}

fn whole_attribute(element: &Element, name: &str) -> Result<i32, SetupError> {
    parse_whole(attribute(element, name)?)
        .ok_or_else(|| SetupError(format!("bad number in {name}")))
}

/// G4 to G7: the adverts and channels of the root. `None` when there is no `Channels` element.
fn build_file(root: &Element, line_text: LineText<'_>) -> Result<Option<RadioFile>, SetupError> {
    let mut file = RadioFile::default();
    for adverts in root.children.iter().filter(|c| c.tag == "Adverts") {
        let scripts = read_scripts(adverts, &file.adverts, line_text, true)?;
        for script in scripts {
            if !file.adverts.iter().any(|a| a.guid == script.guid) {
                file.adverts.push(script);
            }
        }
    }
    let mut found_channels = false;
    for channels in root.children.iter().filter(|c| c.tag == "Channels") {
        found_channels = true;
        for entry in channels.children.iter().filter(|c| c.tag == "ChannelEntry") {
            let channel = read_channel(entry, &file.adverts, line_text)?;
            file.channels.push(channel);
        }
    }
    Ok(found_channels.then_some(file))
}

fn read_channel(
    entry: &Element,
    adverts: &[RadioScript],
    line_text: LineText<'_>,
) -> Result<RadioChannel, SetupError> {
    let guid = attribute(entry, "ID")?.to_owned();
    let name = attribute(entry, "name")?.to_owned();
    let category = attribute(entry, "cat")?.to_owned();
    let frequency = whole_attribute(entry, "freq")?;
    let start_script = attribute(entry, "startscript")?.to_owned();
    if !CATEGORY_NAMES.contains(&category.as_str()) {
        return Err(SetupError(format!("unknown category {category}")));
    }
    let mut scripts: Vec<RadioScript> = Vec::new();
    for script in read_scripts(entry, adverts, line_text, false)? {
        if !scripts.iter().any(|s| s.name == script.name) {
            scripts.push(script);
        }
    }
    Ok(RadioChannel {
        guid,
        name,
        category,
        frequency,
        start_script,
        scripts,
        vanilla: false,
        current_script: None,
        current_loop: 1,
        max_loops: 1,
    })
}

/// G7: the `ScriptEntry` children of a channel or of `Adverts`.
fn read_scripts(
    parent: &Element,
    adverts: &[RadioScript],
    line_text: LineText<'_>,
    is_advert: bool,
) -> Result<Vec<RadioScript>, SetupError> {
    let mut scripts = Vec::new();
    for entry in parent.children.iter().filter(|c| c.tag == "ScriptEntry") {
        let mut script = RadioScript {
            guid: attribute(entry, "ID")?.to_owned(),
            name: attribute(entry, "name")?.to_owned(),
            loop_min: whole_attribute(entry, "loopmin")?,
            loop_max: whole_attribute(entry, "loopmax")?,
            broadcasts: Vec::new(),
            exit_options: Vec::new(),
        };
        for child in &entry.children {
            match child.tag.as_str() {
                "BroadcastEntry" => read_broadcast(child, &mut script, adverts, line_text)?,
                "ExitOptions" if !is_advert => read_exit_options(child, &mut script)?,
                _ => {}
            }
        }
        scripts.push(script);
    }
    Ok(scripts)
}

/// G8: reads a broadcast and keeps it when the acceptance rule allows.
fn read_broadcast(
    element: &Element,
    script: &mut RadioScript,
    adverts: &[RadioScript],
    line_text: LineText<'_>,
) -> Result<(), SetupError> {
    let id = attribute(element, "ID")?.to_owned();
    let start_minute = whole_attribute(element, "timestamp")?;
    let end_minute = whole_attribute(element, "endstamp")?;
    let is_segment = attribute(element, "isSegment")?.eq_ignore_ascii_case("true");
    let advert_link = attribute(element, "advertCat")?;
    let mut lines = Vec::new();
    for line in element.children.iter().filter(|c| c.tag == "LineEntry") {
        lines.push(read_line(line, line_text)?);
    }
    let links_to_advert = !is_segment
        && !advert_link.eq_ignore_ascii_case(NO_ADVERT)
        && adverts.iter().any(|a| a.guid == advert_link);
    let broadcast = Broadcast {
        id,
        start_minute,
        end_minute,
        is_segment,
        lines,
        advert_script: links_to_advert.then(|| advert_link.to_owned()),
        segment: None,
    };
    if broadcast_is_accepted(&broadcast, script) {
        script.broadcasts.push(broadcast);
    }
    Ok(())
}

/// G8: a segment is always kept; another broadcast needs a sensible span that starts after the last kept one ends.
fn broadcast_is_accepted(broadcast: &Broadcast, script: &RadioScript) -> bool {
    if broadcast.is_segment {
        return true;
    }
    let sensible = broadcast.start_minute >= 0 && broadcast.end_minute > broadcast.start_minute;
    let after_last = script
        .broadcasts
        .last()
        .is_none_or(|last| last.end_minute <= broadcast.start_minute);
    sensible && after_last
}

/// G9: one line: its colour, effects string and text.
fn read_line(element: &Element, line_text: LineText<'_>) -> Result<RadioLine, SetupError> {
    let id = attribute(element, "ID")?;
    let channel = |name: &str| -> Result<f32, SetupError> {
        let value = parse_float(attribute(element, name)?)
            .ok_or_else(|| SetupError(format!("bad number in {name}")))?;
        Ok((f64::from(value) / COLOUR_RANGE) as f32)
    };
    let (red, green, blue) = (channel("r")?, channel("g")?, channel("b")?);
    let effects = element.attribute("codes").map_or("", str::trim).to_owned();
    let edited = apply_custom_air_time(&line_text(id));
    Ok(RadioLine {
        text: edited.text,
        red,
        green,
        blue,
        effects,
        custom_air_time: edited.custom_air_time,
        air_time: edited.air_time,
    })
}

/// G10: exit options in order; one that would take the chances over 100 is dropped.
fn read_exit_options(element: &Element, script: &mut RadioScript) -> Result<(), SetupError> {
    for option in element.children.iter().filter(|c| c.tag == "ExitOption") {
        let target = attribute(option, "script")?.to_owned();
        let chance = whole_attribute(option, "chance")?;
        let delay = whole_attribute(option, "delay")?;
        let total: i32 = script.exit_options.iter().map(|o| o.chance).sum();
        if total + chance <= MOST_EXIT_CHANCE {
            script.exit_options.push(ExitOption {
                script: target,
                chance,
                delay,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> ReadResult {
        read_radio_file(text, &|id| format!("text of {id}"))
    }

    const HEADER: &str =
        "<RadioData><RootInfo><FileGUID>g</FileGUID><Version>1</Version></RootInfo>";

    fn file(body: &str) -> String {
        format!("{HEADER}{body}</RadioData>")
    }

    const CHANNEL: &str = "<Channels><ChannelEntry ID=\"c\" name=\"N\" cat=\"Radio\" freq=\"100\" startscript=\"main\">{S}</ChannelEntry></Channels>";

    fn with_script(inner: &str) -> String {
        let script = format!(
            "<ScriptEntry ID=\"s\" name=\"main\" loopmin=\"1\" loopmax=\"2\">{inner}</ScriptEntry>"
        );
        file(&CHANNEL.replace("{S}", &script))
    }

    #[test]
    fn broadcasts_are_accepted_by_span_and_order_and_segments_always() {
        let text = with_script(
            "<BroadcastEntry ID=\"a\" timestamp=\"0\" endstamp=\"60\" isSegment=\"false\" advertCat=\"none\"/>\
             <BroadcastEntry ID=\"b\" timestamp=\"100\" endstamp=\"200\" isSegment=\"false\" advertCat=\"none\"/>\
             <BroadcastEntry ID=\"c\" timestamp=\"50\" endstamp=\"90\" isSegment=\"false\" advertCat=\"none\"/>\
             <BroadcastEntry ID=\"d\" timestamp=\"120\" endstamp=\"120\" isSegment=\"false\" advertCat=\"none\"/>\
             <BroadcastEntry ID=\"e\" timestamp=\"5\" endstamp=\"1\" isSegment=\"TRUE\" advertCat=\"none\"/>\
             <BroadcastEntry ID=\"f\" timestamp=\"0\" endstamp=\"0\" isSegment=\"yes\" advertCat=\"none\"/>",
        );
        let channels = read(&text).unwrap().unwrap().channels;
        let ids: Vec<&str> = channels[0].scripts[0]
            .broadcasts
            .iter()
            .map(|b| b.id.as_str())
            .collect();
        assert_eq!(ids, ["a", "b", "e"]);
    }

    #[test]
    fn exit_options_stop_at_one_hundred_percent() {
        let text = with_script(
            "<ExitOptions><ExitOption script=\"x\" chance=\"60\" delay=\"1\"/><ExitOption script=\"y\" chance=\"50\" delay=\"1\"/>\
             <ExitOption script=\"z\" chance=\"40\" delay=\"1\"/><ExitOption script=\"w\" chance=\"1\" delay=\"1\"/></ExitOptions>",
        );
        let channels = read(&text).unwrap().unwrap().channels;
        let kept: Vec<&str> = channels[0].scripts[0]
            .exit_options
            .iter()
            .map(|o| o.script.as_str())
            .collect();
        assert_eq!(kept, ["x", "z"]);
    }

    #[test]
    fn bad_files_are_skipped_and_bad_attributes_stop_the_setup() {
        assert!(matches!(read("<not xml").unwrap(), Err(SkippedFile(_))));
        assert!(matches!(read("<Other/>").unwrap(), Err(SkippedFile(_))));
        let no_guid = "<RadioData><RootInfo><Version>1</Version></RootInfo><Channels/></RadioData>";
        assert!(matches!(read(no_guid).unwrap(), Err(SkippedFile(_))));
        let negative = "<RadioData><RootInfo><FileGUID>g</FileGUID><Version>-1</Version></RootInfo><Channels/></RadioData>";
        assert!(matches!(read(negative).unwrap(), Err(SkippedFile(_))));
        assert!(matches!(read(&file("")).unwrap(), Err(SkippedFile(_))));
        assert!(
            read(&file("<Channels/>"))
                .unwrap()
                .unwrap()
                .channels
                .is_empty()
        );
        let bad_category = file(
            "<Channels><ChannelEntry ID=\"c\" name=\"N\" cat=\"radio\" freq=\"1\" startscript=\"m\"/></Channels>",
        );
        assert!(read(&bad_category).is_err());
        let missing = file(
            "<Channels><ChannelEntry ID=\"c\" name=\"N\" cat=\"Radio\" startscript=\"m\"/></Channels>",
        );
        assert!(read(&missing).is_err());
    }

    #[test]
    fn a_wrapped_root_and_a_version_less_file_load() {
        let wrapped = format!("<Wrapper>{}</Wrapper>", file("<Channels/>"));
        assert!(read(&wrapped).unwrap().is_ok());
        let no_version =
            "<RadioData><RootInfo><FileGUID>g</FileGUID></RootInfo><Channels/></RadioData>";
        assert!(read(no_version).unwrap().is_ok());
    }

    #[test]
    fn line_colours_are_thirds_of_255_and_text_comes_from_the_table() {
        let text = with_script(
            "<BroadcastEntry ID=\"a\" timestamp=\"0\" endstamp=\"60\" isSegment=\"false\" advertCat=\"none\">\
             <LineEntry ID=\"L1\" r=\"255\" g=\"127.5\" b=\"0\" codes=\" BOR-1 \"/></BroadcastEntry>",
        );
        let channels = read(&text).unwrap().unwrap().channels;
        let line = &channels[0].scripts[0].broadcasts[0].lines[0];
        assert_eq!((line.red, line.green, line.blue), (1.0, 0.5, 0.0));
        assert_eq!(line.text, "text of L1");
        assert_eq!(line.effects, "BOR-1");
    }
}
