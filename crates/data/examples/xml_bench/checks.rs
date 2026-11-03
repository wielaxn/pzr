//! Equality, robustness and hand-made cases for the four readers.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::Command;

use pz_data::xml::Element;

use crate::adapters::{READERS, Reader};

/// A cheap deterministic generator for the mutation tests.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// Line ends and attribute white space as the XML standard folds them, which the in-house reader keeps as written.
fn fold_white_space(element: &Element) -> Element {
    let text = element.text.replace("\r\n", "\n").replace('\r', "\n");
    let fold_value = |v: &str| v.replace("\r\n", " ").replace(['\r', '\n', '\t'], " ");
    Element {
        tag: element.tag.clone(),
        attributes: element
            .attributes
            .iter()
            .map(|(k, v)| (k.clone(), fold_value(v)))
            .collect(),
        children: element.children.iter().map(fold_white_space).collect(),
        text,
    }
}

pub fn equality(engine: &[(String, String)], others: &[(String, String)]) {
    for (label, files) in [
        ("engine files (AnimSets, actiongroups)", engine),
        ("all other media XML", others),
    ] {
        println!("\n{label}: {} files", files.len());
        for (name, read) in READERS.iter().skip(1) {
            compare(name, *read, files);
        }
    }
}

fn compare(name: &str, read: Reader, files: &[(String, String)]) {
    let (mut same, mut same_folded, mut differ, mut both_err) = (0, 0, 0, 0);
    let (mut only_inhouse_ok, mut only_other_ok) = (Vec::new(), Vec::new());
    let mut shown = 0;
    for (path, text) in files {
        let (a, b) = (read_in_house(text), read(text));
        match (a, b) {
            (Ok(a), Ok(b)) if a == b => same += 1,
            (Ok(a), Ok(b)) if fold_white_space(&a) == b => same_folded += 1,
            (Ok(a), Ok(b)) => {
                differ += 1;
                if shown < 3 {
                    shown += 1;
                    println!(
                        "    DIFF {path}: {}",
                        first_difference(&fold_white_space(&a), &b)
                    );
                }
            }
            (Err(_), Err(_)) => both_err += 1,
            (Ok(_), Err(e)) => only_inhouse_ok.push((path.clone(), e)),
            (Err(e), Ok(_)) => only_other_ok.push((path.clone(), e)),
        }
    }
    println!(
        "  {name:<10} identical {same}, identical after line-end/attribute white-space folding {same_folded}, different {differ}, both reject {both_err}, only in-house accepts {}, only {name} accepts {}",
        only_inhouse_ok.len(),
        only_other_ok.len()
    );
    for (path, why) in only_inhouse_ok.iter().chain(&only_other_ok).take(4) {
        println!("    accept/reject mismatch {path}: {why}");
    }
}

fn read_in_house(text: &str) -> Result<Element, String> {
    crate::adapters::in_house(text)
}

fn first_difference(a: &Element, b: &Element) -> String {
    if a.tag != b.tag {
        return format!("tag {:?} vs {:?}", a.tag, b.tag);
    }
    if a.attributes != b.attributes {
        return format!(
            "attributes of <{}> {:?} vs {:?}",
            a.tag, a.attributes, b.attributes
        );
    }
    if a.text != b.text {
        return format!("text of <{}> {:?} vs {:?}", a.tag, a.text, b.text);
    }
    if a.children.len() != b.children.len() {
        return format!(
            "child count of <{}> {} vs {}",
            a.tag,
            a.children.len(),
            b.children.len()
        );
    }
    a.children
        .iter()
        .zip(&b.children)
        .map(|(x, y)| first_difference(x, y))
        .find(|d| !d.is_empty())
        .unwrap_or_default()
}

/// Panics are counted, not printed.
fn guarded(read: Reader, text: &str) -> Option<Result<Element, String>> {
    catch_unwind(AssertUnwindSafe(|| read(text))).ok()
}

pub fn fuzz(files: &[(String, String)]) {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    // Small files, spread over the set.
    let small: Vec<&(String, String)> = files
        .iter()
        .filter(|(_, t)| t.len() < 3000)
        .step_by(files.len() / 40)
        .collect();
    println!(
        "truncation: every cut point of {} files; mutation and garbage on all files",
        small.len()
    );
    for (name, read) in READERS {
        let (mut cuts, mut panics, mut accepted_early) = (0, 0, 0);
        for (_, text) in &small {
            let end = text.trim_end().len();
            for cut in (0..end).filter(|c| text.is_char_boundary(*c)) {
                cuts += 1;
                match guarded(read, &text[..cut]) {
                    None => panics += 1,
                    Some(Ok(_)) => accepted_early += 1,
                    Some(Err(_)) => {}
                }
            }
        }
        let (mut mutants, mut mutant_panics, mut garbage_panics) = (0, 0, 0);
        for _ in 0..30_000 {
            let (_, text) = &files[rng.below(files.len())];
            let mut bytes = text.as_bytes().to_vec();
            if bytes.is_empty() {
                continue;
            }
            for _ in 0..1 + rng.below(4) {
                let at = rng.below(bytes.len());
                match rng.below(3) {
                    0 => bytes[at] = rng.next() as u8,
                    1 => bytes.insert(at, b"<>/=\"'&;!?-[] "[rng.below(14)]),
                    _ => {
                        bytes.remove(at);
                    }
                }
            }
            mutants += 1;
            mutant_panics += usize::from(guarded(read, &String::from_utf8_lossy(&bytes)).is_none());
        }
        for _ in 0..5_000 {
            let len = rng.below(200);
            let alphabet: Vec<char> = "<>/=\"'&;!?-[]x \n\u{e2}".chars().collect();
            let junk: String = (0..len)
                .map(|_| alphabet[rng.below(alphabet.len())])
                .collect();
            garbage_panics += usize::from(guarded(read, &junk).is_none());
        }
        println!(
            "  {name:<10} cuts {cuts}, panics {panics}, truncated documents wrongly accepted {accepted_early}; mutants {mutants}, panics {mutant_panics}; garbage 5000, panics {garbage_panics}"
        );
    }
}

