//! "Nothing is taken apart where it's declared. A `{ title }` or `[a, b]` in a parameter's place, in
//! a function, a component or a lambda, is one error over it, with its default values, its nested
//! braces and the type after it" (Language specification → Declarations → The order of parts). A
//! component's are props, and `props_taken_apart.rs` has the advice for them. The table there has
//! `const { id, title } = t` and `const [a, b] = t`, "and with `let` or `var`", whose one error stands
//! at the first word. What stands around either reads as it does around the right text.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for one of the parameters.
const PARAMETERS: [(Entry, &str); 17] = [
    (
        Entry::File,
        "function number f(§) { return 1 }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function number f(§, number n) { return n }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function number f(number n, §) { return n }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "expose function number f(§, number n = 1) {\n  return n\n}\nnumber a = 1\n",
    ),
    (
        Entry::File,
        "function void f() {\n  function number g(§) { return 1 }\n  b()\n}\n",
    ),
    (
        Entry::File,
        "store S {\n  function void f(§) { g() }\n  number n = 1\n}\n",
    ),
    (
        Entry::File,
        "impl R {\n  function void f(§) { g() }\n  function void h() { g() }\n}\n",
    ),
    (Entry::Body, "b(l.map((§) => 1))\ny = 2\n"),
    (Entry::Body, "b(l.map((§) => ({ a: 1 })))\ny = 2\n"),
    (Entry::Body, "b(l.map((§) => <p>a</p>))\ny = 2\n"),
    (Entry::Body, "b(l.map((§, number i) => i), 2)\ny = 2\n"),
    (Entry::Body, "b(l.map((number i, §) => i), 2)\ny = 2\n"),
    (
        Entry::Body,
        "l.forEach((§) => {\n  g(1)\n  h(2)\n})\ny = 2\n",
    ),
    (
        Entry::Body,
        "l.forEach((§) => { g(1) }, { a: 1 }, [2])\ny = 2\n",
    ),
    (Entry::Body, "b({ a: 1 }, [2], (§) => 1)\ny = 2\n"),
    (
        Entry::Body,
        "for (Todo t of l.filter((§) => true)) { g(t) }\ny = 2\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{(§) => g()}>a</button>\n<p>b</p>\n",
    ),
];

/// A value taken apart by its fields: names, defaults, renames, a rest, braces in braces, the type
/// after it, a default of the whole, and several lines.
const FIELDS: [&str; 24] = [
    "{ title }",
    "{ title, onClick }",
    "{title,onClick}",
    "{ title = \"x\" }",
    "{ title = \"x\", count = 1, }",
    "{ tags = [], style = { a: 1 }, onDone = () => { } }",
    "{ count = f(1, 2) + 3 }",
    "{ title: t }",
    "{ title: t = \"x\", id }",
    "{ ...rest }",
    "{ title, ...rest }",
    "{ user: { name } }",
    "{ user: { name: { first = \"x\" }, ...others }, id }",
    "{ user: { name } = { name: \"x\" } }",
    "{ ids: [first, second] }",
    "{ title }: Props",
    "{ title = \"x\" }: Props",
    "{ title }: { title: string }",
    "{ user: { name } }: { user: { name: string }; id?: number }",
    "{ title }: Props<string> | null",
    "{ title, count } = {}",
    "{ title }: Props = { title: \"x\" }",
    "{\n  title,\n  count = 1,\n}",
    "{\n    user: {\n      name,\n    },\n    ...rest\n  }: {\n    user: User\n  }",
];

/// A list taken apart by its items.
const ITEMS: [&str; 9] = [
    "[a, b]",
    "[a]",
    "[, b]",
    "[a = 1, b = \"x\"]",
    "[a, ...rest]",
    "[{ id }, [c, d]]",
    "[a, b]: number[]",
    "[a, b]: [string, number]",
    "[\n  a,\n  b,\n] = []",
];

