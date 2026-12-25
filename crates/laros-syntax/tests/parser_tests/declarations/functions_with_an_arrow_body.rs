//! `function number g(number a, number b) => a + b`, a named function with the body of a lambda, as
//! in C#, Dart and Kotlin, and `= a + b` in the arrow's place. The body of a `FunctionDecl` is a
//! `Block` (Language specification → Declarations → Functions). So it's one error over the `=>` and
//! its value, which writes the block: `{ return a + b }`, or `{ g() }` for a function that returns
//! nothing. The value is the body in the tree, and what stands around it stays. Components are in
//! [`super::components_with_an_arrow_body`].

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S056, S101, S103},
};
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for the function.
const PLACES: [&str; 8] = [
    "§\nnumber n = 1\n",
    "number n = 1\n§\nrecord Below { string s }\n",
    "export §\nnumber n = 1\n",
    "@public\nexpose §\n\nrecord Below { string s }\n",
    "store S {\n  mut number n = 1\n  §\n  number m = 2\n}\nnumber o = 3\n",
    "component C() {\n  §\n  <p>a</p>\n}\nnumber n = 1\n",
    "function void f() {\n  §\n  g()\n}\nnumber n = 1\n",
    "record Above { string s }\n§",
];

/// A function's header, its value, and its body in Laros.
#[rustfmt::skip]
const FUNCTIONS: [(&str, &str, &str); 13] = [
    ("number g(number a, number b)", "a + b", "{ return a + b }"),
    ("number g()", "1", "{ return 1 }"),
    ("string g(string a)", "\"@{a}: { b }\"", "{ return \"@{a}: { b }\" }"),
    ("boolean g(Todo t)", "t.done", "{ return t.done }"),
    ("Todo? g(string id)", "todos.first((Todo t) => t.id == id)", "{ return todos.first((Todo t) => t.id == id) }"),
    ("number g(boolean a)", "if (a) 1 else 2", "{ return if (a) 1 else 2 }"),
    ("Todo g()", "Todo { id: 1 }", "{ return Todo { id: 1 } }"),
    ("List<number> g()", "[1, 2]", "{ return [1, 2] }"),
    ("Markup g()", "<p>a: b</p>", "{ return <p>a: b</p> }"),
    ("T g<T>(T a)", "a", "{ return a }"),
    ("void g()", "save()", "{ save() }"),
    ("void g(number a)", "save(id: a)", "{ save(id: a) }"),
    ("never g()", "panic(\"a\")", "{ panic(\"a\") }"),
];

/// The same with an assignment, which only an arrow stands before.
const ASSIGNING: [(&str, &str, &str); 2] = [
    ("void g()", "n = 1", "{ n = 1 }"),
    ("void g()", "n += 1", "{ n += 1 }"),
];

/// What other languages have before the value.
const SIGNS: [&str; 2] = ["=>", "="];

/// The error over `written`, which starts at `start`: a sign and the value after it, or the sign
/// alone. The specification has the code to write, and no other words for it.
pub(super) fn no_block(start: usize, written: &str, right: &str) -> Diag {
    told(start, written, NoteId::WriteType.with([right]))
}

/// The error at the `sign` that starts at `start`, before braces that are there.
pub(super) fn no_sign(start: usize, sign: &str) -> Diag {
    told(start, sign, NoteId::RemoveIt.with([sign]))
}

/// The error of what's `written` where a `{` goes, with the advice `fix`.
fn told(start: usize, written: &str, fix: Arg) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([written]),
            fix,
        },
        start..start + written.len(),
        written,
    )
}

#[test]
fn a_function_with_an_arrow_and_a_value_is_one_error_that_writes_its_block() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for (header, value, block) in FUNCTIONS.into_iter().chain(ASSIGNING) {
            let signs = if value.starts_with("n ") {
                &SIGNS[..1]
            } else {
                &SIGNS[..]
            };
            for sign in signs {
                let body = format!("{sign} {value}");
                let written = format!("function {header} {body}");
                let followed = format!("function {header} {block}");
                let slip = Slip {
                    written: &written,
                    shown: block,
                    followed: &followed,
                };
                wrong.extend(misleads((Entry::File, text), slip, |start| {
                    no_block(start + "function ".len() + header.len() + 1, &body, block)
                }));
            }
        }
    }
    let all = FUNCTIONS.len() * SIGNS.len() + ASSIGNING.len();
    assert_none(&wrong, PLACES.len() * all);
}

