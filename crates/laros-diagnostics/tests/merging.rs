//! Merging a collected list (Compiler → 12. Diagnostics → What stops a flood of follow-on
//! errors, rule 7): "Equal diagnostics are one, merged by code, anchor and args. A graph error's
//! copies are one too, merged by code, the refused end's anchor and the start's anchor, since
//! the args that name the route can differ from route to route. The merged message keeps the
//! first route's chain and counts the rest in `more`." It's done before any anchor is placed, so
//! two mistakes that print alike stay two.

use laros_base::{FilePath, ItemKey, ItemKind, ItemName, Name, TextRange};
use laros_diagnostics::{
    Anchor, Arg, BodyNode, BodyPart, BodyRef, Code, CommandKind, Diagnostic, ImportPart, ItemPart,
    LineMap, Link, Locate, MessageLine, PlacedDiagnostic, PlacedLink, ShownCode, Source, merge,
    messages::{F007, F010, F034},
    place_all, render_terminal,
};

fn fp(path: &str) -> FilePath {
    FilePath::new(path).expect("valid test path")
}

fn at(start: u32, end: u32) -> Anchor {
    Anchor::Syntax {
        file: fp("lib/a.lr"),
        range: TextRange::new(start.into(), end.into()),
    }
}

/// The `n`th expression of the block or the signature of the function `f`.
fn expr(part: BodyPart, n: u32) -> Anchor {
    Anchor::Body {
        body: BodyRef {
            item: ItemKey {
                file: fp("lib/a.lr"),
                kind: ItemKind::Function,
                name: ItemName::Ident(Name::new("f")),
                nth: 0,
                container: None,
            },
            part,
        },
        node: BodyNode::Expr(n),
    }
}

/// "There's nothing called `name` here", `F007`, at `anchor`.
fn undeclared(anchor: Anchor, name: &str) -> Diagnostic {
    Diagnostic::new(
        F007::Unknown {
            name: Name::new(name),
        },
        anchor,
    )
}

fn with_more(mut diagnostic: Diagnostic, more: u32) -> Diagnostic {
    diagnostic.more = more;
    diagnostic
}

/// Copies of one mistake are one diagnostic, in the place of the first copy, whichever copies
/// stand between them.
#[test]
fn copies_with_one_code_anchor_and_args_are_one_counting_the_others() {
    let x = undeclared(at(3, 4), "x");
    let y = undeclared(at(8, 9), "y");
    assert_eq!(
        merge(&[x.clone(), y.clone(), x.clone(), x.clone(), y.clone()]),
        [with_more(x, 2), with_more(y, 1)]
    );
    assert_eq!(merge(&[]), []);
}

/// A copy that already stands for others brings its own count: a copy that counts 3 more is
/// four mistakes, so with a first that counts 2 more, the one left counts 6.
#[test]
fn a_copys_own_count_is_added_to_the_first_ones() {
    let x = undeclared(at(3, 4), "x");
    assert_eq!(
        merge(&[with_more(x.clone(), 2), with_more(x.clone(), 3)]),
        [with_more(x.clone(), 6)]
    );
    assert_eq!(
        merge(&[with_more(x.clone(), u32::MAX), x.clone()]),
        [with_more(x, u32::MAX)]
    );
}