/// The one error over `written`, which stands for a parameter and starts at `start`. Its message is
/// one line, so of several lines it shows the brackets alone.
fn apart(start: usize, written: &str) -> Diag {
    let quoted = match written.as_bytes()[0] {
        _ if !written.contains('\n') => written,
        b'{' => "{ … }",
        _ => "[ … ]",
    };
    diag(
        Code::S108,
        start..start + written.len(),
        written,
        &format!("`{quoted}` can't stand in for a parameter, which is a type and a name"),
        if written.starts_with('{') {
            "Write a type and a name, like `Point point`, and read its fields in the body, like \
             `point.x`."
        } else {
            "Write a type and a name, like `List<string> items`, and read its items in the body, \
             like `items[0]`."
        },
    )
}

#[test]
fn a_parameter_taken_apart_is_one_error_over_it_wherever_a_parameter_goes() {
    let mut wrong = Vec::new();
    for place in PARAMETERS {
        for written in FIELDS.iter().chain(&ITEMS) {
            wrong.extend(differs(place, written, "Point p", |start| {
                apart(start, written)
            }));
        }
    }
    assert_none(&wrong, PARAMETERS.len() * (FIELDS.len() + ITEMS.len()));
}

/// "Is one error over it": each of a declaration's parameters is a mistake of its own.
#[test]
fn two_parameters_taken_apart_are_an_error_each() {
    let input = concat!(
        "function void f({ title = \"x\", user: { name } }: Props,\n  [a, b], number n) {\n",
        "  todos.map(({ id }) => <li>@{id}</li>)\n",
        "}\n",
        "record R { string s }\n",
    );
    let over = |written: &str| apart(at(input, written, 0).start, written);
    assert_parse(
        "two_parameters_taken_apart",
        Entry::File,
        input,
        &[
            over("{ title = \"x\", user: { name } }: Props"),
            over("[a, b]"),
            over("{ id }"),
        ],
    );
}

/// The brackets left open end where the list does, so they are the one mistake: "one mistake gives
/// one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).
#[test]
fn brackets_left_open_among_parameters_are_part_of_the_one_error() {
    let places = [
        (
            Entry::File,
            "function void f(§ ) { g() }\nrecord R { string s }\n",
        ),
        (
            Entry::File,
            "function void f(number n, §) {\n  g()\n}\nrecord R { string s }\n",
        ),
    ];
    let left_open = ["{ title", "{ title, id", "{ title = \"x\"", "[a", "[a, b"];
    let mut wrong = Vec::new();
    for place in places {
        for written in left_open {
            wrong.extend(differs(place, written, "Point p", |start| {
                apart(start, written)
            }));
        }
    }
    assert_none(&wrong, places.len() * left_open.len());
}

/// Braces and brackets that are a value: alone, in parentheses, and beside a lambda.
#[test]
fn a_map_or_a_list_given_as_an_argument_is_a_value() {
    assert_parse(
        "maps_and_lists_as_arguments",
        Entry::Body,
        concat!(
            "f({ \"a\": 1 }, [1, 2])\n",
            "f({ a: 1 })\n",
            "f([a, b])\n",
            "f(({ \"a\": 1 }), ([1, 2]))\n",
            "f(({ a: b }))\n",
            "f(([a, b]))\n",
            "f({ a: b }, (Todo t) => t.id)\n",
            "f([a, b], () => 1)\n",
            "f(({ a: b }), (Todo t) => t.id)\n",
            "f(([a, b]), (Todo t) => t.id)\n",
            "f([a, b], { a: b }, (Todo t) => ({ a: t }), [a, b])\n",
            "number c = ([a, b]).length\n",
            "x = if (c) ({ a: b }) else ({ b: a })\n",
        ),
        &[],
    );
}

/// What's taken apart after `const`, and what to write for its first field or item.
const CONSTANTS: [(&str, &str); 14] = [
    ("{ id, title } = t", "string id = t.id"),
    ("{ id } = t", "string id = t.id"),
    ("{ id, title, } = t", "string id = t.id"),
    ("{ id: other } = t", "string other = t.id"),
    ("{ id = \"x\" } = t", "string id = t.id"),
    ("{ id, ...rest } = t", "string id = t.id"),
    ("{ id }: Todo = t", "string id = t.id"),
    ("{\n  id,\n  title,\n} = t", "string id = t.id"),
    ("{ id } = a.todo", "string id = a.todo.id"),
    ("[first] = a.items", "string? first = a.items[0]"),
    ("[a, b] = t", "string? a = t[0]"),
    ("[a] = t", "string? a = t[0]"),
    ("[, b] = t", "string? b = t[1]"),
    ("[a, b]: string[] = t", "string? a = t[0]"),
];

