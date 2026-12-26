//! `string name?`, as TypeScript has it: `Type = BaseType [ "?" ] .` (Language specification → Types →
//! Writing types), so the `?` goes behind the type. The name counts as declared, with a type that may be
//! `null`, so nothing that uses it has an error.

use laros_diagnostics::{Message, messages::S199};

use super::{File, Fixed, Found, NoSource, assert_all, unmarked};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// The error at `mark`, and the file as its safe quick fix leaves it.
fn error(mark: std::ops::Range<usize>, fixed: Option<&str>) -> Found {
    let says = Message::from(S199::QuestionMark {});
    Found {
        code: says.code(),
        range: Some(mark),
        said: [says.text(&NoSource), says.help(&NoSource)],
        fixed: fixed.map(|text| Fixed {
            text: text.to_owned(),
            safe: true,
        }),
    }
}

/// Files with § for a type, a name and a `?`, wherever a type and a name stand together. The name is used
/// below, where something can use it.
const PLACES: [File<'_>; 22] = [
    // Parameters, one alone and among others.
    (
        LR,
        "function void go(§) { log.info(\"a\", b: name) }\nfunction void stop() { go(null) }\n",
    ),
    (
        LR,
        "function void go(number a, §, number b) { log.info(\"a\", b: name, c: a + b) }\n",
    ),
    (
        LR,
        "function void go(\n  number a,\n  §,\n) {\n  log.info(\"a\", b: name, c: a)\n}\n",
    ),
    (
        LR,
        "function void go(number a, § = null) { log.info(\"a\", b: name, c: a) }\n",
    ),
    (
        LR,
        "record User { number age }\nimpl User { function void show(§) { log.info(\"a\", b: name, c: self.age) } }\n",
    ),
    (LR, "interface Shown { function void show(§) }\n"),
    // A lambda's.
    (
        LR,
        "function void go() {\n  (string?) => void show = (§) => log.info(\"a\", b: name)\n  show(null)\n}\n",
    ),
    (
        LR,
        "function void go() {\n  (string?, number) => void show = (§, number a) => { log.info(\"a\", b: name, c: a) }\n  show(null, 1)\n}\n",
    ),
    // Fields.
    (
        LR,
        "record User { § }\nfunction string? go(User user) { return user.name }\n",
    ),
    (LR, "record User { §; number age }\n"),
    (LR, "record User {\n  number age\n  §\n  boolean open\n}\n"),
    (LR, "record User {\n  number age\n  § = null\n}\n"),
    (LR, "union Plan = Free | Team(§, number seats)\n"),
    (
        "posts.content.lr",
        "collection Post from \"content/posts/*.md\" { number order; § }\n",
    ),
    // Props.
    (COMPONENT, "component C(§) { <p>@{name ?? \"none\"}</p> }\n"),
    (
        COMPONENT,
        "component C(number a, § = null) { <p>@{name ?? \"none\"} @{a}</p> }\n",
    ),
    // Variables.
    (
        LR,
        "function void go() {\n  § = null\n  log.info(\"a\", b: name)\n}\n",
    ),
    (
        LR,
        "function void go() {\n  mut § = null\n  name = \"b\"\n  log.info(\"a\", b: name)\n}\n",
    ),
    (
        LR,
        "§ = null\nfunction void go() { log.info(\"a\", b: name) }\n",
    ),
    ("lib/a.store.lr", "store S { mut § = null }\n"),
    (
        COMPONENT,
        "component C() {\n  mut § = null\n  <p on:click=@{() => { name = \"b\" }}>@{name ?? \"none\"}</p>\n}\n",
    ),
    // What the app reads from outside.
    (
        "app.config.lr",
        "config {\n  env {\n    @masked string key\n    §\n  }\n}\n",
    ),
];

/// A type, the name, and what's between that and the `?`, with the type as Laros has it.
const FORMS: [(&str, &str); 3] = [
    ("string name«?»", "string? name"),
    ("string name «?»", "string? name"),
    // Behind both, so there's nothing to add.
    ("string? name«?»", "string? name"),
];

#[test]
fn a_question_mark_behind_a_name_is_one_error_that_moves_it_behind_the_type() {
    assert_all(|wrong| {
        for (path, place) in PLACES {
            for (code, right) in FORMS {
                let (text, marks) = unmarked(&place.replace('§', code));
                // What the fix leaves between a name and a blank before its `?` is the reader's own.
                let left = if code.contains(" «") { " " } else { "" };
                let fixed = place.replace('§', &format!("{right}{left}"));
                wrong.check_shown((path, &fixed), &[]);
                let expected = error(marks[0].clone(), Some(&fixed));
                wrong.check_shown((path, &text), &[expected]);
            }
        }
    });
}