/// The key is code, anchor and args together: a difference in any one keeps two diagnostics
/// apart, each with a count of its own.
#[test]
fn a_different_code_anchor_or_argument_stays_a_diagnostic_of_its_own() {
    let base = undeclared(at(3, 4), "x");
    let cases = [
        ("args", undeclared(at(3, 4), "y")),
        // The two arguments print alike, and are two different ones all the same.
        (
            "the kind of argument",
            Diagnostic::new(F007::Unknown { name: "x" }, at(3, 4)),
        ),
        (
            "another message of the code",
            Diagnostic::new(
                F007::Near {
                    name: Name::new("x"),
                    near: Name::new("ex"),
                },
                at(3, 4),
            ),
        ),
        // The same start, so the same line and column once it's placed.
        ("the end of the range", undeclared(at(3, 5), "x")),
        (
            "the kind of anchor",
            undeclared(
                Anchor::Text {
                    file: fp("lib/a.lr"),
                    range: TextRange::new(3.into(), 4.into()),
                },
                "x",
            ),
        ),
        (
            "the code",
            Diagnostic::new(
                F034::Unknown {
                    name: Name::new("x"),
                },
                at(3, 4),
            ),
        ),
    ];
    for (what, other) in cases {
        assert_eq!(
            merge(&[base.clone(), other.clone(), base.clone()]),
            [with_more(base.clone(), 1), other],
            "{what}"
        );
    }
    // One id in a block body and in the signature body beside it names two different nodes.
    let block = undeclared(expr(BodyPart::Block, 0), "x");
    let signature = undeclared(expr(BodyPart::Signature, 0), "x");
    assert_eq!(
        merge(&[block.clone(), signature.clone()]),
        [block, signature]
    );
}

/// `ThemeButton` read above no `<Theme>`, found on `route`: a chain from `start` to the refused
/// end `refused`. No row of the code table has a chain yet, so `F010` stands in for a graph
/// error's: merging reads the chain, not the row.
fn no_theme(refused: Anchor, start: Anchor, route: &str) -> Diagnostic {
    let name = Arg::Name(Name::new("ThemeButton"));
    let message = F010 {
        name: name.clone(),
        function: route,
        later: name,
    };
    Diagnostic::new(message, refused.clone()).with_chain([
        Link {
            at: start,
            note: Arg::Text(format!("rendered on {route}").into()),
        },
        Link {
            at: refused,
            note: Arg::Text("uses Theme".into()),
        },
    ])
}

/// "Route copies of one component's error share all three" of the code and the two ends'
/// anchors, whatever their args say of the route: one message, with the first route's args and
/// chain.
#[test]
fn a_graph_errors_copies_merge_by_their_two_ends_and_keep_the_first_ones_chain() {
    let refused = expr(BodyPart::Block, 4);
    let start = expr(BodyPart::Block, 1);
    let copies =
        ["/", "/about", "/cart"].map(|route| no_theme(refused.clone(), start.clone(), route));
    assert_eq!(merge(&copies), [with_more(copies[0].clone(), 2)]);
}

/// "Two different values sent into one call are two errors": the refused end is one, the starts
/// differ. And an error with a chain is never a copy of one without.
#[test]
fn graph_errors_from_two_starts_or_to_two_ends_stay_apart() {
    let [call, other_call] = [4, 9].map(|n| expr(BodyPart::Block, n));
    let [email, phone] = [1, 2].map(|n| expr(BodyPart::Block, n));
    let from_email = no_theme(call.clone(), email.clone(), "/");
    let from_phone = no_theme(call.clone(), phone, "/");
    let at_other_call = no_theme(other_call, email, "/");
    let mut no_chain = from_email.clone();
    no_chain.chain = Box::new([]);
    let list = [from_email, from_phone, at_other_call, no_chain];
    assert_eq!(merge(&list), list);
}