/// A value that runs something: it "gets a type and a name first, so it runs once".
const LONGER_VALUES: [(&str, &str); 5] = [
    ("{ id } = load()", "Todo todo = load()"),
    ("{ data, error } = await load()", "Todo todo = await load()"),
    ("{ id: other, ...rest } = load(1)", "Todo todo = load(1)"),
    ("{ id }: Todo = todos[0]", "Todo? todo = todos[0]"),
    ("[a, b] = load()", "List<string> items = load()"),
];

/// React's state, whose two parts are one value of Laros that changes.
const STATE: [(&str, &str, &str); 7] = [
    (
        "[count, setCount] = useState(0)",
        "mut number count = 0",
        "setCount",
    ),
    (
        "[name, setName] = useState(\"\")",
        "mut string name = \"\"",
        "setName",
    ),
    (
        "[open, setOpen] = useState(false)",
        "mut boolean open = false",
        "setOpen",
    ),
    (
        "[count, setCount] = React.useState(0)",
        "mut number count = 0",
        "setCount",
    ),
    (
        "[count, setCount] = useState<number>(0)",
        "mut number count = 0",
        "setCount",
    ),
    (
        "[todos, setTodos] = useState<Todo[]>([])",
        "mut List<Todo> todos = []",
        "setTodos",
    ),
    (
        "[user, setUser] = useState<User | null>(null)",
        "mut User? user = null",
        "setUser",
    ),
];

/// Where a value is declared.
const PLACES: [(Entry, &str); 6] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "number n = 1\n§\n"),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "if (a) { § }\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §\n  g()\n})\n"),
];

/// Asserts that each of `table`, after `const`, `let` and `var`, is one error at that word with the
/// advice `fix` gives, and that what's around it reads as around the right text.
#[track_caller]
fn assert_one_error_at_the_word(table: &[(&str, &str)], fix: impl Fn(&str, &str) -> String) {
    let words = ["const", "let", "var"];
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in words {
            for (parts, right) in table {
                wrong.extend(differs(place, &format!("{word} {parts}"), right, |start| {
                    diag(
                        Code::S156,
                        start..start + word.len(),
                        word,
                        &format!("Laros has no `{word}`"),
                        &fix(parts, right),
                    )
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * words.len() * table.len());
}

#[test]
fn a_constant_taken_apart_is_one_error_whose_advice_reads_one_part() {
    assert_one_error_at_the_word(&CONSTANTS, |parts, right| {
        let part = if parts.starts_with('{') {
            "field"
        } else {
            "item"
        };
        format!("Read each {part} on its own, like `{right}`.")
    });
}

/// Reading each part from the call itself would make the call once for each.
#[test]
fn a_longer_value_taken_apart_gets_a_name_first() {
    assert_one_error_at_the_word(&LONGER_VALUES, |parts, _| {
        let read = if parts.starts_with('{') {
            "fields from it, like `todo.id`"
        } else {
            "items from it, like `items[0]`"
        };
        format!("Give the value a type and a name first, and read its {read}.")
    });
}

/// "`mut number count = 0`, and `count = …` where the program calls `setCount(…)`": the declaration
/// is whole, and so is what the setter becomes. State stands in a component or a function, never at
/// a file's top level, so the trees around are compared with a value that has no `mut`.
#[test]
fn the_state_of_react_is_one_error_whose_advice_has_no_setter() {
    let table = STATE.map(|(parts, right, _)| (parts, right.trim_start_matches("mut ")));
    assert_one_error_at_the_word(&table, |parts, right| {
        let row = STATE.iter().find(|row| row.0 == parts);
        let (_, _, setter) = row.expect("a row of the table");
        let name = parts[1..].split(',').next().expect("a name");
        format!("Write `mut {right}`, and `{name} = …` for `{setter}(…)`.")
    });
    for (_, right, _) in STATE {
        let input = format!("component A() {{\n  {right}\n  <p>a</p>\n}}\n");
        assert_eq!(check(Entry::File, &input).diags, [], "{input}");
    }
}
