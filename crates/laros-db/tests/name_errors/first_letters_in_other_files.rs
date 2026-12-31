//! "A name with the wrong first letter is one error, where it's declared, and it's still declared"
//! (Language specification → Lexical structure → Names, rule 7), also for another file, however it
//! reaches the name: by an import, through `import * as`, or as a member of `db`, `content` or
//! `env`. A component may also be used by the name that the error says to write: once it's renamed, that
//! use is right.

use crate::but_the_types::shown_but_the_types;
use crate::edits::with_changes;
use crate::{
    Expected, assert_errors, assert_reported, compare, fp, near_in_file, project, wrong_letter,
};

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
    shared("a record", (B, "record «§» { string id }\n"), (A, "import { § } from \"./b\"\nfunction List<§> all(§ one) { return [one] }\n"), ["todo", "Todo"]),
    shared("a union", (B, "union «§» = Open | Shut\n"), (A, "import { § } from \"./b\"\nfunction § f() { return §.Open }\nfunction number g(§ s) {\n  return match (s) {\n    §.Open => 1\n    §.Shut => 2\n  }\n}\n"), ["state", "State"]),
    shared("a case", (B, "union Shape = «§» | Square\n"), (A, "import { Shape } from \"./b\"\nfunction List<Shape> f() { return [§, Shape.§] }\n"), ["date", "Date"]),
    shared("a newtype", (B, "newtype «§»(string)\n"), (A, "import { § } from \"./b\"\nfunction § f() { return §(\"a\") }\n"), ["email", "Email"]),
    shared("an interface", (B, "interface «§» { function string label() }\n"), (A, "import { § } from \"./b\"\nrecord R { string s }\nimpl § for R { function string label() { return self.s } }\n"), ["labeled", "Labeled"]),
    shared("a component", ("components/b.component.lr", "component «§»() { <p>a</p> }\n"), (COMPONENT, "import { § } from \"./b.component\"\ncomponent A() { <div><§ /></div> }\n"), ["card", "Card"]),
    shared("a store", ("components/b.store.lr", "store «§» { mut number count = 0 }\n"), (COMPONENT, "import { § } from \"./b.store\"\ncomponent A() uses § { <p>@{§.count}</p> }\n"), ["cart", "Cart"]),
    shared("a tag", ("db/b.lr", "tag «§»\n"), ("db/a.lr", "import { § } from \"./b\"\n@reads(§)\nfunction number all() { return 1 }\n"), ["todos", "Todos"]),
    shared("a collection", ("recipes.content.lr", "collection «§» from \"recipes/*.md\" { string title }\n"), (A, "import { § } from \"~/recipes.content\"\nfunction string f(§ r) { return r.title }\n"), ["recipe", "Recipe"]),
    shared("a function", (B, "function number «§»() { return 1 }\n"), (A, "import { § } from \"./b\"\nfunction number f() { return §() + 1 }\n"), ["Total", "total"]),
    shared("a function", (B, "function number «§»() { return 1 }\n"), (A, "import { § as other } from \"./b\"\nfunction number f() { return other() }\n"), ["Total", "total"]),
    shared("a function", ("lib/b.server.lr", "export function number «§»() { return 1 }\n"), (SERVER, "import { § } from \"./b.server\"\nfunction number f() { return §() }\n"), ["Total", "total"]),
    shared("a variable", (B, "number «§» = 3\n"), (A, "import { § } from \"./b\"\nfunction number f() { return § }\n"), ["MAX_SIZE", "maxSize"]),
    // Through `import * as`.
    shared("a function", (B, "function number «§»() { return 1 }\n"), (A, "import * as lib from \"./b\"\nfunction number f() { return lib.§() }\n"), ["Total", "total"]),
    shared("a variable", (B, "number «§» = 3\n"), (A, "import * as lib from \"./b\"\nfunction number f() { return lib.§ }\n"), ["MAX_SIZE", "maxSize"]),
    // As a member of one of the project's own modules.
    shared("a function", ("db/b.lr", "@reads()\nfunction number «§»() { return 1 }\n"), (SERVER, "function number f() { return db.b.§()? }\n"), ["Total", "total"]),
    shared("a function", ("db/b.lr", "@reads()\nfunction number «§»() { return 1 }\n"), ("lib/a.test.lr", "test \"t\" {\n  mock db.b.§ => 1\n}\n"), ["Total", "total"]),
    shared("a collection", ("recipes.content.lr", "collection «§» from \"recipes/*.md\" { string title }\n"), (A, "function List<content.§> f() { return content.§.all() }\n"), ["recipe", "Recipe"]),
    shared("a variable", ("app.config.lr", "config { env { string «§» } }\n"), (SERVER, "function string f() { return env.§ }\n"), ["RatesUrl", "ratesUrl"]),
];