/// A project of one file, whose every anchor names the same byte of it.
struct OneFile(&'static str);

impl OneFile {
    const RANGE: std::ops::Range<u32> = 15..16;
}

impl Source for OneFile {
    fn quote(&self, _anchor: &Anchor, line: MessageLine) -> Option<ShownCode> {
        let range = Self::RANGE.start as usize..Self::RANGE.end as usize;
        Some(ShownCode::of(&self.0[range], line))
    }

    fn place(&self, _anchor: &Anchor) -> Option<String> {
        None
    }
}

impl Locate for OneFile {
    fn item_range(&self, _item: &ItemKey, _part: ItemPart) -> Option<TextRange> {
        None
    }

    fn import_range(
        &self,
        _import: &laros_base::ImportKey,
        _part: ImportPart,
    ) -> Option<TextRange> {
        None
    }

    fn body_range(&self, _body: &BodyRef, _node: BodyNode) -> Option<TextRange> {
        let range = Self::RANGE;
        Some(TextRange::new(range.start.into(), range.end.into()))
    }

    fn line_map(&self, _file: &FilePath) -> Option<LineMap> {
        Some(LineMap::new(self.0))
    }
}

/// Placing a list merges it first, by anchor: copies print once with their count, and two
/// diagnostics whose anchors differ but place at the same bytes with the same words print
/// twice.
#[test]
fn placing_a_list_merges_by_anchor_and_not_by_where_an_anchor_prints() {
    let source = OneFile("number a = 1 + x\nnumber b = 2\n");
    let in_block = undeclared(expr(BodyPart::Block, 0), "x");
    let in_signature = undeclared(expr(BodyPart::Signature, 0), "x");
    let placed = place_all(
        &[in_block.clone(), in_signature, in_block.clone(), in_block],
        &source,
        CommandKind::Check,
    );
    assert_eq!(
        render_terminal(&placed),
        concat!(
            "error[F007]: There's nothing called `x` here (lib/a.lr:1).\n",
            "           1 | number a = 1 + x\n",
            "             |                ^\n",
            "               and 2 more\n",
            "             - To use a variable, make it on a line above, for example: `number x = 0`.\n",
            "             - To get it from outside, write it in the parentheses of the function or the component,\n",
            "               for example: `(number x)`.\n",
            "             - To use something from another file or a package, import it at the top, for example:\n",
            "               `import { x } from \"~/lib/words\"`.\n",
            "error[F007]: There's nothing called `x` here (lib/a.lr:1).\n",
            "           1 | number a = 1 + x\n",
            "             |                ^\n",
            "             - To use a variable, make it on a line above, for example: `number x = 0`.\n",
            "             - To get it from outside, write it in the parentheses of the function or the component,\n",
            "               for example: `(number x)`.\n",
            "             - To use something from another file or a package, import it at the top, for example:\n",
            "               `import { x } from \"~/lib/words\"`.\n",
            "2 errors\n",
            "Read more: laros explain F007\n",
        )
    );
}

/// Errors at one place stand in the order of their codes, and those of one code in the order of their
/// messages, whichever was found first.
#[test]
fn errors_at_one_place_stand_by_code_and_then_by_message() {
    let source = OneFile("number a = 1 + x\n");
    let place = || expr(BodyPart::Block, 0);
    let (a, b) = (undeclared(place(), "a"), undeclared(place(), "b"));
    let later_code = Diagnostic::new(
        F034::Unknown {
            name: Name::new("a"),
        },
        place(),
    );
    for found in [
        [&a, &b, &later_code],
        [&b, &later_code, &a],
        [&later_code, &b, &a],
    ] {
        let placed = place_all(&found.map(Clone::clone), &source, CommandKind::Check);
        let shown: Vec<(Code, &str)> = placed
            .iter()
            .map(|one| (one.code, one.message.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (Code::F007, "There's nothing called `a` here"),
                (Code::F007, "There's nothing called `b` here"),
                (Code::F034, "There's no type called `a` here"),
            ]
        );
    }
}

/// Each line of a chain has the code it's about, what it says of it, and where that code starts.
#[test]
fn a_chains_links_are_placed_with_their_code_their_note_and_their_place() {
    let source = OneFile("number a = 1 + x\n");
    let error = no_theme(expr(BodyPart::Block, 4), expr(BodyPart::Block, 1), "/");
    let placed = place_all(&[error], &source, CommandKind::Check);
    let [PlacedDiagnostic { chain, .. }] = &placed[..] else {
        panic!("one error: {placed:?}");
    };
    let link = |note: &str| PlacedLink {
        text: String::from("x"),
        note: String::from(note),
        file: fp("lib/a.lr"),
        line: 1,
        column: 16,
    };
    assert_eq!(*chain, [link("rendered on /"), link("uses Theme")]);
}
