//! The block structure shared by every script kind: headers, braces, comma-separated entries and nested blocks.
//!
//! spec: data.scripts.grammar.001 rules 4 to 9, 12 and 13. The reader works on cleaned text
//! ([`super::clean_script_text`]) and borrows from it; it never panics, and nesting depth is limited only by
//! memory because open blocks are kept on an explicit stack instead of the call stack.

use super::text::trim_script;

/// The block kind whose body is not split at commas (rule 6: a comma at module level is part of the next header).
const MODULE_KIND: &str = "module";

/// Deepest nesting kept in the returned tree, counting a top-level block as depth 1. The deepest reader needs
/// is a fluid list inside a component inside an item inside a module (depth 4). Deeper blocks are still matched
/// brace for brace, so they cannot end their parent early, but their contents are dropped; this keeps the tree
/// (and dropping it) shallow on hostile input.
const MAX_KEPT_DEPTH: usize = 16;

/// One `header { body }` block of a script file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block<'t> {
    /// The text before the opening brace since the previous brace (or comma, inside entry bodies), trimmed.
    pub header: &'t str,
    /// The whole block from the first character of its header to its closing brace, inclusive.
    pub text: &'t str,
    /// The body in order: comma-ended entries and nested blocks. Module blocks and the file level hold blocks only.
    pub parts: Vec<Part<'t>>,
}

/// One piece of a block body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part<'t> {
    /// The raw text of an entry up to its comma, untrimmed; never blank unless the reader keeps blank entries
    /// ([`read_generic_block`]). Rule 9: text after the last comma of a body is not an entry and does not appear.
    Entry(&'t str),
    /// A nested block.
    Block(Block<'t>),
}

impl<'t> Block<'t> {
    /// The block kind: the header up to the first space or tab (`item`, `module`, `component`, ...).
    /// Case-sensitive; a newline before the name keeps the kind from matching (rule 5).
    pub fn kind(&self) -> &'t str {
        let end = self.header.find([' ', '\t']).unwrap_or(self.header.len());
        &self.header[..end]
    }

    /// The block name: everything in the header after the kind, trimmed and taken literally.
    pub fn name(&self) -> &'t str {
        trim_script(&self.header[self.kind().len()..])
    }

    /// The entries of the body, in order.
    pub fn entries(&self) -> impl Iterator<Item = &'t str> + '_ {
        self.parts.iter().filter_map(|part| match part {
            Part::Entry(text) => Some(*text),
            Part::Block(_) => None,
        })
    }

    /// The nested blocks of the body, in order.
    pub fn children(&self) -> impl Iterator<Item = &Block<'t>> + '_ {
        self.parts.iter().filter_map(|part| match part {
            Part::Block(block) => Some(block),
            Part::Entry(_) => None,
        })
    }

    fn splits_entries_at_commas(&self) -> bool {
        self.kind() != MODULE_KIND
    }
}

/// The result of reading one file's blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileBlocks<'t> {
    /// Every block was closed. The top-level blocks are listed in order.
    Complete(Vec<Block<'t>>),
    /// A block was still open at the end of the file (rule 12). The game abandons the whole file.
    Unterminated {
        /// Header of the outermost block that was not closed.
        open_header: &'t str,
    },
}

/// How a reader treats the characters around closing braces and commas.
#[derive(Debug, Clone, Copy)]
struct ReadRules {
    /// The character right after a nested block's closing brace is not looked at (script-kinds S10, vehicles G2).
    skip_character_after_close: bool,
    /// An entry that is empty or only blanks is kept (vehicles G3 makes it an error).
    keep_blank_entries: bool,
    /// Blocks still open at the end of the text are closed there instead of making the text unterminated.
    close_unfinished_blocks: bool,
}

/// The reader of the item, fluid and recipe files (rules 4 to 9, 12 and 13).
const SHARED_RULES: ReadRules = ReadRules {
    skip_character_after_close: false,
    keep_blank_entries: false,
    close_unfinished_blocks: false,
};

/// The block reader of the kinds that read their block text again (vehicles G2, G3; script-kinds S10).
const GENERIC_BLOCK_RULES: ReadRules = ReadRules {
    skip_character_after_close: true,
    keep_blank_entries: true,
    close_unfinished_blocks: true,
};

