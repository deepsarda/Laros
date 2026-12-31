//! What each declaration calls: "every item its bodies call, render as a component, name as a top-level constant, pass
//! as a named function, or reach through an instantiation's chosen `impl` or the one that `<` uses, and every record
//! they build without a field whose default isn't a literal" (Compiler → 13. The fact engine → Recursion: bodies that
//! call each other, solved in rounds → Call groups).

use std::fmt::Write;

use laros_base::{Container, ItemKey};
use laros_db::graph::calls::callees;
use laros_db::{ItemId, LarosDb, file_items};

use crate::apps::errors_of;
use crate::routes::{path, project};

/// What the programs below call.
const OTHERS: [(&str, &str); 5] = [
    (
        "lib/others.lr",
        "\
number limit = 10
function number base() { return 1 }
function number extra() { return 2 }
function string label(number n) { return \"No. @{n}\" }
function number times(number n, number by = base()) { return n * by }

record Price { number net; number vat = 20 }
record Cost { number net; number total = base() }

record Version { number major }
impl Comparable for Version {
  function number compare(Version other) { return self.major - other.major }
}
impl Version {
  function string text() { return \"v@{self.major}\" }
  function number next() { return self.major + 1 }
}
function boolean isOlder<T>(T one, T two) where T is Comparable { return one < two }
",
    ),
    (
        "db/todos.lr",
        "@reads() function List<string> all() { return [] }\n",
    ),
    (
        "lib/todos.server.lr",
        "@public expose function List<string> listTodos() { return db.todos.all()? }\n",
    ),
    ("ui/card.component.lr", "component Card() { <p>Tea</p> }\n"),
    (
        "ui/basket.store.lr",
        "store Basket {\n  mut number count = 0\n  function void add() { count += 1 }\n}\n",
    ),
];

/// A name as code writes it, with the type of a method: `Version.compare`.
fn shown(key: &ItemKey) -> String {
    let Some(name) = key.name.ident() else {
        return format!("{:?}", key.name);
    };
    match &key.container {
        Some(Container::Impl(of)) => format!("{}.{name}", of.type_name()),
        Some(Container::Interface(of) | Container::Union(of)) => format!("{of}.{name}"),
        None => name.to_string(),
    }
}

/// The declaration `name` of `file`, and what it calls.
fn called_by(db: &LarosDb, file: &str, name: &str) -> String {
    let items = file_items(db, db.laros_file(&path(file)).expect("a Laros file"));
    let mut named = items.all_items().filter(|item| shown(&item.key) == name);
    let key = named
        .next()
        .unwrap_or_else(|| panic!("no `{name}` in {file}"))
        .key
        .clone();
    let callees = callees(db, ItemId::new(db, key));
    let names: Vec<String> = callees.iter().map(shown).collect();
    names.join(", ")
}

/// A program with a declaration `it`, `It` or `It.compare`: what it shows, its text, and what the declaration calls.
type Case = (&'static str, &'static str, &'static str);

/// Checks each program as the file `file`, beside those of [`OTHERS`].
fn check(file: &str, name: &str, cases: &[Case]) {
    let mut wrong = String::new();
    for (what, text, wanted) in cases {
        let mut db = project(&OTHERS);
        db.set_file(path(file), *text);
        let errors = errors_of(&db);
        if !errors.is_empty() {
            let _ = writeln!(wrong, "{what}: {errors:?}");
            continue;
        }
        let called = called_by(&db, file, name);
        if called != *wanted {
            let _ = writeln!(wrong, "{what}: calls `{called}`, and not `{wanted}`");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn a_function_calls_what_its_code_calls_names_or_hands_on() {
    check(
        "lib/it.lr",
        "it",
        &[
            (
                "a call, once however often it stands there, and sorted",
                "import { base, extra } from \"~/lib/others\"\n\
                 function number it() { return extra() + base() + extra() }",
                "base, extra",
            ),
            (
                "a function that's handed on by its name",
                "import { label } from \"~/lib/others\"\n\
                 function List<string> it() { return [1, 2].map(label) }",
                "label",
            ),
            (
                "a function that a record holds",
                "import { label } from \"~/lib/others\"\nrecord Step { (number) => string hint }\n\
                 function Step it() { return Step { hint: label } }",
                "label",
            ),
            (
                "a constant at the top of a file",
                "import { limit } from \"~/lib/others\"\nfunction number it() { return limit }",
                "limit",
            ),
            (
                "the members of a file that's imported whole",
                "import * as others from \"~/lib/others\"\n\
                 function number it() { return others.base() + others.limit }",
                "base, limit",
            ),
            (
                "what an inner function and a lambda in it call",
                "import { base, label } from \"~/lib/others\"\nfunction number it() {\n\
                 \x20 function List<string> all() { return [1].map((number n) => label(n + base())) }\n\
                 \x20 return all().length\n}",
                "base, label",
            ),
            (
                "the default of its own parameter",
                "import { base } from \"~/lib/others\"\nfunction number it(number n = base()) { return n }",
                "base",
            ),
            (
                "nothing of the default of a function that it calls, which has it itself",
                "import { times } from \"~/lib/others\"\nfunction number it() { return times(2) }",
                "times",
            ),
            (
                "itself",
                "function number it(number n) { return if (n <= 1) 1 else n * it(n - 1) }",
                "it",
            ),
            (
                "nothing of the library",
                "function number it() { return math.max(1, 2) }",
                "",
            ),
        ],
    );
}

#[test]
fn a_function_calls_the_methods_of_the_impl_that_its_types_pick() {
    check(
        "lib/it.lr",
        "it",
        &[
            (
                "a method, and none of the others beside it",
                "import { Version } from \"~/lib/others\"\n\
                 function string it(Version v) { return v.text() }",
                "Version.text",
            ),
            (
                "an order between two values",
                "import { Version } from \"~/lib/others\"\n\
                 function boolean it(Version a, Version b) { return a >= b }",
                "Version.compare",
            ),
            (
                "an order that needs no code",
                "function boolean it(number a) { return a < 1 }",
                "",
            ),
            (
                "whether two are equal, which needs none either",
                "import { Version } from \"~/lib/others\"\n\
                 function boolean it(Version a, Version b) { return a == b }",
                "",
            ),
            (
                "a function of the library that sorts",
                "import { Version } from \"~/lib/others\"\n\
                 function List<Version> it(List<Version> all) { return all.sorted() }",
                "Version.compare",
            ),
            (
                "a function of the app's own with a `where`",
                "import { Version, isOlder } from \"~/lib/others\"\n\
                 function boolean it(Version a, Version b) { return isOlder(a, b) }",
                "Version.compare, isOlder",
            ),
            (
                "nothing where only the caller knows the type",
                "function boolean it<T>(T a, T b) where T is Comparable { return a.compare(b) < 0 && a < b }",
                "",
            ),
            (
                "nothing for a type that's only written down",
                "import { Version } from \"~/lib/others\"\nfunction number it(Version v) { return v.major }",
                "",
            ),
        ],
    );
    check(
        "lib/it.lr",
        "It.compare",
        &[(
            "a method has calls of its own",
            "import { base } from \"~/lib/others\"\nrecord It { number n }\n\
             impl Comparable for It { function number compare(It other) { return base() - other.n } }",
            "base",
        )],
    );
}

/// "Every record they build without a field whose default isn't a literal, since that runs the default".
#[test]
fn a_record_is_called_where_it_works_out_a_default() {
    check(
        "lib/it.lr",
        "it",
        &[
            (
                "a default that's worked out",
                "import { Cost } from \"~/lib/others\"\nfunction Cost it() { return Cost { net: 1 } }",
                "Cost",
            ),
            (
                "the same field, written",
                "import { Cost } from \"~/lib/others\"\n\
                 function Cost it() { return Cost { net: 1, total: 2 } }",
                "",
            ),
            (
                "a default that's a literal",
                "import { Price } from \"~/lib/others\"\nfunction Price it() { return Price { net: 1 } }",
                "",
            ),
        ],
    );
    check(
        "lib/it.lr",
        "It",
        &[(
            "the record itself calls what its default does",
            "import { base } from \"~/lib/others\"\nrecord It { number total = base() }",
            "base",
        )],
    );
    check(
        "lib/it.lr",
        "it",
        &[(
            "a constant calls what its value does",
            "import { base, limit } from \"~/lib/others\"\nnumber it = limit * base()",
            "base, limit",
        )],
    );
}

#[test]
fn a_component_calls_what_it_shows_loads_and_starts() {
    check(
        "ui/it.component.lr",
        "It",
        &[
            (
                "a component that it shows",
                "import { Card } from \"./card.component\"\ncomponent It() { <div><Card /></div> }",
                "Card",
            ),
            (
                "a store that it shows",
                "import { Basket } from \"./basket.store\"\n\
                 component It(Markup children) { <Basket>@{children}</Basket> }",
                "Basket",
            ),
            (
                "a function of a store",
                "import { Basket } from \"./basket.store\"\n\
                 component It() uses Basket { <button on:click=@{() => Basket.add()}>Add</button> }",
                "Basket",
            ),
            (
                "nothing for a value of a store",
                "import { Basket } from \"./basket.store\"\n\
                 component It() uses Basket { <p>@{Basket.count}</p> }",
                "",
            ),
            (
                "what stands in a `@catch` block",
                "import { Card } from \"./card.component\"\nimport { label } from \"~/lib/others\"\n\
                 component It() {\n  <Boundary>\n    <Card />\n    @catch (err, ctx) { <p>@{label(1)}</p> }\n\
                 \x20 </Boundary>\n}",
                "label, Card",
            ),
            (
                "a read, whose own calls are the server's",
                "import { listTodos } from \"~/lib/todos.server\"\n\
                 component It() {\n  derived List<string> all = await listTodos()\n  <p>@{all.length}</p>\n}",
                "listTodos",
            ),
        ],
    );
    check(
        "lib/it.server.lr",
        "it",
        &[(
            "a function of a `db/` file",
            "function List<string> it() { return db.todos.all()? }",
            "all",
        )],
    );
}

/// "A callee of type `Unknown` gives nothing", and what's right beside it still counts.
#[test]
fn a_name_that_is_not_there_calls_nothing() {
    let mut db = project(&OTHERS);
    let text =
        "import { base } from \"~/lib/others\"\nfunction number it() { return nowhere() + base() }";
    db.set_file(path("lib/it.lr"), text);
    assert_eq!(errors_of(&db), ["F007 lib/it.lr:2"]);
    assert_eq!(called_by(&db, "lib/it.lr", "it"), "base");
}
