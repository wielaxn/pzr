//! The case runners of the translations probe: replaying a golden language dump, and running a query script.

use std::path::Path;

use pz_data::translations::credits::translator_credits;
use pz_data::translations::language::{
    DEFAULT_LANGUAGE, Language, language_stack, select_language,
};
use pz_data::translations::translator::{TextArg, TranslationSources, Translator};

use super::{Case, World};

/// The system language of the oracle machine (spec L5).
const SYSTEM_LANGUAGE: &str = "en";

pub fn run_case(case: &Case, world: &World) -> Result<Vec<String>, String> {
    match case.kind.as_str() {
        "lang_dump" => lang_dump(case, world),
        "script" => script(case, world),
        other => Err(format!("unknown case kind {other}")),
    }
}

/// Text as the oracle's probes print it: backslash, line feed, carriage return and tab escaped; nil as `<nil>`.
fn enc(value: Option<&str>) -> String {
    match value {
        None => "<nil>".to_owned(),
        Some(text) => text
            .replace('\\', "\\\\")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t"),
    }
}

fn load(
    sources: &TranslationSources,
    languages: &[Language],
    option: &str,
    previous: Option<&Translator>,
) -> (Translator, Option<String>) {
    let selected = select_language(languages, option, SYSTEM_LANGUAGE)
        .map_or(DEFAULT_LANGUAGE, |l| l.name.as_str());
    let stack = language_stack(languages, selected);
    let (translator, failure) = Translator::load(sources, &stack, previous);
    (translator, failure.map(|f| f.reason))
}

/// Replays the lookups of a language dump: the golden's `LANG` and `K` lines tell which languages and keys.
fn lang_dump(case: &Case, world: &World) -> Result<Vec<String>, String> {
    let golden = golden_out_lines(&world.root, &case.input)?;
    let sources = world.sources(&case.mods);
    let mut out = Vec::new();
    let mut translator = Translator::default();
    for line in golden {
        let cells: Vec<&str> = line.split('\t').collect();
        match cells.first().copied() {
            Some("LANG") => {
                let code = cells.get(1).copied().unwrap_or("");
                translator = load(&sources, &world.languages, code, None).0;
                let language = select_language(&world.languages, code, SYSTEM_LANGUAGE);
                out.push(format!(
                    "LANG\t{code}\t{}\t{}",
                    language.map_or("", |l| l.name.as_str()),
                    language.map_or("", |l| l.text.as_str())
                ));
            }
            Some("K") if cells.len() >= 4 => out.push(lookup_line(&translator, &cells)),
            _ => {}
        }
    }
    Ok(out)
}

fn lookup_line(translator: &Translator, cells: &[&str]) -> String {
    let (kind, file, key) = (cells[1], cells[2], cells[3]);
    let value = match kind {
        "text" => translator.get_text_or_null(key, &[]),
        "item" => translator.item_name_from_full_type(key, &|_| None),
        "recipe" => Some(translator.recipe_name(key)),
        "group" => Some(translator.recipe_group_name(key)),
        "moveable" => translator.moveable_display_name_or_null(key),
        "evolved" => translator.item_evolved_recipe_name(key, &|_| None),
        _ => None,
    };
    format!("K\t{kind}\t{file}\t{key}\t{}", enc(value.as_deref()))
}

/// The `out` texts of a golden explore run.
fn golden_out_lines(root: &Path, run: &str) -> Result<Vec<String>, String> {
    let path = root
        .join(".local/golden/explore")
        .join(run)
        .join("snapshots.jsonl");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = Vec::new();
    for raw in text.lines() {
        if raw.contains("\"kind\": \"out\"") || raw.contains("\"kind\":\"out\"") {
            lines.push(out_text(raw).ok_or_else(|| format!("bad out line in {}", path.display()))?);
        }
    }
    Ok(lines)
}