/// Reads the blocks of one cleaned script file.
pub fn read_blocks(text: &str) -> FileBlocks<'_> {
    read_with_rules(text, SHARED_RULES)
}

/// Reads the text of one block (its header to its closing brace) with the generic block rules of the kinds that
/// have nested blocks: the character after a nested block's closing brace is skipped and an entry that is empty
/// is kept (vehicles G2, G3). Returns the block, or `None` when the text holds none.
pub fn read_generic_block(text: &str) -> Option<Block<'_>> {
    match read_with_rules(text, GENERIC_BLOCK_RULES) {
        FileBlocks::Complete(blocks) => blocks.into_iter().next(),
        FileBlocks::Unterminated { .. } => None,
    }
}

fn read_with_rules(text: &str, rules: ReadRules) -> FileBlocks<'_> {
    let mut reader = BlockReader::new(text, rules);
    for (at, byte) in text.bytes().enumerate() {
        if reader.skipping_next_character {
            reader.skipping_next_character = false;
            continue;
        }
        match byte {
            b'{' => reader.open_block(at),
            b'}' => reader.close_block(at),
            b',' => reader.end_entry(at),
            _ => {}
        }
    }
    reader.finish()
}

/// A block being read, with where its header starts.
struct OpenBlock<'t> {
    block: Block<'t>,
    header_start: usize,
}

/// State of the reader while it walks one file.
struct BlockReader<'t> {
    text: &'t str,
    /// The file level (index 0) and every block opened and not yet closed.
    open: Vec<OpenBlock<'t>>,
    /// Start of the piece of text read since the last brace or entry comma.
    piece_start: usize,
    rules: ReadRules,
    /// Set by a closing brace under `skip_character_after_close`: the next character is not a brace or comma.
    skipping_next_character: bool,
}

impl<'t> BlockReader<'t> {
    fn new(text: &'t str, rules: ReadRules) -> Self {
        let file_level = Block {
            header: "",
            text: "",
            parts: Vec::new(),
        };
        BlockReader {
            text,
            open: vec![OpenBlock {
                block: file_level,
                header_start: 0,
            }],
            piece_start: 0,
            rules,
            skipping_next_character: false,
        }
    }

