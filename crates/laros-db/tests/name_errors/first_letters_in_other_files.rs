//! "A name with the wrong first letter is one error, where it's declared, and it's still declared"
//! (Language specification → Lexical structure → Names, rule 7), also for another file, however it
//! reaches the name: by an import, through `import * as`, or as a member of `db`, `content` or
//! `env`. It may use the name as it's written there, or as the error says to write it: once it's
//! renamed, that use is right.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_reported, compare, error, uppercase_in_env};

/// A file that declares a name and another that uses it, with `§` for the name and marks around
/// the one that declares it.
struct Shared {
    kind: &'static str,
    declaring: (&'static str, &'static str),
    using: (&'static str, &'static str),
    wrong: &'static str,
    right: &'static str,
}

const fn shared(
    kind: &'static str,
    declaring: (&'static str, &'static str),
    using: (&'static str, &'static str),
    [wrong, right]: [&'static str; 2],
) -> Shared {
    Shared {
        kind,
        declaring,
        using,
        wrong,
        right,
    }
}

const A: &str = "lib/a.lr";
const B: &str = "lib/b.lr";
const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "components/a.component.lr";

#[rustfmt::skip]
const SHARED: &[Shared] = &[
    // By name.
    shared("record", (B, "record «§» { string id }\n"), (A, "import { § } from \"./b\"\nfunction List<§> all(§ one) { return [one] }\n"), ["todo", "Todo"]),
    shared("union", (B, "union «§» = Open | Shut\n"), (A, "import { § } from \"./b\"\nfunction § f() { return §.Open }\n"), ["state", "State"]),
    shared("case", (B, "union Shape = «§» | Square\n"), (A, "import { Shape } from \"./b\"\nfunction List<Shape> f() { return [§, Shape.§] }\n"), ["date", "Date"]),
    shared("newtype", (B, "newtype «§»(string)\n"), (A, "import { § } from \"./b\"\nfunction § f() { return §(\"a\") }\n"), ["email", "Email"]),
    shared("interface", (B, "interface «§» { function string label() }\n"), (A, "import { § } from \"./b\"\nrecord R { string s }\nimpl § for R { function string label() { return self.s } }\n"), ["labeled", "Labeled"]),
    shared("component", ("components/b.component.lr", "component «§»() { <p>a</p> }\n"), (COMPONENT, "import { § } from \"./b.component\"\ncomponent A() { <div><§ /></div> }\n"), ["card", "Card"]),
    shared("store", ("components/b.store.lr", "store «§» { mut number count = 0 }\n"), (COMPONENT, "import { § } from \"./b.store\"\ncomponent A() uses § { <p>@{§.count}</p> }\n"), ["cart", "Cart"]),
    shared("tag", ("db/b.lr", "tag «§»\n"), ("db/a.lr", "import { § } from \"./b\"\n@reads(§)\nfunction number all() { return 1 }\n"), ["todos", "Todos"]),
    shared("collection", ("recipes.content.lr", "collection «§» from \"recipes/*.md\" { string title }\n"), (A, "import { § } from \"~/recipes.content\"\nfunction string f(§ r) { return r.title }\n"), ["recipe", "Recipe"]),
    shared("function", (B, "function number «§»() { return 1 }\n"), (A, "import { § } from \"./b\"\nfunction number f() { return §() + 1 }\n"), ["Total", "total"]),
    shared("function", (B, "function number «§»() { return 1 }\n"), (A, "import { § as other } from \"./b\"\nfunction number f() { return other() }\n"), ["Total", "total"]),
    shared("function", ("lib/b.server.lr", "export function number «§»() { return 1 }\n"), (SERVER, "import { § } from \"./b.server\"\nfunction number f() { return §() }\n"), ["Total", "total"]),
    shared("constant", (B, "number «§» = 3\n"), (A, "import { § } from \"./b\"\nfunction number f() { return § }\n"), ["MAX_SIZE", "maxSize"]),
    // Through `import * as`.
    shared("function", (B, "function number «§»() { return 1 }\n"), (A, "import * as lib from \"./b\"\nfunction number f() { return lib.§() }\n"), ["Total", "total"]),
    shared("constant", (B, "number «§» = 3\n"), (A, "import * as lib from \"./b\"\nfunction number f() { return lib.§ }\n"), ["MAX_SIZE", "maxSize"]),
    // As a member of one of the project's own modules.
    shared("function", ("db/b.lr", "@reads\nfunction number «§»() { return 1 }\n"), (SERVER, "function number f() { return db.b.§() }\n"), ["Total", "total"]),
    shared("function", ("db/b.lr", "@reads\nfunction number «§»() { return 1 }\n"), ("lib/a.test.lr", "test \"t\" {\n  mock db.b.§ => 1\n}\n"), ["Total", "total"]),
    shared("collection", ("recipes.content.lr", "collection «§» from \"recipes/*.md\" { string title }\n"), (A, "function List<content.§> f() { return content.§.all() }\n"), ["recipe", "Recipe"]),
    shared("variable", ("app.config.lr", "config { env { string «§» } }\n"), (SERVER, "function string f() { return env.§ }\n"), ["RatesUrl", "ratesUrl"]),
];

fn wrong_letter(kind: &str, wrong: &str, right: &str) -> Expected {
    let (code, letter) = if right.starts_with(|c: char| c.is_ascii_uppercase()) {
        (Code::S177, "an uppercase")
    } else {
        (Code::S106, "a lowercase")
    };
    error(
        code,
        &format!("{kind} names start with {letter} letter"),
        &format!("Rename `{wrong}` to `{right}`."),
    )
}

/// Asserts that each line of [`SHARED`] has the errors `errors` gives it, with the name `declared`
/// gives it in the one file and the name `used` gives it in the other.
#[track_caller]
fn assert_lines(
    declared: impl Fn(&Shared) -> String,
    used: impl Fn(&Shared) -> &'static str,
    errors: impl Fn(&Shared) -> Vec<Expected>,
) {
    let mut wrong = Vec::new();
    for line in SHARED {
        let declaring = line.declaring.1.replace("«§»", &declared(line));
        let using = line.using.1.replace('§', used(line));
        let files = [(line.declaring.0, &*declaring), (line.using.0, &*using)];
        let (found, expected) = compare(&files, &errors(line));
        if found != expected {
            wrong.push(format!(
                "{declaring}{using}\n  expected {expected:?}\n  found    {found:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

fn its_error(line: &Shared) -> Vec<Expected> {
    vec![if line.declaring.0 == "app.config.lr" {
        uppercase_in_env(line.right, "RATES_URL")
    } else {
        wrong_letter(line.kind, line.wrong, line.right)
    }]
}

fn marked(line: &Shared) -> String {
    format!("«{}»", line.wrong)
}

#[test]
fn another_files_use_of_a_misnamed_declaration_as_its_written_has_no_error() {
    assert_lines(marked, |line| line.wrong, its_error);
}

#[test]
fn another_files_use_of_a_misnamed_declaration_as_its_to_be_called_has_no_error() {
    assert_lines(marked, |line| line.right, its_error);
}

#[test]
fn another_files_use_of_a_well_named_declaration_has_no_error() {
    let declared = |line: &Shared| String::from(line.right);
    assert_lines(declared, |line| line.right, |_| Vec::new());
}

/// So the lines above say that the declaration counts. An import that finds nothing is the one error,
/// and without one each use is. `Shape.Date` waits for its type.
#[test]
fn another_files_use_of_a_name_that_nothing_declares_is_an_error() {
    for line in SHARED {
        let is_uppercase = line.right.starts_with(|c: char| c.is_ascii_uppercase());
        let declared = if is_uppercase { "Other" } else { "other" };
        for name in [line.wrong, line.right] {
            let declaring = line.declaring.1.replace("«§»", declared);
            let uses = if line.using.1.contains("import { § ") {
                1
            } else {
                line.using.1.replace("Shape.§", "").matches('§').count()
            };
            let using = line.using.1.replace('§', name);
            let files = [(line.declaring.0, &*declaring), (line.using.0, &*using)];
            assert_reported(&files, name, uses);
        }
    }
}

/// The mistake is the import's when the declaration starts as it should. It lists what the file
/// shares, and the unknown name in the code below is no second error.
#[test]
fn an_import_with_the_wrong_first_letter_of_a_well_named_declaration_is_the_error() {
    let declares_no = |name: &str, near: &str| {
        error(
            Code::F028,
            &format!("lib/b.lr declares no {name}"),
            &format!("It shares Todo and total. Did you mean {near}?"),
        )
    };
    assert_errors(
        &[
            (
                B,
                "record Todo { string id }\nfunction number total() { return 1 }\n",
            ),
            (
                A,
                concat!(
                    "import { «todo», «Total» } from \"./b\"\n",
                    "function number f(List<todo> l) { return Total() }\n",
                ),
            ),
        ],
        &[declares_no("todo", "Todo"), declares_no("Total", "total")],
    );
}

/// "A type of a Laros file is the exception, and is imported by its own name" (Modules → Imports,
/// rule 7), so the dot is a mistake of its own where the type is there by the name written. By the
/// name it's to have, there's nothing yet to say that about.
#[test]
fn a_misnamed_type_read_through_star_is_told_the_name_to_import() {
    let row = || wrong_letter("record", "row", "Row");
    let b = (B, "record «row» { string id }\n");
    assert_errors(
        &[
            b,
            (
                A,
                "import * as lib from \"./b\"\nfunction void f(lib.Row r) { }\n",
            ),
        ],
        &[row()],
    );
    let dotted = error(
        Code::F049,
        "lib.row is a type of your own, which is written without a dot",
        "Import it: import { Row } from \"./b\".",
    );
    assert_errors(
        &[
            b,
            (
                A,
                "import * as lib from \"./b\"\nfunction void f(«lib.row» r) { }\n",
            ),
        ],
        &[row(), dotted],
    );
}

/// The file imports the type by its own name already, so that's the name to write.
#[test]
fn a_misnamed_type_read_through_star_and_imported_too_is_told_its_name_to_be() {
    let dotted = error(
        Code::F049,
        "lib.row is a type of your own, which is written without a dot",
        "Write Row: the file imports it by that name.",
    );
    assert_errors(
        &[
            (B, "record «row» { string id }\n"),
            (
                A,
                concat!(
                    "import * as lib from \"./b\"\n",
                    "import { row } from \"./b\"\n",
                    "function void f(«lib.row» r, row other) { }\n",
                ),
            ),
        ],
        &[wrong_letter("record", "row", "Row"), dotted],
    );
}

/// "The cases of a union your file declares or imports are yours too" (Modules → Replaced
/// JavaScript built-ins, rule 2), so `Date` is the case that `date` is to be.
#[test]
fn a_misnamed_case_to_be_called_like_a_javascript_name_is_yours_by_both_names() {
    for name in ["date", "Date"] {
        let case = || vec![wrong_letter("case", "date", "Date")];
        let union = "union Kind = «date» | Other\n";
        let uses = format!("function Kind f() {{ return {name} }}\n");
        assert_errors(&[(A, &format!("{union}{uses}"))], &case());
        let importing = format!("import {{ Kind }} from \"./b\"\n{uses}");
        assert_errors(&[(B, union), (A, &importing)], &case());
    }
}

/// The name before `is` is one of the function's own type parameters (Types → Generics, rule 2),
/// by the name it has or by the one it's to have.
#[test]
fn a_where_clause_names_a_misnamed_type_parameter_either_way() {
    for name in ["t", "T"] {
        let src = [
            "function List<§> sorted<«t»>(List<§> items) where § is Comparable { return items }\n",
            "function void f() {\n",
            "  function § larger<«t»>(§ a, § b) where § is Comparable { return a }\n",
            "  log.info(larger(1, 2))\n",
            "}\n",
        ]
        .concat()
        .replace('§', name);
        let t = || wrong_letter("type parameter", "t", "T");
        assert_errors(&[(A, &src)], &[t(), t()]);
    }
}
