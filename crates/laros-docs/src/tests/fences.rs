//! "**No example can leave the check unnoticed**: a tag outside the list the program keeps fails
//! it, and so does a line that opens a fence but isn't read as one, like a fence indented too
//! far" (Compiler → 19. The tools built on the compiler → The compiler's own tests → The document,
//! as tests).

use crate::*;

/// The problem reported for line `line`, which holds a fence that isn't read as one.
fn unread(line: usize) -> String {
    format!(
        "line {line} holds a code fence that isn't read as one: a fence stands on a line of its \
         own, indented three spaces at most and outside any block quote, and its closing line \
         holds nothing else"
    )
}

/// The problem reported for the fence that opens at line `line` and never closes.
fn unclosed(line: usize) -> String {
    format!("unclosed code fence starting at line {line}")
}

/// Asserts that `markdown` is refused with exactly `problems`, one per line and in this order, by
/// the scanner and by the extraction that reads through it.
fn assert_refused(markdown: &str, problems: &[String]) {
    let report = problems.join("\n");
    assert_eq!(scan_blocks(markdown), Err(report.clone()), "{markdown}");
    assert_eq!(
        extract_from_markdown(markdown, &[]),
        Err(report),
        "{markdown}"
    );
}

#[test]
fn a_fence_indented_by_a_tab_or_by_four_spaces_is_refused_at_both_of_its_lines() {
    for indent in ["\t", " \t", "    ", "        "] {
        for markers in ["```", "~~~", "`````"] {
            assert_refused(
                &format!("{indent}{markers}\n{indent}number x = 1\n{indent}{markers}\n"),
                &[unread(1), unread(3)],
            );
        }
    }
}

#[test]
fn a_fence_in_a_block_quote_is_refused_at_both_of_its_lines() {
    for quote in [">", "> ", "  > ", "> > ", "> - "] {
        assert_refused(
            &format!("{quote}```\n{quote}number x = 1\n{quote}```\n"),
            &[unread(1), unread(3)],
        );
    }
}

/// The closing line then opens a fence of its own, which nothing closes.
#[test]
fn a_fence_on_a_list_markers_line_is_refused() {
    for marker in ["- ", "* ", "1. ", "- [ ] "] {
        assert_refused(
            &format!("{marker}```\n  number x = 1\n  ```\n"),
            &[unread(1), unclosed(3)],
        );
    }
    // Below the marker it's a fence of its own, read as one.
    assert_eq!(
        scan_blocks("- An example:\n\n  ```\n  number x = 1\n  ```\n"),
        Ok(vec![
            BlockEvent::ProseLine { line: 1 },
            BlockEvent::CodeFence {
                start_line: 3,
                end_line: 5,
                info: String::new(),
                content: String::from("number x = 1"),
            },
        ])
    );
}

#[test]
fn a_fence_after_words_on_its_line_is_refused() {
    assert_refused("Write this: ```\n", &[unread(1)]);
    assert_refused("| a | ~~~ |\n", &[unread(1)]);
}

/// Inline code is closed by as many backticks as opened it, no more and no fewer.
#[test]
fn a_run_of_backticks_that_a_run_of_another_length_follows_is_refused() {
    for line in [
        "```x````",
        "````x```",
        "A lone ` then ```.",
        "```x`` and `y`",
    ] {
        assert_refused(&format!("{line}\n"), &[unread(1)]);
    }
}

/// Read as code, it would run the example on into the prose below, up to the next fence.
#[test]
fn a_closing_line_indented_too_far_or_with_words_after_it_is_refused() {
    for closing in ["    ```", "\t```", "``` done", "```lr", "        `````"] {
        assert_refused(
            &format!("```\nnumber x = 1\n{closing}\n```\n"),
            &[unread(3)],
        );
        assert_refused(
            &format!("```\nnumber x = 1\n{closing}\n"),
            &[unread(3), unclosed(1)],
        );
    }
}

