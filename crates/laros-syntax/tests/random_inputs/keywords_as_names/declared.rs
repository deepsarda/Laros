//! The word where a name is declared, imported, or stands after a `.` or before a `:`.

use super::words::contextual_keywords;
use super::{Form, WORD, assert_ordinary_names};

/// Each place, and the files that hold a name there.
const PLACES: &[(&str, &[&str])] = &[
    (
        "a parameter",
        &[
            "function void f(Todo WORD) {}\n",
            "function void f(Todo a, Todo? WORD, List<Todo> b) {}\n",
            "expose function void f(Todo WORD = Todo { a: 1 }) requires Viewer {}\n",
            "function void f(void WORD(Todo a)) {}\n",
            "component C(Todo WORD) {}\n",
            "page P(Todo WORD) {}\n",
            "Todo f = (Todo WORD) => WORD\n",
            "tag T(Todo WORD)\n",
            "component C() {\n  everyFrame(Duration WORD) { g(WORD) }\n}\n",
        ],
    ),
    (
        "a field",
        &[
            "record R { Todo WORD }\n",
            "record R {\n  Todo WORD\n  Todo WORD = Todo { a: 1 }\n  Todo b\n}\n",
            "union U = A(Todo WORD) | B\n",
            "Todo a = Todo { WORD: 1 }\n",
            "Todo a = Todo {\n  WORD: 1\n  b: Todo { WORD: 2 }\n}\n",
            "Todo a = b.WORD\n",
            "Todo a = b?.WORD(1).WORD\n",
            "Todo a = f(WORD: 1, b: 2)\n",
            "store S {\n  mut Todo WORD = 1\n  Todo WORD = 1\n}\n",
        ],
    ),
    (
        "a local",
        &[
            "function void f() {\n  Todo WORD = 1\n  mut Todo WORD = 1\n}\n",
            "function void f() {\n  for (Todo WORD of a) { g(WORD) }\n}\n",
            "component C() {\n  <p>@for (Todo WORD of a; key WORD.id) { WORD }</p>\n}\n",
            "component C() {\n  mut Todo WORD = 1\n  derived Todo WORD = 1\n}\n",
            "component C() {\n  source Todo WORD = a\n  ref Todo WORD\n}\n",
            "component C() {\n  url mut Todo WORD = 1\n  local mut Todo WORD = 1\n}\n",
            "component C() {\n  mount Todo WORD = g() cleanup { WORD.x() }\n}\n",
            "component C() {\n  <Boundary>a@catch (WORD, ctx) { WORD }</Boundary>\n}\n",
            "component C() {\n  <Boundary>a@catch (err, WORD) { WORD }</Boundary>\n}\n",
        ],
    ),
    (
        "a pattern",
        &[
            "Todo a = match (b) {\n  WORD => WORD\n}\n",
            "Todo a = match (b) {\n  A => 1\n  WORD => 2\n}\n",
            "Todo a = match (b) {\n  A => { 1 }\n  Todo WORD => WORD\n}\n",
            "Todo a = match (b) { A(WORD) => WORD; B(Todo WORD) => WORD }\n",
        ],
    ),
    (
        "a constant of the file",
        &[
            "Todo WORD = 1\n",
            "export Todo WORD = Todo { a: 1 }\n",
            "List<Todo> WORD = []\nTodo b = WORD\n",
        ],
    ),
    (
        "a function's name",
        &[
            "function void WORD() {}\n",
            "export function List<Todo> WORD(Todo a) { a }\n",
            "expose function void WORD(Todo a) {}\n",
            "function void f() {\n  function void WORD() {}\n  WORD()\n}\n",
            "component C() {\n  function void WORD() {}\n}\n",
            "store S {\n  function void WORD() {}\n}\n",
            "interface I {\n  function void WORD(Todo a)\n}\n",
            "impl R {\n  function void WORD() {}\n}\n",
        ],
    ),
    (
        "an import",
        &[
            "import WORD from \"chart\"\n",
            "import * as WORD from \"chart\"\n",
            "import { WORD } from \"~/lib/a\"\n",
            "import { WORD, b } from \"~/lib/a\"\n",
            "import { WORD as b } from \"~/lib/a\"\n",
            "import { a as WORD } from \"~/lib/a\"\n",
            "import { WORD as WORD, b as WORD } from \"~/lib/a\"\n",
        ],
    ),
    (
        "a mock's target",
        &["test \"a\" {\n  mock WORD => 1\n  mock db.WORD.WORD => 1\n}\n"],
    ),
    (
        "a setting of the config",
        &[
            "config {\n  WORD: 1\n  a: 2\n}\n",
            "config {\n  env {\n    Todo WORD\n    public Todo WORD = 1\n  }\n}\n",
        ],
    ),
    (
        "a block of settings",
        &["config {\n  WORD {\n    a: 1\n  }\n}\n"],
    ),
];

#[test]
fn where_a_name_is_declared_or_named() {
    let forms: Vec<Form> = PLACES
        .iter()
        .flat_map(|(place, files)| {
            files.iter().map(|file| Form {
                place,
                form: file.trim_end().replace('\n', " "),
                file: (*file).to_owned(),
            })
        })
        .collect();
    assert!(forms.iter().all(|form| form.file.contains(WORD)));
    let is_a_keyword = |word: &str, form: &Form| {
        // `env { … }` in the config is the block of the environment's variables (Declarations →
        // Other declarations, `EnvBlock`).
        word == "env" && form.place == "a block of settings"
    };
    assert_ordinary_names(&contextual_keywords(), &forms, is_a_keyword);
}
