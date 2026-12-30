//! "A type and a name written as in another language are one error, the same one wherever a type
//! and a name can stand" (Language specification → Declarations → Scope). So this is a table: each
//! form of `forms.rs` in each place of `places.rs`, with the errors the whole front end finds. What
//! the form declares and what's declared below it are both used, so losing one is an error too.
//!
//! The table is every form times every place, so a cell is only ever left out by name: one that
//! differs from the rest of its row is in [`RIGHT`] or [`LEFT_OUT`], with the spec's reason.
//!
//! One place has an error of its own for a type that isn't Laros's: a variable of `env`, which has to have a
//! text form ([`no_text_form`]).

mod forms;
mod places;

use std::collections::BTreeSet;

use laros_diagnostics::{
    Message,
    messages::{G008, S102, S104},
    words,
};
use laros_syntax::{SyntaxKind, parse_file};

use crate::{
    Expected, Line, compare, error, fp, joined_types, no_foreign_type, no_type_near, of_word,
    sign_behind,
};

use self::forms::{Form, OTHERS, Slip, TYPE_FIRST};
use self::places::{CONFIG, PLACES, Place};

/// The file with the types of a place whose own file takes none.
const TYPES: &str = "lib/types.lr";

/// A cell that isn't as the rest of its row: the place, the form, and the spec's reason.
type Different = (&'static str, &'static str, &'static str);

/// The cells with no error.
const RIGHT: &[Different] = &[(
    "a function's return type",
    "void a",
    "`void` is \"written as a return type, and as a type argument\" (Types → Writing types, rule 4)",
)];

const NO_FUNCTION: &str = "a cookie's type \"must be a type that can travel\", and a metric's is \
                           one of three (Declarations → Other declarations, rules 3 and 7)";

const NO_TEXT: &str = "an `env` value may be of \"any type with a text form\", so it's no list, no map \
                       and no function (API reference → 5.2 The text-form rule)";

const NO_TEXT_IN_A_TAG: &str = "each parameter of a tag \"is a type with a text form\", so it's no list and no \
                                function (Declarations → Other declarations, rule 1)";

const TWO_PATTERNS: &str = "a `|` stands between two patterns, `SinglePattern { \"|\" SinglePattern }`, and `string` in \
                            front of it is a whole one (Patterns → Grammar)";

/// The cells the table has none of, since the form's type can't be the place's, however it's
/// written.
const LEFT_OUT: &[Different] = &[
    ("a cookie", "() => string[] a", NO_FUNCTION),
    ("a cookie", "a: () => string", NO_FUNCTION),
    ("a metric", "() => string[] a", NO_FUNCTION),
    ("a metric", "a: () => string", NO_FUNCTION),
    ("a setting's variable", "() => string[] a", NO_TEXT),
    ("a setting's variable", "a: () => string", NO_TEXT),
    ("a setting's variable", "List<string[]> a", NO_TEXT),
    ("a setting's variable", "List<Vec<string>> a", NO_TEXT),
    ("a setting's variable", "List<int> a", NO_TEXT),
    ("a setting's variable", "a: List<string>", NO_TEXT),
    ("a setting's variable", "a?: List<string>", NO_TEXT),
    ("a setting's variable", "Map<string, int> a", NO_TEXT),
    ("a tag's parameter", "a: () => string", NO_TEXT_IN_A_TAG),
    ("a tag's parameter", "a: List<string>", NO_TEXT_IN_A_TAG),
    ("a tag's parameter", "a?: List<string>", NO_TEXT_IN_A_TAG),
    (
        "a function's return type",
        "list<string> a",
        "`function list<` starts a function called `list`, with its type parameters",
    ),
    ("a pattern", "string | null a", TWO_PATTERNS),
    ("a pattern", "string | undefined a", TWO_PATTERNS),
    ("a pattern", "string | number a", TWO_PATTERNS),
    ("a pattern", "string | number | null a", TWO_PATTERNS),
];

/// The places where a type in lowercase that nobody has "reads as something else", as rule 7 lists them: "a type
/// in a body before a name without a value" and "a case in a pattern" (Lexical structure → Names).
const ONLY_KNOWN_TYPES: [&str; 3] = ["a `ref`", "a timer's variable", "a pattern"];

/// Each form in each place.
fn all_cells() -> impl Iterator<Item = (&'static Place, &'static Form)> {
    PLACES.iter().flat_map(|place| {
        let others = if place.type_first { &[] } else { OTHERS };
        TYPE_FIRST
            .iter()
            .chain(others)
            .map(move |form| (place, form))
    })
}

/// Each cell of the table.
fn cells() -> impl Iterator<Item = (&'static Place, &'static Form)> {
    all_cells().filter(|(place, form)| {
        let reads_as_another =
            matches!(form.slip, Slip::Near(..)) && ONLY_KNOWN_TYPES.contains(&place.name);
        !reads_as_another && !is_one_of(LEFT_OUT, place, form)
    })
}

fn is_one_of(different: &[Different], place: &Place, form: &Form) -> bool {
    different
        .iter()
        .any(|(name, written, _)| *name == place.name && *written == form.written)
}

/// Whether `form` in `place` gets a type with a text form instead of its own: "An `env` entry holds
/// text", and so does a tag's parameter, so no list, map or function fits there, and no record or union of types that
/// has to be declared (Declarations → Scope).
fn gets_a_text_form(place: &Place, form: &Form) -> bool {
    let made = matches!(form.slip, Slip::Joined(..));
    let holds_others = ["List<", "Map<", "Set<", "() =>"]
        .iter()
        .any(|of| form.right.starts_with(of));
    let ty = form.right.trim_end_matches(" a").trim_end_matches('?');
    let is_a_record = form.beside.contains(&format!("record {ty} "));
    place.holds_text && (made || holds_others || is_a_record)
}

/// The form as Laros writes it in `place`: the value's words, then its type and its name.
fn right(place: &Place, form: &Form) -> String {
    if gets_a_text_form(place, form) {
        let question = if form.right.ends_with("? a") { "?" } else { "" };
        return format!("string{question} a");
    }
    let changes = if form.changes() && place.may_change {
        "mut "
    } else {
        ""
    };
    format!("{}{changes}{}", place.words, form.right)
}

/// The project of `place` with `written` in it, whose own file is the last. The `types` it names, one
/// line each, stand in that file too, or in another that it imports them from if it takes none.
fn project(place: &Place, types: &str, written: &str) -> [(&'static str, String); 2] {
    let file = place.file.replace('§', written);
    if place.path != CONFIG {
        return [
            (TYPES, String::new()),
            (place.path, format!("{file}{types}")),
        ];
    }
    let names: Vec<&str> = types
        .lines()
        .filter_map(|line| line.split(' ').nth(1))
        .collect();
    let import = if names.is_empty() {
        String::new()
    } else {
        format!("import {{ {} }} from \"~/lib/types\"\n", names.join(", "))
    };
    [
        (TYPES, String::from(types)),
        (place.path, format!("{import}{file}")),
    ]
}

/// What `errors` expects of `files`, and what the front end finds, as [`compare`] gives them.
fn compared(files: &[(&'static str, String)], errors: &[Expected]) -> (Vec<Line>, Vec<Line>) {
    let files: Vec<(&str, &str)> = files.iter().map(|(p, text)| (*p, text.as_str())).collect();
    compare(&files, errors)
}

/// The types with a sign of another language that keep its error in `env` too: written as that says, each is a
/// `string?`, which a variable can have.
const MAY_BE_MISSING: [&str; 2] = ["string «| null»", "string «| undefined»"];

/// The error over all of `ty`, the type of a variable of `env` that isn't one of Laros's. What its sign's own
/// error says to write, a list or a union that has to be declared, wouldn't do there.
fn no_text_form(ty: &str) -> Expected {
    if ty.ends_with("[]") {
        error(G008::List { r#type: "List" })
    } else {
        error(G008::Other { r#type: ty })
    }
}

/// The form in its place with its errors' text marked, and those errors: one, but where another language's
/// type holds another.
fn expected(place: &Place, form: &Form) -> (String, Vec<Expected>) {
    if let Slip::Named(names) = form.slip {
        let mut marked = String::from(place.words);
        let mut rest = form.written;
        for name in names {
            let (before, after) = rest.split_once(name).expect("the name is in the form");
            marked.push_str(&format!("{before}«{name}»"));
            rest = after;
        }
        let errors = names.iter().map(|name| no_foreign_type(name)).collect();
        return (format!("{marked}{rest}"), errors);
    }
    let signs = if let Slip::Type(ty, laros) = form.slip {
        Some((ty, sign_behind(ty, laros)))
    } else if let Slip::Joined(ty, _) = form.slip {
        Some((ty, joined_types()))
    } else {
        None
    };
    if let Some((ty, error)) = signs {
        if place.path == CONFIG && !MAY_BE_MISSING.contains(&ty) {
            let ty = ty.replace(['«', '»'], "");
            let error = no_text_form(&ty);
            let marked = form.written.replacen(&ty, &format!("«{ty}»"), 1);
            return (format!("{}{marked}", place.words), vec![error]);
        }
        let marked = form.written.replacen(&ty.replace(['«', '»'], ""), ty, 1);
        return (format!("{}{marked}", place.words), vec![error]);
    }
    if let Slip::OrderAlone(names) = form.slip {
        let mut marked = form.written.to_owned();
        let mut errors = vec![error(S104::VariableWithALongerType {})];
        for name in names {
            marked = marked.replacen(name, &format!("«{name}»"), 1);
            errors.push(no_foreign_type(name));
        }
        return (format!("{}«{marked}»", place.words), errors);
    }
    let (at, error) = match form.slip {
        Slip::Order => {
            let right = form.right;
            let is_one_name = !form.written.contains(['<', '(']);
            let message = if is_one_name {
                Message::from(S104::Variable { right })
            } else {
                S104::VariableWithALongerType {}.into()
            };
            (form.written, error(message).rewritten_as(right))
        }
        Slip::Twice => {
            let right = form.right;
            let second = form.written.strip_prefix(right).expect("a type behind it");
            let error = error(S104::Twice { right }).without(second);
            (form.written, error)
        }
        // The quick fix takes the word out with the space behind it.
        Slip::Word("final") => {
            let error = of_word("final", words::Place::Statement);
            ("final", error.rewritten_with(" ", ""))
        }
        Slip::Word(word) => (word, of_word(word, words::Place::Statement)),
        Slip::Type(..) | Slip::Joined(..) | Slip::Named(_) | Slip::OrderAlone(_) => {
            unreachable!("these have their errors already")
        }
        Slip::Near(name, near) => (name, no_type_near(name, near)),
        Slip::Void => ("void", error(S102 { name: "a" })),
    };
    let marked = form.written.replacen(at, &format!("«{at}»"), 1);
    (format!("{}{marked}", place.words), vec![error])
}

/// Fails with every cell in `wrong`, if there's one.
#[track_caller]
fn assert_none(wrong: &[String]) {
    let all = cells().count();
    assert!(
        wrong.is_empty(),
        "{} of {all} cells are wrong:\n\n{}",
        wrong.len(),
        wrong.join("\n\n")
    );
}

#[test]
fn a_type_and_a_name_of_another_language_are_the_same_one_error_in_every_place() {
    let mut wrong = Vec::new();
    for (place, form) in cells() {
        let (marked, errors) = if is_one_of(RIGHT, place, form) {
            (format!("{}{}", place.words, form.written), Vec::new())
        } else {
            expected(place, form)
        };
        let (found, expected) = compared(&project(place, form.beside, &marked), &errors);
        if found != expected {
            wrong.push(format!(
                "{}: {}\n  expected {expected:?}\n  found    {found:?}",
                place.name, form.written
            ));
        }
    }
    assert_none(&wrong);
}

/// The nodes around each name that the file of `place` declares, and the name.
fn names_declared(place: &Place, types: &str, written: &str) -> Vec<String> {
    let [_, (path, text)] = project(place, types, written);
    parse_file(&fp(path), &text)
        .syntax()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
        .map(|name| {
            let around: Vec<String> = name
                .ancestors()
                .skip(1)
                .map(|node| format!("{:?}", node.kind()))
                .collect();
            format!("{} in {}", name.text(), around.join(" in "))
        })
        .collect()
}

#[test]
fn a_type_and_a_name_of_another_language_leave_every_declaration_where_it_was_meant() {
    let mut wrong = Vec::new();
    for (place, form) in cells() {
        let whole = format!("{}{}", place.words, form.written);
        let written = names_declared(place, form.beside, &whole);
        let meant = names_declared(place, form.beside, &right(place, form));
        if written != meant {
            wrong.push(format!(
                "{}: {}\n  meant    {meant:?}\n  declared {written:?}",
                place.name, form.written
            ));
        }
    }
    assert_none(&wrong);
}

/// "Its advice is what works in Laros": written as it says, the file has no error at all.
#[test]
fn what_the_advice_writes_has_no_error_in_any_place() {
    let mut wrong = Vec::new();
    for (place, form) in cells() {
        let mut types = String::from(form.beside);
        match form.slip {
            _ if gets_a_text_form(place, form) => {}
            Slip::Joined(_, members) => types.push_str(&format!("union Value = {members}\n")),
            Slip::Order
            | Slip::OrderAlone(_)
            | Slip::Twice
            | Slip::Type(..)
            | Slip::Word(_)
            | Slip::Named(_)
            | Slip::Near(..)
            | Slip::Void => {}
        }
        let (found, _) = compared(&project(place, &types, &right(place, form)), &[]);
        if !found.is_empty() {
            wrong.push(format!("{}: {}\n  {found:?}", place.name, form.written));
        }
    }
    assert_none(&wrong);
}

#[test]
fn each_cell_that_differs_from_its_row_is_a_form_in_a_place() {
    let all: BTreeSet<(&str, &str)> = all_cells()
        .map(|(place, form)| (place.name, form.written))
        .collect();
    for (place, written, reason) in RIGHT.iter().chain(LEFT_OUT) {
        assert!(
            all.contains(&(*place, *written)),
            "no cell is {place}: {written}, which differs because {reason}"
        );
    }
}

/// The nodes of the grammar that hold a type and then a name. A union's member has only one of
/// them: it's `type User`, or a case's name. And a loop's item that isn't written as in Laros is a mistake
/// of the whole header.
#[test]
fn every_node_of_the_grammar_with_a_type_and_a_name_is_a_place_of_the_table() {
    let grammar = include_str!("../../../../laros-syntax/laros.ungram");
    let of_grammar: BTreeSet<String> = grammar
        .split("\n\n")
        .filter_map(|rule| {
            let (name, parts) = rule.split_once(" =\n")?;
            let name = name.lines().last()?;
            let is_left_out = ["UnionMember", "ForStmt", "MarkupFor"].contains(&name);
            let holds = parts.contains("Type? NameDef?") && !is_left_out;
            holds.then(|| screaming(name))
        })
        .collect();
    let of_table: BTreeSet<String> = PLACES
        .iter()
        .map(|place| {
            let names = names_declared(place, "", &format!("{}string a", place.words));
            let of_a = names.iter().find_map(|name| name.strip_prefix("a in "));
            let around = of_a.unwrap_or_else(|| panic!("{} declares no `a`", place.name));
            around.split(" in ").next().unwrap_or(around).to_owned()
        })
        .collect();
    assert_eq!(of_table, of_grammar);
}

/// `ValueDecl` as its node kind is named, `VALUE_DECL`.
fn screaming(name: &str) -> String {
    let mut kind = String::new();
    for (i, c) in name.char_indices() {
        if i > 0 && c.is_uppercase() {
            kind.push('_');
        }
        kind.extend(c.to_uppercase());
    }
    kind
}
