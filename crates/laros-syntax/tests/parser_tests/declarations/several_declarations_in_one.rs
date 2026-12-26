//! `let a = 1, b = 2`, and `int a = 1, b = 2` as in Java, C# and C: one error over the whole line, "and
//! every name counts as declared. `int a, b` with no values is the same error, in a component's or a
//! page's body too" (Language specification → Declarations → The order of parts).

use laros_diagnostics::messages::S182;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::recovery::text_in_code;
use crate::{Diag, EXPORTS, Entry, assert_parse, at, check, diag};

/// A line with two names or three, as many as its number says.
const SEVERAL: [(&str, usize); 19] = [
    ("let a = 1, b = 2", 2),
    ("const a = 1, b = \"x\", c = true", 3),
    ("var a = 1,\n    b = 2,\n    c", 3),
    ("let a = 1\n  , b = 2", 2),
    ("let a, b", 2),
    ("let a, b = 1", 2),
    ("let a: number = 1, b: string[] = []", 2),
    ("let a: Array<Todo[]>,\n    b: Foo = make()", 2),
    // A comma inside a value isn't one between two names, and neither is one in what a function shows.
    ("let a = f(1, 2), b = [1, 2], c = { d: 1, e: 2 }", 3),
    ("const a = () => <b>x, y</b>, b = 2", 2),
    // With the type in front, as in Java, C# and C.
    ("number a = 1, b = 2", 2),
    ("int a = 1, b = 2, c = 3", 3),
    ("String a = \"x\",\n    b = \"y\"", 2),
    ("string[] a = [], b = []", 2),
    ("Todo a = first(), b = last()", 2),
    ("int a, b", 2),
    ("int a,\n    b", 2),
    ("List<string> a, b", 2),
    // With both.
    ("const int a = 1, b = 2", 2),
];

/// Where a value is declared, and whether one that changes is a `mut` there: a file's own values
/// never change.
const PLACES: [(Entry, &str, bool); 9] = [
    (
        Entry::File,
        "number n = 1\n§\nrecord R { string s }\n",
        false,
    ),
    (Entry::File, "§;\nrecord R { string s }\n", false),
    (
        Entry::File,
        "store S {\n  §\n  mut number n = 1\n}\nnumber m = 1\n",
        true,
    ),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        true,
    ),
    (
        Entry::File,
        "page Home() {\n  <p>a</p>\n  §\n  <p>b</p>\n}\n",
        true,
    ),
    (
        Entry::File,
        "component A(boolean z) {\n  if (z) {\n    §\n    <p>a</p>\n  }\n}\n",
        true,
    ),
    (Entry::Body, "§\ny = 2\n", true),
    (Entry::Body, "if (a) { § }\ny = 2\n", true),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n", true),
];

/// The one error over the whole declaration, `written`, which starts at `start`.
pub(super) fn one_at_a_time(start: usize, written: &str) -> Diag {
    diag(S182 {}, start..start + written.len(), written)
}

/// The names that `written` declares in the `§` of `text`, in the order they're written.
pub(super) fn names_declared((entry, text): (Entry, &str), written: &str) -> Vec<String> {
    let start = text.find('§').expect("a place for the names");
    check(entry, &text.replace('§', written))
        .root()
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
        .filter(|name| {
            let at = usize::from(name.text_range().start());
            (start..start + written.len()).contains(&at)
        })
        .map(|name| name.text().to_string())
        .collect()
}

/// What's wrong with `written`, a line of `names` names in the `§` of a place, if anything: it isn't the
/// one error, or not every name is declared.
fn wrong_with(place: (Entry, &str), written: &str, right: &str, names: usize) -> Option<String> {
    let differs = differs(place, written, right, |start| one_at_a_time(start, written));
    let declared = names_declared(place, written);
    let every_name = declared == ["a", "b", "c"][..names];
    differs.or_else(|| (!every_name).then(|| format!("{written:?}: {declared:?} in {:?}", place.1)))
}

#[test]
fn several_names_in_one_declaration_are_one_error_over_all_of_them_and_each_is_declared() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text, may_change) in PLACES {
        for (written, names) in SEVERAL {
            all += 1;
            wrong.extend(wrong_with((entry, text), written, "number a = 1", names));
            let has_a_word = ["let ", "const ", "var "]
                .iter()
                .any(|word| written.starts_with(word));
            if may_change && !has_a_word {
                all += 1;
                let written = format!("mut {written}");
                let right = "mut number a = 1";
                wrong.extend(wrong_with((entry, text), &written, right, names));
            }
        }
    }
    assert_none(&wrong, all);
}

