//! Probe `texturepacks`: every sub-texture of every pack with a SHA-256 of its decoded pixels (spec
//! texture-packs.md; format: `tools/parity/data_texturepacks/README.md`).

use std::io::Write;
use std::path::{Path, PathBuf};

use pz_assets::{decode_png, read_texture_pack, sub_texture_pixels};
use sha2::{Digest, Sha256};

const DEFAULT_OUTPUT: &str = ".local/engine/texturepacks.jsonl";
const PACK_FOLDER: &str = "media/texturepacks";
const PACK_EXTENSION: &str = ".pack";

pub fn run(args: &[String]) -> Result<(), String> {
    let mut install = None;
    let mut output = super::repo_root().join(DEFAULT_OUTPUT);
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let value = rest
            .next()
            .cloned()
            .ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--install" => install = Some(PathBuf::from(value)),
            "--out" => output = PathBuf::from(value),
            other => return Err(format!("unknown option {other}")),
        }
    }
    let install = match install {
        Some(path) => path,
        None => super::oracle_install()?,
    };
    let mut lines = Vec::new();
    for (pack, path) in pack_files(&install.join(PACK_FOLDER))? {
        lines.extend(pack_lines(&pack, &path)?);
    }
    write_lines(&output, &lines)?;
    eprintln!(
        "probe texturepacks: {} sub-textures written to {}",
        lines.len(),
        output.display()
    );
    Ok(())
}

/// The packs of the folder, sorted by name, with the name without `.pack`.
fn pack_files(folder: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let entries =
        std::fs::read_dir(folder).map_err(|e| format!("cannot read {}: {e}", folder.display()))?;
    let mut packs: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            Some((name.strip_suffix(PACK_EXTENSION)?.to_owned(), e.path()))
        })
        .collect();
    packs.sort();
    Ok(packs)
}

fn pack_lines(pack: &str, path: &Path) -> Result<Vec<String>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let pages = read_texture_pack(&bytes).map_err(|e| format!("{pack}: {e}"))?;
    let mut lines = Vec::new();
    for page in &pages {
        let image = decode_png(&page.png).map_err(|e| format!("{pack}/{}: {e}", page.name))?;
        for sub in &page.sub_textures {
            let pixels =
                sub_texture_pixels(&image, sub).map_err(|e| format!("{pack}/{}: {e}", sub.name))?;
            let hash: String = Sha256::digest(&pixels)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            lines.push(format!(
                "{{\"kind\":\"subtexture\",\"pack\":{},\"page\":{},\"name\":{},\"page_w\":{},\"page_h\":{},\
                 \"page_alpha\":{},\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"ox\":{},\"oy\":{},\"fw\":{},\"fh\":{},\
                 \"rgba_sha256\":\"{hash}\"}}",
                quoted(pack),
                quoted(&page.name),
                quoted(&sub.name),
                image.width,
                image.height,
                page.alpha,
                sub.x,
                sub.y,
                sub.width,
                sub.height,
                sub.offset_x,
                sub.offset_y,
                sub.frame_width,
                sub.frame_height
            ));
        }
    }
    Ok(lines)
}

/// A JSON string literal.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn write_lines(path: &Path, lines: &[String]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
    }
    let file =
        std::fs::File::create(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let mut out = std::io::BufWriter::new(file);
    for line in lines {
        writeln!(out, "{line}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}
