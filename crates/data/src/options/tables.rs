//! The measured option tables: 269 sandbox options and 144 server options, in the order the game lists them
//! (spec/data/sandbox-options.tsv, spec/data/server-options.tsv). They are compiled in because the engine needs
//! them as constants; they are oracle measurements, not copies of the game's files.

use super::option::{OptionDef, OptionKind, OptionValue};

const SANDBOX_TABLE: &str = include_str!("../../../../spec/data/sandbox-options.tsv");
const SERVER_TABLE: &str = include_str!("../../../../spec/data/server-options.tsv");

/// Placeholder default of the server options that get a random value at first start (O3).
pub const RANDOM_DEFAULT_MARK: &str = "<random>";

/// Sandbox option definitions in table order (T1).
pub fn sandbox_option_defs() -> Vec<OptionDef> {
    data_rows(SANDBOX_TABLE).filter_map(sandbox_row).collect()
}

/// Server option definitions in table order (O1).
pub fn server_option_defs() -> Vec<OptionDef> {
    data_rows(SERVER_TABLE).filter_map(server_row).collect()
}

fn data_rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    table
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
}

fn sandbox_row(cells: Vec<&str>) -> Option<OptionDef> {
    let [
        _index,
        name,
        _table,
        kind,
        default,
        min,
        max,
        values,
        page,
        name_key,
        value_key,
    ] = cells.get(..11)?
    else {
        return None;
    };
    let kind = OptionKind::from_table_name(kind)?;
    let (table, short_name) = OptionDef::split_name(name);
    Some(OptionDef {
        name: (*name).to_owned(),
        table,
        short_name,
        kind,
        default: table_default(kind, default)?,
        min: min.parse().unwrap_or(0.0),
        max: max.parse().unwrap_or(0.0),
        num_values: values.parse().unwrap_or(0),
        page: non_empty(page),
        name_key: (*name_key).to_owned(),
        value_key: (*value_key).to_owned(),
        custom: false,
    })
}

fn server_row(cells: Vec<&str>) -> Option<OptionDef> {
    let [
        _index,
        name,
        kind,
        default,
        min,
        max,
        values,
        page,
        _comment,
    ] = cells.get(..9)?
    else {
        return None;
    };
    let kind = OptionKind::from_table_name(kind)?;
    Some(OptionDef {
        name: (*name).to_owned(),
        table: None,
        short_name: (*name).to_owned(),
        kind,
        default: table_default(kind, default)?,
        min: min.parse().unwrap_or(0.0),
        max: max.parse().unwrap_or(0.0),
        num_values: values.parse().unwrap_or(0),
        page: non_empty(page),
        name_key: String::new(),
        value_key: String::new(),
        custom: false,
    })
}

fn non_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

fn table_default(kind: OptionKind, text: &str) -> Option<OptionValue> {
    if text == RANDOM_DEFAULT_MARK {
        return Some(match kind {
            OptionKind::Integer | OptionKind::Enum => OptionValue::Whole(0),
            _ => OptionValue::Text(String::new()),
        });
    }
    match kind {
        OptionKind::Boolean => Some(OptionValue::Boolean(text == "true")),
        OptionKind::Integer | OptionKind::Enum => text.parse().ok().map(OptionValue::Whole),
        OptionKind::Double => text.parse().ok().map(OptionValue::Double),
        OptionKind::String | OptionKind::Text => Some(OptionValue::Text(text.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_table_has_269_options_in_the_documented_mix() {
        let defs = sandbox_option_defs();
        assert_eq!(defs.len(), 269);
        let count = |kind| defs.iter().filter(|d| d.kind == kind).count();
        assert_eq!(count(OptionKind::Double), 96);
        assert_eq!(count(OptionKind::Enum), 87);
        assert_eq!(count(OptionKind::Boolean), 45);
        assert_eq!(count(OptionKind::Integer), 39);
        assert_eq!(count(OptionKind::String), 2);
        assert_eq!(defs.iter().filter(|d| d.table.is_some()).count(), 86);
    }

    #[test]
    fn server_table_has_144_options() {
        let defs = server_option_defs();
        assert_eq!(defs.len(), 144);
        let count = |kind| defs.iter().filter(|d| d.kind == kind).count();
        assert_eq!(count(OptionKind::Boolean), 73);
        assert_eq!(count(OptionKind::Text), 2);
    }
}
