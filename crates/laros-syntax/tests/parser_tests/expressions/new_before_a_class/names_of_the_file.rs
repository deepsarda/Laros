//! "A name your file declares or imports is yours. … The cases of a union your file declares or
//! imports are yours too" (Language specification → Modules → Replaced JavaScript built-ins, rule 2).
//! So `new Date(n)` is `Date(n)` where the file has a `Date`, or the record literal `Date { … }`
//! where that's a record (Expressions → Type names as values), and gets the table's row where the
//! file only speaks of one. A case of a union from another file is no name of this one's text, so
//! none is here.

use laros_diagnostics::{Arg, NoteId, messages::S106};

use super::{Advice, Call, DATE, ERROR, PATTERN, Without, Write, no_new, no_new_at};
use crate::around::assert_none;
use crate::{Entry, assert_parse, at, check, diag};

/// Classes that Laros has something else for, and what the error at `new Name(n)` says where the
/// name isn't the file's own.
const CLASSES: [(&str, Advice<'_>); 6] = [
    ("Date", DATE),
    ("Set", Write("Set.from(n)")),
    ("Map", Write("Map.from(n)")),
    ("Error", ERROR),
    ("RegExp", PATTERN),
    ("WeakMap", Without("WeakMap")),
];

/// A function with an object of the class `§` in it.
const USE: &str = "function void f(number n) {\n  a = new §(n)\n}\n";

/// What the class is, by what the error says: that its name is called, that a record is written out,
/// or named where it has no fields, or what its row of the table does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Is {
    TheFilesOwn,
    ARecordOfTheFile,
    ARecordWithNoFields,
    Javascripts,
}

/// Asserts that the object in each of `files`, whose `§` is the class's name, is one error for every
/// class, and that its advice takes the class for what it `is`.
#[track_caller]
fn assert_each(files: impl IntoIterator<Item = String>, is: Is) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for file in files {
        for (class, row) in CLASSES {
            all += 1;
            let input = file.replace('§', class);
            let start = input.find("new ").expect("an object");
            let (call, record) = (format!("{class}(n)"), format!("{class} {{ … }}"));
            let advice = match is {
                Is::TheFilesOwn => Call(&call),
                Is::ARecordOfTheFile => Write(&record),
                Is::ARecordWithNoFields => Write(class),
                Is::Javascripts => row,
            };
            let diags = check(Entry::File, &input).diags;
            if diags != [no_new_at(start, advice)] {
                wrong.push(format!("{input:?}\n  {diags:?}\n  not {advice:?}"));
            }
        }
    }
    assert_none(&wrong, all);
}

/// `line` above the object, and below it.
fn on_both_sides(line: &str) -> [String; 2] {
    [format!("{line}\n{USE}"), format!("{USE}{line}\n")]
}

/// Every declaration but a record's that gives the file a name which starts uppercase.
const DECLARED: [&str; 16] = [
    "newtype §(number)",
    "export newtype §(number)",
    "interface § { function number day() }",
    "tag §(string id)",
    "store § {\n  mut number n = 0\n}",
    "component §() {\n  <p>a</p>\n}",
    "export component §(string a) { <p>@{a}</p> }",
    "union § = Early(number n) | Late",
    "union §\n  = Early(number n)\n  | Late",
    // The cases of a union.
    "union Outcome = Done | §(number at)",
    "union Outcome = §(number at) | Done",
    "export union Outcome = § | Done",
    "union Outcome =\n  Done(string text)\n  | §(number at)",
    "union Outcome =\n  | Done\n  | §(number at)\n  | Late",
    "union Outcome = Done(Map<string, number> all) | §(number at)",
    "union Outcome = Done <!-- a | b --> | §(number at)",
];

#[test]
fn a_class_that_the_file_declares_is_called_whether_it_stands_above_or_below() {
    assert_each(
        DECLARED.into_iter().flat_map(on_both_sides),
        Is::TheFilesOwn,
    );
}

/// A record has no call: its fields are written out by their names.
#[test]
fn a_record_that_the_file_declares_is_written_out_with_its_fields() {
    let records = [
        "record § { number day }",
        "record § {\n  number day\n  string text\n}",
        "record §\n{\n  number day\n}",
        "export record § { number day }",
    ];
    assert_each(
        records.into_iter().flat_map(on_both_sides),
        Is::ARecordOfTheFile,
    );
}

/// "A record with no fields, written by its name alone" (Expressions → Type names as values).
#[test]
fn a_record_with_no_fields_that_the_file_declares_is_its_name_alone() {
    let records = [
        "record § {}",
        "record § { }",
        "record § {\n}",
        "record § { <!-- none --> }",
        "export record § {}",
    ];
    assert_each(
        records.into_iter().flat_map(on_both_sides),
        Is::ARecordWithNoFields,
    );
}

