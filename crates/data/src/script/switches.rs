//! The `Enabled` and `DebugOnly` entries that every script kind accepts (spec evolved-recipes.md E3).

const ENABLED_KEY: &str = "Enabled";
const DEBUG_ONLY_KEY: &str = "DebugOnly";

/// Whether a script object takes part in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptSwitches {
    /// `Enabled`: true unless the entry says something other than `true`.
    pub enabled: bool,
    /// `DebugOnly`: false unless the entry says `true`.
    pub debug_only: bool,
}

impl Default for ScriptSwitches {
    fn default() -> Self {
        ScriptSwitches {
            enabled: true,
            debug_only: false,
        }
    }
}

impl ScriptSwitches {
    /// Applies the entry when its key is one of the two switches (key compared ignoring case). A blank value
    /// changes nothing. Returns whether the key was one of the switches.
    pub fn apply(&mut self, key: &str, value: &str) -> bool {
        let is_enabled = key.eq_ignore_ascii_case(ENABLED_KEY);
        let is_debug_only = key.eq_ignore_ascii_case(DEBUG_ONLY_KEY);
        if !value.is_empty() {
            let is_true = value.eq_ignore_ascii_case("true");
            if is_enabled {
                self.enabled = is_true;
            }
            if is_debug_only {
                self.debug_only = is_true;
            }
        }
        is_enabled || is_debug_only
    }

    /// True when the object is in the game's lists (the game is not run in debug mode).
    pub fn is_listed(&self) -> bool {
        self.enabled && !self.debug_only
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_is_true_only_for_the_word_true_in_any_case() {
        let mut switches = ScriptSwitches::default();
        assert!(switches.apply("enabled", "FALSE"));
        assert!(!switches.is_listed());
        assert!(switches.apply("ENABLED", "True"));
        assert!(switches.is_listed());
        switches.apply("Enabled", "yes");
        assert!(!switches.enabled);
    }

    #[test]
    fn debug_only_objects_are_not_listed() {
        let mut switches = ScriptSwitches::default();
        switches.apply("DebugOnly", "true");
        assert!(!switches.is_listed());
    }

    #[test]
    fn blank_value_changes_nothing_and_other_keys_are_not_switches() {
        let mut switches = ScriptSwitches::default();
        assert!(switches.apply("Enabled", ""));
        assert!(switches.enabled);
        assert!(!switches.apply("Name", "false"));
    }
}
