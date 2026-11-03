//! The records of the radio data: channels, scripts, broadcasts and lines. spec: data.radio.data.001.

/// The channel categories (G6), spelled as the files spell them.
pub const CATEGORY_NAMES: [&str; 8] = [
    "Undefined",
    "Radio",
    "Television",
    "Military",
    "Amateur",
    "Bandit",
    "Emergency",
    "Other",
];
/// The category of television channels (G6).
pub const TELEVISION_CATEGORY: &str = "Television";

/// One line of text of a broadcast.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioLine {
    /// The text after translation and the custom air time edit (G9).
    pub text: String,
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    /// The `codes` attribute as written, trimmed (the loader does not interpret it).
    pub effects: String,
    /// Seconds the line is on air when the text gave a positive time (G9).
    pub custom_air_time: Option<f32>,
    /// The air time the line reports: the token's number when it was 0 or more, else -1.
    pub air_time: f32,
}

/// Where an advert segment sits relative to a broadcast's own lines (R1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentPlace {
    Before,
    After,
}

/// An advert segment drawn for a broadcast: which advert broadcast and where it goes (R1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdvertSegment {
    pub place: SegmentPlace,
    /// Index of the chosen broadcast in the advert script.
    pub advert_broadcast: usize,
}

/// A timed broadcast of a script.
#[derive(Debug, Clone, PartialEq)]
pub struct Broadcast {
    pub id: String,
    pub start_minute: i32,
    pub end_minute: i32,
    pub is_segment: bool,
    pub lines: Vec<RadioLine>,
    /// The id of the advert script this broadcast may draw a segment from (G8), when it links to one.
    pub advert_script: Option<String>,
    pub segment: Option<AdvertSegment>,
}

/// What a script does when its loops are over: go to another script (G10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitOption {
    pub script: String,
    pub chance: i32,
    pub delay: i32,
}

/// A channel script or an advert script.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioScript {
    pub guid: String,
    pub name: String,
    pub loop_min: i32,
    pub loop_max: i32,
    pub broadcasts: Vec<Broadcast>,
    pub exit_options: Vec<ExitOption>,
}

/// A radio or television channel.
#[derive(Debug, Clone, PartialEq)]
pub struct RadioChannel {
    pub guid: String,
    pub name: String,
    pub category: String,
    pub frequency: i32,
    pub start_script: String,
    /// The scripts in file order; a second script with a name already used is dropped (G7).
    pub scripts: Vec<RadioScript>,
    /// Comes from the game's own file.
    pub vanilla: bool,
    /// The loop the channel is in and how many it runs (H3); the script is the start script when there is one.
    pub current_script: Option<String>,
    pub current_loop: i32,
    pub max_loops: i32,
}

impl RadioChannel {
    /// G6: television exactly when the category is `Television`.
    pub fn is_television(&self) -> bool {
        self.category == TELEVISION_CATEGORY
    }

    /// The script with this name.
    pub fn script(&self, name: &str) -> Option<&RadioScript> {
        self.scripts.iter().find(|s| s.name == name)
    }
}

/// What one radio file holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RadioFile {
    pub channels: Vec<RadioChannel>,
    /// Advert scripts by their id (G5).
    pub adverts: Vec<RadioScript>,
}