/// Asserts that each of `lines` has the errors `errors` gives it, with the name `declared`
/// gives it in the one file and the name `used` gives it in the other.
#[track_caller]
fn assert_lines<'a>(
    lines: impl Iterator<Item = &'a Shared>,
    declared: impl Fn(&Shared) -> String,
    used: impl Fn(&Shared) -> &'static str,
    errors: impl Fn(&Shared) -> Vec<Expected>,
) {
    let mut wrong = Vec::new();
    for line in lines {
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

/// Whether the quick fix writes the right name: only types tell where a case is used, and the config's `env` is
/// known as a project's member.
fn is_renamed(line: &Shared) -> bool {
    line.kind != "a case" && line.declaring.0 != "app.config.lr"
}

fn its_error(line: &Shared) -> Vec<Expected> {
    let error = wrong_letter(line.kind, line.right);
    vec![if is_renamed(line) {
        error.rewritten_as(line.right)
    } else {
        error
    }]
}

fn marked(line: &Shared) -> String {
    format!("«{}»", line.wrong)
}

#[test]
fn another_files_use_of_a_misnamed_declaration_as_its_written_has_no_error() {
    assert_lines(SHARED.iter(), marked, |line| line.wrong, its_error);
}

#[test]
fn another_files_use_of_a_misnamed_component_as_its_to_be_called_has_no_error() {
    let components = SHARED.iter().filter(|line| line.kind == "a component");
    assert_lines(components, marked, |line| line.right, its_error);
}

/// `laros fix` leaves the uses that name lookup doesn't know: with a lowercase letter, a component's is a tag of
/// HTML and a tag's a destination, and a member in a type isn't looked up yet.
#[test]
fn laros_fix_writes_the_right_name_in_each_file_that_uses_it() {
    const NOT_KNOWN: [&str; 3] = ["<§ />", "@reads(§)", "<content.§>"];
    for line in SHARED.iter().filter(|line| is_renamed(line)) {
        let declaring = (line.declaring.0, line.declaring.1.replace("«§»", "§"));
        let using = (line.using.0, String::from(line.using.1));
        let files = [declaring, using];
        let texts = files
            .each_ref()
            .map(|(path, text)| (*path, text.replace('§', line.wrong)));
        let (db, _) = project(&texts.each_ref().map(|(path, text)| (*path, &**text)));
        let file = db.laros_file(&fp(line.declaring.0)).expect("a Laros file");
        let errors = shown_but_the_types(&db, file);
        let edit = errors
            .iter()
            .find_map(|error| error.edit.as_ref())
            .expect("an edit");
        assert!(edit.safe, "{edit:?}");
        for ((path, text), (_, wrong)) in files.iter().zip(&texts) {
            let right = NOT_KNOWN
                .iter()
                .fold(text.clone(), |text, &use_| {
                    text.replace(use_, &use_.replace('§', line.wrong))
                })
                .replace('§', line.right);
            assert_eq!(with_changes(&db, &edit.changes, path, wrong), right);
        }
    }
}

/// The error has no quick fix where the right name stands for something else already: `laros fix` would give
/// both the same one, here a record and the component that shows it, and a parameter and a variable.
#[test]
fn a_misnamed_declaration_whose_right_name_is_taken_where_its_used_has_no_quick_fix() {
    assert_errors(
        &[
            ("lib/types.lr", "record «todo» { string title }\n"),
            (
                "ui/todo.component.lr",
                concat!(
                    "import { todo } from \"../lib/types\"\n",
                    "component Todo(todo item) { <li>@{item.title}</li> }\n",
                ),
            ),
        ],
        &[wrong_letter("a record", "Todo")],
    );
    assert_errors(
        &[(
            A,
            concat!(
                "function string greeting(string «Name») {\n",
                "  string name = \"Asha\"\n",
                "  return Name + name\n",
                "}\n",
            ),
        )],
        &[wrong_letter("a parameter", "name")],
    );
}

#[test]
fn another_files_use_of_a_well_named_declaration_has_no_error() {
    let declared = |line: &Shared| String::from(line.right);
    assert_lines(SHARED.iter(), declared, |line| line.right, |_| Vec::new());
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
    let declares_no = |name: &str, near: &str| near_in_file("lib/b.lr", name, near);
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

/// "The cases of a union your file declares or imports are yours too" (Modules → Replaced
/// JavaScript built-ins, rule 2), so `Date` is the case that `date` is to be.
#[test]
fn a_misnamed_case_to_be_called_like_a_javascript_name_is_yours_by_both_names() {
    for name in ["date", "Date"] {
        let case = || vec![wrong_letter("a case", "Date")];
        let union = "union Kind = «date» | Other\n";
        let uses = format!("function Kind f() {{ return {name} }}\n");
        assert_errors(&[(A, &format!("{union}{uses}"))], &case());
        let importing = format!("import {{ Kind }} from \"./b\"\n{uses}");
        assert_errors(&[(B, union), (A, &importing)], &case());
    }
}