/// The `text` field of a snapshot line `{"kind": "out", ..., "text": "..."}`.
fn out_text(raw: &str) -> Option<String> {
    let at = raw
        .find("\"text\": \"")
        .map(|i| i + 9)
        .or_else(|| raw.find("\"text\":\"").map(|i| i + 8))?;
    let mut out = String::new();
    let mut chars = raw[at..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let code: String = chars.by_ref().take(4).collect();
                    out.push(
                        char::from_u32(u32::from_str_radix(&code, 16).ok()?).unwrap_or('\u{fffd}'),
                    );
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

/// What a query script keeps while it runs.
struct Session<'a> {
    world: &'a World,
    mods: Vec<String>,
    mods_active: bool,
    option: String,
    translator: Translator,
    /// The tables as they were at start: item scripts took their display names from them.
    startup: Translator,
    language_object: String,
}

fn script(case: &Case, world: &World) -> Result<Vec<String>, String> {
    let path = world.root.join(&case.input);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut session = Session::start(world, &case.mods);
    let mut out = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let [label, op, format, args @ ..] = cells.as_slice() else {
            return Err(format!("bad query line: {line}"));
        };
        out.extend(session.run_query(label, op, format, args));
    }
    Ok(out)
}

impl<'a> Session<'a> {
    /// The server's start state: the mods are not active yet and the language is English (M3).
    fn start(world: &'a World, mods: &[String]) -> Session<'a> {
        let sources = world.sources(&[]);
        let (translator, _) = load(&sources, &world.languages, DEFAULT_LANGUAGE, None);
        Session {
            world,
            mods: mods.to_vec(),
            mods_active: false,
            option: DEFAULT_LANGUAGE.to_owned(),
            startup: translator.clone(),
            translator,
            language_object: DEFAULT_LANGUAGE.to_owned(),
        }
    }

    fn reload(&mut self) -> Option<String> {
        let sources = self
            .world
            .sources(if self.mods_active { &self.mods } else { &[] });
        let (translator, failure) = load(
            &sources,
            &self.world.languages,
            &self.option,
            Some(&self.translator),
        );
        self.translator = translator;
        self.language_object =
            select_language(&self.world.languages, &self.option, SYSTEM_LANGUAGE)
                .map_or(DEFAULT_LANGUAGE, |l| l.name.as_str())
                .to_owned();
        failure
    }

    /// The line a query prints, or nothing for a silent step (format `s`).
    fn run_query(&mut self, label: &str, op: &str, format: &str, args: &[&str]) -> Option<String> {
        let value = self.evaluate(op, args);
        match (op, format) {
            (_, "s") => None,
            ("section", _) => Some(format!("== {label} lang={}", self.language_object)),
            (_, "p") => Some(format!("{label} => {}", enc_result(&value))),
            _ => Some(match value {
                QueryResult::Error(message) => format!("{label} => ERR {message}"),
                other => format!("{label} => [{}]", enc_result(&other)),
            }),
        }
    }

    fn evaluate(&mut self, op: &str, args: &[&str]) -> QueryResult {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let startup = &self.startup;
        let none_script: &dyn Fn(&str) -> Option<String> =
            &|full_type| startup.stored("ItemName", full_type).map(str::to_owned);
        let t = &self.translator;
        match op {
            "section" => QueryResult::Nil,
            "activate_mods" => {
                self.mods_active = true;
                QueryResult::Nil
            }
            "option_language" => {
                self.option = a(0).to_owned();
                QueryResult::Nil
            }
            // A load error is logged, not raised: Lua sees success (R5).
            "reload" => {
                self.reload();
                QueryResult::Text("ok".to_owned())
            }
            "reload_language_name" => {
                self.reload();
                QueryResult::Text(self.language_object.clone())
            }
            "reload_language_name_text" => {
                self.reload();
                let language = self
                    .world
                    .languages
                    .iter()
                    .find(|l| l.name == self.language_object);
                QueryResult::Text(format!(
                    "{}/{}",
                    self.language_object,
                    language.map_or("", |l| l.text.as_str())
                ))
            }
            "reload_azerty" => {
                self.reload();
                let language = self
                    .world
                    .languages
                    .iter()
                    .find(|l| l.name == self.language_object);
                QueryResult::Text(language.is_some_and(|l| l.azerty).to_string())
            }
            "set_language_default_then_exit" => {
                self.language_object = DEFAULT_LANGUAGE.to_owned();
                let exit = self
                    .translator
                    .get_text("UI_mainscreen_exit", &[])
                    .unwrap_or_default();
                QueryResult::Text(format!("{} exit={exit}", self.language_object))
            }
            "set_language_nil" => {
                self.language_object = DEFAULT_LANGUAGE.to_owned();
                QueryResult::Text(self.language_object.clone())
            }
            "default_language" => QueryResult::Text(DEFAULT_LANGUAGE.to_owned()),
            "azerty_map" => QueryResult::Text("1:FR".to_owned()),
            "text_or_null" => {
                option(t.get_text_or_null(a(0), &text_args(&args[1.min(args.len())..])))
            }
            "text_nil" => QueryResult::Nil,
            "text" => match t.get_text(a(0), &text_args(&args[1.min(args.len())..])) {
                Ok(text) => QueryResult::Text(text),
                Err(_) => QueryResult::Nil,
            },
            "item" => option(t.item_name_from_full_type(a(0), none_script)),
            "recipe" => QueryResult::Text(t.recipe_name(a(0))),
            "group" => QueryResult::Text(t.recipe_group_name(a(0))),
            "evolved" => option(t.item_evolved_recipe_name(a(0), none_script)),
            "itemtext" => QueryResult::Text(t.display_item_name(a(0))),
            "moveable" => QueryResult::Text(t.moveable_display_name(a(0))),
            "moveable_or_null" => option(t.moveable_display_name_or_null(a(0))),
            "moveable_or_null_str" => QueryResult::Text(
                t.moveable_display_name_or_null(a(0))
                    .unwrap_or_else(|| "nil".to_owned()),
            ),
            "named" => QueryResult::Text(t.named_text(a(0), a(1))),
            "attr_or_null" => option(t.attribute_text_or_null(a(0))),
            "media_en" => QueryResult::Text(t.media_text_english(a(0))),
            "ui_size" => QueryResult::Text(t.table_len("UI").to_string()),
            "ui_get" => QueryResult::Text(t.stored("UI", a(0)).unwrap_or(a(0)).to_owned()),
            "credits" => {
                let list = translator_credits(&self.world.game_root, a(0));
                QueryResult::Text(format!("{}:{}", list.len(), list.join("|")))
            }
            "credits_table" => QueryResult::Text(self.credits_table_summary()),
            "language_line" => QueryResult::Text(self.language_line(a(0))),
            other => QueryResult::Error(format!("unknown op {other}")),
        }
    }

    /// `N languages; FR=nil; EN=nil`: the languages other than English whose credits list is not empty.
    fn credits_table_summary(&self) -> String {
        let count = self
            .world
            .languages
            .iter()
            .filter(|l| {
                l.name != DEFAULT_LANGUAGE
                    && !translator_credits(&self.world.game_root, &l.name).is_empty()
            })
            .count();
        format!("{count} languages; FR=nil; EN=nil")
    }

    fn language_line(&self, name: &str) -> String {
        let Some(l) = self.world.languages.iter().find(|l| l.name == name) else {
            return String::new();
        };
        format!(
            "{}|{}|{}|{}|{}",
            l.name,
            l.text,
            l.base.as_deref().unwrap_or("nil"),
            l.azerty,
            l.name
        )
    }
}

enum QueryResult {
    Nil,
    Text(String),
    Error(String),
}

fn option(value: Option<String>) -> QueryResult {
    value.map_or(QueryResult::Nil, QueryResult::Text)
}

fn enc_result(result: &QueryResult) -> String {
    match result {
        QueryResult::Nil => enc(None),
        QueryResult::Text(text) => enc(Some(text)),
        QueryResult::Error(message) => format!("ERR {message}"),
    }
}

/// Arguments of a `text` query: `s:abc` text, `n:2.5` number, `b:true` boolean, `nil`.
fn text_args(args: &[&str]) -> Vec<TextArg> {
    args.iter()
        .map(|arg| match arg.split_once(':') {
            Some(("s", text)) => TextArg::Text(text.to_owned()),
            Some(("n", number)) => TextArg::Number(parse_lua_number(number)),
            Some(("b", flag)) => TextArg::Boolean(flag == "true"),
            _ => TextArg::Nil,
        })
        .collect()
}

fn parse_lua_number(text: &str) -> f64 {
    match text {
        "1/0" => f64::INFINITY,
        "0/0" => f64::NAN,
        other => other.parse().unwrap_or(0.0),
    }
}
