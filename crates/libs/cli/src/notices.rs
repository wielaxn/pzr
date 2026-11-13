//! Where the stock layer's lines go.

/// Writes each line of the stock layer (unknown words, words not built yet) to the error output, as the engine's General lines.
pub fn write_notices(notices: &[String]) {
	for notice in notices {
		eprintln!("{notice}");
	}
}
