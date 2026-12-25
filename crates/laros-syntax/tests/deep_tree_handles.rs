//! A tree 100,000 levels deep is walked and freed with no overflow, whichever handle to it goes
//! last and on whichever thread the parse goes (Compiler → 10. The front end → The parser →
//! Recovery: "a tree 100,000
//! levels deep that every stage walks with no overflow"). Each case runs on a plain thread with
//! a 1 MiB stack, and the test grows no stack of its own.
//!
//! The deep inputs are the spec's: a long sum, a run of `!`, a lambda returning a lambda, and
//! 100,000 nested parentheses, which nest past the 1,000-level limit: one error at the 1,001st
//! `(`, and one error node from it to its matching `)` (The parser → Recovery, "Nesting stops at
//! 1,000 levels").

use std::ops::Range;
use std::thread;

use laros_base::FilePath;
use laros_diagnostics::{Anchor, Code};
use laros_syntax::{
    Parse, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken, parse_file,
};

const N: usize = 100_000;

/// One deep input, and what its deepest node is.
#[derive(Debug, Clone)]
struct Deep {
    name: &'static str,
    src: String,
    /// How many nodes stand above the deepest one, the root included.
    depth: usize,
    deepest_kind: SyntaxKind,
    deepest_range: Range<usize>,
    /// How many nodes the tree has.
    nodes: usize,
    errors: Vec<(Code, Range<usize>)>,
}

fn deep_inputs() -> Vec<Deep> {
    // `number n = ` and `boolean b = ` are 11 and 12 bytes.
    vec![
        Deep {
            name: "a sum of 100,000 terms",
            src: format!("number n = 1{}\n", " + 1".repeat(N - 1)),
            // SOURCE_FILE, VALUE_DECL, then one BIN_EXPR per `+`.
            depth: 2 + (N - 1),
            deepest_kind: SyntaxKind::LITERAL_EXPR,
            deepest_range: 11..12,
            // The four nodes above and beside the sum, N - 1 sums and N literals.
            nodes: 4 + (N - 1) + N,
            errors: vec![],
        },
        Deep {
            name: "100,000 `!` before a value",
            src: format!("boolean b = {}true\n", "!".repeat(N)),
            depth: 2 + N,
            deepest_kind: SyntaxKind::LITERAL_EXPR,
            deepest_range: 12 + N..12 + N + 4,
            nodes: 4 + N + 1,
            errors: vec![],
        },
        Deep {
            name: "100,000 lambdas each returning the next",
            src: format!("number n = {}1\n", "() => ".repeat(N)),
            depth: 2 + N,
            // The innermost lambda's `()`, as deep as its `1` and before it.
            deepest_kind: SyntaxKind::PARAM_LIST,
            deepest_range: 11 + 6 * (N - 1)..13 + 6 * (N - 1),
            // Each lambda has its parameter list.
            nodes: 4 + 2 * N + 1,
            errors: vec![],
        },
        Deep {
            name: "100,000 nested parentheses",
            src: format!("number n = {}1{}\n", "(".repeat(N), ")".repeat(N)),
            // 1,000 parenthesized expressions, then the error node.
            depth: 2 + 1_000,
            deepest_kind: SyntaxKind::ERROR,
            // From the 1,001st `(` to the `)` that matches it, the 99,000th.
            deepest_range: 11 + 1_000..11 + N + 1 + (N - 1_000),
            nodes: 4 + 1_000 + 1,
            errors: vec![(Code::S019, 11 + 1_000..11 + 1_001)],
        },
    ]
}

/// Runs `f` on a plain thread with a 1 MiB stack.
fn on_small_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .expect("spawn a 1 MiB thread")
        .join()
        .expect("a deep tree overflowed the stack or a check failed")
}

/// Runs `case` on each deep input, each on its own small stack.
fn for_each_deep_input(case: fn(&Deep)) {
    for deep in deep_inputs() {
        on_small_stack(move || case(&deep));
    }
}

fn parse(deep: &Deep) -> Parse {
    let parse = parse_file(&FilePath::new("lib/deep.lr").unwrap(), &deep.src);
    let errors: Vec<(Code, Range<usize>)> = parse
        .errors()
        .iter()
        .map(|e| {
            let Anchor::Syntax { range, .. } = &e.anchor else {
                panic!("a syntax error with no syntax anchor: {e:?}");
            };
            (e.code(), range.start().into()..range.end().into())
        })
        .collect();
    assert_eq!(errors, deep.errors, "{}", deep.name);
    parse
}

/// The deepest node under `root` (the first one in preorder, of those as deep), and how many
/// nodes stand above it, found with a stack of its own.
fn deepest(root: &SyntaxNode) -> (SyntaxNode, usize) {
    let mut best = (root.clone(), 0);
    let mut stack = vec![(root.clone(), 0)];
    while let Some((node, depth)) = stack.pop() {
        if depth > best.1 {
            best = (node.clone(), depth);
        }
        let children: Vec<SyntaxNode> = node.children().collect();
        stack.extend(children.into_iter().rev().map(|child| (child, depth + 1)));
    }
    best
}

