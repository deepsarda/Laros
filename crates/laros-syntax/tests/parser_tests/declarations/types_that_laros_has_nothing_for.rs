//! A type after its name that Laros has none for: one of React's, like `React.FC`, for which "the advice
//! is «Laros has none of React's types, so write the type it holds»", or a global of JavaScript's, like
//! `Date` (Language specification → Declarations → Scope; API reference → 3.10 JavaScript globals and
//! what replaces them). The advice has a `…` for it, in the type that's around it, and says what the name
//! is in Laros. "A type of yours with such a name is found first, as ever."

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

const OF_REACT: &str = ", with the type it holds: Laros has none of React's types.";
const DATE: &str = ", and for `Date` use `time.now()` and the date types.";
const PROMISE: &str = ", and for `Promise` use line order in server code, browser functions and worker functions, and an `Async` in components.";
const ERROR: &str = ", and for `Error` use `Result`, `?` and `panic`.";
const INTL: &str = ", and for `Intl` use `format.…`, `text.compare` or `text.graphemes`.";
const SYMBOL: &str = ", without `Symbol`: Laros has none, and needs nothing in its place.";
const WEAK_MAP: &str = ", without `WeakMap`: Laros has none, and needs nothing in its place.";
const FUNCTION: &str = ", without `Function`: Laros has none, and needs nothing in its place.";

/// A type as it's written after its name, what the advice has before the name, and what it says of the
/// name of another language.
const TYPES: [(&str, &str, &str); 33] = [
    ("FC", "…", OF_REACT),
    ("React.FC", "…", OF_REACT),
    ("React.FC<Props>", "…", OF_REACT),
    ("CSSProperties", "…", OF_REACT),
    ("React.CSSProperties", "…", OF_REACT),
    ("RefObject<HTMLDivElement>", "…", OF_REACT),
    ("Dispatch<SetStateAction<string>>", "…", OF_REACT),
    (
        "React.Dispatch<React.SetStateAction<string>>",
        "…",
        OF_REACT,
    ),
    ("Dispatch<React.SetStateAction<string>>", "…", OF_REACT),
    ("KeyboardEventHandler<HTMLElement>", "…", OF_REACT),
    ("PropsWithChildren<Props>", "…", OF_REACT),
    ("React.CSSProperties | null", "…?", OF_REACT),
    ("React.CSSProperties?", "…?", OF_REACT),
    ("List<React.FC<Props>>", "List<…>", OF_REACT),
    ("Array<React.CSSProperties>", "List<…>", OF_REACT),
    ("React.CSSProperties[]", "List<…>", OF_REACT),
    ("Map<string, FC>", "Map<string, …>", OF_REACT),
    ("Date", "…", DATE),
    ("Date?", "…?", DATE),
    ("Date | undefined", "…?", DATE),
    ("Date[]", "List<…>", DATE),
    ("Array<Date>", "List<…>", DATE),
    ("Record<string, Date>", "Map<string, …>", DATE),
    ("(Date) => void", "(…) => void", DATE),
    ("Promise<string>", "…", PROMISE),
    ("Array<Promise<User>>", "List<…>", PROMISE),
    ("Error", "…", ERROR),
    ("Error | null", "…?", ERROR),
    ("Intl.NumberFormat", "…", INTL),
    ("Symbol", "…", SYMBOL),
    ("WeakMap<User, string>", "…", WEAK_MAP),
    ("Function", "…", FUNCTION),
    // Laros has a type for what these two hold.
    ("Map<RegExp, URL>", "Map<Regex, Url>", "."),
];

/// Where a name and a type may stand, in either order.
const PLACES: [(Entry, &str); 6] = [
    (
        Entry::File,
        "function void f(§) { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "function void f(number n, §, string s) { g() }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "component A(§) { <p>a</p> }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "record R {\n  §\n  string s\n}\nrecord Below { string s }\n",
    ),
    (Entry::File, "interface I { function void f(§) }\n"),
    (Entry::Body, "x = l.map((§) => g())\nz()\n"),
];

/// The error over `written`, whose advice is the type and the name, and what `more` says.
fn no_type(start: usize, written: &str, right: &str, more: &str) -> Diag {
    diag(
        Code::S104,
        start..start + written.len(),
        written,
        &format!("`{written}` is in TypeScript's order: in Laros the type comes first"),
        &format!("Write `{right}`{more}"),
    )
}

#[test]
fn a_type_that_laros_has_nothing_for_is_left_open_in_the_advice() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (ty, laros, more) in TYPES {
            let written = format!("a: {ty}");
            wrong.extend(differs(place, &written, "string a", |start| {
                no_type(start, &written, &format!("{laros} a"), more)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * TYPES.len());
}

#[test]
fn the_tree_of_types_that_laros_has_nothing_for() {
    let input = concat!(
        "function void f(a: React.FC<Props>,\n  b: Array<Date>) { g(a, b) }\n",
        "record R { string s }\n",
    );
    let error = |written: &str, right: &str, more: &str| {
        no_type(at(input, written, 0).start, written, right, more)
    };
    assert_parse(
        "types_with_nothing_in_laros",
        Entry::File,
        input,
        &[
            error("a: React.FC<Props>", "… a", OF_REACT),
            error("b: Array<Date>", "List<…> b", DATE),
        ],
    );
}

/// A type of the program's own may be missing only its import, so it's told only where its type argument
/// is React's too.
#[test]
fn a_type_that_may_be_the_programs_own_keeps_its_name() {
    let mut wrong = Vec::new();
    let types = [
        "Dispatch",
        "Dispatch<string>",
        "Dispatch<User>",
        "ClickEventHandler",
        "ClickEventHandler<string>",
        "Event",
        "File",
    ];
    for place in PLACES {
        for ty in types {
            let written = format!("a: {ty}");
            wrong.extend(differs(place, &written, "string a", |start| {
                no_type(start, &written, &format!("{ty} a"), ".")
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * types.len());
}

/// Each declared above its use, below it, or imported: the advice keeps its name, and before the name of
/// the value it's no error at all.
#[test]
fn a_type_of_the_files_own_with_such_a_name_is_its_own() {
    for name in [
        "FC",
        "CSSProperties",
        "ReactNode",
        "ChangeEvent",
        "Date",
        "Promise",
        "URL",
        "Error",
    ] {
        let used = |param: &str| format!("function void f({param}) {{ g(a) }}\n");
        for declared in [
            format!("record {name} {{ string s }}\n"),
            format!("union {name} = A | B\n"),
            format!("newtype {name}(string)\n"),
            format!("interface {name} {{ function string s() }}\n"),
            format!("import {{ {name} }} from \"./b\"\n"),
            format!("import {{ B as {name} }} from \"./b\"\n"),
        ] {
            let written = format!("a: {name}");
            let mut inputs = vec![format!("{declared}{}", used(&written))];
            if !declared.starts_with("import") {
                inputs.push(format!("{}{declared}", used(&written)));
            }
            for input in inputs {
                let start = at(&input, &written, 0).start;
                assert_eq!(
                    check(Entry::File, &input).diags,
                    [no_type(start, &written, &format!("{name} a"), ".")],
                    "{input:?}"
                );
                let right = input.replace(&written, &format!("{name} a"));
                assert_eq!(check(Entry::File, &right).diags, [], "{right:?}");
            }
        }
    }
}
