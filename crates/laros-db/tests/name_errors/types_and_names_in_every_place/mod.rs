//! "A type and a name written as in another language are one error, the same one wherever a type
//! and a name can stand" (Language specification → Declarations → Scope). So this is a table: each
//! form of `forms.rs` in each place of `places.rs`, with the errors the whole front end finds. What
//! the form declares and what's declared below it are both used, so losing one is an error too.
//!
//! The table is every form times every place, so a cell is only ever left out by name: one that
//! differs from the rest of its row is in [`RIGHT`] or [`LEFT_OUT`], with the spec's reason.

mod forms;
mod places;

use std::collections::BTreeSet;

use laros_diagnostics::Code;
use laros_syntax::{SyntaxKind, parse_file};

use self::forms::{Form, OTHERS, Slip, TYPE_FIRST};
use self::places::{CONFIG, PLACES, Place};
use crate::{Expected, Line, compare, error, fp};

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
    ("a setting's variable", "Map<string, int> a", NO_TEXT),
    ("a setting's variable", "List<string> a: string[]", NO_TEXT),
    ("a setting's variable", "List<Pick<User, \"s\">> a", NO_TEXT),
    ("a setting's variable", "List<User & Admin> a", NO_TEXT),
];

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
    all_cells().filter(|(place, form)| !is_one_of(LEFT_OUT, place, form))
}

fn is_one_of(different: &[Different], place: &Place, form: &Form) -> bool {
    different
        .iter()
        .any(|(name, written, _)| *name == place.name && *written == form.written)
}

