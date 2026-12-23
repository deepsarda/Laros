//! A line break in the middle of a well-formed text does just what the spec says it does
//! ([`crate::line_breaks`]), in both directions. Where it only continues, the text keeps its tree
//! and has no error. Where it ends a statement, no line goes on with the one above without an
//! error: `mount Pro` above `x = 1` is no declaration.

use laros_syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input};

use crate::invariants::{ENTRIES, entry_named, file, parse};
use crate::line_breaks::{Break, are_in_brackets, break_between, joined_line};
use crate::tree_shape::{TreeShape, clean_shape, shape_if_clean};
use crate::well_formed::{well_formed, with_no_quotes};
use crate::wrong_parts::{holds_lines, is_type};

/// Cases per run, sized for a few seconds in a debug build. `LAROS_FUZZ_CASES` overrides it.
const CASES: usize = 300;

/// How many of a text's breaks that end a statement are tried, each alone.
const ENDS_A_TEXT: usize = 6;

/// Whether an entry's text is code where no bracket is around.
fn is_code(entry: &str) -> bool {
    entry != "content"
}

/// Two tokens on one line with nothing but trivia between them, and what a line break there does.
struct Gap {
    before: SyntaxToken,
    after: SyntaxToken,
    does: Break,
}

impl Gap {
    fn at(&self) -> usize {
        self.after.text_range().start().into()
    }

    /// Whether the token before it is a `kind` of a `parent`'s own.
    fn is_after(&self, kind: K, parent: K) -> bool {
        is_own(&self.before, kind, parent)
    }

    /// Whether the token after it is a `kind` of a `parent`'s own.
    fn is_before(&self, kind: K, parent: K) -> bool {
        is_own(&self.after, kind, parent)
    }

    /// Whether the token after it is the name that a `parent` gives.
    fn is_the_name_of_a(&self, parent: K) -> bool {
        let name = self.after.parent();
        name.is_some_and(|it| {
            let around = it.parent().map(|node| node.kind());
            it.kind() == K::NAME_DEF && around == Some(parent)
        })
    }

    /// Whether it's in the parentheses before a body, as an `if`, a `match` and an `after` have
    /// them, and not in the body; or in a call of a function with a timer's name.
    fn is_in_a_header(&self) -> bool {
        let headers = [
            K::CONDITION,
            K::WHILE_STMT,
            K::FOR_STMT,
            K::MARKUP_FOR,
            K::MATCH_EXPR,
            K::MARKUP_MATCH,
            K::TIMER_EXPR,
        ];
        let bodies = [K::BLOCK, K::CONTENT, K::MATCH_ARM, K::INSERTION_EXPR];
        let is_a_timers_name = |node: &SyntaxNode| {
            let name = node.first_token();
            name.is_some_and(|name| ["after", "every", "everyFrame"].contains(&name.text()))
        };
        self.after
            .parent_ancestors()
            .take_while(|node| !bodies.contains(&node.kind()))
            .any(|node| {
                headers.contains(&node.kind())
                    || node.kind() == K::CALL_EXPR && is_a_timers_name(&node)
            })
    }

    /// The innermost node around it whose items stand on lines of their own.
    fn list(&self) -> Option<K> {
        self.after
            .parent_ancestors()
            .map(|node| node.kind())
            .find(|kind| holds_lines(*kind))
    }

    /// Whether a line break there would stand where one between two fields of a record literal can.
    fn is_between_fields(&self) -> bool {
        self.list() == Some(K::RECORD_EXPR) && self.does == Break::Ends
    }

    /// Whether the token after it is in a type that starts a declaration, not in a value or in the
    /// type of an `is`.
    fn is_in_a_declared_type(&self) -> bool {
        let around = self.after.parent().and_then(|list| list.parent());
        around.is_some_and(|it| {
            let user = it.parent().map(|node| node.kind());
            is_type(it.kind()) && user != Some(K::IS_EXPR)
        })
    }

    /// Whether `string`, `number` or `boolean` follows the token after it.
    fn is_above_a_type_word(&self) -> bool {
        let next = self.after.next_token().map(|token| token.kind());
        matches!(next, Some(K::KW_STRING | K::KW_NUMBER | K::KW_BOOLEAN))
    }
}

fn is_own(token: &SyntaxToken, kind: K, parent: K) -> bool {
    let around = token.parent().map(|node| node.kind());
    token.kind() == kind && around == Some(parent)
}

