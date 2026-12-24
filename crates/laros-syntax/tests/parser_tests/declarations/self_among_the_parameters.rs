//! A `self` among a function's parameters, as in Python and Rust. "It isn't written as a parameter,
//! since a method has it without one: `self`, `&self` and `self: Version` among the parameters are
//! one error each, which says to leave it out" (Language specification → Types → Interfaces, rule 2).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Each way to write one.
const WRITTEN: [&str; 9] = [
    "self",
    "&self",
    "&mut self",
    "mut self",
    "& self",
    "self: Version",
    "self: List<Version>",
    "self: Version?",
    "self: () => void",
];

/// Functions with a list of parameters around the `§`.
const FUNCTIONS: [&str; 5] = [
    "record Version { number major }\nimpl Version {\n  function number next(§) { return self.major + 1 }\n}\nrecord R { string s }\n",
    "record Version { number major }\nimpl Named for Version {\n  @validate\n  function string name(§) { return \"a\" }\n  function void go() { }\n}\n",
    "interface Named {\n  function string name(§)\n  function void go()\n}\nrecord R { string s }\n",
    "function number next(§) { return 1 }\nrecord R { string s }\n",
    "function void go() {\n  function number next(§) { return 1 }\n  g(next)\n}\nrecord R { string s }\n",
];

/// The error at `written`, which starts at `start`.
fn left_out(written: &str, start: usize) -> Diag {
    diag(
        Code::S188,
        start..start + written.len(),
        written,
        &format!("`{written}` isn't written as a parameter"),
        "Leave it out: a method in an `impl` has `self` already. Anywhere else, write a type and a name, like `Todo todo`.",
    )
}

/// The list reads as if it weren't there, and as the comma beside it weren't either.
#[test]
fn a_self_is_one_error_in_any_list_and_the_other_parameters_stay() {
    // What's written before it and after it that goes with it, and the list around both.
    let lists = [
        ("", "", "§"),
        ("", ", ", "§number a"),
        ("", ", ", "§number a, string b = \"c\""),
        (", ", "", "number a§"),
        (", ", "", "number a§, string b = \"c\""),
        ("", ",", "§"),
    ];
    let mut wrong = Vec::new();
    for function in FUNCTIONS {
        for (before, after, list) in lists {
            for written in WRITTEN {
                let text = function.replace('§', list);
                let with_comma = format!("{before}{written}{after}");
                wrong.extend(differs((Entry::File, &text), &with_comma, "", |start| {
                    left_out(written, start + before.len())
                }));
            }
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * lists.len() * WRITTEN.len());
}

#[test]
fn each_self_of_a_list_over_lines_is_an_error_of_its_own() {
    let input = concat!(
        "impl Version {\n",
        "  function number next(\n",
        "    &self,\n",
        "    number a,\n",
        "    self,\n",
        "  ) { return self.major + a }\n",
        "}\n",
    );
    assert_eq!(
        check(Entry::File, input).diags,
        [
            left_out("&self", at(input, "&self", 0).start),
            left_out("self", at(input, "self", 1).start),
        ]
    );
}

/// The correct code that looks most like it, beside the mistake: each is a member of an `impl`, or of
/// an interface where it has no body.
#[test]
fn a_list_or_a_use_that_only_looks_like_a_self_parameter_is_right() {
    for (right, mistaken) in [
        // A method has its `self` without one, and hands it on as an argument.
        (
            "function number next() { return self.major + 1 }",
            "function number next(«self») { return self.major + 1 }",
        ),
        (
            "function void go() { take(self) }",
            "function void go(«self») { take(self) }",
        ),
        (
            "function void go() { take(self, self.major); take((self)) }",
            "function void go(«&self») { take(self, self.major); take((self)) }",
        ),
        (
            "function void go() { xs.map((number n) => n + self.major) }",
            "function void go(«mut self») { xs.map((number n) => n + self.major) }",
        ),
        // `Self` is a type.
        (
            "function number compare(Self other)",
            "function number compare(«self», Self other)",
        ),
        (
            "function number compare(Self other, Self? last)",
            "function number compare(«self: Self», Self other)",
        ),
        // Names that only have the word in them.
        (
            "function number plus(number selfish, Version itself) { return selfish }",
            "function number plus(«self», Version itself) { return 1 }",
        ),
        (
            "function number plus(Selfie self1, number a = 1) { return a }",
            "function number plus(«self: Selfie», number a = 1) { return a }",
        ),
        // A value of the parameter's own.
        (
            "function number plus(number a = self.major) { return a }",
            "function number plus(number a = self.major, «self») { return a }",
        ),
    ] {
        let around = |member: &str| {
            if member.contains('{') {
                format!("impl Version {{\n  {member}\n}}\n")
            } else {
                format!("interface Named {{\n  {member}\n}}\n")
            }
        };
        println!("{right}");
        let checked = check(Entry::File, &around(right));
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::ERROR), 0);

        let marked = around(mistaken);
        let (before, rest) = marked.split_once('«').expect("a mark");
        let (written, _) = rest.split_once('»').expect("a mark that's closed");
        let input = marked.replace(['«', '»'], "");
        assert_eq!(
            check(Entry::File, &input).diags,
            [left_out(written, before.len())]
        );
    }
}

#[test]
fn the_tree_of_methods_with_a_self_among_their_parameters() {
    let input = concat!(
        "impl Version {\n",
        "  function string name(self) { return self.name }\n",
        "  function number plus(&mut self, number a) { return self.major + a }\n",
        "  function number less(number a, self: Version) { return self.major - a }\n",
        "}\n",
        "interface Named { function string name(&self) }\n",
    );
    let mut from = 0;
    let errors = ["self", "&mut self", "self: Version", "&self"].map(|written| {
        // The one after a `(` or a `, `, and not one that's read.
        let start = from
            + [format!("({written}"), format!(", {written}")]
                .iter()
                .filter_map(|opened| Some(input[from..].find(opened)? + opened.len()))
                .min()
                .expect("a parameter")
            - written.len();
        from = start + written.len();
        left_out(written, start)
    });
    assert_parse("self_among_the_parameters", Entry::File, input, &errors);
}