/// Whether `form` in `place` gets a type with a text form instead of its own: "An `env` entry holds
/// text", so no list or map fits there, and no type that has to be declared but a union of texts
/// (Declarations → Scope).
fn gets_a_text_form(place: &Place, form: &Form) -> bool {
    let made = matches!(
        form.slip,
        Slip::Joined(..) | Slip::Record(..) | Slip::Fields(_) | Slip::Made(_)
    );
    let holds_others = ["List<", "Map<", "Set<"]
        .iter()
        .any(|of| form.right.starts_with(of));
    place.path == CONFIG && (made && !form.joins_texts() || holds_others)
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

/// The form in its place with its one error's text marked, and that error.
fn expected(place: &Place, form: &Form) -> (String, Expected) {
    let whole = format!("{}{}", place.words, form.written);
    let right = right(place, form);
    let is_first = TYPE_FIRST.iter().any(|f| f.written == form.written);
    // A value that's written holds a type, which `string` would be a guess at. `v()` doesn't tell
    // which, so it's `…`.
    let like = if place.has_a_value() {
        // The last one is the type of the value, as in `Map<string, any>`.
        match right.rsplit_once("string") {
            Some((before, after)) => format!("{before}…{after}"),
            None => right.clone(),
        }
    } else {
        right.clone()
    };
    let the_type_it_holds = format!(
        "Laros has no type for any value, so write the type it holds before the name, like \
         `{like}`."
    );
    let or_its_type = |fix: String| {
        if form.holds_anything {
            the_type_it_holds.clone()
        } else {
            fix
        }
    };
    let no_type_named = |name: &str, fix: &str| {
        let name = name.split('<').next().unwrap_or(name);
        let message = format!("no type named {name} is declared or imported");
        error(Code::F034, &message, fix)
    };
    // Of a type with no text form, `or` is what a place that may have it says.
    let unless_text = |value: &str, or: String| {
        if gets_a_text_form(place, form) {
            format!(
                "An environment variable holds text, so write one type that has a text form, like \
                 `{value}`."
            )
        } else {
            or
        }
    };
    // Neither the project's config nor its tokens hold a type, so there it's another file's.
    let declare_it = |like: &str, value: &str| {
        let or = if place.path == CONFIG {
            format!(
                "Declare it in another file, like `{like}`, import it, and write `{value}` here."
            )
        } else {
            format!("Declare it at the file's top level, like `{like}`, and write `{value}` here.")
        };
        unless_text(value, or)
    };
    // Of a type that has to be declared, what's marked is what the advice replaces: the type where
    // only that is wrong.
    let declared = |ty: &'static str| {
        if is_first {
            let value = right.trim_start_matches(place.words);
            (ty, value.trim_end_matches(" a"))
        } else {
            (whole.as_str(), right.as_str())
        }
    };
    let (at, error) = match form.slip {
        Slip::Order => (
            whole.as_str(),
            error(
                Code::S104,
                &format!("`{whole}` is in TypeScript's order: in Laros the type comes first"),
                &unless_text(&right, or_its_type(format!("Write `{right}`."))),
            ),
        ),
        Slip::Twice => {
            let fix = format!("Write `{right}`.");
            let error = error(Code::S174, "the type of `a` is written twice", &fix);
            let ty = form.right.trim_end_matches(" a");
            // Of two types that differ, either may be the right one.
            let same = whole == format!("{right}: {ty}");
            let error = if same {
                error.rewritten_as(&right)
            } else {
                error
            };
            (whole.as_str(), error)
        }
        Slip::Type(written, laros) => (
            written,
            error(
                Code::S152,
                &format!("`{written}` is how TypeScript writes this type"),
                &unless_text(
                    right.trim_end_matches(" a"),
                    or_its_type(format!("Write `{laros}`.")),
                ),
            ),
        ),
        Slip::Joined(types, members) => {
            let (at, value) = declared(types);
            let message =
                format!("`{types}` isn't a type: `|` joins types only where a `union` is declared");
            let fix = declare_it(&format!("union Value = {members}"), value);
            (at, error(Code::S153, &message, &fix))
        }
        Slip::Record(ty, record) => {
            let (at, value) = declared(ty);
            let message = format!("`{ty}` isn't a type: a record is declared, and has a name");
            let fix = declare_it(record, value);
            (at, error(Code::S172, &message, &fix))
        }
        Slip::Word(word) => {
            // With no value either, the type is an example.
            let written = if form.names_no_type() { &like } else { &right };
            (
                word,
                error(
                    Code::S156,
                    &format!("Laros has no `{word}`"),
                    &unless_text(
                        &right,
                        or_its_type(format!("Write a type, like {written}.")),
                    ),
                ),
            )
        }
        Slip::NoType(word) => (
            word,
            error(
                Code::S150,
                &format!("`{word}` isn't a type, and a declaration starts with its type"),
                &format!("Write it like `{right}`."),
            ),
        ),
        Slip::Named(name, laros) => {
            let fix = unless_text("string", format!("Write `{laros}`."));
            (name, no_type_named(name, &fix))
        }
        Slip::Nameless(name) => (
            name,
            no_type_named(
                name,
                "Laros has no type for any value, so write the type it holds.",
            ),
        ),
        // After a name, what's wrong is the whole of both, as for a union.
        Slip::Fields(ty) => {
            let (at, value) = if is_first {
                (ty, "string")
            } else {
                (whole.as_str(), right.as_str())
            };
            let message =
                format!("`{ty}` isn't a type: Laros doesn't make one type out of another");
            let fix = unless_text(value, fields_it_has());
            (at, error(Code::S153, &message, &fix))
        }
        Slip::Made(ty) => (
            ty,
            no_type_named(ty, &unless_text("string", fields_it_has())),
        ),
        Slip::Marks(ty, marks) => (
            marks,
            error(
                Code::S105,
                &format!("`{ty}{marks}` has a `?` too many: a type takes one"),
                &format!("Write `{ty}?`."),
            ),
        ),
        Slip::Void => (
            "void",
            error(
                Code::S102,
                "`a` can't have the type `void`: there would be nothing to put in it",
                "Write the type of the value it holds, or remove `a`.",
            ),
        ),
    };
    (whole.replacen(at, &format!("«{at}»"), 1), error)
}

fn fields_it_has() -> String {
    String::from("Declare a record with the fields it has.")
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
        let (marked, error) = if is_one_of(RIGHT, place, form) {
            (format!("{}{}", place.words, form.written), None)
        } else {
            let (marked, error) = expected(place, form);
            (marked, Some(error))
        };
        let errors: Vec<Expected> = error.into_iter().collect();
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
            Slip::Record(_, record) => types.push_str(&format!("{record}\n")),
            Slip::Order
            | Slip::Twice
            | Slip::Type(..)
            | Slip::Word(_)
            | Slip::NoType(_)
            | Slip::Named(..)
            | Slip::Nameless(_)
            | Slip::Fields(_)
            | Slip::Made(_)
            | Slip::Marks(..)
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
/// them: it's `type User`, or a case's name.
#[test]
fn every_node_of_the_grammar_with_a_type_and_a_name_is_a_place_of_the_table() {
    let grammar = include_str!("../../../../laros-syntax/laros.ungram");
    let of_grammar: BTreeSet<String> = grammar
        .split("\n\n")
        .filter_map(|rule| {
            let (name, parts) = rule.split_once(" =\n")?;
            let name = name.lines().last()?;
            let holds = parts.contains("Type? NameDef?") && name != "UnionMember";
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
