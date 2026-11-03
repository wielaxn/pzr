//! Probe `animsets`: reads the install's `media/AnimSets` and `media/actiongroups` with inheritance resolved and
//! prints counts per root element tag (spec anim-sets.md A1, A2; no harness exists yet).

use std::collections::BTreeMap;

use pz_data::animsets::XmlTree;

use crate::options;

const FOLDERS: [&str; 2] = ["media/AnimSets", "media/actiongroups"];

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, ".local/engine/animsets.txt", &[])?;
    for folder in FOLDERS {
        let tree = XmlTree::read_folder(&options.install.join(folder))
            .map_err(|e| format!("{folder}: {e}"))?;
        let mut by_root: BTreeMap<String, usize> = BTreeMap::new();
        let mut resolved = 0;
        for path in tree.files.keys() {
            if let Some(root) = tree.resolved(path) {
                resolved += 1;
                *by_root.entry(root.tag).or_default() += 1;
            }
        }
        println!(
            "{folder}: {} files read, {resolved} resolved, {} unreadable {:?}",
            tree.files.len(),
            tree.unreadable.len(),
            tree.unreadable
        );
        println!("  root tags: {by_root:?}");
    }
    Ok(())
}
