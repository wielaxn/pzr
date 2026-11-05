use std::path::Path;

use super::*;

#[test]
fn a_file_of_the_wrong_size_is_refused() {
	for size in [0, 1, TABLE_BYTES - 1, TABLE_BYTES + 1, 2 * TABLE_BYTES] {
		let error = DrawTable::from_bytes(&vec![7; size]).unwrap_err();
		assert_eq!(error, ErosionError::DrawTableWrongSize { found: size });
	}
}

#[test]
fn a_file_of_the_right_size_with_other_content_is_refused() {
	let error = DrawTable::from_bytes(&[0; TABLE_BYTES]).unwrap_err();
	assert!(matches!(error, ErosionError::DrawTableWrongHash { .. }));
}

#[test]
fn a_refusal_names_the_prepare_step() {
	let errors = [
		DrawTable::from_bytes(&[1, 2, 3]).unwrap_err(),
		DrawTable::from_bytes(&[0; TABLE_BYTES]).unwrap_err(),
		DrawTable::load(Path::new("no/such/folder/draw-table.bin")).unwrap_err(),
	];
	for error in errors {
		assert!(
			error.to_string().contains("tools/erosion_prepare.py"),
			"{error}"
		);
	}
}

#[test]
fn a_missing_file_is_reported_as_missing() {
	let error = DrawTable::load(Path::new("no/such/folder/draw-table.bin")).unwrap_err();
	assert!(matches!(error, ErosionError::DrawTableMissing { .. }));
}

#[test]
fn a_path_that_cannot_be_read_is_reported_as_unreadable() {
	let folder = std::env::temp_dir();
	let error = DrawTable::load(&folder).unwrap_err();
	assert!(
		matches!(error, ErosionError::DrawTableUnreadable { .. }),
		"{error:?}"
	);
}

#[test]
fn the_draw_number_is_the_entry_at_row_y_and_column_x_modulo_90() {
	let table = DrawTable::from_fn(|x, y| ((y * 10 + x) % 100) as u8);
	assert_eq!(table.draw_number(5, 3), 35);
	assert_eq!(table.draw_number(0, 0), 0);
	assert_eq!(table.draw_number(89, 89), ((89 * 10 + 89) % 100) as u8);
	assert_eq!(table.draw_number(95, 93), table.draw_number(5, 3));
	assert_eq!(
		table.draw_number(90 * 100 + 5, 90 * 7 + 3),
		table.draw_number(5, 3)
	);
}

#[test]
fn mirrored_squares_use_the_same_cell() {
	let table = DrawTable::from_fn(|x, y| ((y * 7 + x * 3) % 100) as u8);
	assert_eq!(table.draw_number(-5, -3), table.draw_number(5, 3));
	assert!(
		table.draw_number(i32::MIN, i32::MAX) < 100,
		"extreme coordinates do not panic"
	);
}

#[test]
fn the_users_own_table_loads_when_the_prepare_step_has_run() {
	let path = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../")
		.join(DEFAULT_TABLE_PATH);
	if !path.is_file() {
		eprintln!("skipped: {} not made by the prepare step", path.display());
		return;
	}
	let table = DrawTable::load(&path).expect("the prepare step's file passes the fingerprint");
	assert!(table.draw_number(10657, 9344) <= LARGEST_DRAW);
}
