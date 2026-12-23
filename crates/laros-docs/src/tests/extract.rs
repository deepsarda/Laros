//! Extraction: which fences are examples, and the message fences they pair with.

use crate::*;

/// `titles` as an example's headings.
fn headings(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|title| String::from(*title)).collect()
}

#[test]
fn extracts_complete_examples_and_paired_messages() {
    let md = "\
# Overview

## Examples

```
<!-- routes/shop/page.lr, an excerpt -->
page Shop() {
  string bad = 'single' <!-- syntax error: single quotes -->
  number x = wrong      <!-- error: unknown name -->
  number unused = 1     <!-- warning: unused -->
}
```

```
error: strings use double quotes
```
";

    let extracted = extract_from_markdown(md, &[]).expect("valid markdown");
    assert_eq!(
        extracted,
        ExtractionResult {
            examples: vec![DocExample {
                start_line: DocLine(5),
                end_line: DocLine(12),
                headings: headings(&["Overview", "Examples"]),
                code: String::from(concat!(
                    "<!-- routes/shop/page.lr, an excerpt -->\n",
                    "page Shop() {\n",
                    "  string bad = 'single' <!-- syntax error: single quotes -->\n",
                    "  number x = wrong      <!-- error: unknown name -->\n",
                    "  number unused = 1     <!-- warning: unused -->\n",
                    "}"
                )),
                expected_messages: Some(String::from("error: strings use double quotes")),
                is_excerpt: true,
            }],
            tagged_fences: 0,
            paired_message_fences: 1,
            standalone_message_fences: 0,
            skipped_non_laros: 0,
            skipped_empty: 0,
            unused_non_laros: vec![],
        }
    );
}

