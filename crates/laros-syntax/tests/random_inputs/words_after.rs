//! The random well-formed texts hold what a parser most easily gets wrong about a word: each word
//! that goes on with what stands before it, or that starts something new, directly after a value
//! that ends in every way one can. Most of these words are ordinary names where they aren't
//! keywords, so each is counted as a name there too. The counts are of the very texts
//! `well_formed` checks in a normal run.

use std::collections::BTreeMap;
use std::iter::successors;

use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::generate::CONTEXTUAL_WORDS;
use laros_test_support::fuzz::{Rng, seed_of};

use crate::invariants::{file, parse};
use crate::well_formed::{CASES, NAME, well_formed};
use crate::wrong_parts::is_value;

/// How the text before a word ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    /// A value, in none of the ways below.
    Value,
    /// The `?` that passes an error up.
    QuestionMark,
    /// The `}` of a block, a `match`, a record or a map.
    Brace,
    Element,
    /// A lambda whose body is a value.
    Lambda,
    /// A lambda whose body is a block.
    LambdaBlock,
    /// Markup text, or an `@{ }` in it.
    Content,
}

use End::{Brace, Content, Element, Lambda, LambdaBlock, QuestionMark, Value};

const ENDS_OF_A_VALUE: &[End] = &[Value, QuestionMark, Brace, Element, Lambda, LambdaBlock];

/// Each word the spec makes a keyword, and what it may stand directly after. The words of one row
/// start the same kind of thing, and are counted together.
const KEYWORDS: &[(&[&str], &[End])] = &[
    // They go on with what stands before them.
    (&["cleanup"], ENDS_OF_A_VALUE),
    (&["else"], ENDS_OF_A_VALUE),
    (&["key"], ENDS_OF_A_VALUE),
    // An `is` after a lambda is its body's, and none can follow a block.
    (&["is"], &[Value, QuestionMark, Brace, Element]),
    (&["per"], &[Value]),
    (&["@catch"], &[Brace, Element, Content]),
    // They start a statement of a test.
    (&["assert"], ENDS_OF_A_VALUE),
    (&["mock"], ENDS_OF_A_VALUE),
    (&["provide"], ENDS_OF_A_VALUE),
    // They start a declaration, or a timer, in a body.
    (&["mount"], ENDS_OF_A_VALUE),
    (&["effect"], ENDS_OF_A_VALUE),
    (&["ref"], ENDS_OF_A_VALUE),
    (&["derived", "source"], ENDS_OF_A_VALUE),
    (&["local", "url"], ENDS_OF_A_VALUE),
    (&["after", "every", "everyFrame"], ENDS_OF_A_VALUE),
    // They start a declaration of a file.
    (&["component", "layout", "page"], ENDS_OF_A_VALUE),
    (&["store"], ENDS_OF_A_VALUE),
    (
        &["impl", "interface", "newtype", "record", "union"],
        ENDS_OF_A_VALUE,
    ),
    (&["collection", "metric", "tag"], ENDS_OF_A_VALUE),
    (&["test"], ENDS_OF_A_VALUE),
    (&["theme", "tokens"], ENDS_OF_A_VALUE),
];

/// How the text up to `last` ends, in every way it can be seen: a lambda whose body is an element
/// ends as both do.
fn ends_at(last: &SyntaxToken) -> Vec<End> {
    if last.kind() == K::MARKUP_TEXT {
        return vec![Content];
    }
    let end = last.text_range().end();
    let ending = || {
        last.parent_ancestors()
            .take_while(|node| node.text_range().end() == end)
    };
    let mut ends: Vec<End> = ending().filter_map(|node| end_of(&node)).collect();
    // A rate's number is a token of the rate.
    let is_a_value = || last.kind() == K::NUMBER || ending().any(|node| is_value(node.kind()));
    if ends.is_empty() && is_a_value() {
        ends.push(Value);
    }
    ends.sort_unstable();
    ends.dedup();
    ends
}

fn end_of(node: &SyntaxNode) -> Option<End> {
    let kind = node.kind();
    let has_a_block = || node.children().any(|child| child.kind() == K::BLOCK);
    if kind == K::LAMBDA_EXPR {
        return Some(if has_a_block() { LambdaBlock } else { Lambda });
    }
    let kinds: &[(&[K], End)] = &[
        (&[K::TRY_EXPR], QuestionMark),
        (&[K::ELEMENT], Element),
        (
            &[K::BLOCK, K::MATCH_EXPR, K::RECORD_EXPR, K::MAP_EXPR],
            Brace,
        ),
        (&[K::INSERTION_EXPR], Content),
    ];
    let of_kind = kinds.iter().find(|(kinds, _)| kinds.contains(&kind));
    of_kind.map(|(_, end)| *end)
}

/// A place a word stands in: a word of [`KEYWORDS`] as the keyword, or a contextual one as a name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Role {
    Keyword(String),
    Name(String),
}

/// What `token` is, when it's one of the words counted. The parser leaves a contextual word a
/// `NAME` in every role: the node around it tells a name's from a keyword's, which is a child of
/// the declaration, the statement or the clause it belongs to.
fn role_of(token: &SyntaxToken) -> Option<Role> {
    let word = token.text();
    let around = token.parent().map(|node| node.kind());
    let of_names = [K::PATH_EXPR, K::NAME_REF, K::NAME_DEF, K::BIND_PAT];
    if token.kind() == K::NAME && around.is_some_and(|kind| of_names.contains(&kind)) {
        let is_contextual = CONTEXTUAL_WORDS.contains(&word);
        return is_contextual.then(|| Role::Name(word.to_owned()));
    }
    let is_counted = KEYWORDS.iter().any(|(words, _)| words.contains(&word))
        && around != Some(K::TAG_ATTRIBUTE)
        && token.kind() != K::MARKUP_TEXT;
    is_counted.then(|| Role::Keyword(word.to_owned()))
}

