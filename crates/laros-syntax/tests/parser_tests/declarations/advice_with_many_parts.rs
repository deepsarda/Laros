//! Advice that writes a part for each part of what was written: a field, a case, a parameter, a name
//! to import. "Code it tells you to write stands there whole, up to 300 characters, since people
//! copy it; longer code is cut there with `…`", and "a part is never broken off in the middle before
//! that limit" (Compiler → 12. Diagnostics → How a message's text is put together, step 4). So
//! however many fields or names a list has, the advice doesn't stop after the first ones.

use laros_diagnostics::{
    Arg, Message, NoSource, NoteId,
    messages::{S020, S108, S109, S153, S156, S172, S175, S179, S181, S182},
};

use crate::around::assert_none;
use crate::{Diag, Entry, at, check, diag, diag_in_full};

/// A mistake that has any number of parts, in a file with one declaration after it.
struct Form {
    /// The text, with `§` for all its parts.
    text: &'static str,
    /// What the error says, with a `¶` for the code that it quotes, and one for the code to write.
    message: Message,
    /// The error's place, where `§` is all the parts and `¤` the first one.
    place: &'static str,
    /// The code that the message quotes, written as the place is.
    quoted: &'static str,
    /// A part as it's written, whose name ends in its number, `№`, and what stands between two.
    written: [&'static str; 2],
    /// The same as the advice writes it.
    advised: [&'static str; 2],
    /// The code to write, with `§` for all the parts.
    shown: &'static str,
    /// What `laros fix` writes, in place of the text from the error's place to the line's end.
    edit: Option<&'static str>,
}

const TYPE_PARTS: [&str; 2] = ["n№: string", "; "];
const FIELDS: [&str; 2] = ["string n№", "; "];
const STRINGS: [&str; 2] = ["\"n№\"", " | "];
const CASES: [&str; 2] = ["N№", " | "];
const NAMES: [&str; 2] = ["n№", ", "];
const PARAMS: [&str; 2] = ["string n№", ", "];

fn forms() -> [Form; 15] {
    [
        Form {
            text: "record R(§)",
            message: S020 {
                expected: NoteId::Quoted.with(["{"]),
                found: NoteId::Quoted.with(["¶"]),
                fix: NoteId::WriteIt.with(["¶"]),
            }
            .into(),
            place: "(§)",
            quoted: "(§)",
            written: ["number n№", ", "],
            advised: ["number n№", "; "],
            shown: "record R { § }",
            edit: None,
        },
        Form {
            text: "union S = §",
            message: S020 {
                expected: NoteId::AUnionMember,
                found: NoteId::Quoted.with(["¶"]),
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from("¶")]),
            }
            .into(),
            place: "¤",
            quoted: "¤",
            written: STRINGS,
            advised: CASES,
            shown: "union S = §",
            edit: None,
        },
        Form {
            text: "interface User { §; function void f() }",
            message: S175 {
                fix: NoteId::MoveFieldsIntoARecord.with(["¶"]),
            }
            .into(),
            place: "¤",
            quoted: "",
            written: TYPE_PARTS,
            advised: FIELDS,
            shown: "record UserData { § }",
            edit: None,
        },
        Form {
            text: "type S = §",
            message: S156 {
                word: "type",
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from("¶")]),
            }
            .into(),
            place: "type",
            quoted: "",
            written: STRINGS,
            advised: CASES,
            shown: "union S = §",
            edit: None,
        },
        Form {
            text: "type S = §",
            message: S156 {
                word: "type",
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from("¶")]),
            }
            .into(),
            place: "type",
            quoted: "",
            written: CASES,
            advised: CASES,
            shown: "union S = §",
            edit: None,
        },
        Form {
            text: "enum S { § }",
            message: S156 {
                word: "enum",
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AUnion), Arg::from("¶")]),
            }
            .into(),
            place: "enum",
            quoted: "",
            written: ["N№", ", "],
            advised: CASES,
            shown: "union S = §",
            edit: None,
        },
        Form {
            text: "function void f(x: { § }) { }",
            message: S172 {
                found: "¶",
                fix: NoteId::DeclareItLike.with(["¶", "Value x"]),
            }
            .into(),
            place: "x: { § }",
            quoted: "{ § }",
            written: TYPE_PARTS,
            advised: FIELDS,
            shown: "record Value { § }",
            edit: None,
        },
        Form {
            text: "function void f(x: §) { }",
            message: S153 {
                found: "¶",
                why: NoteId::PipesJoinTypesInUnions,
                fix: NoteId::DeclareItLike.with(["¶", "Value x"]),
            }
            .into(),
            place: "x: §",
            quoted: "§",
            written: STRINGS,
            advised: CASES,
            shown: "union Value = §",
            edit: None,
        },
        Form {
            text: "import x, { § } from \"y\"",
            message: S181 {
                first: "import x from \"y\"",
                second: "¶",
            }
            .into(),
            place: "x, { § }",
            quoted: "",
            written: NAMES,
            advised: NAMES,
            shown: "import { § } from \"y\"",
            edit: Some("x from \"y\"\nimport { § } from \"y\""),
        },
        Form {
            text: "const { § } = require(\"y\")",
            message: S156 {
                word: "const",
                fix: NoteId::WriteAtTheTop.with(["¶"]),
            }
            .into(),
            place: "const",
            quoted: "",
            written: NAMES,
            advised: NAMES,
            shown: "import { § } from \"y\"",
            edit: None,
        },
        Form {
            text: "const f = (§) => 1",
            message: S156 {
                word: "const",
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AFunction), Arg::from("¶")]),
            }
            .into(),
            place: "const",
            quoted: "",
            written: ["n№: string", ", "],
            advised: PARAMS,
            shown: "function number f(§) { … }",
            edit: None,
        },
        // `void changed(number n1)` is a parameter's signature, and a field has a function's type.
        Form {
            text: "record R { void changed(§) }",
            message: S109 {
                kind: NoteId::AField,
                what: NoteId::ParametersOfItsOwn,
                fix: NoteId::GiveItAFunctionType.with(["¶"]),
            }
            .into(),
            place: "(§)",
            quoted: "",
            written: ["number n№", ", "],
            advised: ["number", ", "],
            shown: "(§) => void changed",
            edit: None,
        },
        Form {
            text: "component Card({ § }) { <p>a</p> }",
            message: S108::Parameter {
                found: "¶",
                fix: NoteId::WriteAParameterForEach.with(["¶"]),
            }
            .into(),
            place: "{ § }",
            quoted: "{ § }",
            written: NAMES,
            advised: PARAMS,
            shown: "component Card(§)",
            edit: None,
        },
        Form {
            text: "const Card = ({ § }) => <p>a</p>",
            message: S179 {
                name: "Card",
                kind: NoteId::AComponent,
                right: "¶",
                moved: "",
                rest: "",
            }
            .into(),
            place: "const Card = ({ § }) =>",
            quoted: "",
            written: NAMES,
            advised: PARAMS,
            shown: "component Card(§) { … }",
            edit: None,
        },
        // The body reads its props' fields, and each is a parameter.
        Form {
            text: "function Card(props) { return <p>§</p> }",
            message: S179 {
                name: "Card",
                kind: NoteId::AComponent,
                right: "¶",
                moved: "",
                rest: NoteId::AndThePropAlone.with(["n1", "props"]),
            }
            .into(),
            place: "function Card(props)",
            quoted: "",
            written: ["@{props.n№}", " "],
            advised: PARAMS,
            shown: "component Card(§) { … }",
            edit: None,
        },
    ]
}