    fn piece(&self, end: usize) -> &'t str {
        &self.text[self.piece_start..end]
    }

    fn current(&mut self) -> &mut Block<'t> {
        // The file level is never popped, so the stack is never empty.
        let last = self.open.len() - 1;
        &mut self.open[last].block
    }

    fn open_block(&mut self, at: usize) {
        let piece = self.piece(at);
        let leading = piece.len() - piece.trim_start_matches(|c: char| c <= ' ').len();
        let block = Block {
            header: trim_script(piece),
            text: "",
            parts: Vec::new(),
        };
        self.open.push(OpenBlock {
            block,
            header_start: self.piece_start + leading,
        });
        self.piece_start = at + 1;
    }

    /// Rule 12: a closing brace at file level has nothing to close and is ignored. Rule 9: the text since the
    /// last comma is dropped.
    fn close_block(&mut self, at: usize) {
        if self.open.len() > 1 {
            let depth = self.open.len() - 1;
            if let Some(mut done) = self.open.pop()
                && depth <= MAX_KEPT_DEPTH
            {
                done.block.text = &self.text[done.header_start..=at];
                self.current().parts.push(Part::Block(done.block));
            }
            self.skipping_next_character = self.rules.skip_character_after_close;
        }
        self.piece_start = at + 1;
    }

    fn end_entry(&mut self, at: usize) {
        if self.open.len() > 1
            && self.open[self.open.len() - 1]
                .block
                .splits_entries_at_commas()
        {
            let piece = self.piece(at);
            if self.rules.keep_blank_entries || !trim_script(piece).is_empty() {
                self.current().parts.push(Part::Entry(piece));
            }
            self.piece_start = at + 1;
        }
    }

    /// Closes every block still open at the end of the text, innermost first.
    fn close_unfinished_blocks(&mut self) {
        while self.open.len() > 1 {
            let Some(mut done) = self.open.pop() else {
                return;
            };
            done.block.text = &self.text[done.header_start..];
            if self.open.len() <= MAX_KEPT_DEPTH {
                self.current().parts.push(Part::Block(done.block));
            }
        }
    }

    fn finish(mut self) -> FileBlocks<'t> {
        if self.rules.close_unfinished_blocks {
            self.close_unfinished_blocks();
        }
        if self.open.len() > 1 {
            return FileBlocks::Unterminated {
                open_header: self.open[1].block.header,
            };
        }
        let parts = self.open.pop().map(|b| b.block.parts).unwrap_or_default();
        let blocks = parts
            .into_iter()
            .filter_map(|part| match part {
                Part::Block(block) => Some(block),
                Part::Entry(_) => None,
            })
            .collect();
        FileBlocks::Complete(blocks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete(text: &str) -> Vec<Block<'_>> {
        match read_blocks(text) {
            FileBlocks::Complete(blocks) => blocks,
            other => panic!("expected complete file, got {other:?}"),
        }
    }

    #[test]
    fn module_holds_items_with_comma_ended_entries() {
        let blocks = complete("module M { item A { X = 1, Y = 2 } }");
        assert_eq!(blocks[0].kind(), "module");
        assert_eq!(blocks[0].name(), "M");
        let item = blocks[0].children().next().unwrap();
        assert_eq!((item.kind(), item.name()), ("item", "A"));
        assert_eq!(item.entries().collect::<Vec<_>>(), vec![" X = 1"]);
        assert_eq!(item.text, "item A { X = 1, Y = 2 }");
    }

    #[test]
    fn comma_at_module_level_spoils_the_next_header() {
        let blocks = complete("module M { item A { }, item B { } item C { } }");
        let headers: Vec<_> = blocks[0].children().map(|b| b.header).collect();
        assert_eq!(headers, vec!["item A", ", item B", "item C"]);
    }

    #[test]
    fn header_after_entry_comma_inside_item_is_a_nested_block() {
        let blocks = complete("module M { item A { W = 1, component Fluid { C = 2, } T = 3, } }");
        let item = blocks[0].children().next().unwrap();
        assert_eq!(item.entries().collect::<Vec<_>>(), vec![" W = 1", " T = 3"]);
        assert!(
            matches!(&item.parts[1], Part::Block(b) if b.kind() == "component" && b.name() == "Fluid")
        );
    }

    #[test]
    fn newline_between_kind_and_name_is_not_a_kind_match() {
        let blocks = complete("module M { item\nA { } }");
        assert_ne!(blocks[0].children().next().unwrap().kind(), "item");
    }

    #[test]
    fn stray_close_at_file_level_is_ignored() {
        let blocks = complete("module A { } } module B { }");
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[1].name(), "B");
    }

    #[test]
    fn unclosed_block_reports_the_outermost_open_header() {
        let result = read_blocks("module M { item A { W = 1, }");
        assert_eq!(
            result,
            FileBlocks::Unterminated {
                open_header: "module M"
            }
        );
    }

    #[test]
    fn generic_rules_skip_the_character_after_a_nested_close() {
        // vehicles G2: `}, mass = 9,` loses its comma, so the next entry reads as `, mass = 9`.
        let block =
            read_generic_block("vehicle V { area A { x = 1, }, mass = 9, seats = 3, }").unwrap();
        let entries: Vec<_> = block.entries().collect();
        assert_eq!(entries, vec![", mass = 9", " seats = 3"]);
        // `}}` leaves the inner block open: what follows joins it, with the unread brace in its text.
        let block =
            read_generic_block("vehicle V { part P { area A { x = 1, }} mass = 9, }").unwrap();
        let part = block.children().next().unwrap();
        assert_eq!(part.entries().collect::<Vec<_>>(), vec!["} mass = 9"]);
        assert_eq!(block.entries().count(), 0);
    }

    #[test]
    fn generic_rules_keep_blank_entries_and_close_unfinished_blocks() {
        let block = read_generic_block("vehicle V { a = 1,, b = 2,   , c = 3, ").unwrap();
        let entries: Vec<_> = block.entries().collect();
        assert_eq!(entries, vec![" a = 1", "", " b = 2", "   ", " c = 3"]);
    }

    #[test]
    fn generic_rules_return_none_for_text_without_a_block() {
        assert!(read_generic_block("just text").is_none());
        assert!(read_generic_block("").is_none());
    }

    #[test]
    fn deep_nesting_does_not_overflow_the_stack() {
        let text = "{".repeat(200_000) + &"}".repeat(200_000);
        assert!(matches!(read_blocks(&text), FileBlocks::Complete(_)));
    }
}
