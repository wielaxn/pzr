//! Drawing hair, beard and hair colour for an outfit. spec: data.hair.styles.001 C3 to C6.

use pz_core::rng::WorldRng;

use super::chances::{Chance, Drawn, draw_from};
use super::definitions::{HairOutfitDefinitions, OutfitHairDefinition};
use crate::appearance::beard::BeardStyles;
use crate::appearance::dressing::defaults::random_index;
use crate::appearance::hair::{HairStyle, HairStyles, Sex};

const COLOUR_CHANNELS: usize = 3;
const OPAQUE: f32 = 1.0;

/// A hair colour with channels from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HairColour {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

impl HairColour {
    /// C6: reads `r,g,b` (three numbers separated by commas); the colour is opaque.
    pub fn parse(text: &str) -> Option<HairColour> {
        let channels: Vec<f32> = text
            .split(',')
            .map(|channel| channel.trim().parse::<f32>().ok())
            .collect::<Option<_>>()?;
        let [red, green, blue] = <[f32; COLOUR_CHANNELS]>::try_from(channels).ok()?;
        Some(HairColour {
            red,
            green,
            blue,
            alpha: OPAQUE,
        })
    }
}

/// C1: the head a dressing gives a character.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadLook {
    pub hair: String,
    /// A woman has no beard.
    pub beard: Option<String>,
    pub hair_colour: Option<HairColour>,
}

/// The data the draws read.
pub struct HairChooser<'a> {
    pub hair: &'a HairStyles,
    pub beards: &'a BeardStyles,
    pub definitions: &'a HairOutfitDefinitions,
    /// The common hair colours the Lua fills.
    pub common_colours: &'a [HairColour],
    /// The world's age in days (0 for a new world).
    pub world_age_days: f64,
}

impl HairChooser<'_> {
    /// C3: the styles an outfit may get: the sex's list in order, without `noChoose` styles and without those
    /// a restriction keeps from this outfit or from a world this young. An empty outfit name applies no restriction.
    pub fn valid_styles(&self, sex: Sex, outfit: &str) -> Vec<&HairStyle> {
        self.hair
            .list(sex)
            .iter()
            .filter(|style| !style.no_choose && self.is_allowed_for(style, outfit))
            .collect()
    }

    fn is_allowed_for(&self, style: &HairStyle, outfit: &str) -> bool {
        if outfit.is_empty() {
            return true;
        }
        self.definitions
            .restrictions
            .iter()
            .filter(|restriction| restriction.name == style.name)
            .all(|restriction| {
                restriction.only_for.iter().any(|allowed| allowed == outfit)
                    && restriction.min_world_age <= self.world_age_days
            })
    }

    /// C4: `getRandomMaleStyle` and `getRandomFemaleStyle`: a name (possibly empty), used as written.
    pub fn random_hair_style(&self, sex: Sex, outfit: &str, rng: &mut WorldRng) -> String {
        let valid = self.valid_styles(sex, outfit);
        let first = draw_name(&valid, rng);
        let Some(list) = self.first_list(outfit, |row| hair_list(row, sex)) else {
            return first;
        };
        match draw_from(list, rng) {
            Drawn::Nothing => String::new(),
            Drawn::Random => draw_name(&valid, rng),
            Drawn::Text(text) => text.to_owned(),
        }
    }

    /// C5: `getRandomStyle`: uniform over the whole beard list (the empty style and invalid styles too), then the
    /// outfit's `beard` list may override.
    pub fn random_beard(&self, outfit: &str, rng: &mut WorldRng) -> String {
        let styles = self.beards.styles();
        let draw_beard = |rng: &mut WorldRng| {
            random_index(rng, styles.len())
                .map_or_else(String::new, |index| styles[index].name.clone())
        };
        let first = draw_beard(rng);
        let Some(list) = self.first_list(outfit, |row| row.beard.as_deref()) else {
            return first;
        };
        match draw_from(list, rng) {
            Drawn::Nothing => String::new(),
            Drawn::Random => draw_beard(rng),
            Drawn::Text(text) => text.to_owned(),
        }
    }

    /// C6: a common colour, which the first `haircutColor` list of the outfit may override.
    pub fn random_hair_colour(&self, outfit: &str, rng: &mut WorldRng) -> Option<HairColour> {
        let common =
            random_index(rng, self.common_colours.len()).map(|index| self.common_colours[index]);
        let Some(list) = self.first_list(outfit, |row| row.haircut_colour.as_deref()) else {
            return common;
        };
        match draw_from(list, rng) {
            Drawn::Text(text) => HairColour::parse(text).or(common),
            Drawn::Nothing => common,
            Drawn::Random => {
                random_index(rng, self.common_colours.len()).map(|index| self.common_colours[index])
            }
        }
    }

    /// C1: the hair, beard and colour a character of the sex gets for the outfit (a woman's beard is none).
    pub fn head_for_outfit(&self, outfit: &str, female: bool, rng: &mut WorldRng) -> HeadLook {
        let sex = if female { Sex::Female } else { Sex::Male };
        HeadLook {
            hair: self.random_hair_style(sex, outfit, rng),
            beard: (!female).then(|| self.random_beard(outfit, rng)),
            hair_colour: self.random_hair_colour(outfit, rng),
        }
    }

    /// C4: the first row of the outfit that has a usable list.
    fn first_list<'d>(
        &'d self,
        outfit: &'d str,
        list_of: impl Fn(&'d OutfitHairDefinition) -> Option<&'d [Chance]>,
    ) -> Option<&'d [Chance]> {
        self.definitions.rows_for(outfit).find_map(list_of)
    }
}

