//! What the dedicated server does at start with its options: the command-line flags and the spawn files it
//! creates when they are missing. spec: data.options.server.001 F1 to F7, S1.

use super::java_text::parse_whole;
use super::option::OptionValue;
use super::server::ServerOptions;

/// The `-seed=` flag prefix (F2).
const SEED_FLAG_PREFIX: &str = "-seed=";
/// The `-cachedir=` flag prefix (F1).
const CACHE_DIR_FLAG_PREFIX: &str = "-cachedir=";
/// The four stock regions of a new server's spawn region file (S1), in order.
const STOCK_REGIONS: [&str; 4] = [
    "Muldraugh, KY",
    "West Point, KY",
    "Rosewood, KY",
    "Riverside, KY",
];

/// Why the arguments end the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgError {
    /// A flag that needs a value has none, or a blank one.
    MissingValue(String),
    /// `-port` or `-udpport` got something that is not a number, or `-steamvac` something but true or false.
    BadValue(String),
}

/// The start-up flags the options care about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerArgs {
    pub cache_dir: Option<String>,
    pub server_name: Option<String>,
    pub admin_password: Option<String>,
    pub port: Option<String>,
    pub udp_port: Option<String>,
    pub steam_vac: Option<bool>,
    pub seed: Option<String>,
    pub no_steam: bool,
    /// Arguments that are not flags of the server; they are logged and ignored (F-section).
    pub unknown: Vec<String>,
}

impl ServerArgs {
    /// F1 to F5: reads the arguments (spelling exact).
    pub fn parse(args: &[String]) -> Result<ServerArgs, ArgError> {
        let mut parsed = ServerArgs::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if let Some(dir) = arg.strip_prefix(CACHE_DIR_FLAG_PREFIX) {
                parsed.cache_dir = Some(dir.to_owned());
            } else if let Some(seed) = arg.strip_prefix(SEED_FLAG_PREFIX) {
                parsed.seed = Some(seed.to_owned());
            } else if arg == "-nosteam" {
                parsed.no_steam = true;
            } else if let Some(slot) = parsed.value_slot(arg) {
                *slot = Some(next_value(arg, &mut rest)?);
            } else if arg == "-port" || arg == "-udpport" || arg == "-steamvac" {
                let value = next_value(arg, &mut rest)?;
                parsed.set_checked(arg, value)?;
            } else {
                parsed.unknown.push(arg.clone());
            }
        }
        Ok(parsed)
    }

    fn value_slot(&mut self, flag: &str) -> Option<&mut Option<String>> {
        match flag {
            "-servername" => Some(&mut self.server_name),
            "-adminpassword" => Some(&mut self.admin_password),
            _ => None,
        }
    }

    fn set_checked(&mut self, flag: &str, value: String) -> Result<(), ArgError> {
        match flag {
            "-port" => self.port = Some(number_or_error(flag, value)?),
            "-udpport" => self.udp_port = Some(number_or_error(flag, value)?),
            _ => {
                self.steam_vac = Some(match value.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => return Err(ArgError::BadValue(flag.to_owned())),
                })
            }
        }
        Ok(())
    }

    /// F7: puts the flags on top of the options read from the file. A port outside the option's range is
    /// ignored by the option rules (F4).
    pub fn apply_to(&self, options: &mut ServerOptions) {
        if let Some(port) = &self.port {
            let _ = options.set_text("DefaultPort", port);
        }
        if let Some(port) = &self.udp_port {
            let _ = options.set_text("UDPPort", port);
        }
        if let Some(vac) = self.steam_vac {
            let _ = options.set_text("SteamVAC", &vac.to_string());
        }
        if let Some(seed) = &self.seed {
            options
                .options_mut()
                .set_value("Seed", OptionValue::Text(seed.clone()));
        }
    }
}

fn next_value<'a>(
    flag: &str,
    rest: &mut impl Iterator<Item = &'a String>,
) -> Result<String, ArgError> {
    match rest.next() {
        Some(value) if !value.trim().is_empty() => Ok(value.clone()),
        _ => Err(ArgError::MissingValue(flag.to_owned())),
    }
}

fn number_or_error(flag: &str, value: String) -> Result<String, ArgError> {
    if parse_whole(&value).is_some() {
        Ok(value)
    } else {
        Err(ArgError::BadValue(flag.to_owned()))
    }
}

/// S1: the spawn region file written when `<server>_spawnregions.lua` is missing.
pub fn default_spawn_regions_text(server_name: &str) -> String {
    let mut lines = vec![
        "function SpawnRegions()".to_owned(),
        "\treturn {".to_owned(),
    ];
    for region in STOCK_REGIONS {
        lines.push(format!(
            "\t\t{{ name = \"{region}\", file = \"media/maps/{region}/spawnpoints.lua\" }},"
        ));
    }
    lines.push(
        "\t\t-- Uncomment the line below to add a custom spawnpoint for this server.".to_owned(),
    );
    lines.push(format!(
        "--\t\t{{ name = \"Twiggy's Bar\", serverfile = \"{server_name}_spawnpoints.lua\" }},"
    ));
    lines.push("\t}".to_owned());
    lines.push("end".to_owned());
    lines.join("\n") + "\n"
}

/// S1: the spawn point file written when `<server>_spawnpoints.lua` is missing.
pub fn default_spawn_points_text() -> String {
    [
        "function SpawnPoints()",
        "\treturn {",
        "\t\tunemployed = {",
        "\t\t\t{ worldX = 40, worldY = 22, posX = 67, posY = 201 }",
        "\t\t}",
        "\t}",
        "end",
    ]
    .join("\n")
        + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn flags_override_the_file_and_bad_ports_are_ignored_by_the_option_rules() {
        let parsed = ServerArgs::parse(&args(&[
            "-cachedir=/tmp/x",
            "-servername",
            "s",
            "-port",
            "16495",
            "-udpport",
            "70000",
            "-steamvac",
            "false",
            "-bogus",
            "-seed=ZzSeed",
            "-nosteam",
        ]))
        .unwrap();
        assert_eq!(parsed.unknown, ["-bogus"]);
        let mut options = ServerOptions::new();
        parsed.apply_to(&mut options);
        assert_eq!(options.value_text("DefaultPort").as_deref(), Some("16495"));
        assert_eq!(options.value_text("UDPPort").as_deref(), Some("16262"));
        assert_eq!(options.value_text("SteamVAC").as_deref(), Some("false"));
        assert_eq!(options.value_text("Seed").as_deref(), Some("ZzSeed"));
    }

    #[test]
    fn missing_or_bad_flag_values_are_errors() {
        assert!(ServerArgs::parse(&args(&["-servername"])).is_err());
        assert!(ServerArgs::parse(&args(&["-servername", " "])).is_err());
        assert!(ServerArgs::parse(&args(&["-port", "abc"])).is_err());
        assert!(ServerArgs::parse(&args(&["-steamvac", "maybe"])).is_err());
    }

    #[test]
    fn spawn_files_are_tab_indented_lua_with_the_server_name_in_the_example() {
        let regions = default_spawn_regions_text("srv");
        assert!(regions.contains("\t\t{ name = \"Riverside, KY\", file = \"media/maps/Riverside, KY/spawnpoints.lua\" },\n"));
        assert!(regions.contains("serverfile = \"srv_spawnpoints.lua\""));
        assert!(default_spawn_points_text().contains("worldX = 40"));
    }
}