/// Every gap of `root` between two tokens of code.
fn gaps(root: &SyntaxNode, in_code: bool) -> Vec<Gap> {
    let mut gaps = Vec::new();
    let mut last: Option<SyntaxToken> = None;
    let mut broke = false;
    for element in root.descendants_with_tokens() {
        let Some(after) = element.into_token() else {
            continue;
        };
        if after.kind().is_trivia() {
            broke |= after.text().contains('\n');
            continue;
        }
        if !broke && let Some(before) = last.take() {
            let does = break_between(&before, &after, in_code);
            gaps.push(Gap {
                before,
                after: after.clone(),
                does,
            });
        }
        broke = false;
        last = Some(after);
    }
    gaps
}

/// A line break the parser still gets wrong. Its example fails the test once it's right, so the
/// list only ever gets shorter.
struct Known {
    reason: &'static str,
    /// What the break in the example does by the spec, and not in the parser.
    does: Break,
    example: &'static str,
    is_it: fn(&Gap) -> bool,
}

const KNOWN: &[Known] = &[
    Known {
        reason: "in a header, a line can't start with a record literal's `{`",
        does: Break::Continues,
        example: "function void f() {\n  if (P\n{ }) { }\n}\n",
        is_it: |gap| gap.is_before(K::L_BRACE, K::RECORD_EXPR) && gap.is_in_a_header(),
    },
    Known {
        reason: "a line can't start with the name after a pattern's type",
        does: Break::Continues,
        example: "function void f() {\n  match (a) { A(B\nc) => 1 }\n}\n",
        is_it: |gap| gap.is_the_name_of_a(K::TYPED_PAT),
    },
    Known {
        reason: "an arm's `for` can't start on the line below its `=>`",
        does: Break::Continues,
        example: "function void f() {\n  match (a) { A =>\n  for (Todo x of b) { } }\n}\n",
        is_it: |gap| gap.is_after(K::FAT_ARROW, K::MATCH_ARM) && gap.after.kind() == K::KW_FOR,
    },
    Known {
        reason: "a constant of a `@{ }` can't have its `=` on the line below, above type arguments",
        does: Break::Continues,
        example: "page P() { <p>@{ Post b\n= c; d is R<number> }</p> }\n",
        is_it: |gap| gap.is_before(K::EQ, K::VALUE_DECL) && gap.list() == Some(K::INSERTION_EXPR),
    },
    Known {
        reason: "a `per` goes on with the number above it",
        does: Break::Ends,
        example: "function void f() {\n  x = 10\n  per 1m\n}\n",
        is_it: |gap| gap.is_before(K::NAME, K::RATE_EXPR) && gap.does == Break::Ends,
    },
    Known {
        reason: "a value's type arguments on the line below are read as a comparison",
        does: Break::Ends,
        example: "function void f() {\n  x = a\n  <string>(b)\n}\n",
        is_it: |gap| {
            let is_silent = gap.is_above_a_type_word()
                || gap.is_between_fields()
                || are_in_brackets(&gap.before, &gap.after);
            gap.is_before(K::LT, K::TYPE_ARG_LIST) && !gap.is_in_a_declared_type() && is_silent
        },
    },
];

fn check(input: &Input) -> Result<Exercised, Failure> {
    let mut exercised = Vec::new();
    for (entry, text) in &input.files {
        let parsed = parse(entry, &file(), text);
        // An error here is `well_formed`'s to report.
        let Ok(before) = shape_if_clean(&parsed) else {
            continue;
        };
        exercised.push(entry_named(entry));
        // The text already holds line breaks, and none of them is read wrongly.
        if let Some((last, first)) = joined_line(&parsed.syntax(), is_code(entry)) {
            return Err(joined(&last, &first, text));
        }
        let mut gaps = gaps(&parsed.syntax(), is_code(entry));
        gaps.retain(|gap| !KNOWN.iter().any(|known| (known.is_it)(gap)));
        let places = |wanted| -> Vec<usize> {
            let of = gaps.iter().filter(|gap| gap.does == wanted);
            of.map(Gap::at).collect()
        };

        let continues = places(Break::Continues);
        if !continues.is_empty() {
            exercised.push("a line break that continues");
            check_continues(entry, text, &continues, &before)?;
        }
        let ends = places(Break::Ends);
        let step = ends.len().div_ceil(ENDS_A_TEXT).max(1);
        for at in ends.into_iter().step_by(step) {
            exercised.push("a line break that ends a statement");
            check_ends(entry, text, at)?;
        }
    }
    exercised.sort_unstable();
    exercised.dedup();
    Ok(exercised)
}

