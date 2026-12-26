//! A declaration with one everyday mistake, `newtype Email = string`, `limit := 3` or an interface
//! of fields, still declares its name: "one mistake gives one message" (Compiler → 12. Diagnostics
//! → What stops a flood of follow-on errors), so its uses add no errors (Language specification →
//! Declarations → Scope, the table of types and names written as in another language).

use laros_diagnostics::{
    messages::{S101, S104, S175, S178, S204},
    words::Place::Between,
};

use crate::{Expected, assert_errors, assert_undeclared, error, no_type, of_word, unknown_or_text};

/// The name a mistake's declaration has, the declaration with its marks, and its one error.
struct Slip {
    name: &'static str,
    file: &'static str,
    expected: Expected,
}

fn slips() -> [Slip; 6] {
    let slip = |name, file, expected| Slip {
        name,
        file,
        expected,
    };
    let newtype = || error(S178::Parentheses {});
    let no_walrus = || of_word(":=", Between);
    [
        slip(
            "Email",
            "«newtype Email = string»\n",
            newtype().rewriting(" = string", "(string)"),
        ),
        slip("Email", "«newtype Email =»\n", newtype()),
        slip(
            "limit",
            "«number limit: number» = 3\n",
            error(S104::Twice {
                right: "number limit",
            })
            .without(": number"),
        ),
        slip(
            "limit",
            "number limit «:=» 3\n",
            no_walrus().rewritten_as("="),
        ),
        slip("limit", "limit «:=» 3\n", no_walrus()),
        slip(
            "Shape",
            "union Shape«»\n  Circle\n  Square\n",
            error(S204::EqualsSign {}),
        ),
    ]
}

/// A function that uses the name a slip declares, as each of its kinds is used. The name is known by
/// the slip alone: with nothing to declare it, it's an error where it's marked here.
#[track_caller]
fn uses(name: &str) -> String {
    let marked = match name {
        "Email" => "function «Email» f(List<«Email»> l) { return Email(\"a\") }\n",
        "limit" => "function number f() { return «limit» * 2 }\n",
        _ => "function «Shape» f(«Shape» s) { return Circle }\n",
    };
    assert_undeclared(&[("lib/a.lr", marked)]);
    marked.replace(['«', '»'], "")
}

#[test]
fn the_uses_of_a_name_declared_with_a_slip_have_no_error() {
    for slip in slips() {
        println!("{}", slip.file);
        let file = format!("{}{}", slip.file, uses(slip.name));
        assert_errors(&[("lib/a.lr", &file)], &[slip.expected]);
    }
}

/// The error is in the file that declares the name.
#[test]
fn an_import_of_a_name_declared_with_a_slip_has_no_error() {
    for slip in slips() {
        println!("{}", slip.file);
        let using = format!(
            "import {{ {0} }} from \"./b\"\n{1}",
            slip.name,
            uses(slip.name)
        );
        assert_errors(
            &[("lib/b.lr", slip.file), ("lib/a.lr", &using)],
            &[slip.expected],
        );
    }
}

/// An interface of fields is a type: it's one error, and what's typed by it has none.
#[test]
fn an_interface_of_fields_is_declared_for_the_types_that_name_it() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "«interface User { name: string; age?: number }»\n",
                "record Row { User user; List<User> more }\n",
                "function User? f(User u) { return «wrong1» }\n",
            ),
        )],
        &[error(S175::Fields {}), unknown_or_text("wrong1")],
    );
}

/// An `interface` says nothing of its functions but what they take and give, so the whole attribute goes, and the
/// names in it with it.
#[test]
fn a_name_in_an_attribute_that_an_interfaces_function_cant_have_is_no_second_error() {
    assert_errors(
        &[(
            "lib/a.lr",
            "interface Named {\n  «@reads(Nope)» function string name(«Ghost» a)\n}\n",
        )],
        &[
            error(S101::AnythingElse {}).rewritten_with(" ", ""),
            no_type("Ghost"),
        ],
    );
}