/// The sex's own list, else the shared one.
fn hair_list(row: &OutfitHairDefinition, sex: Sex) -> Option<&[Chance]> {
    let own = match sex {
        Sex::Female => row.female_haircut.as_deref(),
        Sex::Male => row.male_haircut.as_deref(),
    };
    own.or(row.haircut.as_deref())
}

fn draw_name(valid: &[&HairStyle], rng: &mut WorldRng) -> String {
    random_index(rng, valid.len()).map_or_else(String::new, |index| valid[index].name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::beard::read_beard_styles_file;
    use crate::appearance::hair::read_hair_styles_file;
    use crate::appearance::hair_choice::definitions::{HaircutRestriction, OutfitHairRow};
    use std::collections::BTreeMap;

    struct Fixture {
        hair: HairStyles,
        beards: BeardStyles,
        definitions: HairOutfitDefinitions,
        colours: Vec<HairColour>,
    }

    fn fixture(rows: &[OutfitHairRow], restrictions: Vec<HaircutRestriction>) -> Fixture {
        let mut hair = HairStyles::default();
        hair.add_game_styles(
            read_hair_styles_file(
                "<hairStyles><male><name>Bald</name></male><male><name>Bob</name></male><male><name>Mohawk</name></male>\
                 <male><name>Hidden</name><noChoose>true</noChoose></male><female><name>Long</name></female></hairStyles>",
            )
            .unwrap(),
        );
        let mut beards = BeardStyles::default();
        beards.add_game_styles(
            read_beard_styles_file("<beardStyles><style><name>Full</name></style></beardStyles>")
                .unwrap(),
        );
        let (definitions, error) = HairOutfitDefinitions::new(restrictions, rows);
        assert!(error.is_none());
        Fixture {
            hair,
            beards,
            definitions,
            colours: vec![
                HairColour {
                    red: 0.1,
                    green: 0.1,
                    blue: 0.1,
                    alpha: 1.0,
                },
                HairColour {
                    red: 0.9,
                    green: 0.9,
                    blue: 0.9,
                    alpha: 1.0,
                },
            ],
        }
    }

    impl Fixture {
        fn chooser(&self) -> HairChooser<'_> {
            HairChooser {
                hair: &self.hair,
                beards: &self.beards,
                definitions: &self.definitions,
                common_colours: &self.colours,
                world_age_days: 0.0,
            }
        }
    }

    fn row(outfit: &str) -> OutfitHairRow {
        OutfitHairRow {
            outfit: outfit.to_owned(),
            ..OutfitHairRow::default()
        }
    }

    fn histogram(
        draws: usize,
        mut draw: impl FnMut(&mut WorldRng) -> String,
    ) -> BTreeMap<String, usize> {
        let mut rng = WorldRng::from_seed(21);
        let mut counts = BTreeMap::new();
        for _ in 0..draws {
            *counts.entry(draw(&mut rng)).or_insert(0) += 1;
        }
        counts
    }

    #[test]
    fn valid_styles_leave_out_no_choose_and_restricted_styles() {
        let restrictions = vec![
            HaircutRestriction::new("Mohawk", "Punk", 0.0),
            HaircutRestriction::new("Bob", "Punk", 100.0),
        ];
        let f = fixture(&[], restrictions);
        let names = |outfit: &str| -> Vec<String> {
            f.chooser()
                .valid_styles(Sex::Male, outfit)
                .iter()
                .map(|s| s.name.clone())
                .collect()
        };
        assert_eq!(names("Other"), ["Bald"]);
        assert_eq!(names("Punk"), ["Bald", "Mohawk"]);
        assert_eq!(names(""), ["Bald", "Bob", "Mohawk"]);
    }

    #[test]
    fn a_definition_sets_shares_and_the_rest_is_random_among_the_valid_styles() {
        let mut punk = row("Punk");
        punk.haircut = Some("Picard:20;null:10".into());
        let f = fixture(&[punk], Vec::new());
        let counts = histogram(10_000, |rng| {
            f.chooser().random_hair_style(Sex::Female, "Punk", rng)
        });
        assert!((1800..2200).contains(&counts["Picard"]), "{counts:?}");
        assert!((800..1200).contains(&counts[""]), "{counts:?}");
        assert!((6600..7400).contains(&counts["Long"]), "{counts:?}");
    }

    #[test]
    fn the_sex_specific_list_beats_the_shared_one_and_the_first_row_with_a_list_wins() {
        let mut first = row("O");
        first.male_haircut = Some("Bob:100".into());
        let mut second = row("O");
        second.haircut = Some("Other:100".into());
        let f = fixture(&[row("O"), first, second], Vec::new());
        let male = histogram(100, |rng| {
            f.chooser().random_hair_style(Sex::Male, "O", rng)
        });
        let female = histogram(100, |rng| {
            f.chooser().random_hair_style(Sex::Female, "O", rng)
        });
        assert_eq!(male, BTreeMap::from([("Bob".to_owned(), 100)]));
        assert_eq!(female, BTreeMap::from([("Other".to_owned(), 100)]));
    }

    #[test]
    fn beards_come_from_the_whole_list_including_the_empty_style() {
        let f = fixture(&[], Vec::new());
        let counts = histogram(4000, |rng| f.chooser().random_beard("x", rng));
        assert!(
            (1800..2200).contains(&counts[""]) && (1800..2200).contains(&counts["Full"]),
            "{counts:?}"
        );
        let mut bare = row("Bare");
        bare.beard = Some("null:100".into());
        let f = fixture(&[bare], Vec::new());
        assert_eq!(
            histogram(50, |rng| f.chooser().random_beard("Bare", rng)),
            BTreeMap::from([(String::new(), 50)])
        );
    }

    #[test]
    fn a_hair_colour_definition_overrides_the_common_colours() {
        let mut dyed = row("Dyed");
        dyed.haircut_colour = Some("0.1,0.2,0.3:40".into());
        let f = fixture(&[dyed], Vec::new());
        let mut rng = WorldRng::from_seed(2);
        let chooser = f.chooser();
        let dyed_count = (0..5000)
            .filter(|_| {
                chooser.random_hair_colour("Dyed", &mut rng) == HairColour::parse("0.1,0.2,0.3")
            })
            .count();
        assert!((1850..2150).contains(&dyed_count), "{dyed_count}");
        assert!((0..100).all(|_| {
            chooser
                .random_hair_colour("Plain", &mut rng)
                .is_some_and(|c| f.colours.contains(&c))
        }));
    }

    #[test]
    fn colours_need_three_numbers_and_a_woman_has_no_beard() {
        assert_eq!(HairColour::parse("1, 0.5,0").unwrap().green, 0.5);
        assert!(
            HairColour::parse("1,2").is_none()
                && HairColour::parse("a,b,c").is_none()
                && HairColour::parse("1,2,3,4").is_none()
        );
        let f = fixture(&[], Vec::new());
        let mut rng = WorldRng::from_seed(4);
        assert!(
            f.chooser()
                .head_for_outfit("x", true, &mut rng)
                .beard
                .is_none()
        );
        assert!(
            f.chooser()
                .head_for_outfit("x", false, &mut rng)
                .beard
                .is_some()
        );
    }

    #[test]
    fn no_valid_style_gives_the_empty_name() {
        let f = Fixture {
            hair: HairStyles::default(),
            beards: BeardStyles::default(),
            definitions: HairOutfitDefinitions::default(),
            colours: Vec::new(),
        };
        let mut rng = WorldRng::from_seed(1);
        assert_eq!(f.chooser().random_hair_style(Sex::Male, "x", &mut rng), "");
        assert!(f.chooser().random_hair_colour("x", &mut rng).is_none());
    }
}
