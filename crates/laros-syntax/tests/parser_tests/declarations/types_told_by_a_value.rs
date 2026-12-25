//! What an advice declares has a type, and where nobody wrote one, only the value can tell it:
//! "a return type that isn't written, and that the value doesn't tell, is `…`" (Language
//! specification → Declarations → The order of parts). A guess would send its reader to a second
//! error. A comparison is a `boolean` whatever it compares, but a sum may be one of texts, and a
//! product a length of time, so a calculation is a `number` only where every operand is one.
//!
//! It's the same for every advice that declares something, so each value here stands in each place.

use laros_diagnostics::{
    Arg, Code, Message, NoteId,
    messages::{S103, S108, S149, S156, S173},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, check, diag};

/// A value, the type it tells, with `…` for what it doesn't, and whether it's "one word, one number
/// or one string", which an advice for a single line repeats.
struct Value {
    written: &'static str,
    ty: &'static str,
    short: bool,
}

const fn short(written: &'static str, ty: &'static str) -> Value {
    Value {
        written,
        ty,
        short: true,
    }
}

const fn long(written: &'static str, ty: &'static str) -> Value {
    Value {
        written,
        ty,
        short: false,
    }
}

const VALUES: [Value; 50] = [
    short("1", "number"),
    short("\"c\"", "string"),
    short("true", "boolean"),
    short("5m", "Duration"),
    short("150kB", "Size"),
    short("40pct", "Percent"),
    short("null", "…?"),
    // A comparison, a `!`, and a `&&` or `||` with one of them, and with nothing of another type.
    long("2 < count", "boolean"),
    long("items.length == 0", "boolean"),
    long("!open", "boolean"),
    long("a == b && !open", "boolean"),
    long("count > 1 && open", "boolean"),
    long("open || true", "boolean"),
    long("1 < 2", "boolean"),
    long("a < b", "boolean"),
    long("a < b && c > d", "boolean"),
    long("make<string>(1) == b", "boolean"),
    // A list of what its items show.
    long("[true, false]", "List<boolean>"),
    long("[-1, 2]", "List<number>"),
    long("[\"c\", \"d\"]", "List<string>"),
    long("[]", "List<…>"),
    long("[n - 1, 2]", "List<…>"),
    long("[a < b, c > d]", "List<boolean>"),
    long("[a < b, c > (d)]", "List<boolean>"),
    long("[Map<string, number>()]", "List<…>"),
    long("[f()]", "List<…>"),
    // Numbers alone.
    long("2 * 3", "number"),
    long("-1 - 2", "number"),
    long("(1 + 2) * 3", "number"),
    // Two numbers, two texts, or a length of time.
    long("count + 1", "…"),
    long("a - b", "…"),
    long("b * 2", "…"),
    long("pause * 2", "…"),
    long("-pause", "…"),
    long("items.length - 1", "…"),
    long("time.now() - started", "…"),
    long("5m * 2", "…"),
    // A text on one side makes a text.
    long("\"a\" + n * 2", "string"),
    // JavaScript's `&&` and `||` give one of their operands, whatever it is.
    long("a && b", "…"),
    long("a || b", "…"),
    long("name || \"c\"", "…"),
    long("count > 1 || \"c\"", "…"),
    long("f()", "…"),
    // The `<` of type arguments compares nothing, and neither does a call whose argument does.
    long("make<string>(1)", "…"),
    long("make<string, number>(1)", "…"),
    long("Map<string, number>()", "…"),
    long("Map<string, List<number>>()", "…"),
    long("f(a < b)", "…"),
    long("a.b", "…"),
    long("l[0]", "…"),
];

impl Value {
    fn is_told(&self) -> bool {
        !self.ty.contains('…')
    }

    /// A literal, a list or a `!` value, and not one that's worked out from others.
    fn is_one_part(&self) -> bool {
        self.short || self.written.starts_with(['[', '!'])
    }

    /// The value behind the `=` of an advice that has room for a short one alone.
    fn or_ellipsis(&self) -> &str {
        if self.short { self.written } else { "…" }
    }

    /// The same where an empty list is short too, as a state or a prop often starts with one.
    fn empty_or_ellipsis(&self) -> &str {
        match self.written {
            "[]" => "[]",
            _ => self.or_ellipsis(),
        }
    }

    /// The type before a function's name. A list of anything isn't a type that its `return` tells.
    fn as_a_result(&self) -> &str {
        match self.ty {
            "List<…>" => "…",
            ty => ty,
        }
    }

    /// The declaration of `v`, which ends at its name where the value is a long one.
    fn as_an_example(&self) -> String {
        let shown = if self.short {
            format!(" = {}", self.written)
        } else {
            String::new()
        };
        format!("{} v{shown}", self.ty)
    }
}

/// A place that reads the type of a value.
struct Place {
    entry: Entry,
    /// The text around what's written.
    text: &'static str,
    /// What's written, with `§` for the value.
    written: &'static str,
    /// What's valid there.
    right: &'static str,
    /// The error where what's written starts.
    error: fn(usize, &Value) -> Diag,
}