#[test]
fn a_shorter_run_or_the_other_marker_inside_a_fence_is_its_text() {
    let markdown = "````\n```\n    ```\n~~~~\n````\n~~~\n```\n~~~\n";
    assert_eq!(
        scan_blocks(markdown),
        Ok(vec![
            BlockEvent::CodeFence {
                start_line: 1,
                end_line: 5,
                info: String::new(),
                content: String::from("```\n    ```\n~~~~"),
            },
            BlockEvent::CodeFence {
                start_line: 6,
                end_line: 8,
                info: String::new(),
                content: String::from("```"),
            },
        ])
    );
}

#[test]
fn every_problem_of_a_document_is_reported_once_in_line_order() {
    let markdown = concat!(
        "# Guide\n",
        "> ```\n",
        "\n",
        "```\n",
        "number x = 1\n",
        "    ```\n",
        "```\n",
        "\t~~~ and ```\n",
        "```\n",
        "number y = 2\n",
    );
    assert_refused(markdown, &[unread(2), unread(6), unread(8), unclosed(9)]);
}

#[test]
fn a_run_of_markers_in_inline_code_closed_on_its_line_is_prose() {
    for line in [
        "```x```",
        "An inline ```x``` stands in a line.",
        "Two of them, ```x``` and ```y```.",
        "```` ``` ```` opens a fence, and ``` `` ``` doesn't.",
        "`~~~` does too, and `` ~~~~ ``.",
        "~~struck out~~, a lone `, a lone `` and a ~.",
        "> ```x```",
        "\t```x```",
    ] {
        // The fence after it is still read as one.
        let markdown = format!("{line}\n```\nnumber x = 1\n```\n");
        assert_eq!(
            scan_blocks(&markdown),
            Ok(vec![
                BlockEvent::ProseLine { line: 1 },
                BlockEvent::CodeFence {
                    start_line: 2,
                    end_line: 4,
                    info: String::new(),
                    content: String::from("number x = 1"),
                },
            ]),
            "{line}"
        );
    }
}

/// The problem reported for the fence that opens at line `line` under `tag`.
fn unknown(line: usize, tag: &str) -> String {
    format!(
        "line {line} opens a fence tagged `{tag}`, which isn't a tag the document uses (css, ebnf, \
         html, http, js, json, markdown, rust, sh, sql, text, ts): leave a Laros example untagged, \
         or add a new language to `FENCE_TAGS`"
    )
}

#[test]
fn a_fence_under_a_tag_outside_the_list_is_refused_and_each_one_is_reported() {
    let markdown = concat!(
        "```lr\nnumber x = 1\n```\n",
        "```rust\nfn f() {}\n```\n",
        "~~~laros\nnumber y = 2\n~~~\n",
        // A tag is the whole of what follows the markers, in its own letter case.
        "```Rust\nfn f() {}\n```\n",
        "``` ts title\nlet x = 1\n```\n",
        // A fence of messages is untagged or `text`.
        "```error\nerror: strings use double quotes.\n```\n",
    );
    assert_eq!(
        extract_from_markdown(markdown, &[]),
        Err([
            unknown(1, "lr"),
            unknown(7, "laros"),
            unknown(10, "Rust"),
            unknown(13, "ts title"),
            unknown(16, "error"),
        ]
        .join("\n"))
    );
}

#[test]
fn a_fence_under_each_tag_of_the_list_is_skipped_and_counted() {
    let markdown: String = FENCE_TAGS
        .iter()
        .map(|tag| format!("``` {tag} \nnumber x = 1\n```\n"))
        .collect();
    assert_eq!(
        extract_from_markdown(&markdown, &[]),
        Ok(ExtractionResult {
            examples: vec![],
            tagged_fences: 12,
            paired_message_fences: 0,
            standalone_message_fences: 0,
            skipped_non_laros: 0,
            skipped_empty: 0,
            unused_non_laros: vec![],
        })
    );
}