/// `text`, a clean text of the shape `before`, is as clean with a line break at each of `places`,
/// where one only continues, and its tree the same.
fn check_continues(
    entry: &str,
    text: &str,
    places: &[usize],
    before: &TreeShape,
) -> Result<(), Failure> {
    let problem = |places: &[usize]| {
        let mut broken = text.to_owned();
        for at in places.iter().rev() {
            broken.insert(*at, '\n');
        }
        let problem = match clean_shape(entry, &broken) {
            Ok(after) if without_trivia(&after) == without_trivia(before) => return None,
            Ok(_) => "no error, but another tree".to_owned(),
            Err(error) => error,
        };
        Some((problem, broken))
    };
    let Some(all) = problem(places) else {
        return Ok(());
    };
    // One break alone says more than all of them.
    let alone = places.iter().find_map(|at| problem(&[*at]));
    let (problem, broken) = alone.unwrap_or(all);
    Err(Failure::new(
        "a line break that only continues changes nothing",
        with_no_quotes(&problem),
        format!("{problem}\n      with the break: {broken:?}"),
    ))
}

/// The nodes and tokens of `shape` that a line break may not change.
fn without_trivia(shape: &TreeShape) -> Vec<K> {
    let kinds = shape.iter().map(|(kind, _)| *kind);
    kinds.filter(|kind| !kind.is_trivia()).collect()
}

/// `text` broken into two lines at `at`, where a break ends a statement, has an error, or two
/// statements there.
fn check_ends(entry: &str, text: &str, at: usize) -> Result<(), Failure> {
    let broken = format!("{}\n{}", &text[..at], &text[at..]);
    let parsed = parse(entry, &file(), &broken);
    if shape_if_clean(&parsed).is_err() {
        return Ok(());
    }
    let Some((last, first)) = joined_line(&parsed.syntax(), is_code(entry)) else {
        return Ok(());
    };
    Err(joined(&last, &first, &broken))
}

/// The line of `text` that starts with `first` is joined to the one above, which ends in `last`.
fn joined(last: &SyntaxToken, first: &SyntaxToken, text: &str) -> Failure {
    let around = first.parent().map(|node| node.kind());
    Failure::new(
        "a line isn't joined to the one above where the spec ends a statement",
        format!("{:?} after {:?} in {around:?}", first.kind(), last.kind()),
        format!("{:?} above {:?}: {text:?}", last.text(), first.text()),
    )
}

#[test]
fn a_line_break_in_well_formed_text_ends_a_statement_just_where_the_spec_says() {
    let summary = Fuzz::new("well-formed syntax over more lines", CASES).run(well_formed, check);
    for entry in ENTRIES {
        summary.assert_share(entry, 20);
    }
    summary.assert_share("a line break that continues", 3);
    summary.assert_share("a line break that ends a statement", 3);
}

/// Each known mistake is still made.
#[test]
fn the_line_breaks_known_to_go_wrong_still_do() {
    let is_right = |known: &&Known| {
        let parsed = parse("file", &file(), known.example);
        let is_clean = shape_if_clean(&parsed).is_ok();
        match known.does {
            Break::Ends => !is_clean || joined_line(&parsed.syntax(), true).is_none(),
            Break::Continues | Break::Unsaid => is_clean,
        }
    };
    let right: Vec<&str> = KNOWN
        .iter()
        .filter(is_right)
        .map(|known| known.reason)
        .collect();
    assert_eq!(right, [""; 0], "take these off the list");
}

/// A declaration's type at a line's end, above an assignment: each line stands for itself.
#[test]
fn a_declarations_type_never_takes_its_name_from_the_line_below() {
    let starts = [
        "",
        "mut ",
        "mount ",
        "ref ",
        "derived ",
        "source ",
        "url mut ",
        "local mut ",
    ];
    let types = [
        "Pro",
        "Set<Todo>",
        "string",
        "Todo?",
        "Stripe.Checkout.Session",
    ];
    let mut joined = Vec::new();
    for around in ["component C()", "store C", "function void f()"] {
        for start in starts {
            for name in types {
                let text = format!("{around} {{\n  {start}{name}\n  x = 1\n}}\n");
                let parsed = parse("file", &file(), &text);
                let is_clean = shape_if_clean(&parsed).is_ok();
                if is_clean && joined_line(&parsed.syntax(), true).is_some() {
                    joined.push(text);
                }
            }
        }
    }
    assert_eq!(joined, [""; 0], "read as one declaration, with no error");
}