/// Hand-made inputs where the readers may differ.
pub fn cases() {
    std::panic::set_hook(Box::new(|_| {}));
    let cases: [(&str, &str); 22] = [
        (
            "entities in text and attribute",
            "<a x='&lt;1&amp;&#65;&#x42;'>t &quot;&apos;&gt;</a>",
        ),
        ("unknown entity", "<a>&nbsp;x</a>"),
        ("lone ampersand", "<a>fish & chips</a>"),
        ("bad char ref", "<a>&#0;&#xD800;&#99999999;</a>"),
        (
            "cdata and comment in text",
            "<a>x<![CDATA[<y>]]>z<!-- c -->w</a>",
        ),
        ("cdata end in text", "<a>x]]>y</a>"),
        ("double dash in comment", "<a><!-- a -- b --></a>"),
        ("bom", "\u{feff}<a/>"),
        (
            "crlf in text and attribute",
            "<a x='1\r\n2\t3'>l1\r\nl2</a>",
        ),
        (
            "doctype with internal subset",
            "<!DOCTYPE a [<!ENTITY e \"v\">]><a>&e;</a>",
        ),
        ("doctype simple", "<!DOCTYPE a><a/>"),
        ("namespace prefix", "<n:a xmlns:n='u' n:k='v'><n:b/></n:a>"),
        ("duplicate attribute", "<a k='1' k='2'/>"),
        ("unquoted attribute", "<a k=1/>"),
        ("lt in attribute value", "<a k='<'/>"),
        ("mismatched tags", "<a><b></a></b>"),
        ("two roots", "<a/><b/>"),
        ("text before root", "x<a/>"),
        ("junk after root", "<a/>junk"),
        ("invalid name chars", "<a$ 1='x'/>"),
        ("unclosed comment before root end", "<a><!-- x</a>"),
        ("empty and whitespace", "  "),
    ];
    print!("{:<34}", "case");
    for (name, _) in READERS {
        print!(" | {name:<28}");
    }
    println!();
    for (label, text) in cases {
        print!("{label:<34}");
        for (_, read) in READERS {
            let shown = match guarded(read, text) {
                None => "PANIC".to_owned(),
                Some(Err(_)) => "error".to_owned(),
                Some(Ok(e)) => summary(&e),
            };
            print!(" | {shown:<28}");
        }
        println!();
    }
}

fn summary(e: &Element) -> String {
    let mut s = format!("<{}", e.tag);
    for (k, v) in &e.attributes {
        s.push_str(&format!(" {k}={v:?}"));
    }
    s.push_str(&format!("> {:?} +{}", e.text, e.children.len()));
    s.chars().take(28).collect()
}

/// Deep nesting runs in a child process, because a stack overflow aborts the process instead of panicking.
pub fn deep_children() {
    let exe = std::env::current_exe().expect("current exe");
    for (name, _) in READERS {
        print!("  {name:<10}");
        for depth in [1_000, 10_000, 100_000, 1_000_000] {
            let status = Command::new(&exe)
                .args(["x", "deep-child", name, &depth.to_string()])
                .output();
            let verdict = match status {
                Ok(out) if out.status.success() => {
                    String::from_utf8_lossy(&out.stdout).trim().to_owned()
                }
                Ok(out) => {
                    use std::os::unix::process::ExitStatusExt;
                    format!("CRASH (signal {:?})", out.status.signal())
                }
                Err(e) => e.to_string(),
            };
            print!("  depth {depth}: {verdict:<22}");
        }
        println!();
    }
}

pub fn deep_child(reader: &str, depth: usize) {
    let text = format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
    let read = READERS
        .iter()
        .find(|(n, _)| *n == reader)
        .map(|(_, r)| *r)
        .expect("known reader");
    println!(
        "{}",
        if read(&text).is_ok() {
            "ok"
        } else {
            "error (no crash)"
        }
    );
}

/// Inputs that could make a reader slow: many ampersands before one semicolon, and very many siblings.
pub fn slow_inputs() {
    let ampersands = format!("<a>{};</a>", "&".repeat(200_000));
    let siblings = format!("<a>{}</a>", "<b x='1'/>".repeat(200_000));
    for (name, read) in READERS {
        let timed = |text: &str| {
            let start = std::time::Instant::now();
            let _ = std::hint::black_box(read(text));
            start.elapsed().as_secs_f64() * 1e3
        };
        println!(
            "  {name:<10} 200k ampersands then one semicolon {:8.1} ms; 200k sibling elements {:8.1} ms",
            timed(&ampersands),
            timed(&siblings)
        );
    }
}