fn range(node: &SyntaxNode) -> Range<usize> {
    node.text_range().start().into()..node.text_range().end().into()
}

fn token_range(token: &SyntaxToken) -> Range<usize> {
    token.text_range().start().into()..token.text_range().end().into()
}

fn assert_is_deepest(deep: &Deep, node: &SyntaxNode, depth: usize) {
    assert_eq!(
        (node.kind(), range(node), depth),
        (deep.deepest_kind, deep.deepest_range.clone(), deep.depth),
        "{}",
        deep.name
    );
}

#[test]
fn the_root_outlives_its_parse() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        drop(parse);
        assert_eq!(root.text(), deep.src.as_str(), "{}", deep.name);
        assert_eq!(root.descendants().count(), deep.nodes, "{}", deep.name);
        drop(root);
    });
}

#[test]
fn the_deepest_node_outlives_the_parse_and_the_root() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        let (node, depth) = deepest(&root);
        drop(parse);
        drop(root);
        assert_is_deepest(deep, &node, depth);
        assert_eq!(node.ancestors().count(), depth + 1, "{}", deep.name);
        drop(node);
    });
}

#[test]
fn the_deepest_token_outlives_every_node() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        let (node, _) = deepest(&root);
        let token = node.first_token().expect("the deepest node has a token");
        let expected_start = deep.deepest_range.start;
        drop(node);
        drop(root);
        drop(parse);
        assert_eq!(token_range(&token).start, expected_start, "{}", deep.name);
        assert_eq!(
            token.parent_ancestors().count(),
            deep.depth + 1,
            "{}",
            deep.name
        );
        drop(token);
    });
}

#[test]
fn a_syntax_text_outlives_its_tree() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        let (node, _) = deepest(&root);
        let whole = root.text();
        let deepest_text = node.text();
        drop(node);
        drop(root);
        drop(parse);
        assert_eq!(whole, deep.src.as_str(), "{}", deep.name);
        assert_eq!(
            deepest_text.to_string(),
            deep.src[deep.deepest_range.clone()],
            "{}",
            deep.name
        );
        drop(whole);
        drop(deepest_text);
    });
}

#[test]
fn child_iterators_and_elements_outlive_their_tree() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        let (node, _) = deepest(&root);
        let parent = node.parent().expect("the deepest node has a parent");
        let mut elements = parent.children_with_tokens();
        let mut nodes = root.children();
        let element: SyntaxElement = parent
            .children_with_tokens()
            .last()
            .expect("a parent has children");
        drop(node);
        drop(parent);
        drop(root);
        drop(parse);
        assert!(elements.next().is_some(), "{}", deep.name);
        assert_eq!(
            nodes.next().map(|decl| decl.kind()),
            Some(SyntaxKind::VALUE_DECL),
            "{}",
            deep.name
        );
        drop(nodes);
        drop(elements);
        assert!(element.text_range().end() <= deep.src.len().try_into().unwrap());
        drop(element);
    });
}

#[test]
fn the_parse_dropped_on_another_thread_while_a_node_lives_here() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let (node, depth) = deepest(&parse.syntax());
        let kept = parse.clone();
        on_small_stack(move || drop(parse));
        on_small_stack(move || drop(kept));
        assert_is_deepest(deep, &node, depth);
        drop(node);
    });
}

#[test]
fn a_token_walk_is_the_preorder_of_the_tokens_both_ways() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        let preorder: Vec<SyntaxToken> = root
            .descendants_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .collect();

        let forward: Vec<SyntaxToken> =
            std::iter::successors(root.first_token(), SyntaxToken::next_token).collect();
        assert_eq!(forward, preorder, "{}", deep.name);
        let mut backward: Vec<SyntaxToken> =
            std::iter::successors(root.last_token(), SyntaxToken::prev_token).collect();
        backward.reverse();
        assert_eq!(backward, preorder, "{}", deep.name);

        let text: String = forward.iter().map(SyntaxToken::text).collect();
        assert_eq!(text, deep.src, "{}", deep.name);
        let mut end = 0;
        for token in &forward {
            let at = token_range(token);
            assert_eq!(
                at.start, end,
                "{}: tokens cover the text end to end",
                deep.name
            );
            end = at.end;
        }
        assert_eq!(end, deep.src.len(), "{}", deep.name);
        assert_eq!(root.to_string(), deep.src, "{}", deep.name);
    });
}

#[test]
fn a_pointer_to_the_deepest_node_finds_it_again() {
    for_each_deep_input(|deep| {
        let parse = parse(deep);
        let root = parse.syntax();
        let (node, _) = deepest(&root);
        let ptr = SyntaxNodePtr::new(&node);
        drop(node);
        let found = ptr.to_node(&root);
        let depth = found.ancestors().count() - 1;
        assert_is_deepest(deep, &found, depth);
        // The smallest element covering it is the node, or its only token.
        let covering = match root.covering_element(found.text_range()) {
            SyntaxElement::Node(node) => node,
            SyntaxElement::Token(token) => token.parent().expect("a token has a parent"),
        };
        assert_eq!(covering, found, "{}", deep.name);
    });
}
