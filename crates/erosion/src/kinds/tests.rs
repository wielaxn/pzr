use super::*;

#[test]
fn the_built_in_table_has_all_kinds() {
	let kinds = Kinds::built_in().expect("the spec table parses");
	assert_eq!(kinds.count(Category::Tree), 11);
	assert_eq!(kinds.count(Category::Bush), 16);
	assert_eq!(kinds.count(Category::Plant), 24);
	assert_eq!(kinds.count(Category::Grass), 0);
}

#[test]
fn a_tree_kind_has_its_name_sheet_and_season_flag() {
	let kinds = Kinds::built_in().unwrap();
	let dogwood = kinds.get(Category::Tree, 5).unwrap();
	assert_eq!(dogwood.name, "Dogwood");
	assert_eq!(dogwood.sheet, "e_dogwood_1");
	assert!(dogwood.seasonal);
	let holly = kinds.get(Category::Tree, 0).unwrap();
	assert!(!holly.seasonal);
	assert_eq!(kinds.tree_with_sheet("e_dogwood_1"), Some(5));
	assert_eq!(kinds.tree_with_sheet("e_dogwood_2"), None);
}

#[test]
fn a_flowering_bush_has_its_window() {
	let kinds = Kinds::built_in().unwrap();
	let ninebark = kinds.get(Category::Bush, 1).unwrap();
	assert!(ninebark.flowers);
	assert_eq!((ninebark.bloom_start, ninebark.bloom_end), (0.65, 0.75));
	assert_eq!(kinds.get(Category::Bush, 16), None);
}

#[test]
fn larger_sheets_replace_the_trailing_one() {
	let kinds = Kinds::built_in().unwrap();
	let dogwood = kinds.get(Category::Tree, 5).unwrap();
	assert_eq!(
		dogwood.sheet_variant(SIZE_JUMBO).as_deref(),
		Some("e_dogwoodJUMBO_1")
	);
	assert_eq!(
		dogwood.sheet_variant(SIZE_EXTRA_LARGE).as_deref(),
		Some("e_dogwoodJUMBOXL_1")
	);
	assert_eq!(
		dogwood.sheet_variant(SIZE_EXTRA_EXTRA_LARGE).as_deref(),
		Some("e_dogwoodJUMBOXXL_1")
	);
	let bush = kinds.get(Category::Bush, 0).unwrap();
	assert_eq!(bush.sheet_variant(SIZE_JUMBO), None);
}

const HEADER: &str =
	"category\tkind\tname\tsheet\tseasonal\tflower\tbloom_start\tbloom_end\tcycle\n";

#[test]
fn malformed_tables_are_refused_without_a_panic() {
	let cases = [
		"tree\t0\tOak\te_oak_1\t1\t0\t0\n",         // a column is missing
		"shrub\t0\tOak\te_oak_1\t1\t0\t0\t0\t60\n", // unknown category
		"tree\t1\tOak\te_oak_1\t1\t0\t0\t0\t60\n",  // kinds not in order
		"tree\tzero\tOak\te_oak_1\t1\t0\t0\t0\t60\n", // kind is not a number
		"tree\t0\tOak\te_oak_1\t1\t0\tsoon\t0\t60\n", // window is not a number
		"grass\t0\tGrass\t\t0\t0\t0\t0\t60\n",      // grass has no kinds
	];
	for body in cases {
		let error = Kinds::parse(&format!("{HEADER}{body}")).unwrap_err();
		assert!(
			matches!(
				error,
				ErosionError::BadTable {
					table: "erosion-kinds.tsv",
					..
				}
			),
			"{body}"
		);
	}
}

#[test]
fn comments_blank_lines_and_the_header_are_skipped() {
	let text = format!("# note\n\n{HEADER}# more\ntree\t0\tOak\te_oak_1\t1\t0\t0\t0\t60\n");
	let kinds = Kinds::parse(&text).unwrap();
	assert_eq!(kinds.count(Category::Tree), 1);
	assert_eq!(kinds.get(Category::Tree, 0).unwrap().name, "Oak");
}
