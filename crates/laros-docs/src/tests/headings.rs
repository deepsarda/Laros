//! The headings an example stands under, and whether they mark its feature *(later)*.

use crate::*;

/// Each example of `markdown`, as its code, its section and whether it's a later feature's.
fn placed(markdown: &str) -> Vec<(String, String, bool)> {
    extract_from_markdown(markdown, &[])
        .expect("valid markdown")
        .examples
        .into_iter()
        .map(|ex| (ex.code.clone(), ex.section(), ex.is_later()))
        .collect()
}

fn expect(rows: &[(&str, &str, bool)]) -> Vec<(String, String, bool)> {
    rows.iter()
        .map(|&(code, section, later)| (code.to_owned(), section.to_owned(), later))
        .collect()
}

#[test]
fn an_example_holds_every_heading_above_it_until_one_of_the_same_or_a_higher_level() {
    let md = "\
```
a
```
# Guide
```
b
```
## Pages
### Lists
#### Keys
```
c
```
### Forms
```
d
```
# Runtime
###### Deep
```
e
```
## Calls
```
f
```
";
    assert_eq!(
        placed(md),
        expect(&[
            ("a", "(root)", false),
            ("b", "Guide", false),
            ("c", "Guide → Pages → Lists → Keys", false),
            ("d", "Guide → Pages → Forms", false),
            // A level left out is no heading, and the next `##` ends the `######`.
            ("e", "Runtime → Deep", false),
            ("f", "Runtime → Calls", false),
        ])
    );
}

#[test]
fn a_later_mark_at_any_level_covers_its_section_and_its_subsections_and_ends_with_it() {
    let md = "\
# Guide
## Fonts *(later)*
```
a
```
### Formats
#### Subsets
```
b
```
## Pages
```
c
```
###### Queues *(later)*
```
d
```
# Runtime *(later)*
## Calls
```
e
```
# Security
```
f
```
";
    assert_eq!(
        placed(md),
        expect(&[
            ("a", "Guide → Fonts *(later)*", true),
            ("b", "Guide → Fonts *(later)* → Formats → Subsets", true),
            ("c", "Guide → Pages", false),
            ("d", "Guide → Pages → Queues *(later)*", true),
            ("e", "Runtime *(later)* → Calls", true),
            ("f", "Security", false),
        ])
    );
}

#[test]
fn only_the_mark_itself_on_a_heading_makes_a_section_a_later_one() {
    // The word in a heading's text, and the mark in the prose or the example, mark nothing.
    let md = "\
# What comes later
```
a
```
# The items (later)
```
b
```
# Fonts
The fonts setting *(later)*.
```
<!-- *(later)* -->
```
";
    assert_eq!(
        placed(md),
        expect(&[
            ("a", "What comes later", false),
            ("b", "The items (later)", false),
            ("<!-- *(later)* -->", "Fonts", false),
        ])
    );
}

#[test]
fn an_examples_line_is_counted_from_the_line_after_its_opening_fence() {
    let extracted = extract_from_markdown("# A\n\n```\none\ntwo\n```\n", &[]).expect("valid");
    let ex = &extracted.examples[0];
    assert_eq!((ex.start_line, ex.end_line), (DocLine(3), DocLine(6)));
    assert_eq!((ex.doc_line(1), ex.doc_line(2)), (DocLine(4), DocLine(5)));
}