#[test]
fn barriers_prevent_false_message_attachment() {
    // Test every barrier independently:
    // 1. Start of document (no prior example)
    // 2. Intervening prose line
    // 3. Intervening ### subheading
    // 4. Intervening tagged fence
    // 5. Intervening non-Laros fence
    // 6. Second message fence after an already-paired message fence
    let md = "\
```
error: isolated at root
```

```
number a = 1
```

Prose between example and message must block attachment.

```
warning: blocked by prose
```

```
number b = 2
```

### Subheading blocks attachment

```
error[H002]: blocked by h3
```

```
number c = 3
```

```rust
fn barrier() {}
```

```
warning[V003]: blocked by tagged fence
```

```
number d = 4
```

```
ANALYSIS: never fails
```

```
error at test \"x\": blocked by non-laros fence
```

```
number e = 5
```

```
error: attached to e
```

```
warning: second message must stay standalone
```
";

    let extracted = extract_from_markdown(
        md,
        &[NonLarosEntry {
            first_line: "ANALYSIS: never fails",
        }],
    )
    .expect("valid markdown");
    assert_eq!(extracted.tagged_fences, 1);
    assert_eq!(extracted.skipped_non_laros, 1);
    assert_eq!(extracted.unused_non_laros, Vec::<&str>::new());
    assert_eq!(extracted.paired_message_fences, 1);
    assert_eq!(extracted.standalone_message_fences, 6);
    assert_eq!(extracted.examples.len(), 5);
    let sections: Vec<String> = extracted.examples.iter().map(DocExample::section).collect();
    let under_h3 = "Subheading blocks attachment";
    assert_eq!(sections, ["(root)", "(root)", under_h3, under_h3, under_h3]);
    assert_eq!(extracted.examples[0].expected_messages, None);
    assert_eq!(extracted.examples[1].expected_messages, None);
    assert_eq!(extracted.examples[2].expected_messages, None);
    assert_eq!(extracted.examples[3].expected_messages, None);
    assert_eq!(
        extracted.examples[4].expected_messages.as_deref(),
        Some("error: attached to e")
    );
}

/// A list of two untagged fences that aren't Laros, the second matching no fence below.
const LISTED: &[NonLarosEntry] = &[
    NonLarosEntry {
        first_line: "npx laros dev",
    },
    NonLarosEntry {
        first_line: "GET /",
    },
];

#[test]
fn classifies_empty_listed_and_all_message_fence_forms_and_reports_an_unused_listed_one() {
    let md = concat!(
        "```\n\n```\n\n",
        "```\nnpx laros dev\n```\n\n",
        "```\nwarning: lone warning\n```\n\n",
        "```\nerror[V006]: coded error\n```\n\n",
        "```\nwarning[V003]: coded warning\n```\n\n",
        "```\nerror at: colon variant\n```\n",
    );
    let extracted = extract_from_markdown(md, LISTED).expect("valid markdown");
    assert_eq!(
        extracted,
        ExtractionResult {
            examples: vec![],
            tagged_fences: 0,
            paired_message_fences: 0,
            standalone_message_fences: 4,
            skipped_non_laros: 1,
            skipped_empty: 1,
            unused_non_laros: vec!["GET /"],
        }
    );
}

/// The list names a fence by its whole first line, so a Laros example that only begins like a
/// listed fence is checked.
#[test]
fn a_fence_that_only_starts_like_a_listed_one_is_an_example() {
    let md = concat!(
        "```\nnpx laros dev --port 3000\n```\n",
        "```\nGET /todos\n```\n",
        "```\nnpx laros\n```\n",
        "```\nnpx laros dev <!-- not the line alone -->\n```\n",
        // Blank lines above the line, spaces around it and lines below it don't count.
        "```\n\n  npx laros dev  \nready in 40 ms\n```\n",
    );
    let example = |line: usize, code: &str| DocExample {
        start_line: DocLine(line),
        end_line: DocLine(line + 2),
        headings: vec![],
        code: String::from(code),
        expected_messages: None,
        is_excerpt: false,
    };
    assert_eq!(
        extract_from_markdown(md, LISTED),
        Ok(ExtractionResult {
            examples: vec![
                example(1, "npx laros dev --port 3000"),
                example(4, "GET /todos"),
                example(7, "npx laros"),
                example(10, "npx laros dev <!-- not the line alone -->"),
            ],
            tagged_fences: 0,
            paired_message_fences: 0,
            standalone_message_fences: 0,
            skipped_non_laros: 1,
            skipped_empty: 0,
            unused_non_laros: vec!["GET /"],
        })
    );
}

/// What a fence whose text is `content`, right after an example, is read as.
#[derive(Debug, PartialEq, Eq)]
enum ReadAs {
    /// The messages of the example before it.
    Messages,
    /// An example of its own.
    Example,
    /// A fence in another language.
    Tagged,
}

fn after_an_example(tag: &str, content: &str) -> ReadAs {
    let md = format!("```\nnumber x = 1\n```\n\n```{tag}\n{content}\n```\n");
    let extracted = extract_from_markdown(&md, &[]).expect("valid markdown");
    let first = &extracted.examples[0];
    match (
        first.expected_messages.as_deref(),
        extracted.examples.get(1),
        extracted.tagged_fences,
    ) {
        (Some(messages), None, 0) => {
            assert_eq!(messages, content);
            ReadAs::Messages
        }
        (None, Some(second), 0) => {
            assert_eq!(second.code, content);
            ReadAs::Example
        }
        (None, None, 1) => ReadAs::Tagged,
        other => panic!("{content}: {other:?}"),
    }
}

/// "An untagged fence whose first line starts with `error:`, `warning:` or `error at` is a fence of
/// messages", and a real message "starts `error[CODE]:` or `warning[CODE]:`" (Language
/// specification → How to read this specification → Marks and examples).
#[test]
fn a_fence_whose_first_line_starts_as_a_message_does_holds_messages() {
    for content in [
        "error: strings use double quotes.",
        "error:",
        "warning: `total` is never read.",
        "warning:",
        "error at test \"adds\": 2 isn't 3",
        "error at\ttests/adds.test.lr",
        "error at: colon variant",
        "error[S006]: strings use double quotes.",
        "error[S006]:",
        "warning[V003]: `total` is never read.",
        "  error: indented",
        "\nerror: after a blank line",
        "error: the first\nnumber x = 1",
    ] {
        assert_eq!(after_an_example("", content), ReadAs::Messages, "{content}");
        assert_eq!(
            after_an_example("text", content),
            ReadAs::Messages,
            "{content}"
        );
        // In a fence of another language it's that language's.
        assert_eq!(after_an_example("sh", content), ReadAs::Tagged, "{content}");
    }
}

/// Read as messages, an example would leave the check with nothing to say so.
#[test]
fn a_fence_whose_first_line_only_resembles_a_message_is_an_example() {
    for content in [
        "error = null",
        "error.message",
        "error",
        "errors: 3",
        "warnings: Strict",
        "error attribute = 1",
        "error[0] = 1",
        "error[first.id]: 1",
        "error[]: 1",
        "errors[S006]: 1",
        "Error: 1",
        "myerror: 1",
        "number x = 1\nerror: not its first line",
        "<!-- error: a mark --> number x = 1",
    ] {
        assert_eq!(after_an_example("", content), ReadAs::Example, "{content}");
        assert_eq!(
            after_an_example("text", content),
            ReadAs::Tagged,
            "{content}"
        );
    }
}

#[test]
fn an_untagged_fence_in_another_language_is_a_laros_example_unless_listed() {
    // No guessing from the text: a grammar written untagged is checked as Laros (and fails),
    // so the honest fix is its tag, which skips it.
    let md = concat!(
        "```\nType = BaseType [ \"?\" ] .\n```\n\n",
        "```ebnf\nType = BaseType [ \"?\" ] .\n```\n",
    );
    let extracted = extract_from_markdown(md, &[]).expect("valid markdown");
    assert_eq!(
        extracted,
        ExtractionResult {
            examples: vec![DocExample {
                start_line: DocLine(1),
                end_line: DocLine(3),
                headings: vec![],
                code: String::from("Type = BaseType [ \"?\" ] ."),
                expected_messages: None,
                is_excerpt: false,
            }],
            tagged_fences: 1,
            paired_message_fences: 0,
            standalone_message_fences: 0,
            skipped_non_laros: 0,
            skipped_empty: 0,
            unused_non_laros: vec![],
        }
    );
}

