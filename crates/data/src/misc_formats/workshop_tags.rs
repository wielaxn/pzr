//! `WorkshopTags.txt`: the tags a mod author may choose. spec: data.misc.formats.001 K1.

/// K1: each line trimmed, empty lines dropped, the rest in file order.
pub fn read_workshop_tags(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_trimmed_and_blank_ones_dropped() {
        assert_eq!(
            read_workshop_tags("Build 42\r\n\n  Map \n\t\nWIP"),
            ["Build 42", "Map", "WIP"]
        );
    }
}
