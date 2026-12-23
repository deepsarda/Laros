//! Each way to cite a line of the document by its number, and what only looks like one. The texts
//! are put together at run time, so this file holds no citation of its own for the check to find.

use super::citations;

/// `text` with `DOC` as the document's name, `N` as a number of three digits, and `~` as nothing.
fn written(text: &str) -> String {
    text.replace("DOC", "design.md")
        .replace('N', "120")
        .replace('~', "")
}

/// Asserts of each text, in a comment, in code, and as a paragraph of a Markdown file, whether its
/// line is reported as a citation.
fn assert_citations(texts: &[&str], cited: bool) {
    for text in texts.iter().map(|text| written(text)) {
        for (path, line) in [
            ("crates/a/src/lib.rs", format!("// {text}")),
            ("crates/a/src/lib.rs", format!("let s = \"{text}\";")),
            ("README.md", text.clone()),
        ] {
            let reported = if cited {
                vec![format!("{path}:2: {line}")]
            } else {
                vec![]
            };
            assert_eq!(citations(path, &format!("\n{line}\n")), reported, "{line}");
        }
    }
}

#[test]
fn a_line_after_the_documents_name_is_a_citation_in_each_form() {
    assert_citations(
        &[
            "docs/DOC:N",
            "DOC:7",
            "docs/DOC, line N",
            "docs/DOC line 7",
            "docs/DOC (lines 12 to 14)",
            "docs/DOC lines 12-14",
            "docs/DOC, Line N",
            "docs/DOC L~N",
            "docs/DOC#L~N",
            "docs/DOC#L7",
            "`docs/DOC` at line N",
            "`docs/DOC`, around line N",
            "docs/DOC: on line N",
            "[the spec](docs/DOC#L~N-L~N)",
        ],
        true,
    );
}

#[test]
fn a_line_formatted_in_after_the_documents_name_is_a_citation_in_each_form() {
    assert_citations(
        &[
            "docs/DOC:{}",
            "docs/DOC:{line}",
            "docs/DOC, line {}",
            "docs/DOC#L{line}",
            "line {} of docs/DOC",
        ],
        true,
    );
}

#[test]
fn a_line_before_the_documents_name_is_a_citation() {
    assert_citations(
        &[
            "line N of docs/DOC",
            "line 7 of DOC",
            "lines 12 to 14 of `docs/DOC`",
            "lines 12-14 in docs/DOC",
            "line N, from docs/DOC",
        ],
        true,
    );
}

#[test]
fn a_line_before_the_documents_name_is_a_citation_at_the_start_of_a_sentence_too() {
    assert_citations(
        &["Line N of docs/DOC says so.", "Lines 12 to 14 of docs/DOC."],
        true,
    );
}

#[test]
fn a_links_line_alone_is_a_citation_from_three_digits() {
    assert_citations(
        &["L~N", "see L~N.", "#L~N", "L~N-L~130", "L~12345", "(L~N)"],
        true,
    );
    // A shorter one is a name in too much code, and no line starts with a 0, as a code's number
    // does.
    assert_citations(&["L12", "#L7", "L001", "L0120"], false);
}

#[test]
fn a_name_that_holds_an_l_and_digits_is_no_citation() {
    assert_citations(
        &["XL~N", "_L~N", "L~N_MAX", "L~Na", "l~N", "HTML500", "L"],
        false,
    );
}

/// The line is another file's, on a site whose address is written whole.
#[test]
fn a_line_in_the_address_of_another_sites_file_is_no_citation() {
    assert_citations(
        &[
            "https://example.com/spec/lexer.rs#L~N",
            "https://example.com/spec/lexer.rs#L~N-L~130",
            "(http://example.com/a#L~N)",
        ],
        false,
    );
    // Only that word is the address: the one after it stands alone.
    assert_citations(&["https://example.com/spec/lexer.rs L~N"], true);
    // The document's own name in an address is still the document.
    assert_citations(&["https://example.com/docs/DOC#L~N"], true);
}

#[test]
fn a_number_or_the_word_line_beside_the_name_that_names_no_line_of_it_is_no_citation() {
    assert_citations(
        &[
            "docs/DOC, rule 3",
            "docs/DOC, 19.1",
            "docs/DOC and line N of the table",
            "line N of the file that docs/DOC names",
            "line N of the output",
            "the line of docs/DOC",
            "docs/DOC, line by line",
            "outline 3 of docs/DOC",
            "docs/other.md:N",
            "docs/other.md, line N",
        ],
        false,
    );
}

/// A comment wrapped between the name and the number is one passage, reported at the line the
/// citation starts on; code isn't.
#[test]
fn a_citation_wrapped_over_two_lines_is_reported_where_it_starts() {
    let wrapped = written("/// As docs/DOC,\n/// line N, says.\n");
    assert_eq!(
        citations("crates/a/src/lib.rs", &wrapped),
        [written("crates/a/src/lib.rs:1: /// As docs/DOC,")]
    );
    let before = written("# lines 12 to\n# 14 of docs/DOC\n");
    assert_eq!(
        citations("crates/a/Cargo.toml", &before),
        ["crates/a/Cargo.toml:1: # lines 12 to"]
    );
    let apart = written("/// As docs/DOC,\n///\n/// line N, says.\n");
    assert_eq!(
        citations("crates/a/src/lib.rs", &apart),
        Vec::<String>::new()
    );
}
