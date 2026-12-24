//! Advice that writes a part for each part of what was written: a field, a case, a parameter, a name
//! to import. "Code it tells you to write stands there whole, up to 300 characters, since people
//! copy it; longer code is cut there with `…`", and "a part is never broken off in the middle before
//! that limit" (Compiler → 12. Diagnostics → How a message's text is put together, step 4). So
//! however many fields or names a list has, the advice doesn't stop after the first ones.

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Diag, Entry, at, check, diag};

/// A mistake that has any number of parts, in a file with one declaration after it.
struct Form {
    /// The text, with `§` for all its parts.
    text: &'static str,
    code: Code,
    /// The error's place, where `§` is all the parts and `¤` the first one.
    place: &'static str,
    /// The code that the message quotes, at its `¶`, written as the place is.
    quoted: &'static str,
    message: &'static str,
    /// A part as it's written, whose name ends in its number, `№`, and what stands between two.
    written: [&'static str; 2],
    /// The same as the advice writes it.
    advised: [&'static str; 2],
    /// The code to write, with `§` for all the parts, and the fix line around it, at its `¶`.
    shown: &'static str,
    fix: &'static str,
    /// What `laros fix` writes, in place of the text from the error's place to the line's end.
    edit: Option<&'static str>,
}

const TYPE_PARTS: [&str; 2] = ["n№: string", "; "];
const FIELDS: [&str; 2] = ["string n№", "; "];
const STRINGS: [&str; 2] = ["\"n№\"", " | "];
const CASES: [&str; 2] = ["N№", " | "];
const NAMES: [&str; 2] = ["n№", ", "];
const PARAMS: [&str; 2] = ["string n№", ", "];

const NO_CONST: &str = "Laros has no `const`";
const NO_TYPE: &str = "Laros has no `type`";
const IN_AN_INTERFACE: &str = "an interface holds only functions, and `¶` is a field";
const DECLARE_IT: &str = "Declare it at the file's top level, like `¶`, and write `Value x` here.";

const FORMS: [Form; 16] = [
    Form {
        text: "record R(§)",
        code: Code::S020,
        place: "(§)",
        quoted: "(§)",
        message: "expected `{`, found `¶`",
        written: ["number n№", ", "],
        advised: ["number n№", "; "],
        shown: "record R { § }",
        fix: "Write `¶`.",
        edit: None,
    },
    Form {
        text: "union S = §",
        code: Code::S020,
        place: "¤",
        quoted: "¤",
        message: "expected a union member, found `¶`",
        written: STRINGS,
        advised: CASES,
        shown: "union S = §",
        fix: "Write a union, like ¶.",
        edit: None,
    },
    Form {
        text: "interface User { § }",
        code: Code::S175,
        place: "interface User { § }",
        quoted: "",
        message: "an interface holds only functions, and `n1: string` is a field",
        written: TYPE_PARTS,
        advised: FIELDS,
        shown: "record User { § }",
        fix: "Write `¶`.",
        edit: None,
    },
    Form {
        text: "interface User { §; function void f() }",
        code: Code::S175,
        place: "¤",
        quoted: "¤",
        message: IN_AN_INTERFACE,
        written: TYPE_PARTS,
        advised: FIELDS,
        shown: "record UserData { § }",
        fix: "Move its fields into a record, like `¶`.",
        edit: None,
    },
    Form {
        text: "type S = §",
        code: Code::S156,
        place: "type",
        quoted: "",
        message: NO_TYPE,
        written: STRINGS,
        advised: CASES,
        shown: "union S = §",
        fix: "Write a union, like ¶.",
        edit: None,
    },
    Form {
        text: "type S = §",
        code: Code::S156,
        place: "type",
        quoted: "",
        message: NO_TYPE,
        written: CASES,
        advised: CASES,
        shown: "union S = §",
        fix: "Write a union, like ¶.",
        edit: None,
    },
    Form {
        text: "enum S { § }",
        code: Code::S156,
        place: "enum",
        quoted: "",
        message: "Laros has no `enum`",
        written: ["N№", ", "],
        advised: CASES,
        shown: "union S = §",
        fix: "Write a union, like ¶.",
        edit: None,
    },
    Form {
        text: "function void f(x: { § }) { }",
        code: Code::S172,
        place: "x: { § }",
        quoted: "{ § }",
        message: "`¶` isn't a type: a record is declared, and has a name",
        written: TYPE_PARTS,
        advised: FIELDS,
        shown: "record Value { § }",
        fix: DECLARE_IT,
        edit: None,
    },
    Form {
        text: "function void f(x: §) { }",
        code: Code::S153,
        place: "x: §",
        quoted: "§",
        message: "`¶` isn't a type: `|` joins types only where a `union` is declared",
        written: STRINGS,
        advised: CASES,
        shown: "union Value = §",
        fix: DECLARE_IT,
        edit: None,
    },
    Form {
        text: "import x, { § } from \"y\"",
        code: Code::S181,
        place: "x, { § }",
        quoted: "",
        message: "an import has one form, and this has two at once",
        written: NAMES,
        advised: NAMES,
        shown: "import { § } from \"y\"",
        fix: "Write two imports: `import x from \"y\"` and `¶`.",
        edit: Some("x from \"y\"\nimport { § } from \"y\""),
    },
    Form {
        text: "const { § } = require(\"y\")",
        code: Code::S156,
        place: "const",
        quoted: "",
        message: NO_CONST,
        written: NAMES,
        advised: NAMES,
        shown: "import { § } from \"y\"",
        fix: "Write `¶` at the top of the file.",
        edit: None,
    },
    Form {
        text: "const f = (§) => 1",
        code: Code::S156,
        place: "const f = (§) =>",
        quoted: "",
        message: NO_CONST,
        written: ["n№: string", ", "],
        advised: PARAMS,
        shown: "function number f(§) { … }",
        fix: "Write a function, like ¶.",
        edit: None,
    },
    // `void changed(number n1)` is a parameter's signature, and a field has a function's type.
    Form {
        text: "record R { void changed(§) }",
        code: Code::S109,
        place: "(§)",
        quoted: "",
        message: "a field is a type and a name, so it can't have parameters of its own",
        written: ["number n№", ", "],
        advised: ["number", ", "],
        shown: "(§) => void changed",
        fix: "Give it a function type, like `¶`.",
        edit: None,
    },
    Form {
        text: "component Card({ § }) { <p>a</p> }",
        code: Code::S108,
        place: "{ § }",
        quoted: "{ § }",
        message: "`¶` can't stand in for a parameter, which is a type and a name",
        written: NAMES,
        advised: PARAMS,
        shown: "component Card(§)",
        fix: "Write a parameter for each prop, like `¶`.",
        edit: None,
    },
    Form {
        text: "const Card = ({ § }) => <p>a</p>",
        code: Code::S179,
        place: "const Card = ({ § }) =>",
        quoted: "",
        message: "`Card` is a component, written as in React",
        written: NAMES,
        advised: PARAMS,
        shown: "component Card(§) { … }",
        fix: "Write `¶`, with its markup in the body and no `return`.",
        edit: None,
    },
    // The body reads its props' fields, and each is a parameter.
    Form {
        text: "function Card(props) { return <p>§</p> }",
        code: Code::S179,
        place: "function Card(props)",
        quoted: "",
        message: "`Card` is a component, written as in React",
        written: ["@{props.n№}", " "],
        advised: PARAMS,
        shown: "component Card(§) { … }",
        fix: "Write `¶`, with its markup in the body and no `return`, and `n1` for `props.n1`.",
        edit: None,
    },
];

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
    let error = diag(
        form.code,
        at(&input, &place, 0),
        &place,
        &form.message.replace('¶', &up_to(100, &quoted)),
        &form.fix.replace('¶', &up_to(300, &shown)),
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
    let mut wrong = Vec::new();
    for form in &FORMS {
        for count in SHORT.into_iter().chain(LONG) {
            let shown = form.shown.replace('§', &parts(form.advised, count));
            assert!(shown.chars().count() <= 300, "{shown}");
            wrong.extend(wrong_with(form, count));
        }
    }
    assert_none(&wrong, FORMS.len() * (SHORT.len() + LONG.len()));
}

/// Only the 300 characters end it, and what `laros fix` writes has every part.
#[test]
fn advice_with_too_many_parts_is_cut_after_300_characters_and_an_edit_is_not() {
    let mut wrong = Vec::new();
    for form in &FORMS {
        for count in TOO_LONG {
            assert!(parts(form.advised, count).chars().count() > 300);
            wrong.extend(wrong_with(form, count));
        }
    }
    assert_none(&wrong, FORMS.len() * TOO_LONG.len());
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
        let expected = diag(
            Code::S172,
            at(&input, &place, 0),
            &place,
            &format!("`{quoted}` isn't a type: a record is declared, and has a name"),
            &DECLARE_IT.replace('¶', &up_to(300, &record)),
        );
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
fn several(code: Code, line: &str, message: &str, declarations: &[String]) -> Diag {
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
    diag(
        code,
        0..line.len(),
        line,
        message,
        &format!(
            "Write a declaration for each: `{}` and `{}`.",
            up_to(300, &shown),
            up_to(300, last)
        ),
    )
}

const ONE_NAME: &str = "a declaration declares one name, and this one declares several";

/// What several names are declared with: the word or the type, its error, what stands before each
/// name in Laros, and what's written for the value of the `№`th one and stands there in Laros.
#[rustfmt::skip]
const SEVERAL: [(&str, Code, &str, &str, [&str; 2]); 9] = [
    ("let", Code::S156, "Laros has no `let`", "mut number", [" = №", " = №"]),
    ("var", Code::S156, "Laros has no `var`", "mut number", [" = №", " = №"]),
    ("const", Code::S156, NO_CONST, "number", [" = №", " = №"]),
    ("int", Code::S182, ONE_NAME, "number", [" = №", " = №"]),
    ("int", Code::S182, ONE_NAME, "number", ["", " = 0"]),
    ("number", Code::S182, ONE_NAME, "number", [" = №", " = №"]),
    ("number", Code::S182, ONE_NAME, "number", ["", " = 0"]),
    ("mut number", Code::S182, ONE_NAME, "mut number", [" = №", " = №"]),
    ("string", Code::S182, ONE_NAME, "string", ["", " = \"\""]),
];

#[test]
fn a_line_that_declares_several_names_is_told_the_declaration_of_each() {
    let mut wrong = Vec::new();
    let counts = [2, 3, 4, 5, 6, 8, 10, 12, 14, 100, 500];
    for (word, code, message, right, [value, shown]) in SEVERAL {
        for count in counts {
            let names = parts([&format!("n№{value}"), ", "], count);
            let line = format!("{word} {names}");
            let declarations: Vec<_> = (1..=count)
                .map(|nth| format!("{right} n№{shown}").replace('№', &nth.to_string()))
                .collect();
            let input = format!("{line}\nbelow = 1\n");
            let found = check(Entry::Body, &input).diags;
            if found != [several(code, &line, message, &declarations)] {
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
        let expected = several(Code::S156, &line, "Laros has no `let`", &declarations);
        if found != [expected] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, all_lengths.len());
}
