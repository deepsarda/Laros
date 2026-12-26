//! What an advice declares has a type, and where nobody wrote one, only the value can tell it:
//! "a return type that isn't written, and that the value doesn't tell, is `…`" (Language
//! specification → Declarations → The order of parts). A guess would send its reader to a second
//! error. A comparison is a `boolean` whatever it compares, but a sum may be one of texts, and a
//! product a length of time, so a calculation is a `number` only where every operand is one.
//!
//! It's the same for every advice that declares something, so each value here stands in two of them.

use laros_diagnostics::{
    NoteId,
    messages::{S103, S108},
};

use crate::around::{assert_none, differs};
use crate::{Entry, diag};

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
    /// The value behind the `=` of an advice that has room for a short one alone, or for an empty list, as a
    /// prop often starts with one.
    fn or_ellipsis(&self) -> &str {
        if self.short || self.written == "[]" {
            self.written
        } else {
            "…"
        }
    }

    /// The type before a function's name. A list of anything isn't a type that its `return` tells.
    fn as_a_result(&self) -> &str {
        match self.ty {
            "List<…>" => "…",
            ty => ty,
        }
    }
}

/// A component's props as React takes them apart, one with a value for when it isn't given.
#[test]
fn a_prop_in_braces_is_told_the_type_of_its_value_and_no_guess() {
    let mut wrong = Vec::new();
    let file = (
        Entry::File,
        "component Card(§) {\n  <p>a</p>\n}\nrecord R { string s }\n",
    );
    for value in &VALUES {
        let written = format!("{{ v = {} }}", value.written);
        let like = format!("component Card({} v = {})", value.ty, value.or_ellipsis());
        wrong.extend(differs(file, &written, "Point p", |start| {
            diag(
                S108::Parameter {
                    found: &written,
                    fix: NoteId::WriteAParameterForEach.with([like.as_str()]),
                },
                start..start + written.len(),
                &written,
            )
        }));
    }
    assert_none(&wrong, VALUES.len());
}

/// A function with no result type is told the one that its `return` tells. One that gives `null` alone tells
/// none.
#[test]
fn a_function_with_no_result_type_is_told_the_type_of_its_value_and_no_guess() {
    let mut wrong = Vec::new();
    let file = (Entry::File, "§\nrecord R { string s }\n");
    let values = VALUES.iter().filter(|value| value.written != "null");
    for value in values.clone() {
        let ty = value.as_a_result();
        let written = format!("function f() {{ return {} }}", value.written);
        wrong.extend(differs(
            file,
            &written,
            "function number f() { return 1 }",
            |start| {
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
            },
        ));
    }
    assert_none(&wrong, values.count());
}
