//! Writing dump lines and encoding values in the harness format (`tools/parity/data_items/README.md`).

use std::io::Write;
use std::path::Path;

use crate::json;

/// `"<tag><body>"`.
pub fn tagged(tag: &str, body: &str) -> String {
    json::string(&format!("{tag}{body}"))
}

pub fn flag(value: bool) -> String {
    tagged("b:", &value.to_string())
}

pub fn number(value: f64) -> String {
    tagged("n:", &value.to_string())
}

pub fn text(value: &str) -> String {
    tagged("s:", value)
}

pub fn object_text(value: &str) -> String {
    tagged("o:", value)
}

/// A nested `{"class":..., "props":{...}}` object, props sorted by name.
pub fn nested(class: &str, mut props: Vec<(String, String)>) -> String {
    props.sort();
    json::object(&[
        ("class".to_owned(), json::string(class)),
        ("props".to_owned(), json::object(&props)),
    ])
}

/// A 32-bit float as the platform prints it: shortest text that reads back, at least one digit after the point.
pub fn float_text(value: f32) -> String {
    let text = value.to_string();
    if text.contains('.') || text.contains("inf") || text.contains("NaN") {
        text
    } else {
        format!("{text}.0")
    }
}

/// The six recipe values of an item (craft-recipes.md U1 to U7), as the dumps encode them: the researchable and
/// used-in recipe names, whether a craft recipe makes the item and whether a build recipe uses it.
pub fn recipe_value_props(
    researchable: &[String],
    used_in: &[String],
    product: bool,
    used_in_build: bool,
) -> Vec<(String, String)> {
    let names = |list: &[String]| json::array(&list.iter().map(|n| text(n)).collect::<Vec<_>>());
    vec![
        ("getResearchableRecipes".to_owned(), names(researchable)),
        ("getUsedInRecipes".to_owned(), names(used_in)),
        (
            "hasResearchableRecipes".to_owned(),
            flag(!researchable.is_empty()),
        ),
        ("isCraftRecipeProduct".to_owned(), flag(product)),
        ("isUsedInBuildRecipes".to_owned(), flag(used_in_build)),
        ("isUsedInRecipes".to_owned(), flag(!used_in.is_empty())),
    ]
}

/// Writes one line per element, creating the folder and replacing the file.
pub fn write_lines<'a>(path: &Path, lines: impl Iterator<Item = &'a str>) -> Result<(), String> {
    write_lines_to(path, false, lines)
}

/// Writes one line per element, creating the folder; adds to the file when `append` is set (`--append`).
pub fn write_lines_to<'a>(
    path: &Path,
    append: bool,
    lines: impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
    }
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .append(append)
        .truncate(!append)
        .open(path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let mut out = std::io::BufWriter::new(file);
    for line in lines {
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

/// Reads an install file as text.
pub fn read_install_text(install: &Path, relative: &str) -> Result<String, String> {
    let path = install.join(relative);
    let bytes = std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