/// C# writes an object so. What stands behind the `new` is a record literal already, whatever its name
/// is.
#[test]
fn a_record_written_out_behind_a_new_stays_as_it_is() {
    let todo = "Todo { title: \"b\" }";
    let rows = [
        ("record Todo { string title }", todo),
        (
            "record Todo { string title }",
            "Todo { title: \"b\" }.title",
        ),
        ("import { Todo } from \"./todos\"", todo),
        ("string s = \"\"", todo),
        ("import ui from \"./ui\"", "ui.Todo { title: \"b\" }.title"),
        ("record Map { number size }", "Map { size: 1 }"),
        ("record Map { number size }", "Map { size: 1 }.size"),
    ];
    for (line, made) in rows {
        let input = format!("{line}\nfunction void f() {{\n  a = new {made}\n}}\n");
        assert_eq!(
            check(Entry::File, &input).diags,
            [no_new(&input, 0, Write(made))],
            "{input:?}"
        );
    }
}

/// "If you write a function called `fetch` … it's an ordinary name". One that starts uppercase is an
/// error of its own, and the file's all the same.
#[test]
fn a_class_with_the_name_of_a_function_of_the_file_is_called() {
    for function in [
        "function string §(number n) { return \"a\" }",
        "function List<string> §(number n) { return [] }",
        "export function string §<T>(T n) { return \"a\" }",
    ] {
        for (class, _) in CLASSES {
            let input = format!("{function}\n{USE}").replace('§', class);
            let (first, rest) = class.split_at(1);
            let renamed = format!("{}{rest}", first.to_lowercase());
            let mut name = at(&input, &format!(" {class}"), 0);
            name.start += 1;
            let expected = [
                diag(
                    S106 {
                        kind: NoteId::FunctionNames,
                        fix: NoteId::RenameTo.with([Arg::from(class), Arg::from(&renamed)]),
                    },
                    name,
                    class,
                ),
                no_new(&input, 0, Call(&format!("{class}(n)"))),
            ];
            assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
        }
    }
}

/// The name of a class that Laros has nothing else for goes the same way, called or not.
#[test]
fn a_new_before_any_record_of_the_file_writes_the_record() {
    let input = concat!(
        "record Todo { string title }\n",
        "function void f() {\n",
        "  a = new Todo(\"b\")\n",
        "  a = new Todo({ title: \"b\" })\n",
        "  a = new Todo\n",
        "  a = new Todo(\"b\").title\n",
        "  a = new Todos(\"b\")\n",
        "}\n",
    );
    let todo = Write("Todo { … }");
    assert_parse(
        "new_before_a_record_of_the_file",
        Entry::File,
        input,
        &[
            no_new(input, 0, todo),
            no_new(input, 1, todo),
            no_new(input, 2, todo),
            no_new(input, 3, todo),
            no_new(input, 4, Call("Todos(\"b\")")),
        ],
    );
}

/// What an imported name declares is in another file, so it's a class as any other.
#[test]
fn a_class_that_the_file_imports_is_called() {
    let imports = [
        "import { § } from \"./days\"",
        "import { Day, § } from \"./days\"",
        "import { §, Day } from \"./days\"",
        "import { Day as § } from \"./days\"",
        "import {\n  Day,\n  §,\n} from \"./days\"",
        "import {\n  Day as §,\n} from \"./days\"",
        "import { § }\n  from \"./days\"",
        "import § from \"some-package\"",
        "import { Day } from \"./days\"\nimport { § } from \"some-package\"",
    ];
    assert_each(
        imports.map(|import| format!("{import}\n{USE}")),
        Is::TheFilesOwn,
    );
}

/// "`as` renames, only inside imports", so the name before it is none of this file's.
#[test]
fn a_class_imported_under_another_name_is_javascripts() {
    let imports = [
        "import { § as Day } from \"./days\"",
        "import { Late, § as Day } from \"./days\"",
        "import {\n  § as Day,\n} from \"./days\"",
        "import { day } from \"./§\"",
    ];
    assert_each(
        imports.map(|import| format!("{import}\n{USE}")),
        Is::Javascripts,
    );
}

/// A type's name doesn't declare it, wherever it stands, and neither does a longer name.
#[test]
fn a_class_that_the_file_only_names_is_javascripts() {
    let used = [
        "function void g(§ d) { h(d) }",
        "function §? g() { return null }",
        "record Event { § at }",
        "record Event {\n  § at\n}",
        "union Outcome = Done(§ at) | Late",
        "union Outcome =\n  | Done(\n    § at\n  )\n  | Late",
        "interface Planned { function § day() }",
        "impl § for Day {\n  function number day() { return 1 }\n}",
        "component Day(§ d) {\n  <p>a</p>\n}",
        "store Day {\n  mut §? d = null\n}",
        "record §s { number day }",
        "record My§ { number day }",
        "record Day { number my§ }",
        "string s = \"record § { number day }\"",
    ];
    assert_each(used.into_iter().flat_map(on_both_sides), Is::Javascripts);
}