/// A `?` behind the last part of any other type belongs to the whole of it.
#[test]
fn the_question_mark_moves_behind_the_whole_type() {
    assert_all(|wrong| {
        for (before, name) in [
            ("List<string>", "names"),
            ("Map<string, List<number>>", "names"),
            ("List<string?>", "names"),
            ("User", "user"),
            ("Money<Eur>", "price"),
        ] {
            let program = |field: &str| {
                format!(
                    "record User {{ string name }}\nrecord All {{ {field}; number b }}\nfunction void go(number a, {field}) {{ log.info(\"a\", b: a) }}\n"
                )
            };
            let (text, marks) = unmarked(&program(&format!("{before} {name}«?»")));
            // Each stands on a line of its own, and each fix changes its own line.
            let line = |fixed: usize| {
                let right = format!("{before}? {name}");
                let written = format!("{before} {name}?");
                let place = text.match_indices(&written).nth(fixed).expect("a field").0;
                let mut fixed = text.clone();
                fixed.replace_range(place..place + written.len(), &right);
                fixed
            };
            let expected = [0, 1].map(|n| error(marks[n].clone(), Some(&line(n))));
            wrong.check_shown((LR, &text), &expected);
            wrong.check_shown((LR, &program(&format!("{before}? {name}"))), &[]);
        }
    });
}

/// `(string) => void done?` would need parentheses around its type, `((string) => void)? done`. Behind the
/// `void`, the `?` would say something else.
#[test]
fn a_question_mark_behind_the_name_of_a_function_has_no_quick_fix() {
    assert_all(|wrong| {
        for (path, place) in [
            (LR, "function void go(§) { log.info(\"a\", b: done) }\n"),
            (LR, "record Work { §; number a }\n"),
            (LR, "record Work {\n  number a\n  §\n}\n"),
        ] {
            for code in [
                "(string) => void done«?»",
                "() => string done«?»",
                "(number, number) => List<string> done«?»",
            ] {
                let (text, marks) = unmarked(&place.replace('§', code));
                wrong.check_shown((path, &text), &[error(marks[0].clone(), None)]);
            }
        }
    });
}

/// With the `?` behind its type, the variable would have its next error, since a value is still missing.
#[test]
fn a_question_mark_behind_a_variable_without_a_value_has_no_quick_fix() {
    assert_all(|wrong| {
        for marked in [
            "function void go() {\n  string name«?»\n  log.info(\"a\", b: name)\n}\n",
            "function void go() {\n  mut string name «?»\n  name = \"b\"\n  log.info(\"a\", b: name)\n}\n",
            "function void go() {\n  if (true) { number age«?» }\n}\n",
        ] {
            let (text, marks) = unmarked(marked);
            wrong.check_shown((LR, &text), &[error(marks[0].clone(), None)]);
        }
    });
}

/// Every line has its own error, and a line with two shows the first.
#[test]
fn each_line_with_a_question_mark_behind_a_name_has_one_error() {
    let marked = "record User {\n  string name«?»\n  number age«?»; string mail?\n  boolean open\n}\nfunction void go(string a«?», string b?) { log.info(\"a\", b: a, c: b) }\n";
    let (text, marks) = unmarked(marked);
    let fixed = [
        ("string name?", "string? name"),
        ("number age?", "number? age"),
        ("string a?", "string? a"),
    ];
    let expected: Vec<Found> = fixed
        .iter()
        .zip(marks)
        .map(|((written, right), mark)| error(mark, Some(&text.replacen(written, right, 1))))
        .collect();
    assert_all(|wrong| wrong.check_shown((LR, &text), &expected));
}

/// Behind a value, `?` hands on what went wrong, and behind a type it stands for `null`.
#[test]
fn a_question_mark_that_belongs_where_it_stands_is_correct() {
    let files: [File<'_>; 6] = [
        (
            LR,
            "record User { string? name; List<string?>? names; ((string) => void)? done }\nfunction void go(string? name, ((string) => void)? done = null) { log.info(\"a\", b: name) }\n",
        ),
        (
            LR,
            "union Fault = Missing\nfunction Result<string, Fault> find() { return Ok(\"a\") }\nfunction Result<string, Fault> go() {\n  string name = find()?\n  Result<string, Fault> found = find()\n  string other = found?\n  return Ok(name + other)\n}\n",
        ),
        (
            LR,
            "record User { string name }\nfunction string? go(User? user) { return user?.name }\nfunction string all(string? name) { return name ?? \"none\" }\n",
        ),
        (
            LR,
            "function string? go(boolean open) {\n  mut string? name = null\n  if (open) { name = \"open?\" }\n  return name\n}\n",
        ),
        (
            COMPONENT,
            "component C(string? name) { <p title=\"string name?\">A name? @{name ?? \"none\"}?</p> }\n",
        ),
        (
            "app.config.lr",
            "config {\n  env {\n    @masked string? key\n    public string? name\n  }\n}\n",
        ),
    ];
    assert_all(|wrong| {
        for file in files {
            wrong.check_shown(file, &[]);
        }
    });
}
