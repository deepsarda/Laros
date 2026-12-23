//! Which heading paths are followed, and which titles of them are reported. The paths stand in
//! string literals here, which the check of this workspace reads as code, not as citations.

use super::super::sections::Sections;
use super::{Findings, scan_file};

const DOC: &str = "\
# Compiler
## 10. The front end
### The lexers
#### Eight modes
**Rule 2 of the list.** Words.
- **A closing quote:** more words.
1. **Lone `@`** and more.
| **Mode** | Which lexer |
### Name resolution
## 11. Diagnostics: what they say
### Anchors
## 19. Tools
### 19.1 The formatter
### 19.10 The benchmark
# API reference
## Anchors
## 4. Forms *(later)*
### Uploads
# Runtime
## modes
";

/// What's found in `text`, a file at `rel_path`.
fn scanned(rel_path: &str, text: &str) -> Findings {
    scan_file(rel_path, text, &Sections::read(DOC).expect("a document"))
}

/// Asserts that every path of `comment` leads to a section, `titles` titles in all.
fn assert_followed(comment: &str, titles: usize) {
    assert_eq!(
        scanned("crates/a/src/lib.rs", &format!("// {comment}\n")),
        Findings {
            lines: vec![],
            stale: vec![],
            titles,
        },
        "{comment}"
    );
}

/// Asserts that the one title of `comment` that leads nowhere is `title`, under `under`, after
/// `titles` that lead somewhere.
fn assert_stale(comment: &str, titles: usize, title: &str, under: &str) {
    assert_eq!(
        scanned("crates/a/src/lib.rs", &format!("\n/// {comment}\n")),
        Findings {
            lines: vec![],
            stale: vec![format!(
                "crates/a/src/lib.rs:2: no section \"{title}\" under \"{under}\""
            )],
            titles,
        },
        "{comment}"
    );
}

#[test]
fn a_title_may_be_whole_without_its_number_by_its_number_or_cut_at_its_colon() {
    for (comment, titles) in [
        ("Compiler → 10. The front end → The lexers → Eight modes", 3),
        ("Compiler → The front end → Name resolution, rule 3.", 2),
        ("Compiler -> 10 -> The lexers", 2),
        ("Compiler → 11. Diagnostics: what they say → Anchors", 2),
        ("(Compiler → Diagnostics → Anchors: its example)", 2),
        ("Compiler → 19.1", 1),
        ("Compiler → 19.10", 1),
        ("API reference → Forms → Uploads", 2),
        ("`Compiler` → **The front end** → *not read*", 1),
    ] {
        if comment.contains("*not read*") {
            assert_stale(comment, titles, "*not read*", "The front end");
        } else {
            assert_followed(comment, titles);
        }
    }
}

/// A section between may be left out: the title stands somewhere under the one before it.
#[test]
fn a_path_may_skip_the_sections_between() {
    assert_followed("Compiler → Eight modes", 1);
    assert_followed("Compiler → Anchors", 1);
    assert_followed("The front end → Eight modes → Mode", 2);
}

#[test]
fn a_title_the_document_doesnt_hold_is_stale_and_named_with_the_one_before_it() {
    assert_stale("Compiler → The graph, case 6", 0, "The graph", "Compiler");
    assert_stale(
        "Compiler → The front end → The lexers → Seven modes).",
        2,
        "Seven modes",
        "The lexers",
    );
    // A section elsewhere, above this title's or below it, isn't one under it.
    assert_stale("Compiler → Uploads", 0, "Uploads", "Compiler");
    assert_stale(
        "Compiler → The lexers → Name resolution",
        1,
        "Name resolution",
        "The lexers",
    );
    assert_stale("Runtime → Eight modes", 0, "Eight modes", "Runtime");
    assert_stale(
        "API reference → Name resolution",
        0,
        "Name resolution",
        "API reference",
    );
    // A number or a word that a title only starts with.
    assert_stale("Compiler → 19.2", 0, "19.2", "Compiler");
    assert_stale("Compiler → 1", 0, "1", "Compiler");
    assert_stale("Compiler → Name", 0, "Name", "Compiler");
    assert_stale("Compiler → The lexerss", 0, "The lexerss", "Compiler");
}

/// After a title that leads nowhere the rest of its path has nothing to be under, so one renamed
/// section is one report.
#[test]
fn the_titles_after_a_stale_one_arent_reported() {
    assert_stale(
        "Compiler → The back end → The printers → Six modes",
        0,
        "The back end",
        "Compiler",
    );
}