/// `count` of a part, with `between` them.
fn parts([part, between]: [&str; 2], count: usize) -> String {
    let numbered = |nth: usize| part.replace('№', &nth.to_string());
    (1..=count).map(numbered).collect::<Vec<_>>().join(between)
}

/// The start of `code` up to `most` characters, and a `…` where there's more of it.
fn up_to(most: usize, code: &str) -> String {
    match code.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &code[..end]),
        None => code.to_owned(),
    }
}

/// What's wrong with `form` with `count` parts, if anything.
fn wrong_with(form: &Form, count: usize) -> Option<String> {
    let written = parts(form.written, count);
    let advised = parts(form.advised, count);
    let line = form.text.replace('§', &written);
    let input = format!("{line}\nnumber below = 1\n");
    let in_the_text = |code: &str| {
        code.replace('§', &written)
            .replace('¤', &parts(form.written, 1))
    };
    let place = in_the_text(form.place);
    let quoted = in_the_text(form.quoted);
    let shown = form.shown.replace('§', &advised);
    let help = form.message.help(&NoSource);
    // The ` { … }` behind a component stands in `shown`, since it's cut as one with the code before it.
    let help = help.replace("¶ { … }", "¶");
    let error = diag_in_full(
        form.message.code(),
        at(&input, &place, 0),
        &place,
        &form
            .message
            .text(&NoSource)
            .replace('¶', &up_to(100, &quoted)),
        &help.replace('¶', &up_to(300, &shown)),
    );
    let expected = match form.edit {
        Some(edit) => {
            let range = error.at.start..line.len();
            error.safe_over(range, &edit.replace('§', &advised))
        }
        None => error,
    };
    let found = check(Entry::File, &input).diags;
    (found != [expected]).then(|| format!("{line:?}\n  {found:?}"))
}

