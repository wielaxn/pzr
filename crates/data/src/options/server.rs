//! The dedicated server's options: the 144-option table, the `<server>.ini` file, the start-up flags and the
//! spawn files created at first start. spec: data.options.server.001.

use pz_core::WorldRng;

use super::ini::read_ini;
use super::option::{OptionSet, OptionValue, SetError};
use super::tables::server_option_defs;

/// The version word of the server file (I2).
const VERSION_WORD: &str = "Version";
/// Options not listed to clients (O4).
const PRIVATE_OPTIONS: [&str; 7] = [
    "Password",
    "RCONPort",
    "RCONPassword",
    "DiscordToken",
    "DiscordChatChannel",
    "DiscordLogChannel",
    "DiscordCommandChannel",
];
/// The most players a server holds, whatever `MaxPlayers` says (O6).
const MAX_PLAYERS_LIMIT: i64 = 254;
/// Options that get a random value at first start (O3).
const RESET_ID: &str = "ResetID";
const SERVER_PLAYER_ID: &str = "ServerPlayerID";
const SEED: &str = "Seed";
/// `ResetID` is drawn below this (source only, O3).
const RESET_ID_LIMIT: u64 = 1_000_000_000;
/// `ServerPlayerID` is drawn below this (source only, O3).
const SERVER_PLAYER_ID_LIMIT: u64 = 2_147_483_647;
/// Length of the random `Seed` text (O3).
const SEED_LENGTH: usize = 16;
const SEED_LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The options of one dedicated server.
#[derive(Debug, Clone)]
pub struct ServerOptions {
    options: OptionSet,
}

impl Default for ServerOptions {
    fn default() -> Self {
        ServerOptions::new()
    }
}

impl ServerOptions {
    /// I4: the options at their table defaults.
    pub fn new() -> ServerOptions {
        ServerOptions {
            options: OptionSet::new(server_option_defs()),
        }
    }

    /// The options with definitions and values in table order.
    pub fn options(&self) -> &OptionSet {
        &self.options
    }

    /// The text form of an option's current value.
    pub fn value_text(&self, name: &str) -> Option<String> {
        self.options.value_text(name)
    }

    /// I3: sets an option from text; a rejected text changes nothing.
    pub fn set_text(&mut self, name: &str, text: &str) -> Result<(), SetError> {
        self.options.set_text(name, text)
    }

    /// I2, I3: applies the lines of a server file. Returns false when the read fails (a line with an empty key):
    /// nothing is applied then.
    pub fn load_ini_text(&mut self, text: &str) -> bool {
        let Ok(file) = read_ini(text, VERSION_WORD) else {
            return false;
        };
        for (key, value) in &file.entries {
            let _ = self.set_text(key, value);
        }
        true
    }

    /// I5: the file as the game writes it, without comment lines (their text depends on the language): options in
    /// table order, one blank line between them, no line end after the last.
    pub fn to_ini_text(&self) -> String {
        let lines: Vec<String> = self
            .options
            .defs()
            .iter()
            .zip(self.options.values())
            .map(|(def, value)| format!("{}={}", def.name, value.text()))
            .collect();
        lines.join("\n\n")
    }

