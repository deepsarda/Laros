//! The body visitor over a source for each kind of node there is (`laros_hir::visit`): it
//! reaches every node a body holds, in written order, but for a function type, whose parameters
//! always come before its return type. Each row is a piece of source and all that's visited there,
//! and each node of the body is visited once.
//!
//! In a source every name is a letter or two of its own, so one left out, visited twice or out
//! of its order shows as itself.

mod sources;

use std::collections::BTreeSet;

use laros_hir::{
    AttrValue, Body, ClauseTypes, Expr, InnerBodyOrigin, MarkupChild, Pat, Stmt, TypeRef,
};

use crate::visit::visit_labels;
use sources::{
    Source, broken, declarations, markup_and_tests, patterns, statements, types, values,
};

/// Asserts all that's visited in each of `sources`. Its root block comes first in a block body,
/// and last, with nothing in it, in a signature body.
#[track_caller]
fn assert_visited(sources: &[Source]) {
    for source in sources {
        println!("{}:\n{}", source.path, source.src);
        let (block, signature) = source.lower();
        let block = visit_labels(&block);
        let (root, inside) = block.split_first().expect("a root block");
        assert_eq!(
            (root.as_str(), inside.join(", ")),
            ("{", source.block.clone())
        );
        let signature = visit_labels(&signature);
        let (root, written) = signature.split_last().expect("a root block");
        assert_eq!(
            (written.join(", ").as_str(), root.as_str()),
            (source.signature, "{")
        );
    }
}

#[test]
fn each_kind_of_statement_is_visited_whole_in_written_order() {
    assert_visited(&statements());
}

#[test]
fn each_kind_of_value_is_visited_whole_in_written_order() {
    assert_visited(&values());
}

#[test]
fn each_kind_of_pattern_and_type_is_visited_whole_in_written_order() {
    assert_visited(&patterns());
    assert_visited(&types());
}

#[test]
fn each_part_of_markup_and_each_statement_of_a_test_is_visited_whole_in_written_order() {
    assert_visited(&markup_and_tests());
}

#[test]
fn each_kind_of_declaration_is_visited_whole_its_types_before_its_code() {
    assert_visited(&declarations());
}

#[test]
fn what_an_error_leaves_out_or_refuses_is_visited_with_the_rest() {
    assert_visited(&broken());
}

/// For an enum, the names of its variants and a function that gives a value's. It doesn't compile
/// with a variant left out, so a new one is named here, and then it needs a source: see
/// [`every_kind_of_node_stands_in_a_source`].
macro_rules! kinds {
    ($names:ident, $name_of:ident, $kind:ident: $($variant:ident)+) => {
        const $names: &[&str] = &[$(concat!(stringify!($kind), "::", stringify!($variant))),+];

        fn $name_of(node: &$kind) -> &'static str {
            match node {
                $($kind::$variant { .. } => {
                    concat!(stringify!($kind), "::", stringify!($variant))
                })+
            }
        }
    };
}

kinds!(STMTS, stmt, Stmt:
    Value Ref Mount Effect Function Assign Expr If For While Return Break Continue AfterResponse
    Markup Head Style Assert Mock Provide Setting EnvDefault Catch Refused Missing);
kinds!(EXPRS, expr, Expr:
    Missing Refused Path Lit Call Field Index ChainEnd Unary Binary Is Try If Match Lambda Block
    List Map EmptyBraces Record Braces Str Element Timer Raise NotFound Nothing Null SelfValue);
kinds!(PATS, pat, Pat: Missing Wildcard Bind Typed Case Lit Null Or);
kinds!(TYPE_REFS, type_ref, TypeRef: Named Nullable Function Valueless Missing);
kinds!(CLAUSES, clause, ClauseTypes: Requires Uses Reports Where);
kinds!(ORIGINS, origin, InnerBodyOrigin: NestedFunction Lambda EventHandlerLambda);
kinds!(ATTR_VALUES, attr_value, AttrValue: Bare Text TextWithHoles Value Missing);
kinds!(CHILDREN, child, MarkupChild: Element Text Insertion Stmt);

/// The kind of every node of `body`.
fn kinds_in(body: &Body) -> BTreeSet<&'static str> {
    let mut kinds = BTreeSet::new();
    kinds.extend(body.stmts.iter().map(|(_, node)| stmt(node)));
    kinds.extend(body.exprs.iter().map(|(_, node)| expr(node)));
    kinds.extend(body.pats.iter().map(|(_, node)| pat(node)));
    kinds.extend(body.types.iter().map(|(_, node)| type_ref(node)));
    kinds.extend(body.signature_types.clauses.iter().map(clause));
    for (_, inner) in body.inner.iter() {
        kinds.insert(origin(&inner.origin));
        kinds.extend(inner.clauses.iter().map(clause));
    }
    for (_, element) in body.elements.iter() {
        kinds.extend(element.attrs.iter().map(|attr| attr_value(&attr.value)));
        kinds.extend(element.children.iter().map(child));
    }
    kinds
}

#[test]
fn every_kind_of_node_stands_in_a_source() {
    let sources = [
        statements(),
        values(),
        patterns(),
        types(),
        markup_and_tests(),
        declarations(),
        broken(),
    ];
    let seen: BTreeSet<&str> = sources
        .iter()
        .flatten()
        .flat_map(|source| {
            let (block, signature) = source.lower();
            [kinds_in(&block), kinds_in(&signature)]
        })
        .flatten()
        .collect();
    let every = [
        STMTS,
        EXPRS,
        PATS,
        TYPE_REFS,
        CLAUSES,
        ORIGINS,
        ATTR_VALUES,
        CHILDREN,
    ];
    let every: BTreeSet<&str> = every
        .iter()
        .flat_map(|names| names.iter().copied())
        .collect();
    assert_eq!(seen, every);
}
