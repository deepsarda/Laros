//! The type that TypeScript writes after a value taken apart, as in `const { title }: Props<{ title:
//! string }> = t`. It's "part of the same mistake" (Language specification → Declarations → The order of
//! parts). Whatever type it is, its braces, its `<` and its `=>` are its own: the value's `=` is the one
//! after it. And it declares nothing, so only the parts' names count as declared.

mod constants;
mod constants_with_no_value_yet;

use std::ops::Range;

use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::around::differs;
use crate::{Diag, Entry, check};

/// Types with braces, brackets and other types between `<` and `>`.
const GENERIC: [&str; 11] = [
    "PropsWithChildren<{ title: string }>",
    "Props<{ a: { b: string } }>",
    "Props<{ a: string; b?: number }>",
    "Props<{ a: string }, { b: number }>",
    "Props<{ on: (a: { b: string }) => void }>",
    "Readonly<Partial<{ title: string }>>",
    "Map<string, List<{ id: string }>>",
    "Record<string, { a: string }[]>",
    "Array<[string, { a: string }]>",
    "React.FC<{ a: string }>",
    "a.b.C<{ d: string }>",
];

/// Unions and intersections.
const JOINED: [&str; 11] = [
    "A | { b: string }",
    "{ a: string } | { b: string }",
    "{ a: string } | null",
    "A & { b: string }",
    "{ a: string } & { b: string }",
    "{ a: string } & B & { c: string }",
    "Props<A & { b: string }>",
    "Props<{ a: string } | undefined>",
    "Omit<Props, \"a\" | \"b\"> & { c: string }",
    "(A | { b: string }) & C",
    "\"a\" | \"b\"",
];

/// Arrays, tuples and the type of one item or field.
const LISTS: [&str; 8] = [
    "{ a: string }[]",
    "{ a: string }[][]",
    "Props<{ a: string }[]>",
    "(A | { b: string })[]",
    "({ a: string } & B)[]",
    "[{ a: string }, { b: string }]",
    "{ a: string }[\"a\"]",
    "Props<{ a: string }>[\"item\"]",
];

/// Functions. Some take their own parameters apart, and those declare nothing here either.
const FUNCTIONS: [&str; 10] = [
    "() => void",
    "(a: string) => void",
    "(a: { b: string }, c: number) => { d: string }",
    "({ b }: { b: string }) => void",
    "([c, d]: [string, string]) => void",
    "(...args: string[]) => void",
    "() => () => void",
    "() => Promise<{ a: string }>",
    "(() => void) | null",
    "(() => { a: string })[]",
];

/// Types over several lines.
const OVER_LINES: [&str; 9] = [
    "{\n    a: string\n    b?: number\n  }",
    "Props<{\n    title: string\n    size?: number\n  }>",
    "Props<\n    { a: string }\n  >",
    "Props<\n    A,\n    { b: string }\n  >",
    "\n    | A\n    | { b: string }",
    "A\n    | { b: string }",
    "A &\n    { b: string }",
    "{ a: string } & {\n    b: string\n  }",
    "(\n    a: string,\n    b: { c: string },\n  ) => void",
];

/// Types that start with a word of TypeScript's, or hold one, and a conditional type.
const WITH_WORDS: [&str; 20] = [
    "React.ComponentProps<typeof Button>",
    "React.ComponentProps<\"button\"> & VariantProps<typeof buttonVariants> & { a?: boolean }",
    "typeof defaults",
    "typeof a.b",
    "ReturnType<typeof load>[\"a\"]",
    "keyof Props",
    "keyof typeof sizes",
    "(typeof sizes)[number]",
    "Props<keyof T>",
    "readonly string[]",
    "readonly { a: string }[]",
    "A extends B ? { a: string } : C",
    "A extends { b: infer T } ? T : () => { a: string }",
    "A extends List<infer T> ? { a: T } : B",
    "unique symbol",
    "(a: A) => a is { b: string }",
    "(a: A) => asserts a",
    "import(\"react\").FC<{ a: string }>",
    "-1 | 1",
    "Props?",
];

/// Functions among a type's arguments, and those that start with a word or with type parameters.
const FUNCTIONS_INSIDE: [&str; 11] = [
    "Props<() => void>",
    "Props<(a: { b: string }) => { c: string }>",
    "Map<string, () => { a: string }>",
    "Props<A, () => B, { c: string }>",
    "A | (() => { b: string })",
    "new () => { a: string }",
    // The parentheses hold parameters, though one has a type's name.
    "(Todo) => { a: string }",
    "new (Todo) => { a: string }",
    "abstract new (a: A) => { b: string }",
    "<T>(a: T) => T",
    "<T extends { a: string }, U = {}>(a: T) => { b: U }",
];

/// Every type above.
fn types() -> impl Iterator<Item = &'static str> {
    GENERIC
        .into_iter()
        .chain(JOINED)
        .chain(LISTS)
        .chain(FUNCTIONS)
        .chain(WITH_WORDS)
        .chain(FUNCTIONS_INSIDE)
        .chain(OVER_LINES)
}

/// The names that count as declared in the text at `hole`.
fn declared_in(root: &SyntaxNode, hole: &Range<usize>) -> Vec<String> {
    root.descendants()
        .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
        .filter(|node| hole.contains(&usize::from(node.text_range().start())))
        .map(|node| node.text().to_string())
        .collect()
}

/// What's wrong with `written` in the `§` of a place, if anything: it isn't the one error
/// `expected`, what stands around it isn't what stands around `right`, or the names it declares
/// aren't `names`.
#[track_caller]
fn misread(
    place: (Entry, &str),
    written: &str,
    right: &str,
    names: &[&str],
    expected: impl Fn(usize) -> Diag,
) -> Option<String> {
    let (entry, text) = place;
    let start = text.find('§').expect("a place for the mistake");
    let input = text.replace('§', written);
    let declared = declared_in(
        &check(entry, &input).root(),
        &(start..start + written.len()),
    );
    if declared != names {
        return Some(format!("{input:?}\n  declares {declared:?}"));
    }
    differs(place, written, right, expected)
}
