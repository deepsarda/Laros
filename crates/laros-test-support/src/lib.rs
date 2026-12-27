//! Shared testing primitives enforcing Laros's high-rigor testing standards.
//!
//! Every lexer/parser/CST test must verify:
//! 1. Lossless byte-for-byte round-trip (`reconstructed == input`).
//! 2. Valid UTF-8 char boundaries and in-bounds byte spans on all nodes/diagnostics.
//! 3. Contiguous token+trivia coverage summing to `input.len()`.
//! 4. Complete tree structure + complete diagnostic list (never single-node checks).
//!
//! [`fuzz`] checks properties like these on generated and mutated inputs. [`programs`] has wrong programs
//! as text files, each with the errors it must give.

pub mod fuzz;
mod processors;
pub mod programs;

use std::fs;
use std::path::{Path, PathBuf};

pub use processors::threads_to_start;

/// Every file below `folder`, in the order of their names: its path from there, with `/` between the
/// folders, and where it is. A folder that isn't there has none.
#[must_use]
pub fn files_below(folder: &Path) -> Vec<(String, PathBuf)> {
    let entries = fs::read_dir(folder).into_iter().flatten();
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| Some(e.ok()?.path())).collect();
    entries.sort();
    let mut files = Vec::new();
    for entry in entries {
        let name = entry
            .file_name()
            .expect("an entry's name")
            .to_string_lossy();
        if entry.is_dir() {
            let below = files_below(&entry).into_iter();
            files.extend(below.map(|(path, file)| (format!("{name}/{path}"), file)));
        } else {
            files.push((name.into_owned(), entry));
        }
    }
    files
}

/// Asserts that a reconstructed lossless tree string matches the original source
/// text byte for byte, pinpointing the exact byte offset, line:column, and
/// localized context on failure.
pub fn assert_lossless_round_trip(input: &str, reconstructed: &str) {
    if input == reconstructed {
        return;
    }

    let first_diff = input
        .bytes()
        .zip(reconstructed.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| input.len().min(reconstructed.len()));

    let (line, col) = byte_offset_to_line_col(input, first_diff);
    let expected_window = localized_window(input, first_diff);
    let actual_window = localized_window(reconstructed, first_diff);

    panic!(
        "lossless round-trip invariant violated at byte offset {first_diff} (line {line}, col {col})\n\
         expected len: {} bytes\n\
         actual len:   {} bytes\n\
         expected around diff: {expected_window:?}\n\
         actual around diff:   {actual_window:?}",
        input.len(),
        reconstructed.len()
    );
}

/// Asserts that a byte span `[start, end)` lies within `input` and falls on valid
/// UTF-8 character boundaries on both ends.
pub fn assert_span_in_bounds(input: &str, start: usize, end: usize) {
    assert!(
        start <= end,
        "inverted span {start}..{end} for input of {} bytes",
        input.len()
    );
    assert!(
        end <= input.len(),
        "span {start}..{end} exceeds input length of {} bytes",
        input.len()
    );
    assert!(
        input.is_char_boundary(start),
        "span start {start} is not a UTF-8 char boundary in input of {} bytes",
        input.len()
    );
    assert!(
        input.is_char_boundary(end),
        "span end {end} is not a UTF-8 char boundary in input of {} bytes",
        input.len()
    );
}

/// Asserts that a sequence of token/trivia byte lengths covers `input` contiguously
/// with zero gaps, zero overlap, and valid UTF-8 character boundaries between pieces.
pub fn assert_contiguous_coverage(input: &str, piece_lengths: impl IntoIterator<Item = usize>) {
    let mut offset = 0usize;
    for (idx, len) in piece_lengths.into_iter().enumerate() {
        let next = offset
            .checked_add(len)
            .unwrap_or_else(|| panic!("token length overflow at piece #{idx}"));
        assert!(
            next <= input.len(),
            "piece #{idx} ({offset}..{next}) exceeds input length of {} bytes",
            input.len()
        );
        assert!(
            input.is_char_boundary(next),
            "piece #{idx} ends at byte {next}, which is not a UTF-8 char boundary"
        );
        offset = next;
    }
    assert_eq!(
        offset,
        input.len(),
        "token/trivia coverage ended at byte {offset}, expected full input length {}",
        input.len()
    );
}

/// Computes a deterministic, collision-free snapshot name from a fixture path
/// relative to `root` (e.g., `fixtures/expr/add.lr` -> `expr__add`).
///
/// Using only `file_stem()` silently collides when subdirectories contain files
/// with the same stem.
#[must_use]
pub fn snapshot_name_from_fixture(root: &Path, fixture_path: &Path) -> String {
    let rel = fixture_path.strip_prefix(root).unwrap_or(fixture_path);
    let without_ext = rel.with_extension("");
    let parts: Vec<String> = without_ext
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let joined = parts.join("__");
    assert!(
        !joined.is_empty(),
        "fixture path `{}` yielded an empty snapshot name",
        fixture_path.display()
    );
    joined
}