/// How many parts the advice has room for: a few, and as many as a type or a list of props really
/// has.
const SHORT: [usize; 3] = [2, 3, 4];
const LONG: [usize; 7] = [5, 6, 7, 8, 12, 17, 20];
const TOO_LONG: [usize; 2] = [100, 500];

#[test]
fn advice_with_a_part_for_each_part_that_was_written_leaves_none_out() {
    let forms = forms();
    let mut wrong = Vec::new();
    for form in &forms {
        for count in SHORT.into_iter().chain(LONG) {
            let shown = form.shown.replace('§', &parts(form.advised, count));
            assert!(shown.chars().count() <= 300, "{shown}");
            wrong.extend(wrong_with(form, count));
        }
    }
    assert_none(&wrong, forms.len() * (SHORT.len() + LONG.len()));
}

/// Only the 300 characters end it, and what `laros fix` writes has every part.
#[test]
fn advice_with_too_many_parts_is_cut_after_300_characters_and_an_edit_is_not() {
    let forms = forms();
    let mut wrong = Vec::new();
    for form in &forms {
        for count in TOO_LONG {
            assert!(parts(form.advised, count).chars().count() > 300);
            wrong.extend(wrong_with(form, count));
        }
    }
    assert_none(&wrong, forms.len() * TOO_LONG.len());
}

/// The name of the `nth` field of a record that stands for a list of types, which has none.
fn name_by_place(nth: usize) -> String {
    let names = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
    ];
    match names.get(nth - 1) {
        Some(name) => (*name).to_owned(),
        None => format!("item{nth}"),
    }
}

/// "What the advice writes has to compile" (Language specification → Declarations → The order of
/// parts), so no two fields of the record have one name.
#[test]
fn a_type_that_lists_its_types_is_a_record_with_a_field_for_each() {
    let mut wrong = Vec::new();
    let counts = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 17, 40, 200];
    for count in counts {
        let types = format!("[{}]", vec!["string"; count].join(", "));
        let fields: Vec<_> = (1..=count)
            .map(|nth| format!("string {}", name_by_place(nth)))
            .collect();
        let record = format!("record Value {{ {} }}", fields.join("; "));
        let place = format!("x: {types}");
        let input = format!("function void f({place}) {{ }}\nnumber below = 1\n");
        let quoted = up_to(100, &types);
        let message = S172 {
            found: quoted,
            fix: NoteId::DeclareItLike.with([up_to(300, &record).as_str(), "Value x"]),
        };
        let expected = diag(message, at(&input, &place, 0), &place);
        let found = check(Entry::File, &input).diags;
        if found != [expected] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
        assert_eq!(check(Entry::File, &format!("{record}\n")).diags, []);
    }
    assert_none(&wrong, counts.len());
}

