//! Parts of calls, of values and of tags.

use laros_diagnostics::{
    Message, NoteId,
    messages::{F034, S021, S065, S078, S201, T015, T023},
    words::Place,
};

use super::{COMPONENT, LR, LostPart, PAGE, USER, mismatch, near_field, word};

const ADD: &str = "function number add(number a, number b) { return a + b }\n";
const TODO: &str = concat!(
    "record Todo { string title }\n",
    "function Todo load(string id) { return Todo { title: id } }\n",
    "function void save(Todo todo, string note) { log.info(\"seen\", title: todo.title, note: note) }\n",
);
const CARD: &str = "component Card(string title, number size) { <p>@{title} @{size}</p> }\n";

pub(super) fn rows() -> Vec<LostPart> {
    let no_value = || S065::Value {
        sign: ":",
        what: NoteId::MissingValue,
    };
    let never_closed = || S021::Bracket {
        open: "(",
        close: ")",
    };
    let open_block = || Message::from(S021::Brace {});
    let no_argument = |callee, name| Message::from(T015::MissingArg { callee, name });
    vec![
        LostPart {
            what: "an argument",
            path: LR,
            head: ADD,
            lost: vec![(
                "function number f(List<number> n) { return add(«...»n, 1) }\n",
                vec![word("...", Place::Call)],
            )],
            there_and_wrong: vec![(
                "function number f() { return add(«\"two\"», 1) }\n",
                vec![mismatch("number", "string")],
            )],
            left_out: vec![(
                "function number f() { return «add(1)» }\n",
                vec![no_argument("add", "b")],
            )],
            lost_beside_another_mistake: vec![
                (
                    "function number f(List<number> n) { return add(«\"two\"», «...»n) }\n",
                    vec![mismatch("number", "string"), word("...", Place::Call)],
                ),
                (
                    "function number f(List<number> n) { return add(«...»n, b: «\"two\"») }\n",
                    vec![word("...", Place::Call), mismatch("number", "string")],
                ),
                (
                    "function number f(List<number> n) { return add(«...»n, «c»: 1) }\n",
                    vec![
                        word("...", Place::Call),
                        T015::UnknownArgName {
                            callee: "add",
                            name: "c",
                            left: "`a` and `b`",
                        }
                        .into(),
                    ],
                ),
            ],
        },
        LostPart {
            what: "the value of a named argument",
            path: LR,
            head: ADD,
            lost: vec![(
                "function number f() { return add(1, b:«» ) }\n",
                vec![no_value().into()],
            )],
            there_and_wrong: vec![(
                "function number f() { return add(1, b: «\"two\"») }\n",
                vec![mismatch("number", "string")],
            )],
            left_out: vec![(
                "function number f() { return «add(1)» }\n",
                vec![no_argument("add", "b")],
            )],
            lost_beside_another_mistake: vec![(
                "function number f() { return add(«\"one\"», b:«» ) }\n",
                vec![mismatch("number", "string"), no_value().into()],
            )],
        },
        LostPart {
            what: "the arguments of a call that breaks off",
            path: LR,
            head: TODO,
            lost: vec![
                (
                    "function void f() {\n  Todo t = load«(»\n}\n",
                    vec![never_closed().into()],
                ),
                (
                    "function void f(Todo todo) {\n  save«(»todo, \n}\n",
                    vec![never_closed().into()],
                ),
                (
                    "function Result<Todo, string> f() {\n  return Ok«(»\n}\n",
                    vec![never_closed().into()],
                ),
            ],
            there_and_wrong: vec![
                (
                    "function void f() {\n  Todo t = load(«1»)\n}\n",
                    vec![mismatch("string", "number")],
                ),
                (
                    "function void f(Todo todo) {\n  save(todo, «1»)\n}\n",
                    vec![mismatch("string", "number")],
                ),
                (
                    "function Result<Todo, string> f() {\n  return Ok(«1»)\n}\n",
                    vec![mismatch("Todo", "number")],
                ),
            ],
            left_out: vec![
                (
                    "function void f() {\n  Todo t = «load()»\n}\n",
                    vec![no_argument("load", "id")],
                ),
                (
                    "function void f(Todo todo) {\n  «save(todo)»\n}\n",
                    vec![no_argument("save", "note")],
                ),
            ],
            lost_beside_another_mistake: vec![(
                "function void f() {\n  save«(»«\"a\"», \n}\n",
                vec![never_closed().into(), mismatch("Todo", "string")],
            )],
        },
        LostPart {
            what: "the function that `action` takes",
            path: COMPONENT,
            head: "",
            lost: vec![
                (
                    "component Panel() {\n  Action<void, number> saving = action«(»\n}\n",
                    vec![never_closed().into()],
                ),
                (
                    // Of random letters and signs. Its error had no place at all.
                    "«n»<«r»>d=action«(»",
                    vec![
                        F034::UnknownInLowercase {
                            name: "n",
                            right: "N",
                        }
                        .into(),
                        F034::UnknownInLowercase {
                            name: "r",
                            right: "R",
                        }
                        .into(),
                        never_closed().into(),
                    ],
                ),
            ],
            there_and_wrong: vec![(
                "component Panel() {\n  Action<void, number> saving = action(«42»)\n  <p>ok</p>\n}\n",
                vec![T015::InvalidTaskArg { name: "action" }.into()],
            )],
            left_out: vec![],
            lost_beside_another_mistake: vec![],
        },
        LostPart {
            what: "an option of `with`",
            path: LR,
            head: USER,
            lost: vec![(
                "function User f(User u) { return u.with(«...»u) }\n",
                vec![word("...", Place::Call)],
            )],
            there_and_wrong: vec![
                (
                    "function User f(User u) { return u.with(age: «\"3\"») }\n",
                    vec![mismatch("number", "string")],
                ),
                (
                    "function User f(User u) { return u.with(«agee»: 3) }\n",
                    vec![near_field("User", "agee", "age")],
                ),
            ],
            left_out: vec![],
            lost_beside_another_mistake: vec![
                (
                    "function User f(User u) { return u.with(«...»u, age: «\"3\"») }\n",
                    vec![word("...", Place::Call), mismatch("number", "string")],
                ),
                (
                    "function User f(User u) { return u.with(«...»u, «agee»: 3) }\n",
                    vec![word("...", Place::Call), near_field("User", "agee", "age")],
                ),
            ],
        },
        LostPart {
            what: "the value of a field in a `head`",
            path: PAGE,
            head: "",
            lost: vec![
                (
                    "page Home() {\n  head { title:«» }\n  <p>Hi</p>\n}\n",
                    vec![no_value().into()],
                ),
                // The name isn't said to be wrong while it's being typed.
                (
                    "page Home() {\n  head { titel:«» }\n  <p>Hi</p>\n}\n",
                    vec![no_value().into()],
                ),
                // The file ends there, so both blocks are open as well.
                (
                    "page Home() «{»\n  head «{» title:«»\n",
                    vec![open_block(), open_block(), no_value().into()],
                ),
                (
                    "page Home() «{»\n  head «{» g:«»",
                    vec![open_block(), open_block(), no_value().into()],
                ),
            ],
            there_and_wrong: vec![
                (
                    "page Home() {\n  head { title: «5» }\n  <p>Hi</p>\n}\n",
                    vec![mismatch("string?", "number")],
                ),
                (
                    "page Home() {\n  head { «titel»: \"Hi\" }\n  <p>Hi</p>\n}\n",
                    vec![
                        T015::NearArgName {
                            callee: "head",
                            name: "titel",
                            near: "title",
                        }
                        .into(),
                    ],
                ),
            ],
            // Each field may be left out.
            left_out: vec![],
            lost_beside_another_mistake: vec![(
                "page Home() {\n  head {\n    description: «5»\n    title:«»\n  }\n  <p>Hi</p>\n}\n",
                vec![mismatch("string?", "number"), no_value().into()],
            )],
        },
        LostPart {
            what: "a field in a record's value",
            path: LR,
            head: USER,
            lost: vec![
                (
                    "function User f(User u) { return User { «...»u, age: 3 } }\n",
                    vec![word("...", Place::Record)],
                ),
                (
                    "function User f(string name) { return User { «name», age: 3 } }\n",
                    vec![S201::FieldWithoutAValue { name: "name" }.into()],
                ),
                (
                    "function User f() { return User { age: 3, name:«» } }\n",
                    vec![no_value().into()],
                ),
            ],
            there_and_wrong: vec![(
                "function User f() { return User { name: «1», age: 3 } }\n",
                vec![mismatch("string", "number")],
            )],
            left_out: vec![(
                "function User f() { return «User { age: 3 }» }\n",
                vec![
                    T015::MissingField {
                        record: "User",
                        field: "name",
                    }
                    .into(),
                ],
            )],
            lost_beside_another_mistake: vec![
                (
                    "function User f(User u) { return User { «...»u, age: «\"3\"» } }\n",
                    vec![word("...", Place::Record), mismatch("number", "string")],
                ),
                (
                    "function User f(User u) { return User { «...»u, «agee»: 3 } }\n",
                    vec![
                        word("...", Place::Record),
                        near_field("User", "agee", "age"),
                    ],
                ),
            ],
        },
        LostPart {
            what: "an attribute of a tag",
            path: COMPONENT,
            head: CARD,
            lost: vec![
                (
                    "component B(User user) { <Card «{...user}» size=@{1} /> }\nrecord User { string title }\n",
                    vec![word("{...props}", Place::Attribute)],
                ),
                (
                    "component B(string title) { <Card «{title}» size=@{1} /> }\n",
                    vec![S078 {}.into()],
                ),
            ],
            there_and_wrong: vec![(
                "component B() { <Card title=@{«1»} size=@{1} /> }\n",
                vec![mismatch("string", "number")],
            )],
            left_out: vec![(
                "component B() { <«Card» size=@{1} /> }\n",
                vec![
                    T023::MissingProp {
                        component: "Card",
                        prop: "title",
                    }
                    .into(),
                ],
            )],
            lost_beside_another_mistake: vec![
                (
                    "component B(string title) { <Card «{title}» size=@{«\"big\"»} /> }\n",
                    vec![S078 {}.into(), mismatch("number", "string")],
                ),
                (
                    "component B(string title) { <Card «{title}» «sise»=@{1} /> }\n",
                    vec![
                        S078 {}.into(),
                        T023::NearProp {
                            component: "Card",
                            prop: "sise",
                            near: "size",
                        }
                        .into(),
                    ],
                ),
            ],
        },
    ]
}
