//! The tables that decide which hair styles an outfit may get and which it prefers, as the game's Lua defines
//! them (`HairOutfitDefinitions`). spec: data.hair.styles.001 C2.

use super::chances::{Chance, ChanceError, parse_chances};

/// C2: a style that only some outfits may get, and not before the world is old enough.
#[derive(Debug, Clone, PartialEq)]
pub struct HaircutRestriction {
    pub name: String,
    /// The outfits it is allowed for, from the comma separated text (compared exactly).
    pub only_for: Vec<String>,
    /// The age of the world in days from which it is allowed.
    pub min_world_age: f64,
}

impl HaircutRestriction {
    /// Reads the table row: `onlyFor` is split at commas.
    pub fn new(name: &str, only_for: &str, min_world_age: f64) -> HaircutRestriction {
        HaircutRestriction {
            name: name.to_owned(),
            only_for: only_for
                .split(',')
                .filter(|outfit| !outfit.is_empty())
                .map(str::to_owned)
                .collect(),
            min_world_age,
        }
    }
}

/// C2: one row of the outfit table, with the chance lists as the Lua wrote them (a missing text is `None`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OutfitHairRow {
    pub outfit: String,
    pub haircut: Option<String>,
    pub female_haircut: Option<String>,
    pub male_haircut: Option<String>,
    pub beard: Option<String>,
    pub haircut_colour: Option<String>,
}

/// One row with its chance lists read.
#[derive(Debug, Clone, Default)]
pub struct OutfitHairDefinition {
    pub outfit: String,
    pub haircut: Option<Vec<Chance>>,
    pub female_haircut: Option<Vec<Chance>>,
    pub male_haircut: Option<Vec<Chance>>,
    pub beard: Option<Vec<Chance>>,
    pub haircut_colour: Option<Vec<Chance>>,
}

impl OutfitHairDefinition {
    fn read(row: &OutfitHairRow) -> Result<OutfitHairDefinition, ChanceError> {
        let list = |text: &Option<String>| -> Result<Option<Vec<Chance>>, ChanceError> {
            text.as_deref().map_or(Ok(None), parse_chances)
        };
        Ok(OutfitHairDefinition {
            outfit: row.outfit.clone(),
            haircut: list(&row.haircut)?,
            female_haircut: list(&row.female_haircut)?,
            male_haircut: list(&row.male_haircut)?,
            beard: list(&row.beard)?,
            haircut_colour: list(&row.haircut_colour)?,
        })
    }
}

/// Both tables.
#[derive(Debug, Clone, Default)]
pub struct HairOutfitDefinitions {
    pub restrictions: Vec<HaircutRestriction>,
    pub outfits: Vec<OutfitHairDefinition>,
}

impl HairOutfitDefinitions {
    /// C2: reads the rows once. A chance list that cannot be read breaks the reading of the whole outfit table:
    /// it then holds no rows (the first error is returned alongside).
    pub fn new(
        restrictions: Vec<HaircutRestriction>,
        rows: &[OutfitHairRow],
    ) -> (HairOutfitDefinitions, Option<ChanceError>) {
        match rows
            .iter()
            .map(OutfitHairDefinition::read)
            .collect::<Result<Vec<_>, _>>()
        {
            Ok(outfits) => (
                HairOutfitDefinitions {
                    restrictions,
                    outfits,
                },
                None,
            ),
            Err(error) => (
                HairOutfitDefinitions {
                    restrictions,
                    outfits: Vec::new(),
                },
                Some(error),
            ),
        }
    }

    /// The rows of an outfit, in table order (names compared exactly).
    pub fn rows_for<'d>(
        &'d self,
        outfit: &'d str,
    ) -> impl Iterator<Item = &'d OutfitHairDefinition> {
        self.outfits.iter().filter(move |row| row.outfit == outfit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_for_is_split_at_commas() {
        let restriction = HaircutRestriction::new("Mohawk", "Punk,Biker", 30.0);
        assert_eq!(restriction.only_for, ["Punk", "Biker"]);
        assert!(HaircutRestriction::new("X", "", 0.0).only_for.is_empty());
    }

    #[test]
    fn one_bad_list_leaves_the_outfit_table_empty() {
        let good = OutfitHairRow {
            outfit: "A".into(),
            haircut: Some("Bob:50".into()),
            ..OutfitHairRow::default()
        };
        let bad = OutfitHairRow {
            outfit: "B".into(),
            beard: Some("Full".into()),
            ..OutfitHairRow::default()
        };
        let (table, error) = HairOutfitDefinitions::new(Vec::new(), &[good.clone(), bad]);
        assert!(table.outfits.is_empty() && error.is_some());
        let (table, error) = HairOutfitDefinitions::new(Vec::new(), &[good]);
        assert_eq!(table.rows_for("A").count(), 1);
        assert_eq!(table.rows_for("a").count(), 0);
        assert!(error.is_none());
    }
}
