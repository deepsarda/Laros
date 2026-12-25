//! `record Admin extends User { string role }`: "Nothing inherits" (Language specification → Types → No
//! classes), so what the header names is an error node of its own. Everything else is as in the
//! declaration without it: its name, its type parameters, its fields or cases, and what stands around it.

use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::{outline, shape};
use crate::{Entry, check};

/// Where a type is declared.
const PLACES: [&str; 4] = [
    "§\n",
    "record R { string s }\n§\nfunction void f() { g() }\n",
    "export §\n\nnumber a = 1\n",
    "function void f() { g() }\n§",
];

/// Declarations with `¶` for what they build on.
const RECORDS_AND_INTERFACES: [&str; 6] = [
    "record Admin¶ { string role }",
    "record Admin¶ { string role; number age = 1 }",
    "record Admin¶ {\n  string role\n  @length(max: 5) string? note\n}",
    "record Page<T>¶ { List<T> items }",
    "record Admin¶ { }",
    "interface Solid¶ { function number volume() }",
];

/// The others have no such form in any language, so only the words are read, and on the same line.
const OTHERS: [&str; 3] = [
    "union Shape¶ = Circle(number radius) | Dot",
    "newtype Email¶(string)",
    "store Cart¶ { mut number count = 0; function void add() { count += 1 } }",
];

/// What another language writes there.
const WITH_WORDS: [&str; 6] = [
    "extends User",
    "implements Named",
    "extends A, B",
    "extends User implements A, B",
    "extends Base<string>",
    "extends db.Row",
];

const WITH_A_COLON: [&str; 2] = [": User", ": User, INamed"];

#[test]
fn what_a_record_or_an_interface_builds_on_is_an_error_node_and_nothing_else_changes() {
    let bases = [&WITH_WORDS[..], &WITH_A_COLON].concat();
    let mut wrong = Vec::new();
    for declaration in RECORDS_AND_INTERFACES {
        for base in &bases {
            for gap in [" ", "\n  "] {
                wrong.extend(differences(declaration, gap, base));
            }
        }
    }
    let texts = PLACES.len() * RECORDS_AND_INTERFACES.len() * bases.len() * 2;
    assert_none(&wrong, texts);
}

#[test]
fn what_another_type_or_a_store_builds_on_is_an_error_node_and_nothing_else_changes() {
    let mut wrong = Vec::new();
    for declaration in OTHERS {
        for base in WITH_WORDS {
            wrong.extend(differences(declaration, " ", base));
        }
    }
    assert_none(&wrong, PLACES.len() * OTHERS.len() * WITH_WORDS.len());
}

/// `declaration` in each place where its tree with `base` differs from the one without it by more than
/// one error node with `base` in it.
fn differences(declaration: &str, gap: &str, base: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    for place in PLACES {
        let with = |bases: &str| place.replace('§', &declaration.replace('¶', bases));
        let written = check(Entry::File, &with(&format!("{gap}{base}"))).root();
        let meant = check(Entry::File, &with(""));
        assert_eq!(meant.diags, []);
        let errors: Vec<String> = written
            .descendants()
            .filter(|node| node.kind() == SyntaxKind::ERROR)
            .map(|node| node.text().to_string().trim().to_owned())
            .collect();
        if errors != [base] || outline(&written) != outline(&meant.root()) {
            wrong.push(format!("{written}: {}", shape(&written)));
        }
    }
    wrong
}

#[test]
fn the_tree_of_a_record_and_an_interface_that_build_on_others() {
    let input = concat!(
        "record Admin extends User, Base<string> { string role }\n",
        "interface Solid\n",
        "  extends Shape {\n",
        "  function number volume()\n",
        "}\n",
    );
    assert_eq!(
        shape(&check(Entry::File, input).root()),
        concat!(
            "SOURCE_FILE[",
            "RECORD_DECL[record NAME_DEF[Admin] ERROR[extends User , Base < string >] ",
            "{ FIELD_DECL[NAME_TYPE[string] NAME_DEF[role]] }] ",
            "INTERFACE_DECL[interface NAME_DEF[Solid] ERROR[extends Shape] ",
            "{ FUNCTION_DECL[function NAME_TYPE[number] NAME_DEF[volume] PARAM_LIST[( )]] }]",
            "]"
        )
    );
}