/// The error over `text`, which starts with a word that Laros doesn't have.
fn no_word(start: usize, text: &str, fix: Arg) -> Diag {
    let word = text.split(' ').next().expect("a word");
    diag(S156 { word, fix }, start..start + text.len(), text)
}

/// The error at the `:=` of `v := …`.
fn no_walrus(start: usize, message: impl Into<Message>) -> Diag {
    let start = start + "v ".len();
    diag(message, start..start + ":=".len(), ":=")
}

/// `Write a type, like …`, with this declaration.
fn a_type_like(declaration: String) -> Arg {
    NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(declaration)])
}

/// `Write a type, like …`, at a `const`, a `let` or a `var`.
fn like(start: usize, word: &str, mutable: &str, value: &Value) -> Diag {
    let fix = a_type_like(format!("{mutable}{}", value.as_an_example()));
    no_word(start, word, fix)
}

/// A `:=` on a line of its own.
fn colon_equals(start: usize, value: &Value) -> Diag {
    let fix = if value.is_told() {
        NoteId::WriteType.with([format!("{} v = {}", value.ty, value.or_ellipsis())])
    } else {
        a_type_like(value.as_an_example())
    };
    no_walrus(start, S149 { word: ":=", fix })
}

/// A `:=` in a value's place, whose declaration stands on a line above.
fn colon_equals_in_a_value(start: usize, value: &Value) -> Diag {
    let ty = value.ty;
    let fix = if value.is_told() && value.is_one_part() {
        NoteId::DeclareAbove.with([ty, "v", value.written])
    } else {
        NoteId::DeclareAboveWithType.with([ty, "v"])
    };
    no_walrus(start, S173::InsideAValue { fix })
}

/// The error at the `const` of a function with the name on the left, whose header is `like` in Laros.
fn no_const(start: usize, like: &str) -> Diag {
    let header = Arg::from(format!("function {like} {{ … }}"));
    let fix = NoteId::WriteOneLike.with([NoteId::AFunction.into(), header]);
    no_word(start, "const", fix)
}

const PLACES: [Place; 12] = [
    Place {
        entry: Entry::File,
        text: "§\nrecord R { string s }\n",
        written: "const v = §",
        right: "number a = 1",
        error: |start, value| like(start, "const", "", value),
    },
    Place {
        entry: Entry::Body,
        text: "§\ny = 2\n",
        written: "let v = §",
        right: "number a = 1",
        error: |start, value| like(start, "let", "mut ", value),
    },
    Place {
        entry: Entry::File,
        text: "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        written: "var v = §",
        right: "number a = 1",
        error: |start, value| like(start, "var", "mut ", value),
    },
    Place {
        entry: Entry::Body,
        text: "§\ny = 2\n",
        written: "const v = §, w = 1",
        right: "number a = 1",
        error: |start, value| {
            let written = format!("const v = {}, w = 1", value.written);
            let first = format!("{} v = {}", value.ty, value.empty_or_ellipsis());
            let fix = NoteId::WriteEachDeclaration.with([first.as_str(), "number w = 1"]);
            no_word(start, &written, fix)
        },
    },
    Place {
        entry: Entry::Body,
        text: "§\ny = 2\n",
        written: "v := §",
        right: "number a = 1",
        error: colon_equals,
    },
    Place {
        entry: Entry::Body,
        text: "x = (§)\ny = 2\n",
        written: "v := §",
        right: "a",
        error: colon_equals_in_a_value,
    },
    Place {
        entry: Entry::Body,
        text: "g([1, §])\ny = 2\n",
        written: "v := §",
        right: "a",
        error: colon_equals_in_a_value,
    },
    Place {
        entry: Entry::Body,
        text: "return §\n",
        written: "v := §",
        right: "a",
        error: colon_equals_in_a_value,
    },
    Place {
        entry: Entry::File,
        text: "component Card(§) {\n  <p>a</p>\n}\nrecord R { string s }\n",
        written: "{ v = § }",
        right: "Point p",
        error: |start, value| {
            let written = format!("{{ v = {} }}", value.written);
            diag(
                S108 {
                    found: &written,
                    fix: NoteId::WriteAParameterForEach.with([format!(
                        "component Card({} v = {})",
                        value.ty,
                        value.empty_or_ellipsis()
                    )]),
                },
                start..start + written.len(),
                &written,
            )
        },
    },
    Place {
        entry: Entry::File,
        text: "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        written: "const [v, setV] = useState(§)",
        right: "number a = 1",
        error: |start, value| {
            let state = format!("mut {} v = {}", value.ty, value.empty_or_ellipsis());
            let fix = NoteId::WriteItAndItsUses.with([state.as_str(), "v = …", "setV(…)"]);
            no_word(start, "const", fix)
        },
    },
    Place {
        entry: Entry::File,
        text: "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        written: "const v = useMemo(() => §, [])",
        right: "number a = 1",
        error: |start, value| {
            let derived = format!("derived {} v = {}", value.ty, value.empty_or_ellipsis());
            no_word(start, "const", NoteId::WriteType.with([derived]))
        },
    },
    Place {
        entry: Entry::File,
        text: "§\nrecord R { string s }\n",
        written: "const f = (v = §) => { g(v) }",
        right: "function void f(number v = 1) { g(v) }",
        error: |start, value| {
            let like = format!("void f({} v = {})", value.ty, value.empty_or_ellipsis());
            no_const(start, &like)
        },
    },
];

