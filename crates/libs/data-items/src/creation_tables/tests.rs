use super::*;

fn count(table: &str) -> usize {
	stock_tables().rows(table).len()
}

#[test]
fn the_registry_tables_have_the_row_counts_the_spec_states() {
	assert_eq!(stock_tables().books().len(), 1187);
	assert_eq!(stock_tables().magazines().len(), 167);
	assert_eq!(stock_tables().comics().len(), 224);
	assert_eq!(stock_tables().newspapers().len(), 4);
	assert_eq!(stock_tables().colours().len(), 142);
}

#[test]
fn the_list_tables_have_the_row_counts_the_spec_states() {
	let expected = [
		("photo_list", 344),
		("secret_photo_list", 48),
		("racy_photo_list", 12),
		("very_old_photo_list", 138),
		("doodle", 56),
		("doodle_kids", 47),
		("postcard", 300),
		("postcard_list", 300),
		("locket", 45),
		("pet_name_list", 228),
		("catalogue", 56),
		("rpg_manual", 16),
		("brochure", 22),
		("flier", 111),
		("job", 115),
		("old_newspaper_list", 22),
		("generic_mail_list", 22),
		("letter_handwritten_list", 12),
		("stock_certificate_1_list", 31),
		("stock_certificate_2_list", 32),
		("food_recipe_list", 20),
		("scratch_ticket_prize", 11),
	];
	for (table, rows) in expected {
		assert_eq!(count(table), rows, "table {table}");
	}
}

#[test]
fn the_schematic_lists_have_the_recipe_counts_the_spec_states() {
	let expected = [
		("explosive_schematic_list", 15),
		("melee_schematic_list", 37),
		("blacksmith_schematic_list", 47),
		("armor_schematic_list", 53),
		("cookware_schematic_list", 5),
		("survival_schematic_list", 60),
		("sewing_pattern_list", 17),
	];
	for (table, rows) in expected {
		assert_eq!(count(table), rows, "table {table}");
	}
}

#[test]
fn the_old_newspaper_table_weighs_thirty_three_chances_over_twenty_two_papers() {
	let rows = stock_tables().rows("old_newspaper_list");
	assert_eq!(rows.iter().map(|row| row.weight).sum::<u32>(), 33);
}

#[test]
fn the_scratch_ticket_weights_sum_to_the_spec_total() {
	let rows = stock_tables().rows("scratch_ticket_prize");
	assert_eq!(rows.iter().map(|row| row.weight).sum::<u32>(), 1194);
}

#[test]
fn the_generic_mail_list_gives_the_plain_letter_eighty_of_its_chances() {
	let rows = stock_tables().rows("generic_mail_list");
	let plain = rows.iter().find(|row| row.id == "Letter").expect("the plain letter");
	assert_eq!(plain.weight, 80);
	assert_eq!(rows.iter().filter(|row| row.weight == 10).count(), 21);
}

#[test]
fn a_book_reads_its_cover_and_its_subjects() {
	let book =
		stock_tables().books().iter().find(|book| book.id == "AStudyinScarlet").expect("the book");
	assert_eq!(book.cover, BookCover::Hard);
	assert_eq!(book.subjects, ["classic_fiction", "classic", "crime_fiction"]);
}

#[test]
fn a_cover_matches_when_either_side_is_both_or_they_are_equal() {
	assert!(BookCover::Both.matches(BookCover::Hard));
	assert!(BookCover::Soft.matches(BookCover::Both));
	assert!(BookCover::Hard.matches(BookCover::Hard));
	assert!(!BookCover::Hard.matches(BookCover::Soft));
}

#[test]
fn a_magazine_keeps_its_subjects_in_lower_case_and_its_first_year() {
	let magazine = stock_tables()
		.magazines()
		.iter()
		.find(|magazine| magazine.id == "AltF4")
		.expect("the magazine");
	assert_eq!(magazine.first_year, 1988);
	assert!(magazine.has_subject("tech"));
}

#[test]
fn a_comic_reads_its_issue_count_and_whether_it_is_in_print() {
	let comics = stock_tables().comics();
	let one_off = comics.iter().find(|comic| comic.id == "AtomLizardAwakes").expect("comic");
	assert_eq!(one_off.issues, 3);
	assert!(!one_off.in_print);
	assert!(comics.iter().any(|comic| comic.in_print));
}

#[test]
fn a_paper_lists_its_issues_oldest_first() {
	let herald = &stock_tables().newspapers()[0];
	assert_eq!(herald.id, "KentuckyHerald");
	assert_eq!(herald.issues.len(), 5);
	assert_eq!(herald.issues[0], "KentuckyHerald_July6");
}

#[test]
fn the_colour_table_ends_with_the_colour_the_pick_never_gives() {
	let colours = stock_tables().colours();
	assert_eq!(colours[0].name, "White");
	assert_eq!(colours[0].rgb, [1.0, 1.0, 1.0]);
	assert_eq!(colours.last().expect("colours").name, "FruitPunch");
}

#[test]
fn a_colour_cell_gives_three_channels() {
	assert_eq!(parse_channels("0.502,0.0,0.502"), [0.502, 0.0, 0.502]);
	assert_eq!(parse_channels("1.0"), [1.0, 0.0, 0.0]);
}

#[test]
fn a_row_with_a_missing_weight_has_one_chance() {
	let tables = CreationTables::parse("table\tid\tweight\ta\tb\nflier\tX\t\t\t\n");
	assert_eq!(tables.rows("flier")[0].weight, 1);
}

#[test]
fn an_unknown_table_has_no_rows() {
	assert!(stock_tables().rows("nothing").is_empty());
}
