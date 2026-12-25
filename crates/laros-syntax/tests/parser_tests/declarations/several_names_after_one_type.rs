//! `int a = 1, b = 2`, as in Java, C# and C: a declaration for each, "with the type on each line.
//! Again it's one error, over the whole line, and every name counts as declared", and "`int a, b`
//! with no values is the same error, in a component's or a page's body too" (Language specification
//! → Declarations → The order of parts).

use laros_diagnostics::Code;

use super::several_declarations_in_one::{PLACES, names_declared};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// Java, C# and C write one type for several names: the type, the names, and the declaration of
/// each in Laros, which has the type again.
pub(super) const WITH_A_TYPE: [(&str, &str, &[&str]); 15] = [
    ("number", "a = 1, b = 2", &["number a = 1", "number b = 2"]),
    ("int", "a = 1, b = 2", &["number a = 1", "number b = 2"]),
    (
        "int",
        "a = 1, b = 2, c = 3",
        &["number a = 1", "number b = 2", "number c = 3"],
    ),
    (
        "int",
        "a = 1,\n    b = 2",
        &["number a = 1", "number b = 2"],
    ),
    (
        "String",
        "a = \"x\", b = \"y\"",
        &["string a = \"x\"", "string b = \"y\""],
    ),
    (
        "boolean",
        "a = true, b = false",
        &["boolean a = true", "boolean b = false"],
    ),
    ("int", "a, b", &["number a = 0", "number b = 0"]),
    ("int?", "a, b", &["number? a = null", "number? b = null"]),
    ("int", "a = 1, b", &["number a = 1", "number b = 0"]),
    (
        "string[]",
        "a = [], b = []",
        &["List<string> a = []", "List<string> b = []"],
    ),
    (
        "Todo",
        "a = first(), b = last()",
        &["Todo a = …", "Todo b = …"],
    ),
    // "What the advice already puts right, like the quotes of `'x'`, isn't an error beside it."
    (
        "string",
        "a = 'x', b = 'y'",
        &["string a = \"x\"", "string b = \"y\""],
    ),
    ("string", "a, b", &["string a = \"\"", "string b = \"\""]),
    (
        "List<string>",
        "a, b",
        &["List<string> a = []", "List<string> b = []"],
    ),
    (
        "Todo?",
        "a = null, b = null",
        &["Todo? a = null", "Todo? b = null"],
    ),
];

/// The one error over the whole declaration, `written`, which starts at `start`.
pub(super) fn one_name_only(start: usize, written: &str, declarations: &[String]) -> Diag {
    let quoted: Vec<String> = declarations.iter().map(|d| format!("`{d}`")).collect();
    let (last, others) = quoted.split_last().expect("a declaration");
    diag(
        Code::S182,
        start..start + written.len(),
        written,
        "a declaration declares one name, and this one declares several",
        &format!(
            "Write a declaration for each: {} and {last}.",
            others.join(", ")
        ),
    )
}

/// "The same, with the type on each line. Again it's one error, over the whole line."
#[test]
fn several_names_after_one_type_are_one_error_that_writes_a_declaration_for_each() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (entry, text, may_change) in PLACES {
        for kept in ["", "mut "] {
            if !kept.is_empty() && !may_change {
                continue;
            }
            for (ty, names, declarations) in WITH_A_TYPE {
                all += 1;
                let written = format!("{kept}{ty} {names}");
                let right = format!("{kept}number a = 1");
                let declarations: Vec<String> =
                    declarations.iter().map(|d| format!("{kept}{d}")).collect();
                wrong.extend(differs((entry, text), &written, &right, |start| {
                    one_name_only(start, &written, &declarations)
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn every_name_after_one_type_is_declared() {
    let mut wrong = Vec::new();
    for (entry, text, _) in PLACES {
        for (ty, names, declarations) in WITH_A_TYPE {
            let written = format!("{ty} {names}");
            let declared = names_declared((entry, text), &written);
            if declared != ["a", "b", "c"][..declarations.len()] {
                wrong.push(format!("{written:?} in {text:?}\n  {declared:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WITH_A_TYPE.len());
}

/// A type that the file declares or imports is a type wherever it stands, so words that start with
/// its name are no text.
#[test]
fn several_names_with_no_values_after_a_type_of_yours_are_the_same_error_in_every_body() {
    let bodies = [
        "component A() {\n  §\n  <p>a</p>\n}\n",
        "page Home() {\n  <p>a</p>\n  §\n  <p>b</p>\n}\n",
        "component A(boolean z) {\n  if (z) {\n    §\n    <p>a</p>\n  }\n}\n",
        "function void f() {\n  §\n  g()\n}\n",
        "store S {\n  §\n  mut number n = 1\n}\n",
    ];
    // What gives the file the type: above the body, and below it.
    let types = [
        ("", "record Todo { string s }\n"),
        ("record Todo { string s }\n", ""),
        ("", "union Todo = Open | Done\n"),
        ("import { Todo } from \"./todos\"\n", ""),
    ];
    let mut wrong = Vec::new();
    for body in bodies {
        for (above, below) in types {
            for kept in ["", "mut "] {
                let text = format!("{above}{body}{below}");
                let written = format!("{kept}Todo a, b");
                let right = format!("{kept}Todo a = v()");
                let declarations = [format!("{kept}Todo a = …"), format!("{kept}Todo b = …")];
                let place = (Entry::File, text.as_str());
                wrong.extend(differs(place, &written, &right, |start| {
                    one_name_only(start, &written, &declarations)
                }));
                assert_eq!(names_declared(place, &written), ["a", "b"], "{text:?}");
            }
        }
    }
    assert_none(&wrong, 2 * bodies.len() * types.len());
}

/// "Words typed there, like `Hello there`, are reported as text in the wrong place, once for the
/// whole line" (Markup → Text, rule 2). With no type of the name in the file, `Todo a, b` can't be
/// told from a greeting.
#[test]
fn words_with_a_comma_that_start_with_no_type_are_text_in_the_wrong_place() {
    for line in ["Hello there, you", "Todo a, b"] {
        let input = format!("component A() {{\n  {line}\n  <p>a</p>\n}}\n");
        let expected = diag(
            Code::S024,
            at(&input, line, 0),
            line,
            &format!("`{line}` is text in the wrong place: a body's top level is code"),
            &format!(
                "Put it inside a tag, like <p>{line}</p>, or write it as a string: \"{line}\"."
            ),
        );
        assert_eq!(check(Entry::File, &input).diags, [expected]);
    }
}

/// "A whole part that stays as it was written may stand as `…`" (Compiler → 12. Diagnostics → How a
/// message's text is put together, rule 4), so a slip in it is still there afterwards. It's recorded with
/// its own error, which shows when the declarations are right.
#[test]
fn a_value_that_the_advice_writes_as_dots_keeps_its_own_errors() {
    let input = "List<string> a = ['x', 'y'], b = []\n";
    let quotes = |written: &str| {
        let right = written.replace('\'', "\"");
        diag(
            Code::S006,
            at(input, written, 0),
            written,
            &format!("strings use double quotes, and {written} uses single ones"),
            &format!("Write {right}. laros fix writes it."),
        )
        .safe(&right)
    };
    let declarations = ["List<string> a = …", "List<string> b = []"].map(str::to_owned);
    let several = one_name_only(0, input.trim_end(), &declarations);
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, std::slice::from_ref(&several));
    assert_eq!(checked.found, [several, quotes("'x'"), quotes("'y'")]);
}