#[test]
fn each_place_that_declares_something_has_the_type_that_its_value_tells_and_no_guess() {
    let mut wrong = Vec::new();
    for place in &PLACES {
        for value in &VALUES {
            let written = place.written.replace('§', value.written);
            wrong.extend(differs(
                (place.entry, place.text),
                &written,
                place.right,
                |start| (place.error)(start, value),
            ));
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len());
}

/// An arm has its declaration in braces.
#[test]
fn an_arm_has_the_type_that_its_value_tells_and_no_guess() {
    let arm = (Entry::Body, "match (s) {\n  1 => §\n  _ => 3\n}\ny = 2\n");
    let mut wrong = Vec::new();
    for value in &VALUES {
        let written = format!("v := {}", value.written);
        wrong.extend(differs(arm, &written, "{ g() }", |start| {
            let how = if value.is_told() {
                NoteId::PutInBracesWithEq
            } else {
                NoteId::PutInBracesWithTypeAndEq
            };
            let fix = how.with([format!("{} v = {}", value.ty, value.or_ellipsis())]);
            no_walrus(start, S149 { word: ":=", fix })
        }));
    }
    assert_none(&wrong, VALUES.len());
}

/// "A `@{ }` block holds constants and then its value" (Markup → Inserting values), so one with a
/// declaration alone has it above the markup.
#[test]
fn an_insertion_has_the_type_that_its_value_tells_and_no_guess() {
    let insertion = (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n");
    let rows: Vec<&Value> = VALUES.iter().filter(|v| v.short || !v.is_told()).collect();
    let mut wrong = Vec::new();
    for value in &rows {
        let written = format!("v := {}", value.written);
        wrong.extend(differs(insertion, &written, "v", |start| {
            let line = format!("{} v = {}", value.ty, value.or_ellipsis());
            let how = if value.is_told() {
                NoteId::WriteAboveTheMarkup
            } else {
                NoteId::WriteAboveTheMarkupWithType
            };
            let fix = how.with([line.as_str(), "v"]);
            no_walrus(start, S149 { word: ":=", fix })
        }));
    }
    assert_none(&wrong, rows.len());
}

/// A function that JavaScript's words write has no result type, and its `return` tells it. What gives
/// `null` alone is a row of `arrow_functions_with_a_name.rs`.
#[test]
fn a_function_with_no_result_type_is_told_the_type_of_its_value_and_no_guess() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let file = (Entry::File, "§\nrecord R { string s }\n");
    for value in VALUES.iter().filter(|value| value.written != "null") {
        let (ty, given) = (value.as_a_result(), value.written);
        let right = "function number f() { return 1 }";
        for arrow in [
            format!("() => {given}"),
            format!("() => {{ return {given} }}"),
        ] {
            all += 1;
            let written = format!("const f = {arrow}");
            wrong.extend(differs(file, &written, right, |start| {
                no_const(start, &format!("{ty} f()"))
            }));
        }
        all += 1;
        let written = format!("function f() {{ return {given} }}");
        wrong.extend(differs(file, &written, right, |start| {
            let name = start + "function ".len();
            diag(
                S103 {
                    name: "f",
                    what: NoteId::ReturnType,
                    fix: NoteId::WriteItBeforeTheName.with([format!("function {ty} f()")]),
                },
                name..name + 1,
                "f",
            )
        }));
    }
    assert_none(&wrong, all);
}

/// "`const total` with no value" shows no type either, and has one as an example, since what the
/// advice writes "has to compile" (Declarations → Scope).
#[test]
fn a_variable_with_no_value_has_a_type_as_an_example() {
    for (written, word, like) in [
        ("const total", "const", "string total = \"\""),
        ("let total", "let", "mut string total = \"\""),
        ("var total", "var", "mut string total = \"\""),
    ] {
        let expected = no_word(0, word, a_type_like(like.to_owned()));
        let input = format!("{written}\ny = 2\n");
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}

/// A regular expression has no literal in Laros, and markup behind a `&&` is React's way to show it or
/// nothing. Neither tells a type. How the value itself is reported isn't what this asserts.
#[test]
fn a_value_that_laros_writes_another_way_tells_no_type() {
    for value in ["/ab/g", "open && <p>a</p>"] {
        let input = format!("const v = {value}\ny = 2\n");
        let found = check(Entry::Body, &input).diags;
        let words: Vec<&Diag> = found.iter().filter(|e| e.code == Code::S156).collect();
        let expected = no_word(0, "const", a_type_like("… v".to_owned()));
        assert_eq!(words, [&expected], "{input:?}\n  {found:?}");
    }
}
