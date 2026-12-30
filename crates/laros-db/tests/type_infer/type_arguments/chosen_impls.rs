//! Which `impl` runs for each constraint of a generic function, at each of its uses (Language specification → Types →
//! What a call through a constraint runs; Compiler → Type checking → Generic calls, and inference, step 6).

use std::collections::BTreeMap;

use laros_base::{Container, FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, body};
use laros_diagnostics::messages::T013;
use laros_hir::Expr;
use laros_types::MemberRef;

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, uses_of_generic_functions, wrong_errors,
};
use crate::{infer_named, item_key, make_db};

/// Files beside the one that the rows stand in: an `impl` is found through its type, which nobody has to import for it.
const BESIDE: &[(&str, &str)] = &[
    (
        "lib/version.lr",
        "\
import { Named } from \"./named\"
record Version { number major }
impl Named for Version { function string name() { return \"v@{self.major}\" } }
impl Comparable for Version { function number compare(Version other) { return self.major - other.major } }
",
    ),
    (
        "lib/named.lr",
        "\
import { Version } from \"./version\"
interface Named { function string name() }
function Version newest() { return Version { major: 9 } }
",
    ),
];

const FUNCTIONS: &str = "\
import { Version } from \"./version\"
import { Named, newest } from \"./named\"
record User { string label }
impl Named for User { function string name() { return self.label } }
impl User { function T? best<T>(List<T> items) where T is Comparable { return items.max() } }
record Plain { string text }
function T? largest<T>(List<T> items) where T is Comparable { return items.max() }
function T? firstOf<T>(List<T> items) { return items.first }
function string nameOf<T>(T one) where T is Named { return one.name() }
function string both<T, U>(T one, U other) where U is Named, T is Comparable, T is Named { return one.name() }
";

/// What the rows are the body of.
#[derive(Clone, Copy)]
struct Of(&'static str);

/// A function with a value of each kind.
const SHOW: Of = Of(
    "void show(List<number> scores, List<Version> versions, Version version, User user, List<List<number>> table, List<List<Version>> releases, List<Plain> plains, List<List<Plain>> pages, List<PlainDate> days, List<Money<Inr>> prices, List<Money<Currency>> amounts)",
);

/// A generic function: what its own type parameters have, its caller says.
const CHECK: Of = Of(
    "void check<T, U>(T one, U other, List<T> items, List<List<T>> lists, List<number> scores) where U is Named, T is Comparable, T is Named",
);

impl Of {
    fn source(self, body: &str) -> String {
        format!("{FUNCTIONS}function {} {{\n{body}\n}}\n", self.0)
    }

    fn program(self, source: &str) -> Program<'_> {
        Program {
            path: "lib/a.lr",
            item: if self.0 == SHOW.0 { "show" } else { "check" },
            source,
            beside: BESIDE,
        }
    }

    fn assert_uses(self, rows: &[(&str, &[&str])]) {
        let mut wrong = Vec::new();
        for (row, uses) in rows {
            match uses_of_generic_functions(self.program(&self.source(row))) {
                Ok(found) if found == *uses => {}
                Ok(found) => wrong.push(format!("{row}\n  uses {found:#?}")),
                Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
            }
        }
        assert_no_row_is_wrong(rows.len(), &wrong);
    }

    /// Rows with one mistake each, a type without the `impl` that a constraint asks for.
    fn assert_missing(self, rows: &[(&str, &'static str, &'static str)]) {
        let mut wrong = Vec::new();
        for (row, ty, interface) in rows {
            let says: Says = T013::ConstraintNotMet {
                ty: *ty,
                interface: *interface,
            }
            .into();
            if let Some(difference) = wrong_errors(self.program(&self.source(row)), &[says]) {
                wrong.push(format!("{row}\n{difference}"));
            }
        }
        assert_no_row_is_wrong(rows.len(), &wrong);
    }
}

#[test]
fn a_call_runs_the_impl_of_the_type_that_the_parameter_became() {
    SHOW.assert_uses(&[
        ("number? best = largest(scores)", &["largest(scores) <number>: built in"]),
        ("string? last = largest([\"a\", \"b\"])", &["largest([\"a\", \"b\"]) <string>: built in"]),
        ("Duration? longest = largest([1s, 2m])", &["largest([1s, 2m]) <Duration>: built in"]),
        ("PlainDate? last = largest(days)", &["largest(days) <PlainDate>: built in"]),
        ("Money<Inr>? most = largest(prices)", &["largest(prices) <Money<Inr>>: built in"]),
        ("Version? last = largest(versions)", &["largest(versions) <Version>: impl Comparable for Version in lib/version.lr"]),
        // Of a type that has two, the one for this interface.
        ("string label = nameOf(version)", &["nameOf(version) <Version>: impl Named for Version in lib/version.lr"]),
        // The type is never named here.
        ("string label = nameOf(newest())", &["nameOf(newest()) <Version>: impl Named for Version in lib/version.lr"]),
        // In the order of the `where`, not of `< >`.
        (
            "string label = both(version, user)",
            &["both(version, user) <Version, User>: impl Named for User in lib/a.lr, impl Comparable for Version in lib/version.lr, impl Named for Version in lib/version.lr"],
        ),
        (
            "string label = nameOf<Version>(largest<Version>(versions) ?? version)",
            &[
                "nameOf<Version>(largest<Version>(versions) ?? version) <Version>: impl Named for Version in lib/version.lr",
                "largest<Version>(versions) <Version>: impl Comparable for Version in lib/version.lr",
            ],
        ),
        (
            "List<string> labels = versions.map((Version v) => nameOf(v))",
            &[
                "versions.map((Version v) => nameOf(v)) <Version, string>: ",
                "nameOf(v) <Version>: impl Named for Version in lib/version.lr",
            ],
        ),
        // A method, and a function of the library.
        ("Version? last = user.best(versions)", &["user.best(versions) <Version>: impl Comparable for Version in lib/version.lr"]),
        ("List<Version> rising = versions.sorted()", &["versions.sorted() <Version>: impl Comparable for Version in lib/version.lr"]),
        ("Plain? first = firstOf(plains)", &["firstOf(plains) <Plain>: "]),
        ("log.info(\"a\", n: scores.length)", &[]),
    ]);
    SHOW.assert_missing(&[
        ("Plain? last = «largest(plains)»", "Plain", "Comparable"),
        ("User? last = «largest([user])»", "User", "Comparable"),
        ("string label = «nameOf(3)»", "number", "Named"),
        (
            "List<number>? longest = «largest(table)»",
            "List<number>",
            "Comparable",
        ),
        ("string label = «both(user, version)»", "User", "Comparable"),
        ("Plain? last = «user.best(plains)»", "Plain", "Comparable"),
    ]);
    // Only amounts of one currency that's known have an order. And the library has a function that takes what to go by.
    let amounts = || T013::AmountsWithoutOrder {}.into();
    let plains = T013::NoOrder {
        callee: "sorted",
        ty: "Plain",
        by: "sortedBy",
        item: "p",
        field: "text",
    };
    for (row, says) in [
        ("Money<Currency>? most = «largest(amounts)»", amounts()),
        (
            "List<Money<Currency>> rising = «amounts.sorted()»",
            amounts(),
        ),
        ("List<Plain> rising = «plains.sorted()»", plains.into()),
    ] {
        let source = SHOW.source(row);
        assert_eq!(wrong_errors(SHOW.program(&source), &[says]), None, "{row}");
    }
}

#[test]
fn a_generic_function_passes_on_the_impl_that_it_was_called_with() {
    CHECK.assert_uses(&[
        // By the position of the constraint in this function's own `where`.
        ("T? best = largest(items)", &["largest(items) <T>: its own 1"]),
        ("string label = nameOf(one)", &["nameOf(one) <T>: its own 2"]),
        ("string label = nameOf(other)", &["nameOf(other) <U>: its own 0"]),
        ("string label = both(one, other)", &["both(one, other) <T, U>: its own 0, its own 1, its own 2"]),
        ("string label = both(one, one)", &["both(one, one) <T, T>: its own 2, its own 1, its own 2"]),
        ("check(one, other, items, lists, scores)", &["check(one, other, items, lists, scores) <T, U>: its own 0, its own 1, its own 2"]),
        ("List<string> labels = items.map((T item) => nameOf(item))", &["items.map((T item) => nameOf(item)) <T, string>: ", "nameOf(item) <T>: its own 2"]),
        ("List<T> rising = items.sorted()", &["items.sorted() <T>: its own 1"]),
        // A type that's known here has its own.
        ("number? best = largest(scores)", &["largest(scores) <number>: built in"]),
        ("string label = both(newest(), other)", &["both(newest(), other) <Version, U>: its own 0, impl Comparable for Version in lib/version.lr, impl Named for Version in lib/version.lr"]),
        ("T? first = firstOf(items)", &["firstOf(items) <T>: "]),
    ]);
    CHECK.assert_missing(&[
        ("U? best = «largest([other])»", "U", "Comparable"),
        ("string label = «both(other, one)»", "U", "Comparable"),
        (
            "List<T>? longest = «largest(lists)»",
            "List<T>",
            "Comparable",
        ),
    ]);
}

/// It reads the outer function's `T` as it is, so nobody passes that on.
#[test]
fn a_generic_function_inside_another_is_called_with_its_own_type_arguments_only() {
    CHECK.assert_uses(&[
        (
            "function R kept<R>(R value, T beside) { return value }\nnumber same = kept(1, one)",
            &["kept(1, one) <number>: "],
        ),
        (
            "function R? best<R>(List<R> all, T beside) where R is Comparable { return all.max() }\nnumber? most = best(scores, one)",
            &["all.max() <R>: its own 3", "best(scores, one) <number>: built in"],
        ),
    ]);
}

#[test]
fn a_generic_function_that_is_only_named_has_its_impls_too() {
    SHOW.assert_uses(&[
        (
            "List<number?> best = table.map(largest)",
            &[
                "table.map(largest) <List<number>, number?>: ",
                "largest <number>: built in",
            ],
        ),
        (
            "List<Version?> last = releases.map(largest)",
            &[
                "releases.map(largest) <List<Version>, Version?>: ",
                "largest <Version>: impl Comparable for Version in lib/version.lr",
            ],
        ),
        (
            "List<string> labels = versions.map(nameOf)",
            &[
                "versions.map(nameOf) <Version, string>: ",
                "nameOf <Version>: impl Named for Version in lib/version.lr",
            ],
        ),
        (
            "(List<Version>) => Version? pick = largest",
            &["largest <Version>: impl Comparable for Version in lib/version.lr"],
        ),
        (
            "List<Plain?> first = pages.map(firstOf)",
            &[
                "pages.map(firstOf) <List<Plain>, Plain?>: ",
                "firstOf <Plain>: ",
            ],
        ),
    ]);
    CHECK.assert_uses(&[
        (
            "List<T?> best = lists.map(largest)",
            &[
                "lists.map(largest) <List<T>, T?>: ",
                "largest <T>: its own 1",
            ],
        ),
        (
            "List<string> labels = items.map(nameOf)",
            &["items.map(nameOf) <T, string>: ", "nameOf <T>: its own 2"],
        ),
    ]);
    SHOW.assert_missing(&[
        (
            "List<Plain?> last = pages.map(«largest»)",
            "Plain",
            "Comparable",
        ),
        (
            "List<string> labels = scores.map(«nameOf»)",
            "number",
            "Named",
        ),
        (
            "(List<User>) => User? pick = «largest»",
            "User",
            "Comparable",
        ),
    ]);
    CHECK.assert_missing(&[(
        "List<U?> best = [[other]].map(«largest»)",
        "U",
        "Comparable",
    )]);
}

/// Whose method it is, only a call of the function around it decides. So it names the constraint.
#[test]
fn a_method_of_a_type_parameter_names_the_constraint_that_it_comes_from() {
    let named = ("lib/named.lr", "Named");
    let comparable = (".laros/std/values.lr", "Comparable");
    for (row, (file, interface), method, constraint) in [
        ("string label = other.name()", named, "name", 0),
        ("number order = one.compare(one)", comparable, "compare", 1),
        ("string label = one.name()", named, "name", 2),
    ] {
        let source = CHECK.source(row);
        let mut files = BESIDE.to_vec();
        files.push(("lib/a.lr", &source));
        let db = make_db(&files);
        let body = body(&db, ItemId::new(&db, item_key(&db, "lib/a.lr", "check")));
        let callees = body.exprs.iter().filter_map(|(_, expr)| {
            if let Expr::Call { callee, .. } = expr {
                Some(*callee)
            } else {
                None
            }
        });
        let name = Name::new(method);
        let expected = MemberRef::ConstraintMethod {
            constraint,
            method_key: ItemKey {
                file: FilePath::new(file).unwrap(),
                kind: ItemKind::Function,
                name: ItemName::Ident(name.clone()),
                nth: 0,
                container: Some(Container::Interface(Name::new(interface))),
            },
            name,
        };
        let expected: BTreeMap<_, _> = callees.map(|callee| (callee, expected.clone())).collect();
        let result = infer_named(&db, "lib/a.lr", "check");
        assert_eq!(result.diagnostics, vec![], "{row}");
        assert_eq!(result.block.members, expected, "{row}");
    }
}
