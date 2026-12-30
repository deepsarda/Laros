//! What stands in front of a `:` in braces. "In braces, a bare name in front of a `:` is always a name, never a
//! variable" (Language specification → Expressions → Literals): a field's name where a type's fields are meant, and
//! an error where a map is.

use laros_db::{ItemId, infer};
use laros_diagnostics::Code;
use laros_diagnostics::messages::{T010, T011};

use crate::programs::{
    Around, Program, Says, assert_no_row_is_wrong, assert_rows, types_of_all_expressions,
    wrong_errors_of_the_checker, wrong_rows,
};
use crate::{fp, item_key, make_db, render_diags};

/// A function with a variable `id`, and none that's called `asha`.
const IN_GO: Around = Around {
    path: "lib/a.lr",
    item: "go",
    before: "\
union Color = Red | Green
newtype UserId(string)
record User { string name; number age; List<string> tags = [] }
function void keep(Map<string, number> counts) {}
function void add(User user) {}
function void go(string id, number n, User who) {
",
    after: "\n}\n",
};

fn bare(name: &'static str) -> Says {
    T010::BareKey { name }.into()
}

fn bare_case(name: &'static str) -> Says {
    T010::BareCaseKey { name }.into()
}

#[test]
fn a_maps_key_is_a_value() {
    assert_rows(
        IN_GO,
        &[
            (
                "Map<string, number> m = { \"id\": 1, (id): 2, who.name: 3, \"@{id}-a\": 4 }",
                &[
                    "\"id\": string",
                    "1: number",
                    "id: string",
                    "2: number",
                    "who: User",
                    "who.name: string",
                    "3: number",
                    "id: string",
                    "\"@{id}-a\": string",
                    "4: number",
                    "{ \"id\": 1, (id): 2, who.name: 3, \"@{id}-a\": 4 }: Map<string, number>",
                ],
            ),
            (
                "Map<Color, number> m = { (Red): 1, Color.Green: 2 }",
                &[
                    "Red: Color",
                    "1: number",
                    "Color: no type",
                    "Color.Green: Color",
                    "2: number",
                    "{ (Red): 1, Color.Green: 2 }: Map<Color, number>",
                ],
            ),
            (
                "Map<number, string> m = { 1: \"a\", -1: \"b\", (n): \"c\", n + 1: \"d\" }",
                &[
                    "1: number",
                    "\"a\": string",
                    "1: number",
                    "-1: number",
                    "\"b\": string",
                    "n: number",
                    "\"c\": string",
                    "n: number",
                    "1: number",
                    "n + 1: number",
                    "\"d\": string",
                    "{ 1: \"a\", -1: \"b\", (n): \"c\", n + 1: \"d\" }: Map<number, string>",
                ],
            ),
            (
                "Map<UserId, number> m = { UserId(\"u_1\"): 1 }",
                &[
                    "\"u_1\": string",
                    "UserId(\"u_1\"): UserId",
                    "1: number",
                    "{ UserId(\"u_1\"): 1 }: Map<UserId, number>",
                ],
            ),
            (
                "log.info(\"a\", all: { (id): 1, \"b\": 2 })",
                &[
                    "log: no type",
                    "\"a\": string",
                    "id: string",
                    "1: number",
                    "\"b\": string",
                    "2: number",
                    "{ (id): 1, \"b\": 2 }: Map<string, number>",
                    "log.info(\"a\", all: { (id): 1, \"b\": 2 }): void",
                ],
            ),
        ],
        vec![
            ("Map<string, number> m = { «id»: 1 }", vec![bare("id")]),
            ("Map<string, number> m = { «asha»: 21 }", vec![bare("asha")]),
            (
                "Map<Color, number> m = { «Red»: 1 }",
                vec![bare_case("Red")],
            ),
            ("Map<number, string> m = { «n»: \"a\" }", vec![bare("n")]),
            // JavaScript's key that's worked out: here it's a list.
            (
                "Map<string, number> m = { «[id]»: 1 }",
                vec![Says::Something(Code::T010)],
            ),
        ],
    );
}

/// Where the braces of a map can stand, with a `§` for them.
const PLACES: [&str; 14] = [
    "Map<string, number> m = §",
    "Map<string, number>? m = §",
    "mut Map<string, number> m = {}\nm = §",
    "keep(§)",
    "keep(counts: §)",
    "List<Map<string, number>> all = [§]",
    "Map<string, Map<string, number>> all = { \"a\": § }",
    "() => Map<string, number> make = () => §",
    "List<Map<string, number>> all = [1].map((number x) => §)",
    "Map<string, number> m = if (n > 1) § else {}",
    "Map<string, number> m = if (n > 1) { \"b\": 2 } else §",
    "Map<string, number> m = match (n) {\n  1 => §\n  _ => {}\n}",
    "log.info(\"a\", all: §)",
    "number? one = §.get(\"b\")",
];

/// Checks both kinds of key in each place: a value has no error and makes a map, and a name is the one error.
fn assert_in_places(around: Around, places: &[&str]) {
    let mut rows = 0;
    let mut wrong = Vec::new();
    for place in places {
        for key in ["\"id\"", "(id)"] {
            rows += 1;
            let map = format!("{{ {key}: 1 }}");
            let row = place.replace('§', &map);
            let source = format!("{}{row}{}", around.before, around.after);
            let line = format!("{map}: Map<string, number>");
            match types_of_all_expressions(Program {
                path: around.path,
                item: around.item,
                source: &source,
                beside: &[],
            }) {
                Ok(types) if types.contains(&line) => {}
                Ok(types) => wrong.push(format!("{row}\n  has the types {types:#?}")),
                Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
            }
        }
        for (key, says) in [
            ("id", bare("id")),
            ("asha", bare("asha")),
            ("Red", bare_case("Red")),
        ] {
            rows += 1;
            let row = place.replace('§', &format!("{{ «{key}»: 1 }}"));
            wrong.extend(wrong_rows(around, &[], vec![(&row, vec![says])]));
        }
    }
    assert_no_row_is_wrong(rows, &wrong);
}

#[test]
fn a_bare_name_is_an_error_wherever_a_map_can_stand() {
    assert_in_places(IN_GO, &PLACES);
}

#[test]
fn a_bare_name_is_an_error_in_the_map_that_a_function_gives_back() {
    let made = Around {
        path: "lib/a.lr",
        item: "made",
        before: "function Map<string, number> made(string id, number n) {\n",
        after: "\n}\n",
    };
    assert_in_places(made, &["return §", "if (n > 1) { return {} }\nreturn §"]);
}

#[test]
fn a_bare_name_is_an_error_in_the_map_that_a_component_is_given() {
    let list = Around {
        path: "components/list.component.lr",
        item: "List",
        before: "component Ages(Map<string, number> counts) { <p>@{counts.length}</p> }\ncomponent List(string id) {\n",
        after: "\n}\n",
    };
    assert_in_places(list, &["<Ages counts=@{§} />"]);
}

/// The spec's own example, a constant of the file.
#[test]
fn a_bare_name_is_an_error_in_the_map_of_a_constant() {
    let ages = Around {
        path: "lib/a.lr",
        item: "ages",
        before: "string id = \"a\"\nMap<string, number> ages = ",
        after: "\n",
    };
    assert_in_places(ages, &["§"]);
}

/// Ten keys without quotes are one mistake, and braces inside braces count by themselves.
#[test]
fn only_the_first_bare_name_in_a_pair_of_braces_has_the_error() {
    assert_rows(
        IN_GO,
        &[],
        vec![
            (
                "Map<string, number> m = { «id»: 1, n: 2, asha: 3 }",
                vec![bare("id")],
            ),
            (
                "Map<string, number> m = {\n  «asha»: 1,\n  id: 2,\n}",
                vec![bare("asha")],
            ),
            (
                "Map<string, number> m = { \"a\": 1, «id»: 2, asha: 3 }",
                vec![bare("id")],
            ),
            (
                "Map<string, number> m = { (id): 1, «asha»: 2, \"b\": 3 }",
                vec![bare("asha")],
            ),
            (
                "Map<Color, number> m = { «Red»: 1, Green: 2 }",
                vec![bare_case("Red")],
            ),
            (
                "Map<string, Map<string, number>> m = { \"a\": { «id»: 1 }, \"b\": { «asha»: 2 } }",
                vec![bare("id"), bare("asha")],
            ),
            (
                "Map<string, Map<string, number>> m = { «asha»: { «id»: 1 } }",
                vec![bare("asha"), bare("id")],
            ),
        ],
    );
}

/// What the braces are for isn't known while a key is wrong, so neither their other keys, nor their values, nor
/// the whole is held against a type.
#[test]
fn braces_with_a_bare_name_have_no_second_error() {
    assert_rows(
        IN_GO,
        &[],
        vec![
            // The key, as the variable that has its name, or as text, would be of another type.
            ("Map<number, string> m = { «id»: \"a\" }", vec![bare("id")]),
            ("Map<UserId, number> m = { «id»: 1 }", vec![bare("id")]),
            (
                "Map<string, number> m = { «id»: 1, 2: 3 }",
                vec![bare("id")],
            ),
            ("log.info(\"a\", all: { «id»: 1, 2: 3 })", vec![bare("id")]),
            // The value is of another type, or says what it is only by the type around it.
            (
                "Map<string, number> m = { «name»: \"Asha\" }",
                vec![bare("name")],
            ),
            (
                "log.info(\"a\", all: { «id»: 1, \"b\": \"c\" })",
                vec![bare("id")],
            ),
            ("Map<string, Color> m = { «id»: Red }", vec![bare("id")]),
            (
                "Map<string, List<number>> m = { «id»: [] }",
                vec![bare("id")],
            ),
            ("Map<string, number?> m = { «id»: null }", vec![bare("id")]),
            (
                "Map<string, Map<string, number>> m = { «id»: {} }",
                vec![bare("id")],
            ),
            // The map is read further down.
            (
                "Map<string, number> m = { «id»: 1 }\nnumber? one = m.get(\"id\")\nkeep(m)",
                vec![bare("id")],
            ),
        ],
    );
}

/// JavaScript's object, where Laros has a record.
#[test]
fn a_record_without_its_type_in_front_is_one_error_at_its_first_name() {
    assert_rows(
        IN_GO,
        &[
            (
                "User asha = User { name: \"Asha\", age: 21 }",
                &[
                    "\"Asha\": string",
                    "21: number",
                    "User { name: \"Asha\", age: 21 }: User",
                ],
            ),
            (
                "add(User { name: id, age: n })",
                &[
                    "id: string",
                    "n: number",
                    "User { name: id, age: n }: User",
                    "add(User { name: id, age: n }): void",
                ],
            ),
        ],
        vec![
            (
                "User asha = { «name»: \"Asha\", age: 21 }",
                vec![bare("name")],
            ),
            (
                "User? asha = {\n  «name»: \"Asha\",\n  age: 21,\n  tags: [],\n}",
                vec![bare("name")],
            ),
            ("add({ «name»: id, age: n })", vec![bare("name")]),
            (
                "List<User> all = [{ «name»: \"Asha\", age: 21 }, { «name»: \"Ben\", age: 30 }]",
                vec![bare("name"), bare("name")],
            ),
            ("number one = { «id»: 1 }", vec![bare("id")]),
        ],
    );
}

#[test]
fn an_error_inside_a_value_stays_beside_a_bare_name() {
    assert_rows(
        IN_GO,
        &[],
        vec![
            (
                "Map<string, string> m = { «asha»: «\"a\" + id» }",
                vec![bare("asha"), T011::StringPlus {}.into()],
            ),
            (
                "Map<string, string> m = { \"a\": «\"a\" + id», «asha»: id }",
                vec![T011::StringPlus {}.into(), bare("asha")],
            ),
        ],
    );
}

/// Checks right code whose braces set fields: it has no error, and the types of its expressions hold `types`.
fn assert_fields(program: impl Fn(&str) -> (String, Program<'static>), rows: &[(&str, &[&str])]) {
    let mut wrong = Vec::new();
    for (row, types) in rows {
        let (source, around) = program(row);
        let found = types_of_all_expressions(Program {
            source: &source,
            ..around
        });
        match found {
            Ok(found) if types.iter().all(|line| found.iter().any(|f| f == line)) => {}
            Ok(found) => wrong.push(format!("{row}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

/// A function that takes `mode`, in a file with a class and a function of an npm package.
fn with_a_package(row: &str) -> (String, Program<'static>) {
    let source = format!(
        "import {{ Tool, make }} from \"some-package\"\nfunction void go(string mode, List<number> all, number n) {{\n{row}\n}}\n"
    );
    let around = Program {
        path: "lib/a.server.lr",
        item: "go",
        source: "",
        beside: &[],
    };
    (source, around)
}

/// "The keys are the object's field names, written bare", and "a field whose name is a reserved word is written
/// quoted there, beside the bare ones".
#[test]
fn a_bare_name_is_a_field_where_a_packages_object_is_expected() {
    assert_fields(
        with_a_package,
        &[
            ("Tool a = { mode: 1 }", &["1: number"]),
            ("Tool a = { mode: mode }", &["mode: string"]),
            (
                "Tool a = { quantity: 1, mode: 2 }",
                &["1: number", "2: number"],
            ),
            ("Tool a = { mode: 1, \"function\": n }", &["n: number"]),
            ("Tool a = { \"function\": n, mode: 1 }", &["n: number"]),
            ("Tool a = { mode: Payment, quantity: 1 }", &["1: number"]),
            ("Tool? a = { mode: 1 }", &["1: number"]),
            (
                "List<Tool> a = [{ mode: 1 }, { quantity: 2, \"if\": 3 }]",
                &["3: number"],
            ),
            (
                "Tool a = { deep: { mode: 1, \"if\": 2 }, all: [{ mode: 3 }], none: [], no: null }",
                &["3: number"],
            ),
            (
                "Tool a = if (n > 1) { mode: 1 } else { mode: 2, \"if\": 3 }",
                &["3: number"],
            ),
            (
                "Tool a = match (n) {\n  1 => { mode: 1 }\n  _ => { quantity: 2 }\n}",
                &["2: number"],
            ),
            ("() => Tool a = () => { mode: 1 }", &["1: number"]),
            ("Tool a = Tool({ mode: 1 })", &["1: number"]),
        ],
    );
}

/// The types of what a package's function takes are the package's too, so what's meant is known only from them.
#[test]
fn a_bare_name_is_a_field_in_what_a_packages_function_is_given() {
    assert_fields(
        with_a_package,
        &[
            ("make({ mode: 1 }).orBug(\"a\")", &["1: number"]),
            (
                "make({ mode: mode, \"function\": 2 }).orBug(\"a\")",
                &["mode: string"],
            ),
            (
                "make(1, options: { mode: Payment }).orBug(\"a\")",
                &["1: number"],
            ),
            ("make([{ mode: 1 }]).orBug(\"a\")", &["1: number"]),
            ("make(() => { mode: 1 }).orBug(\"a\")", &["1: number"]),
            (
                "make(all.map((number x) => { mode: x })).orBug(\"a\")",
                &["x: number"],
            ),
            ("Tool.of({ mode: 1 }).orBug(\"a\")", &["1: number"]),
        ],
    );
}

/// A component with a parameter `title`, and a form over a record that has a field of that name. The field has no
/// input, so each `start:` has to set it.
fn with_a_form(start: &str) -> (String, Program<'static>) {
    let source = format!(
        "\
import {{ NewTodo, Todo, Color, addTodo }} from \"~/routes/todos.server\"
component Add(string title, boolean open) {{
  Form<NewTodo, Todo, never> add = formFor(addTodo, start: {start})
  <form action=@{{add}}><button>Add</button></form>
}}
"
    );
    let around = Program {
        path: "components/add.component.lr",
        item: "Add",
        source: "",
        beside: &[(
            "routes/todos.server.lr",
            "\
union Color = Red | Green
record NewTodo { string? id = null; string title; Color color = Red }
record Todo { string title }
@public
expose function Todo addTodo(NewTodo input) { return Todo { title: input.title } }
",
        )],
    };
    (source, around)
}

/// "Where a form's `start:` expects its input, braces set some of its fields by name, also as a lambda's value."
#[test]
fn a_bare_name_is_a_field_in_what_a_form_starts_with() {
    assert_fields(
        with_a_form,
        &[
            ("{ title: \"\" }", &["\"\": string"]),
            ("{ title: title }", &["title: string"]),
            (
                "{ id: random.uuid(), title: title, color: Green }",
                &["title: string"],
            ),
            (
                "() => { id: random.uuid(), title: \"\" }",
                &["\"\": string"],
            ),
            ("() => { title: title }", &["title: string"]),
            (
                "if (open) { title: \"a\" } else { id: \"b\", title: title }",
                &["\"a\": string", "\"b\": string", "title: string"],
            ),
            (
                "NewTodo { id: \"a\", title: title }",
                &["NewTodo { id: \"a\", title: title }: NewTodo"],
            ),
        ],
    );
}

/// The function's own error is the one that counts, and what it takes isn't known.
#[test]
fn a_bare_name_has_no_error_in_a_call_of_a_function_that_nothing_declares() {
    let source = "function void go(string id) { nope({ id: 1 }); nope({ id: 1, \"a\": 2 }) }\n";
    let program = Program {
        path: "lib/a.lr",
        item: "go",
        source,
        beside: &[],
    };
    assert_eq!(wrong_errors_of_the_checker(program, &[]), None);
}

/// The parentheses are all that tells the two apart, so an edit that writes them reaches the types.
#[test]
fn parentheses_written_around_a_key_and_taken_away_again_change_its_error() {
    let path = "lib/a.lr";
    let source = |key: &str| {
        format!(
            "function void go(string id) {{ Map<string, number> m = {{ {key}: 1, \"b\": 2 }} }}\n"
        )
    };
    let mut db = make_db(&[(path, &source("id"))]);
    let errors = |db: &_| {
        let go = ItemId::new(db, item_key(db, path, "go"));
        let found = render_diags(db, &infer(db, go).diagnostics);
        found
            .into_iter()
            .map(|e| (e.code, e.text))
            .collect::<Vec<_>>()
    };
    let one = vec![(Code::T010, Some("id".to_owned()))];
    assert_eq!(errors(&db), one);
    db.set_file(fp(path), source("(id)").as_str());
    assert_eq!(errors(&db), []);
    db.set_file(fp(path), source("id").as_str());
    assert_eq!(errors(&db), one);
}