/// "A whole part that stays as it was written may stand as `…`" (Compiler → 12. Diagnostics → How a
/// message's text is put together, step 4).
#[test]
fn a_long_value_after_an_arrow_is_left_out_of_the_advice() {
    let value = "first.second.third(one: 1, other: 2, another: 3)";
    let mut wrong = Vec::new();
    let rows = [
        ("number g()", "{ return … }", "{ return VALUE }"),
        ("void g()", "{ … }", "{ VALUE }"),
    ];
    for text in PLACES {
        for (header, shown, block) in rows {
            let written = format!("function {header} => {value}");
            let followed = format!("function {header} {}", block.replace("VALUE", value));
            let slip = Slip {
                written: &written,
                shown,
                followed: &followed,
            };
            wrong.extend(misleads((Entry::File, text), slip, |start| {
                let before = "function ".len() + header.len() + 1;
                no_block(start + before, &format!("=> {value}"), shown)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

/// With the braces there, the sign before them is all that's wrong.
#[test]
fn an_arrow_before_a_functions_braces_is_one_error_that_removes_it() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for header in ["number g(number a)", "void g()"] {
            for sign in SIGNS {
                for block in ["{ return a }", "{\n    save(a)\n    return a\n  }"] {
                    let input = text.replace('§', &format!("function {header} {sign} {block}"));
                    let right = text.replace('§', &format!("function {header} {block}"));
                    assert_eq!(check(Entry::File, &right).diags, [], "{right:?}");
                    let start = text.find('§').expect("a place");
                    let expected = no_sign(start + "function ".len() + header.len() + 1, sign);
                    let found = check(Entry::File, &input).diags;
                    if found != [expected] {
                        wrong.push(format!("{input:?}\n  {found:?}"));
                    }
                }
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 2 * SIGNS.len() * 2);
}

/// The next line starts a declaration, which is no value, so the value is what's missing.
#[test]
fn an_arrow_with_no_value_is_one_error_and_the_declaration_below_it_stays() {
    for sign in SIGNS {
        let input = format!("function number g() {sign}\nrecord R {{ string s }}\nnumber n = 1\n");
        let checked = check(Entry::File, &input);
        let start = "function number g() ".len();
        assert_eq!(
            checked.diags,
            [no_block(start, sign, "{ return … }")],
            "{input:?}"
        );
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1);
    }
}

/// The value is read, so a mistake of its own is told too, where it isn't on the arrow's line, and the
/// advice for the arrow doesn't copy it.
#[test]
fn a_mistake_in_the_value_after_an_arrow_is_still_an_error() {
    let input = "function number g(number a) =>\n  a ** 2\nnumber n = 1\n";
    let power = diag(
        S056 {
            instead: "math.pow(a, 2)",
        },
        at(input, "**", 0),
        "**",
    );
    let arrow = no_block(at(input, "=>", 0).start, "=>", "{ return … }");
    assert_parse(
        "mistake_in_the_value_after_a_functions_arrow",
        Entry::File,
        input,
        &[arrow, power],
    );
}

/// The type is missing too, a mistake of its own (`FunctionDecl = "function" ReturnType …`) that's told
/// on the name's line, and the value tells which one to write.
#[test]
fn a_function_with_an_arrow_and_no_type_is_told_the_type_of_its_value() {
    for (value, ty) in [("1", "number"), ("\"a\"", "string"), ("true", "boolean")] {
        let input = format!("function g()\n  => {value}\nnumber n = 1\n");
        let start = "function g()\n  ".len();
        let no_type = diag(
            S103 {
                name: "g",
                what: NoteId::ReturnType,
                fix: NoteId::WriteItBeforeTheName.with([format!("function {ty} g()")]),
            },
            "function ".len().."function g".len(),
            "g",
        );
        let arrow = no_block(
            start,
            &format!("=> {value}"),
            &format!("{{ return {value} }}"),
        );
        assert_eq!(
            check(Entry::File, &input).diags,
            [no_type, arrow],
            "{input}"
        );
        let right = format!("function {ty} g() {{ return {value} }}\nnumber n = 1\n");
        assert_eq!(check(Entry::File, &right).diags, [], "{right}");
    }
}

/// "An interface holds only functions" with no body (Types → Interfaces, `FunctionSig`), however
/// that's written.
#[test]
fn an_arrow_after_an_interfaces_function_is_a_body_that_it_cant_have() {
    for sign in SIGNS {
        let input = format!(
            "interface I {{\n  function number f() {sign} a + 1\n  function void g()\n}}\nnumber n = 1\n"
        );
        let checked = check(Entry::File, &input);
        let expected = diag(
            S101 {
                what: NoteId::ABody,
            },
            at(&input, sign, 0),
            sign,
        );
        assert_eq!(checked.diags, [expected], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2, "{input:?}");
    }
}

#[test]
fn the_tree_of_functions_with_an_arrow_keeps_their_values_and_what_stands_around_them() {
    let input = concat!(
        "function number add(number a, number b) => a + b\n",
        "record R { string s }\n",
        "store S {\n",
        "  mut number n = 1\n",
        "  function void up() => n += 1\n",
        "  function number get() = n\n",
        "}\n",
        "function void g() { f(() => 1) }\n",
    );
    let error = |body: &str, block| no_block(at(input, body, 0).start, body, block);
    let checked = assert_parse(
        "functions_with_an_arrow_body",
        Entry::File,
        input,
        &[
            error("=> a + b", "{ return a + b }"),
            error("=> n += 1", "{ n += 1 }"),
            error("= n", "{ return n }"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::STORE_DECL), 1);
}