/// Each is what's left of a declaration, or a sentence that reads like one, at its line's start.
#[test]
fn a_declaration_in_a_comment_a_string_or_a_pages_text_declares_nothing() {
    let texts = [
        "<!-- record § { number day } -->",
        "<!-- record § { number day }\nnewtype §(number) -->",
        "<!--\nrecord § { number day }\n-->",
        "<!--\nimport { § } from \"./days\"\n-->",
        "union Outcome = Done <!-- | § --> | Late",
        "string s = \"\"\"\nrecord § { number day }\n\"\"\"",
        "component Day() {\n<p>\nrecord § is a word of this page\n</p>\n}",
        "Markup words = <p>\nrecord § is a word of this page\n</p>",
    ];
    assert_each(texts.into_iter().flat_map(on_both_sides), Is::Javascripts);
}

/// How a line is indented says nothing, "a `;` may stand in its place" where a line break ends a
/// declaration, and one that isn't complete goes on below (Lexical structure → Statements and line
/// breaks).
#[test]
fn a_class_declared_on_a_line_of_any_form_is_the_files_own() {
    let lines = [
        "  newtype §(number)",
        "\tnewtype §(number)",
        "<!-- a day --> newtype §(number)",
        "record Day { number n }; newtype §(number)",
        "export <!-- a day --> newtype §(number)",
        "union Outcome =\nDone\n| §(number at)",
    ];
    assert_each(lines.into_iter().flat_map(on_both_sides), Is::TheFilesOwn);
    let records = [
        "  record § { number day }",
        "<!-- a day --> record § { number day }",
        "newtype Day(number); record § { number day }",
        "export <!-- a day --> record § { number day }",
    ];
    assert_each(
        records.into_iter().flat_map(on_both_sides),
        Is::ARecordOfTheFile,
    );
    let imports = [
        "import {\n§,\nDay\n} from \"./days\"",
        "import {\n  Day, <!-- and -->\n  §\n} from \"./days\"",
    ];
    assert_each(
        imports.map(|import| format!("{import}\n{USE}")),
        Is::TheFilesOwn,
    );
}

#[test]
fn a_class_is_the_files_own_with_a_byte_order_mark_and_with_windows_line_breaks() {
    let above = |declared: &str| format!("{declared}\n{USE}");
    assert_each(
        [
            format!("\u{FEFF}{}", above("newtype §(number)")),
            format!("\u{FEFF}{}", above("import { § } from \"./days\"")),
            above("union Outcome =\n  | Done\n  | §(number at)").replace('\n', "\r\n"),
            above("import {\n  Day,\n  §,\n} from \"./days\"").replace('\n', "\r\n"),
            format!("{USE}newtype §(number)\n").replace('\n', "\r\n"),
        ],
        Is::TheFilesOwn,
    );
}

/// With its members, with no call, and with the tree of the whole file.
#[test]
fn objects_of_the_files_own_classes_and_of_javascripts_in_one_file() {
    let input = concat!(
        "import { Map, Bag as Set, Date as Day } from \"./bags\"\n",
        "import Error from \"some-package\"\n",
        "union Outcome = RegExp(string text) | Late(Date at)\n",
        "function void f() {\n",
        "  a = new Map()\n",
        "  a = new Map<string, number>().size\n",
        "  a = new Set([b, c])\n",
        "  a = new Error\n",
        "  a = new RegExp(\"b\")\n",
        "  a = new Day(1)\n",
        "  a = new Date()\n",
        "  a = new Proxy(b)\n",
        "  a = new WeakRef(b)\n",
        "}\n",
        "newtype Proxy(number)\n",
        "record WeakRef { number n }\n",
    );
    assert_parse(
        "new_before_the_files_own_classes",
        Entry::File,
        input,
        &[
            no_new(input, 0, Call("Map()")),
            no_new(input, 1, Call("Map<string, number>().size")),
            no_new(input, 2, Call("Set([b, c])")),
            no_new(input, 3, Call("Error()")),
            no_new(input, 4, Call("RegExp(\"b\")")),
            no_new(input, 5, Call("Day(1)")),
            no_new(input, 6, DATE),
            no_new(input, 7, Call("Proxy(b)")),
            no_new(input, 8, Write("WeakRef { … }")),
        ],
    );
}
