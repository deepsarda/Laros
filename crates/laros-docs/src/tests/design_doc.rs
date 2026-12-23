//! The real `docs/design.md`: its extraction's invariants. That its examples parse is the
//! `doc_examples` test of `laros-syntax`.

use std::collections::BTreeSet;
use std::path::Path;

use crate::extract::{first_non_empty_line, is_message_fence};
use crate::*;

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
}

fn extracted() -> ExtractionResult {
    design_doc_examples(workspace_root()).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn parses_real_design_document_with_strict_invariants() {
    let extracted = extracted();

    assert!(
        extracted.examples.len() > 500,
        "expected >500 Laros examples in docs/design.md, got {}",
        extracted.examples.len()
    );

    // No message fence, and no shell command or TypeScript excerpt. A fence in another language
    // that isn't tagged or listed is caught by the parse check.
    for ex in &extracted.examples {
        let first = first_non_empty_line(&ex.code).expect("no empty examples");
        assert!(
            !is_message_fence(&ex.code),
            "message fence misclassified at {}: {first}",
            ex.start_line
        );
        assert!(
            !first.starts_with("npx ") && !first.starts_with("// "),
            "non-Laros block misclassified at {}: {first}",
            ex.start_line
        );
    }

    // Verify the very first example in Overview: it opens where the document's first untagged
    // fence does.
    let first = &extracted.examples[0];
    assert_eq!(first.headings, ["Overview", "A first look"]);
    let doc = read_design_doc(workspace_root()).expect("the document is read");
    let first_untagged = doc
        .lines()
        .position(|line| line.trim() == "```")
        .expect("an untagged fence");
    assert_eq!(first.start_line, DocLine(first_untagged + 1));
    assert!(
        first
            .code
            .starts_with("<!-- routes/shop/products.server.lr -->")
    );
    assert_eq!(first.expected_messages, None);
}

#[test]
fn every_entry_of_the_non_laros_list_matches_an_untagged_fence() {
    let unused = extracted().unused_non_laros;
    assert!(
        unused.is_empty(),
        "{} entry(ies) of `NON_LAROS_FENCES` match no untagged fence of docs/design.md; \
         remove them: {unused:?}",
        unused.len()
    );
}

#[test]
fn every_tag_of_the_list_is_a_fences_and_no_fence_has_another() {
    let doc = read_design_doc(workspace_root()).expect("the document is read");
    let tags: BTreeSet<String> = scan_blocks(&doc)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter_map(|event| match event {
            BlockEvent::CodeFence { info, .. } if !info.is_empty() => Some(info),
            BlockEvent::CodeFence { .. }
            | BlockEvent::Heading { .. }
            | BlockEvent::ProseLine { .. } => None,
        })
        .collect();
    assert_eq!(tags.iter().collect::<Vec<_>>(), FENCE_TAGS);
}