/// The error over `line`, a declaration of several names. Each declaration is code of its own, so
/// it stands there whole or not at all: as many as 300 characters have room for, and a `…` for the
/// rest. Two always stand there, and only one that's longer than that by itself is cut.
fn several(message: Told, line: &str, declarations: &[String]) -> Diag {
    let (last, others) = declarations.split_last().expect("a declaration");
    let (first, more) = others.split_first().expect("two declarations");
    let mut shown = first.clone();
    let mut last = last.as_str();
    for declaration in more {
        let longer = format!("{shown}`, `{declaration}");
        if longer.chars().count() > 300 {
            last = "…";
            break;
        }
        shown = longer;
    }
    let each = NoteId::WriteEachDeclaration.with([up_to(300, &shown), up_to(300, last)]);
    diag(message(each), 0..line.len(), line)
}

/// What an error says, once its advice is there.
type Told = fn(Arg) -> Message;

const NO_LET: Told = |fix| S156 { word: "let", fix }.into();
const NO_VAR: Told = |fix| S156 { word: "var", fix }.into();
const NO_CONST: Told = |fix| S156 { word: "const", fix }.into();
const ONE_NAME: Told = |fix| S182 { fix }.into();

/// What several names are declared with: the word or the type, its error, what stands before each
/// name in Laros, and what's written for the value of the `№`th one and stands there in Laros.
#[rustfmt::skip]
const SEVERAL: [(&str, Told, &str, [&str; 2]); 9] = [
    ("let", NO_LET, "mut number", [" = №", " = №"]),
    ("var", NO_VAR, "mut number", [" = №", " = №"]),
    ("const", NO_CONST, "number", [" = №", " = №"]),
    ("int", ONE_NAME, "number", [" = №", " = №"]),
    ("int", ONE_NAME, "number", ["", " = 0"]),
    ("number", ONE_NAME, "number", [" = №", " = №"]),
    ("number", ONE_NAME, "number", ["", " = 0"]),
    ("mut number", ONE_NAME, "mut number", [" = №", " = №"]),
    ("string", ONE_NAME, "string", ["", " = \"\""]),
];

#[test]
fn a_line_that_declares_several_names_is_told_the_declaration_of_each() {
    let mut wrong = Vec::new();
    let counts = [2, 3, 4, 5, 6, 8, 10, 12, 14, 100, 500];
    for (word, message, right, [value, shown]) in SEVERAL {
        for count in counts {
            let names = parts([&format!("n№{value}"), ", "], count);
            let line = format!("{word} {names}");
            let declarations: Vec<_> = (1..=count)
                .map(|nth| format!("{right} n№{shown}").replace('№', &nth.to_string()))
                .collect();
            let input = format!("{line}\nbelow = 1\n");
            let found = check(Entry::Body, &input).diags;
            if found != [several(message, &line, &declarations)] {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, SEVERAL.len() * counts.len());
}

#[test]
fn a_very_long_declaration_among_several_is_cut_only_where_it_is_the_first_or_one_of_two() {
    let mut wrong = Vec::new();
    let names = |lengths: &[usize]| -> Vec<String> {
        let name = |(nth, &length): (usize, &usize)| {
            let letter = ["a", "b", "c", "d"][nth];
            letter.repeat(length)
        };
        lengths.iter().enumerate().map(name).collect()
    };
    let all_lengths: [&[usize]; 8] = [
        &[400, 1],
        &[1, 400],
        &[400, 400],
        &[400, 1, 1],
        &[1, 400, 1],
        &[1, 1, 400, 1],
        // The first two, with what stands between them, are 300 characters, and then 301.
        &[138, 128, 1],
        &[138, 129, 1],
    ];
    for lengths in all_lengths {
        let values = names(lengths).into_iter().map(|name| format!("{name} = 1"));
        let line = format!("let {}", values.clone().collect::<Vec<_>>().join(", "));
        let declarations: Vec<_> = values.map(|value| format!("mut number {value}")).collect();
        let input = format!("{line}\nbelow = 1\n");
        let found = check(Entry::Body, &input).diags;
        let expected = several(NO_LET, &line, &declarations);
        if found != [expected] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, all_lengths.len());
}