/// How often each word stands directly after each kind of end, in the texts of a normal run.
type Counts = BTreeMap<(Role, End), usize>;

/// Counts each word of the tree of `root`.
fn count_words(root: &SyntaxNode, counts: &mut Counts) {
    let mut last: Option<SyntaxToken> = None;
    for element in root.descendants_with_tokens() {
        let Some(token) = element.into_token() else {
            continue;
        };
        // A `;` between two statements on one line stands for the line break between them.
        if token.kind().is_trivia() || token.kind() == K::SEMI {
            continue;
        }
        if let (Some(role), Some(last)) = (role_of(&token), &last) {
            for end in ends_at(last) {
                *counts.entry((role.clone(), end)).or_default() += 1;
            }
        }
        last = Some(token);
    }
}

/// The fewest times a pair may be in the texts of a normal run. One is enough to notice a parser
/// that always gets it wrong; the rest is for one that does so only sometimes, and for the next
/// change to the generator.
const ENOUGH: usize = 3;

#[test]
fn each_word_stands_after_every_kind_of_end_often_enough() {
    let mut counts = Counts::new();
    let mut shapes: BTreeMap<String, usize> = BTreeMap::new();
    for case in 0..CASES {
        for (entry, text) in &well_formed(&mut Rng::for_case(seed_of(NAME), case)).files {
            let root = parse(entry, &file(), text).syntax();
            count_words(&root, &mut counts);
            count_shapes(&root, &mut shapes);
        }
    }
    let count = |role: Role, end: End| counts.get(&(role, end)).copied().unwrap_or(0);
    let mut table = Vec::new();
    for (words, ends) in KEYWORDS {
        for end in *ends {
            let of_word = |word: &&str| count(Role::Keyword((*word).to_owned()), *end);
            let total: usize = words.iter().map(of_word).sum();
            table.push((
                format!("the keyword {} after {end:?}", words.join("/")),
                total,
            ));
        }
    }
    for word in CONTEXTUAL_WORDS {
        let of_end = |end: &End| count(Role::Name((*word).to_owned()), *end);
        let total: usize = ENDS_OF_A_VALUE.iter().map(of_end).sum();
        table.push((format!("the name `{word}` after a value"), total));
    }
    for end in ENDS_OF_A_VALUE {
        let of_word = |word: &&str| count(Role::Name((*word).to_owned()), *end);
        let total: usize = CONTEXTUAL_WORDS.iter().map(of_word).sum();
        table.push((format!("a contextual word as a name after {end:?}"), total));
    }
    for shape in SHAPES {
        table.push((shape.to_owned(), shapes.get(shape).copied().unwrap_or(0)));
    }
    let rows: Vec<String> = table
        .iter()
        .map(|(what, count)| format!("{count:>6}  {what}"))
        .collect();
    println!("{}", rows.join("\n"));
    let rare: Vec<&(String, usize)> = table.iter().filter(|row| row.1 < ENOUGH).collect();
    assert!(rare.is_empty(), "rarer than {ENOUGH} in a run: {rare:#?}");
}

const CLEANUP: &str = "a `mount`'s value ends in `?`, and its `cleanup` holds an element";
const CHAINED: &str = "a setup statement that calls what a call gives";
const SHAPES: [&str; 5] = [
    CLEANUP,
    CHAINED,
    "a `match` statement directly above `mock`",
    "a `match` statement directly above `assert`",
    "a `match` statement directly above `provide`",
];

/// Counts the shapes that broke once, of [`SHAPES`].
fn count_shapes(root: &SyntaxNode, shapes: &mut BTreeMap<String, usize>) {
    for node in root.descendants() {
        let child = |kind| node.children().find(|child| child.kind() == kind);
        if node.kind() == K::MOUNT_DECL
            && child(K::TRY_EXPR).is_some()
            && let Some(cleanup) = child(K::CLEANUP_CLAUSE)
            && cleanup.children().any(|block| {
                block
                    .children()
                    .any(|statement| statement.descendants().any(|at| at.kind() == K::ELEMENT))
            })
        {
            *shapes.entry(CLEANUP.to_owned()).or_default() += 1;
        }
        let calls = |node: &SyntaxNode| node.children().find(|child| child.kind() == K::CALL_EXPR);
        if node.kind() == K::SETUP_STMT
            && let Some(call) = calls(&node)
            && successors(call.first_child(), SyntaxNode::first_child)
                .any(|called| called.kind() == K::CALL_EXPR)
        {
            *shapes.entry(CHAINED.to_owned()).or_default() += 1;
        }
        let is_a_match = node.kind() == K::MATCH_EXPR
            || node.kind() == K::EXPR_STMT && child(K::MATCH_EXPR).is_some();
        let next = node.next_sibling().and_then(|next| next.first_token());
        if is_a_match && let Some(next) = next {
            let shape = format!("a `match` statement directly above `{}`", next.text());
            *shapes.entry(shape).or_default() += 1;
        }
    }
}