/// A type that the file declares or imports is a type wherever it stands, so words that start with
/// its name are no text.
#[test]
fn several_names_with_no_values_after_a_type_of_yours_are_the_same_error_in_every_body() {
    // What gives the file the type: above the body, and below it.
    let types = [
        ("", "record Todo { string s }\n"),
        ("record Todo { string s }\n", ""),
        ("", "union Todo = Open | Done\n"),
        ("import { Todo } from \"./todos\"\n", ""),
    ];
    let bodies = PLACES
        .iter()
        .filter(|(entry, _, may_change)| *may_change && matches!(entry, Entry::File));
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (_, body, _) in bodies {
        for (above, below) in types {
            for kept in ["", "mut "] {
                all += 1;
                let text = format!("{above}{body}{below}");
                let written = format!("{kept}Todo a, b");
                let right = format!("{kept}Todo a = v()");
                wrong.extend(wrong_with((Entry::File, &text), &written, &right, 2));
            }
        }
    }
    assert_none(&wrong, all);
}

/// JavaScript's `export` is for every name behind it, so the error is over those, and each is declared.
#[test]
fn an_export_in_front_leaves_several_names_the_one_error() {
    let mut wrong = Vec::new();
    for (entry, export) in EXPORTS {
        let place = (entry, "number n = 1\n§\nrecord R { string s }\n");
        let right = format!("{export}number a = 1");
        for (behind, names) in SEVERAL {
            let written = format!("export {behind}");
            wrong.extend(differs(place, &written, &right, |start| {
                one_at_a_time(start + "export ".len(), behind)
            }));
            let declared = names_declared(place, &written);
            if declared != ["a", "b", "c"][..names] {
                wrong.push(format!("{written:?}: {declared:?}"));
            }
        }
    }
    assert_none(&wrong, EXPORTS.len() * SEVERAL.len());
}

/// "Words typed there, like `Hello there`, are reported as text in the wrong place, once for the
/// whole line" (Markup → Text, rule 2), whatever the first word and the commas are. With no type of the
/// name in the file, `Todo a, b` can't be told from a greeting.
#[test]
fn a_line_of_words_with_a_comma_is_text_in_the_wrong_place() {
    for line in [
        "let there be light, and more",
        "let us begin, he said",
        "let a: string and b, too",
        "Hello there, you",
        "Todo a, b",
    ] {
        let input = format!("component A() {{\n  {line}\n  <p>a</p>\n}}\n");
        let expected = text_in_code(&input, line);
        assert_eq!(check(Entry::File, &input).diags, [expected]);
    }
}

/// A comma inside one value, or between two parameters, stands between no two names.
#[test]
fn a_comma_that_stands_between_no_two_names_is_no_error() {
    for input in [
        "number a = f(1, 2)\n",
        "List<number> a = [1, 2]\n",
        "Map<string, number> a = { \"b\": 1, \"c\": 2 }\n",
        "(number, number) => number a = (number b, number c) => b + c\n",
        "function void f(number a, number b) { g(a, b) }\n",
        "record R { number a = 1, number b = 2 }\n",
    ] {
        assert_eq!(check(Entry::File, input).diags, [], "{input}");
    }
}

#[test]
fn the_trees_of_several_declarations_in_one() {
    let input = concat!(
        "const a = 1, b = 'x'\n",
        "component A() {\n",
        "  let open = false, <!-- whether it shows -->\n",
        "    size: number = 1,\n",
        "    items = [1, 2];\n",
        "  <p>@{size}</p>\n",
        "}\n",
        "int c, d\n",
        "number n = 1\n",
    );
    let error = |written: &str| one_at_a_time(at(input, written, 0).start, written);
    assert_parse(
        "several_declarations_in_one",
        Entry::File,
        input,
        &[
            error("const a = 1, b = 'x'"),
            error(
                "let open = false, <!-- whether it shows -->\n    size: number = 1,\n    items = [1, 2]",
            ),
            error("int c, d"),
        ],
    );
}