/// Formats a canonical test snapshot combining source (with lossless metadata for
/// byte length, BOM, CRLF, and trailing EOF newline), full output (e.g., complete
/// CST or HIR dump), and exact diagnostics.
///
/// Distinct inputs like `""` vs `"\n"` or `"a"` vs `"a\n"` vs `"a\r\n"` always
/// produce distinct snapshot representations, and so do a carriage return or a byte-order mark
/// and the text of its marker.
#[must_use]
pub fn format_compiler_snapshot<S: AsRef<str>>(
    source: &str,
    tree_dump: &str,
    diagnostics: &[S],
) -> String {
    let mut out = String::new();
    let eof_tag = if source.ends_with('\n') {
        "trailing-lf"
    } else {
        "no-trailing-lf"
    };
    out.push_str(&format!(
        "=== SOURCE ({} bytes, {eof_tag}) ===\n",
        source.len()
    ));
    let visible_source = make_invisible_source_chars_visible(source);
    out.push_str(&visible_source);
    if !visible_source.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("=== OUTPUT ===\n");
    out.push_str(tree_dump);
    if !tree_dump.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("=== DIAGNOSTICS ===\n");
    if diagnostics.is_empty() {
        out.push_str("(none)\n");
    } else {
        for diag in diagnostics {
            let text = diag.as_ref();
            out.push_str(text);
            if !text.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    out
}

/// The source as a snapshot shows it. A carriage return prints as `<CR>` and a byte-order mark,
/// wherever it stands, as `<BOM>`, since neither shows otherwise. A source that holds either of
/// them, or the text `<CR>` or `<BOM>` itself, is shown marked: each of its `<` that a reader
/// could take for a marker's start (one right before another `<`, a carriage return, a
/// byte-order mark, `CR>` or `BOM>`) is doubled. Any other source is shown as it is.
///
/// So a shown source holds the text `<CR>` or `<BOM>` exactly when it's marked, and each shown
/// source reads back as one source: read from the left, `<<` is a `<`, `<CR>` a carriage return,
/// `<BOM>` a byte-order mark, and every other character itself.
fn make_invisible_source_chars_visible(source: &str) -> String {
    let marked = source.contains(['\r', '\u{feff}'])
        || source.contains(CR_MARKER)
        || source.contains(BOM_MARKER);
    if !marked {
        return source.to_owned();
    }
    let mut out = String::with_capacity(source.len() + 8);
    for (at, ch) in source.char_indices() {
        match ch {
            '\r' => out.push_str(CR_MARKER),
            '\u{feff}' => out.push_str(BOM_MARKER),
            '<' => {
                let rest = &source[at + 1..];
                let reads_as_a_marker = rest.starts_with(['<', '\r', '\u{feff}'])
                    || rest.starts_with(&CR_MARKER[1..])
                    || rest.starts_with(&BOM_MARKER[1..]);
                out.push_str(if reads_as_a_marker { "<<" } else { "<" });
            }
            _ => out.push(ch),
        }
    }
    out
}

const CR_MARKER: &str = "<CR>";
const BOM_MARKER: &str = "<BOM>";

fn byte_offset_to_line_col(text: &str, byte_offset: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (idx, ch) in text.char_indices() {
        if idx + ch.len_utf8() > byte_offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

fn localized_window(text: &str, byte_offset: usize) -> &str {
    const RADIUS: usize = 32;
    let clamped = byte_offset.min(text.len());
    let mut start = clamped.saturating_sub(RADIUS);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (clamped + RADIUS).min(text.len());
    while end < text.len() && !text.is_char_boundary(end) {
        end += 1;
    }
    &text[start..end]
}

#[cfg(test)]
mod tests {
    use std::panic;

    use super::*;

    fn panic_message(f: impl FnOnce() + panic::UnwindSafe) -> String {
        let payload = panic::catch_unwind(f).expect_err("expected panic");
        if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else if let Some(s) = payload.downcast_ref::<&str>() {
            (*s).to_owned()
        } else {
            String::from("<non-string panic>")
        }
    }

    #[test]
    fn lossless_round_trip_passes_on_identical_text_and_empty() {
        assert_lossless_round_trip("", "");
        assert_lossless_round_trip(
            "page Shop() {\n  <h1>Shop</h1>\n}\n",
            "page Shop() {\n  <h1>Shop</h1>\n}\n",
        );
        assert_lossless_round_trip("\u{feff}a\r\nb", "\u{feff}a\r\nb");
    }

    #[test]
    fn lossless_round_trip_reports_exact_offset_lengths_and_direction() {
        let mismatch = panic_message(|| assert_lossless_round_trip("hello world", "hello!world"));
        assert!(
            mismatch.contains("byte offset 5 (line 1, col 6)"),
            "{mismatch}"
        );
        assert!(mismatch.contains("expected len: 11 bytes"), "{mismatch}");
        assert!(mismatch.contains("actual len:   11 bytes"), "{mismatch}");
        assert!(
            mismatch.contains("expected around diff: \"hello world\""),
            "{mismatch}"
        );
        assert!(
            mismatch.contains("actual around diff:   \"hello!world\""),
            "{mismatch}"
        );

        // Truncated actual (`input.len() > reconstructed.len()`).
        let truncated = panic_message(|| assert_lossless_round_trip("abcd", "abc"));
        assert!(
            truncated.contains("byte offset 3 (line 1, col 4)"),
            "{truncated}"
        );
        assert!(truncated.contains("expected len: 4 bytes"), "{truncated}");
        assert!(truncated.contains("actual len:   3 bytes"), "{truncated}");

        // Extra bytes in actual (`input.len() < reconstructed.len()`).
        let extended = panic_message(|| assert_lossless_round_trip("abc", "abcd"));
        assert!(
            extended.contains("byte offset 3 (line 1, col 4)"),
            "{extended}"
        );
        assert!(extended.contains("expected len: 3 bytes"), "{extended}");
        assert!(extended.contains("actual len:   4 bytes"), "{extended}");

        // Empty vs non-empty both directions.
        let empty_vs_a = panic_message(|| assert_lossless_round_trip("", "a"));
        assert!(
            empty_vs_a.contains("byte offset 0 (line 1, col 1)"),
            "{empty_vs_a}"
        );
        let a_vs_empty = panic_message(|| assert_lossless_round_trip("a", ""));
        assert!(
            a_vs_empty.contains("byte offset 0 (line 1, col 1)"),
            "{a_vs_empty}"
        );

        // Multi-byte UTF-8 byte offset (not char index) + BOM/CRLF sensitivity.
        let utf8 = panic_message(|| assert_lossless_round_trip("😀a", "😀b"));
        assert!(utf8.contains("byte offset 4 (line 1, col 2)"), "{utf8}");
        let mid_char = panic_message(|| assert_lossless_round_trip("—", "…"));
        assert!(
            mid_char.contains("byte offset 2 (line 1, col 1)"),
            "{mid_char}"
        );
        let crlf = panic_message(|| assert_lossless_round_trip("a\r\nb", "a\nb"));
        assert!(crlf.contains("byte offset 1 (line 1, col 2)"), "{crlf}");
        let bom = panic_message(|| assert_lossless_round_trip("\u{feff}a", "a"));
        assert!(bom.contains("byte offset 0 (line 1, col 1)"), "{bom}");
    }

    #[test]
    fn span_bounds_checks_range_and_utf8_boundaries() {
        assert_span_in_bounds("héllo", 0, 0);
        assert_span_in_bounds("héllo", 0, 6);
        assert_span_in_bounds("héllo", 1, 3); // "é" is bytes 1..3

        let inverted = panic_message(|| assert_span_in_bounds("abc", 2, 1));
        assert!(inverted.contains("inverted span 2..1"), "{inverted}");
        let oob = panic_message(|| assert_span_in_bounds("abc", 0, 4));
        assert!(oob.contains("exceeds input length of 3 bytes"), "{oob}");
        let bad_start = panic_message(|| assert_span_in_bounds("hé", 2, 3));
        assert!(
            bad_start.contains("span start 2 is not a UTF-8 char boundary"),
            "{bad_start}"
        );
        let bad_end = panic_message(|| assert_span_in_bounds("hé", 1, 2));
        assert!(
            bad_end.contains("span end 2 is not a UTF-8 char boundary"),
            "{bad_end}"
        );
    }

    #[test]
    fn contiguous_coverage_checks_full_input_and_utf8_boundaries() {
        assert_contiguous_coverage("hé!", [1, 2, 1]);
        assert_contiguous_coverage("", []);

        let short = panic_message(|| assert_contiguous_coverage("abc", [1, 1]));
        assert!(
            short.contains("ended at byte 2, expected full input length 3"),
            "{short}"
        );
        let long = panic_message(|| assert_contiguous_coverage("abc", [2, 2]));
        assert!(long.contains("exceeds input length of 3 bytes"), "{long}");
        let split_utf8 = panic_message(|| assert_contiguous_coverage("é", [1, 1]));
        assert!(
            split_utf8.contains("not a UTF-8 char boundary"),
            "{split_utf8}"
        );
    }

    #[test]
    fn snapshot_name_prevents_subdirectory_collisions() {
        let root = Path::new("tests/fixtures");
        let a = snapshot_name_from_fixture(root, Path::new("tests/fixtures/expr/add.lr"));
        let b = snapshot_name_from_fixture(root, Path::new("tests/fixtures/stmt/add.lr"));
        let top = snapshot_name_from_fixture(root, Path::new("tests/fixtures/hello.txt"));

        assert_eq!(a, "expr__add");
        assert_eq!(b, "stmt__add");
        assert_ne!(a, b);
        assert_eq!(top, "hello");
    }

    /// Reads a shown source back, as the doc of [`make_invisible_source_chars_visible`] says a
    /// reader does.
    fn read_back(shown: &str) -> String {
        if !shown.contains(CR_MARKER) && !shown.contains(BOM_MARKER) {
            return shown.to_owned();
        }
        let mut out = String::new();
        let mut rest = shown;
        while let Some(ch) = rest.chars().next() {
            let (read, len) = if rest.starts_with("<<") {
                ('<', 2)
            } else if rest.starts_with(CR_MARKER) {
                ('\r', CR_MARKER.len())
            } else if rest.starts_with(BOM_MARKER) {
                ('\u{feff}', BOM_MARKER.len())
            } else {
                (ch, ch.len_utf8())
            };
            out.push(read);
            rest = &rest[len..];
        }
        out
    }

    #[test]
    fn a_marker_written_as_text_never_reads_as_the_character_it_marks() {
        let cases = [
            // Shown as they are: no carriage return, no byte-order mark, no marker's text.
            ("a << b", "a << b"),
            ("<p>a</p>", "<p>a</p>"),
            ("<CRx>", "<CRx>"),
            // Marked: each character, and each `<` a marker could start with doubled.
            ("a\r\nb", "a<CR>\nb"),
            ("\u{feff}a", "<BOM>a"),
            ("a\u{feff}b", "a<BOM>b"),
            ("x = \"<CR>\"", "x = \"<<CR>\""),
            ("<!-- <BOM> -->", "<!-- <<BOM> -->"),
            ("<\r", "<<<CR>"),
            ("<\u{feff}", "<<<BOM>"),
            ("<<CR>", "<<<<CR>"),
            ("a << b\r", "a <<< b<CR>"),
            ("<p>a\rb</p>", "<p>a<CR>b</p>"),
        ];
        for (source, shown) in cases {
            assert_eq!(
                make_invisible_source_chars_visible(source),
                shown,
                "{source:?}"
            );
            assert_eq!(read_back(shown), source, "{shown:?}");
        }
        // A carriage return and the text of its marker are told apart, as are a byte-order mark
        // and the text of its.
        for (a, b) in [("a\r", "a<CR>"), ("\u{feff}a", "<BOM>a")] {
            assert_ne!(
                format_compiler_snapshot(a, "T", &[] as &[&str]),
                format_compiler_snapshot(b, "T", &[] as &[&str]),
            );
        }
    }

    #[test]
    fn formats_snapshot_preserving_eof_crlf_bom_and_multiple_diagnostics() {
        let no_lf = format_compiler_snapshot("1 + 2", "BIN_EXPR", &[] as &[&str]);
        let with_lf = format_compiler_snapshot("1 + 2\n", "BIN_EXPR\n", &[] as &[&str]);
        assert_ne!(no_lf, with_lf);
        assert_eq!(
            no_lf,
            "=== SOURCE (5 bytes, no-trailing-lf) ===\n1 + 2\n=== OUTPUT ===\nBIN_EXPR\n=== DIAGNOSTICS ===\n(none)\n"
        );
        assert_eq!(
            with_lf,
            "=== SOURCE (6 bytes, trailing-lf) ===\n1 + 2\n=== OUTPUT ===\nBIN_EXPR\n=== DIAGNOSTICS ===\n(none)\n"
        );

        let empty = format_compiler_snapshot("", "FILE", &[] as &[&str]);
        let lone_lf = format_compiler_snapshot("\n", "FILE", &[] as &[&str]);
        assert_ne!(empty, lone_lf);

        let bom_crlf = format_compiler_snapshot(
            "\u{feff}a === b\r\n",
            "BIN_EXPR",
            &[
                "error[L001] 2..5: use == instead of ===\n",
                "error[L002] 6..7: second diagnostic",
            ],
        );
        assert_eq!(
            bom_crlf,
            "=== SOURCE (12 bytes, trailing-lf) ===\n<BOM>a === b<CR>\n=== OUTPUT ===\nBIN_EXPR\n=== DIAGNOSTICS ===\nerror[L001] 2..5: use == instead of ===\nerror[L002] 6..7: second diagnostic\n"
        );
    }
}