#[test]
fn every_stale_title_of_a_file_is_reported_by_its_line_in_order() {
    let text = concat!(
        "//! Compiler → The back end\n",
        "fn f() {}\n",
        "\n",
        "/// Runtime → One; Compiler → Two (Compiler → The lexers).\n",
        "fn g() {}\n",
    );
    assert_eq!(
        scanned("crates/a/src/lib.rs", text),
        Findings {
            lines: vec![],
            stale: vec![
                String::from(
                    "crates/a/src/lib.rs:1: no section \"The back end\" under \"Compiler\""
                ),
                String::from("crates/a/src/lib.rs:4: no section \"One\" under \"Runtime\""),
                String::from("crates/a/src/lib.rs:4: no section \"Two\" under \"Compiler\""),
            ],
            titles: 1,
        }
    );
}

/// A title is reported at the line it starts on, wherever the comment wraps its path.
#[test]
fn a_path_wrapped_over_lines_is_followed_and_its_stale_title_is_reported_at_its_own_line() {
    let followed = concat!(
        "/// Compiler → 10. The\n",
        "/// front end →\n",
        "/// The lexers → Eight\n",
        "/// modes, rule 2.\n",
    );
    assert_eq!(
        scanned("crates/a/src/lib.rs", followed),
        Findings {
            lines: vec![],
            stale: vec![],
            titles: 3,
        }
    );
    let stale = concat!(
        "/// Compiler → 10. The\n",
        "/// front end →\n",
        "/// The lexers → Seven\n",
        "/// modes, rule 2.\n",
    );
    assert_eq!(
        scanned("crates/a/src/lib.rs", stale),
        Findings {
            lines: vec![],
            stale: vec![String::from(
                "crates/a/src/lib.rs:3: no section \"Seven modes\" under \"The lexers\""
            )],
            titles: 2,
        }
    );
    // No path runs from one comment into the next.
    let apart = "/// Compiler →\n\n/// Seven modes\nfn f() {}\n";
    assert_eq!(
        scanned("crates/a/src/lib.rs", apart),
        Findings {
            lines: vec![],
            stale: vec![String::from(
                "crates/a/src/lib.rs:1: no section \"\" under \"Compiler\""
            )],
            titles: 0,
        }
    );
}

/// The document names its smaller parts by a paragraph, an item or a row that starts in bold.
#[test]
fn a_part_named_in_bold_is_a_section_under_its_heading() {
    assert_followed("The front end → Rule 2 of the list", 1);
    assert_followed("The front end → A closing quote, twice", 1);
    assert_followed("The front end → Eight modes → Lone @", 2);
    assert_followed("Compiler → Eight modes → Mode", 2);
    // It isn't under the next heading, and no path starts with one.
    assert_stale("Runtime → Mode", 0, "Mode", "Runtime");
    assert_followed("Mode → anything", 0);
}

/// Only a heading's title right before an arrow starts a path.
#[test]
fn an_arrow_with_no_title_before_it_cites_nothing() {
    for comment in [
        "`a → b`, and `a -> b`",
        "fn f() -> bool",
        "→ Compiler",
        "The old Compilers → The graph",
        "Decompiler → The graph",
        "MetaCompiler → The graph",
        "Compiler, → The graph",
        "from modes → The graph",
        "10 → The graph",
        "<!-- Compiler --> The graph",
        "Compiler and The front end",
    ] {
        assert_followed(comment, 0);
    }
}

/// Code holds arrows of its own, and only a comment or a Markdown file is words for a reader.
#[test]
fn paths_are_followed_in_comments_and_markdown_and_not_in_code() {
    let path = "Compiler → The graph";
    let stale = |file: &str| Findings {
        lines: vec![],
        stale: vec![format!(
            "{file}:1: no section \"The graph\" under \"Compiler\""
        )],
        titles: 0,
    };
    for (file, line) in [
        ("crates/a/src/lib.rs", format!("//! {path}")),
        ("crates/a/src/lib.rs", format!("    // {path}")),
        ("crates/a/Cargo.toml", format!("# {path}")),
        ("AGENTS.md", format!("- See {path}.")),
    ] {
        assert_eq!(scanned(file, &format!("{line}\n")), stale(file), "{line}");
    }
    for line in [
        format!("let s = \"{path}\";"),
        format!("#[doc = \"{path}\"]"),
        format!("f(); // {path}"),
    ] {
        assert_eq!(
            scanned("crates/a/src/lib.rs", &format!("{line}\n")),
            Findings::default(),
            "{line}"
        );
    }
}