#[test]
fn handles_crlf_nested_longer_fences_and_tilde_fences() {
    let md = concat!(
        "# Spec\r\n\r\n",
        "````\r\n",
        "match (x) {\r\n",
        "  Done(v) => ...\r\n",
        "}\r\n",
        "```\r\n",
        "````\r\n\r\n",
        "~~~\r\n",
        "number t = 1\r\n",
        "~~~\r\n",
    );
    let extracted = extract_from_markdown(md, &[]).expect("valid markdown");
    assert_eq!(
        extracted,
        ExtractionResult {
            examples: vec![
                DocExample {
                    start_line: DocLine(3),
                    end_line: DocLine(8),
                    headings: headings(&["Spec"]),
                    code: String::from("match (x) {\n  Done(v) => ...\n}\n```"),
                    expected_messages: None,
                    is_excerpt: false,
                },
                DocExample {
                    start_line: DocLine(10),
                    end_line: DocLine(12),
                    headings: headings(&["Spec"]),
                    code: String::from("number t = 1"),
                    expected_messages: None,
                    is_excerpt: false,
                },
            ],
            tagged_fences: 0,
            paired_message_fences: 0,
            standalone_message_fences: 0,
            skipped_non_laros: 0,
            skipped_empty: 0,
            unused_non_laros: vec![],
        }
    );
}

#[test]
fn rejects_unclosed_code_fence_with_exact_line_number() {
    let md = "# Broken\n\n```\nnumber x = 1\n";
    let err = extract_from_markdown(md, &[]).expect_err("must reject unclosed fence");
    assert_eq!(err, "unclosed code fence starting at line 3");
}