    /// O4: the names listed to clients, sorted.
    pub fn public_option_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .options
            .defs()
            .iter()
            .map(|def| def.name.clone())
            .filter(|name| !PRIVATE_OPTIONS.contains(&name.as_str()))
            .collect();
        names.sort();
        names
    }

    /// O6: the number of players the server holds.
    pub fn max_players(&self) -> i64 {
        match self.options.value("MaxPlayers") {
            Some(OptionValue::Whole(n)) => (*n).min(MAX_PLAYERS_LIMIT),
            _ => MAX_PLAYERS_LIMIT,
        }
    }

    /// O3: gives the three random options a value, as a first start without a stored value does.
    pub fn fill_random_defaults(&mut self, rng: &mut WorldRng) {
        let reset_id = rng.below(RESET_ID_LIMIT) as i64;
        self.options
            .set_value(RESET_ID, OptionValue::Whole(reset_id));
        let player_id = rng.below(SERVER_PLAYER_ID_LIMIT);
        self.options
            .set_value(SERVER_PLAYER_ID, OptionValue::Text(player_id.to_string()));
        let seed: String = (0..SEED_LENGTH)
            .map(|_| SEED_LETTERS[rng.below(SEED_LETTERS.len() as u64) as usize] as char)
            .collect();
        self.options.set_value(SEED, OptionValue::Text(seed));
    }

    pub(crate) fn options_mut(&mut self) -> &mut OptionSet {
        &mut self.options
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_values_follow_the_option_rules() {
        let mut o = ServerOptions::new();
        assert!(o.load_ini_text(
            "PVP =false\r\nPVPLogToolChat=false\nSafetyDisconnectDelay=30.7\nPublicDescription=line one\\nline two\n\
             Map=Muldraugh, KY;Rosewood, KY\nServerWelcomeMessage=a=b=c\nGlobalChat=yes\nVoiceMinDistance=1e3\nKnockedDownAllowed=true\nKnockedDownAllowed=false\n\
             KnockedDownAllowed=maybe\nPassword=  spaced pw\nSleepAllowed=false # note\nAntiCheatSafety=9\n"
        ));
        let v = |name: &str| o.value_text(name).unwrap();
        assert_eq!(v("PVP"), "true");
        assert_eq!(v("PVPLogToolChat"), "false");
        assert_eq!(v("SafetyDisconnectDelay"), "30");
        assert_eq!(v("PublicDescription"), "line one\\nline two");
        assert_eq!(v("Map"), "Muldraugh, KY;Rosewood, KY");
        assert_eq!(v("ServerWelcomeMessage"), "a=b=c");
        assert_eq!(v("GlobalChat"), "true");
        assert_eq!(v("VoiceMinDistance"), "1000.0");
        assert_eq!(v("KnockedDownAllowed"), "false");
        assert_eq!(v("Password"), "  spaced pw");
        assert_eq!(v("AntiCheatSafety"), "2");
    }

    #[test]
    fn an_empty_key_fails_the_read_and_applies_nothing() {
        let mut o = ServerOptions::new();
        assert!(!o.load_ini_text("PVPLogToolChat=false\n=x\n"));
        assert_eq!(o.value_text("PVPLogToolChat").as_deref(), Some("true"));
    }

    #[test]
    fn written_text_reads_back_and_the_public_list_leaves_out_secrets() {
        let mut o = ServerOptions::new();
        o.set_text("PublicName", "My own server").unwrap();
        let text = o.to_ini_text();
        let mut back = ServerOptions::new();
        assert!(back.load_ini_text(&text));
        assert_eq!(
            back.value_text("PublicName").as_deref(),
            Some("My own server")
        );
        let public = o.public_option_names();
        assert_eq!(public.len(), 137);
        assert!(!public.contains(&"Password".to_owned()));
        assert!(public.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn random_options_get_values_inside_their_ranges() {
        let mut o = ServerOptions::new();
        o.fill_random_defaults(&mut WorldRng::from_seed(3));
        let seed = o.value_text("Seed").unwrap();
        assert_eq!(seed.len(), 16);
        assert!(seed.chars().all(|c| c.is_ascii_alphabetic()));
        assert!(
            o.value_text("ServerPlayerID")
                .unwrap()
                .parse::<u64>()
                .is_ok()
        );
        assert!(o.value_text("ResetID").unwrap().parse::<i64>().unwrap() >= 0);
    }

    #[test]
    fn max_players_is_capped() {
        let mut o = ServerOptions::new();
        assert_eq!(o.max_players(), 32);
        o.set_text("MaxPlayers", "100").unwrap();
        assert_eq!(o.max_players(), 100);
    }
}
