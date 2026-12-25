//! Every code example of `docs/design.md`, cut off at sampled points, parses into a tree that
//! holds its text byte for byte, with no zero-width node but the root and an empty element's
//! `CONTENT` (an element with nothing between its tags), and with each error's range inside the
//! text, on character boundaries. A prefix is the input a person is typing, so it exercises
//! the recovery paths the examples' forms reach.
//!
//! **What is parsed.** Every fenced block of the spec, whatever its language tag: the
//! invariants hold for any text, and the blocks in other languages are text a person might
//! paste. A block inside a list item is dedented by its fence's indentation. Each prefix is
//! parsed as a file and as a body's statements.
//!
//! **How the prefixes are sampled**, so the test runs in a few seconds: for each block, the
//! whole block, the empty prefix, the prefix ending at each line break, and up to 32 more cut
//! points at character boundaries, chosen by a xorshift seeded with the block's index, so every
//! run cuts at the same points. The blocks are shared out among threads, and what each finds is
//! merged in block order, so the report is the same on every run.

use std::collections::BTreeMap;
use std::path::Path;
use std::thread;

use laros_base::FilePath;
use laros_diagnostics::Anchor;
use laros_docs::{BlockEvent, DocLine, read_design_doc, scan_blocks};
use laros_syntax::{Parse, SyntaxKind, parse_body_snippet, parse_file};
use laros_test_support::threads_to_start;

/// One fenced block: the spec line its text starts on, and its text.
struct Block {
    line: DocLine,
    text: String,
}

fn spec_blocks() -> Vec<Block> {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let spec = read_design_doc(&workspace_root).expect("the document is read");
    scan_blocks(&spec)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter_map(|event| match event {
            BlockEvent::CodeFence {
                start_line,
                content,
                ..
            } => Some(Block {
                line: DocLine(start_line + 1),
                text: content + "\n",
            }),
            BlockEvent::Heading { .. } | BlockEvent::ProseLine { .. } => None,
        })
        .collect()
}

/// The cut points of block `index` (see the module docs), sorted and distinct.
fn cut_points(index: usize, text: &str) -> Vec<usize> {
    let mut cuts = vec![0, text.len()];
    cuts.extend(text.match_indices('\n').map(|(at, _)| at));
    let boundaries: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
    let mut state =
        (u64::try_from(index).expect("fits") + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for _ in 0..32.min(boundaries.len()) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let pick =
            usize::try_from(state % u64::try_from(boundaries.len()).expect("fits")).expect("fits");
        cuts.push(boundaries[pick]);
    }
    cuts.sort_unstable();
    cuts.dedup();
    cuts
}

/// One broken invariant: what broke, and where.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Violation {
    what: String,
    block: usize,
    cut: usize,
    detail: String,
}

fn check(
    entry: &str,
    (index, block): (usize, &Block),
    prefix: &str,
    parse: &Parse,
) -> Vec<Violation> {
    let mut found = Vec::new();
    let mut add = |what: String, detail: String| {
        found.push(Violation {
            what: format!("{entry}: {what}"),
            block: index,
            cut: prefix.len(),
            detail: format!(
                "{} cut at {}: {prefix:?}; {detail}",
                block.line,
                prefix.len()
            ),
        });
    };
    let root = parse.syntax();
    if root.text() != prefix {
        add(
            String::from("the tree's text isn't the input"),
            String::new(),
        );
    }
    let len = u32::try_from(prefix.len()).expect("fits");
    if u32::from(root.text_range().start()) != 0 || u32::from(root.text_range().end()) != len {
        add(
            String::from("the root doesn't span the input"),
            String::new(),
        );
    }
    for node in root.descendants().skip(1) {
        if node.text_range().is_empty() && node.kind() != SyntaxKind::CONTENT {
            let at = u32::from(node.text_range().start());
            add(format!("zero-width {:?}", node.kind()), format!("at {at}"));
        }
    }
    // The parser reports an error where it wraps what it can't use in an error node (Compiler → 10. The
    // front end → The parser → Recovery, rule 1).
    let silent = root
        .descendants()
        .find(|node| node.kind() == SyntaxKind::ERROR);
    if parse.errors().is_empty()
        && let Some(node) = silent
    {
        add(
            String::from("an error node and no error"),
            format!("{:?}", node.text_range()),
        );
    }
    for error in parse.errors() {
        let Anchor::Syntax { range, .. } = &error.anchor else {
            add(
                format!("{:?} has no syntax anchor", error.code()),
                String::new(),
            );
            continue;
        };
        let (start, end) = (usize::from(range.start()), usize::from(range.end()));
        let inside = start <= end && end <= prefix.len();
        if !inside || !prefix.is_char_boundary(start) || !prefix.is_char_boundary(end) {
            add(
                format!("{:?} out of bounds", error.code()),
                format!("at {start}..{end}"),
            );
        }
    }
    found
}

/// Every violation in the blocks whose index is `first`, `first + step`, and so on.
fn check_blocks(blocks: &[Block], first: usize, step: usize) -> (usize, Vec<Violation>) {
    let file = FilePath::new("lib/example.lr").unwrap();
    let mut prefixes = 0;
    let mut found = Vec::new();
    for (index, block) in blocks.iter().enumerate().skip(first).step_by(step) {
        for cut in cut_points(index, &block.text) {
            let prefix = &block.text[..cut];
            prefixes += 1;
            found.extend(check(
                "file",
                (index, block),
                prefix,
                &parse_file(&file, prefix),
            ));
            found.extend(check(
                "body",
                (index, block),
                prefix,
                &parse_body_snippet(&file, prefix),
            ));
        }
    }
    (prefixes, found)
}

#[test]
fn every_sampled_prefix_of_every_spec_example_keeps_its_text_and_has_no_zero_width_node() {
    let blocks = spec_blocks();
    assert!(blocks.len() > 1_000, "found only {} blocks", blocks.len());
    let threads = threads_to_start(thread::available_parallelism().map_or(4, usize::from));
    let (prefixes, mut found) = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|first| {
                let blocks = &blocks;
                scope.spawn(move || check_blocks(blocks, first, threads))
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().expect("a worker panicked"))
            .fold((0, Vec::new()), |(n, mut all), (more, found)| {
                all.extend(found);
                (n + more, all)
            })
    });
    assert!(prefixes > 40_000, "sampled only {prefixes} prefixes");
    found.sort();
    let mut report: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    for violation in &found {
        report
            .entry(&violation.what)
            .and_modify(|(count, _)| *count += 1)
            .or_insert((1, &violation.detail));
    }
    let report: String = report
        .iter()
        .map(|(what, (count, first))| format!("{what} ({count} times), first: {first}\n"))
        .collect();
    assert!(found.is_empty(), "{report}");
}
