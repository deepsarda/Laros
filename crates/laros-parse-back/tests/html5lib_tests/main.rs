//! The trees that a browser builds, by html5lib-tests, the suite that browsers and parsers share (Compiler → The
//! parse-back check → The compiler's own suites, point 1). Each case goes through the check's own parser, so what the
//! check does with the parser's answers is tested, and not only html5ever.
//!
//! `exceptions.txt` lists the cases that fail, and why. It only gets shorter: the test also fails at a case on it that
//! passes.

mod cases;

use std::collections::BTreeSet;
use std::path::Path;

use laros_parse_back::html::{Context, parse};

use crate::cases::{Case, Line, all_cases, printed};

#[test]
fn the_parser_builds_the_tree_of_each_case_but_those_on_the_list() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/html5lib_tests");
    let cases = all_cases(&folder.join("suite"));
    // As many as the version of the suite has that `SOURCE.md` names.
    assert_eq!(cases.len(), 1_792);
    // The check parses as a browser does that runs scripts.
    let cases: Vec<Case> = cases
        .into_iter()
        .filter(|case| !case.is_without_scripts)
        .collect();
    assert_eq!(cases.len(), 1_765);

    let exceptions = include_str!("exceptions.txt");
    let exceptions = exceptions.lines().filter(|line| !line.starts_with('#'));
    let mut left: BTreeSet<&str> = exceptions
        .map(|line| line.split_whitespace().next().expect("a case"))
        .collect();
    let mut wrong = String::new();
    for case in &cases {
        let context = case.context();
        let tree = parse(&case.text, context, |_, _| {});
        let tree = printed(&tree, context == Context::Document);
        if tree != case.tree && !left.remove(case.name.as_str()) {
            wrong += &format!(
                "{}: {:?}\n  in {context:?} is\n{}  and not\n{}",
                case.name,
                case.text,
                shown(&tree),
                shown(&case.tree)
            );
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
    assert!(
        left.is_empty(),
        "these pass, so they come off the list: {left:#?}"
    );
}

fn shown(tree: &[Line]) -> String {
    let lines = tree.iter();
    let lines =
        lines.map(|(depth, node)| format!("    {:indent$}{node}\n", "", indent = depth * 2));
    lines.collect()
}
