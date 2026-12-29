//! Parts of declarations, and what uses them.

use laros_diagnostics::{
    Message,
    messages::{L001, S020, S198, S204, T008, T009, T014, T015},
};

use super::{LR, LostPart, USER, mismatch, unknown_field};

const NAMED: &str =
    "interface Named { function string name(); function string label() }\nrecord A { string x }\n";

fn leftover(found: &str) -> Message {
    S020::Leftover { found }.into()
}

pub(super) fn rows() -> Vec<LostPart> {
    let no_function = |interface, r#type, method| {
        Message::from(T009 {
            interface,
            r#type,
            method,
        })
    };
    vec![
        LostPart {
            what: "a field of a declaration",
            path: LR,
            head: USER,
            lost: vec![(
                concat!(
                    "record Admin «extends User» { string role }\n",
                    "function string f(Admin a) { return a.name }\n",
                    "function Admin g() { return Admin { name: \"x\", role: \"y\" } }\n",
                    "function Admin h(Admin a) { return a.with(name: \"x\") }\n",
                ),
                vec![S198::Extends {}.into()],
            )],
            there_and_wrong: vec![(
                concat!(
                    "record Admin { number name; string role }\n",
                    "function string f(Admin a) { return «a.name» }\n",
                    "function Admin g() { return Admin { name: «\"x\"», role: \"y\" } }\n",
                    "function Admin h(Admin a) { return a.with(name: «\"x\"») }\n",
                ),
                vec![
                    mismatch("string", "number"),
                    mismatch("number", "string"),
                    mismatch("number", "string"),
                ],
            )],
            left_out: vec![(
                concat!(
                    "record Admin { string role }\n",
                    "function string f(Admin a) { return «a.name» }\n",
                    "function Admin g() { return Admin { name: «\"x\"», role: \"y\" } }\n",
                    "function Admin h(Admin a) { return a.with(name: «\"x\"») }\n",
                ),
                vec![
                    T014::NoSuchMember {
                        ty: "Admin",
                        name: "name",
                    }
                    .into(),
                    unknown_field("Admin", "name"),
                    unknown_field("Admin", "name"),
                ],
            )],
            lost_beside_another_mistake: vec![(
                concat!(
                    "record Admin «extends User» { string role }\n",
                    "function number f(Admin a) { return «a.role» }\n",
                    "function Admin g() { return Admin { name: \"x\", role: «1» } }\n",
                    "function Admin h() { return «Admin { name: \"x\" }» }\n",
                ),
                vec![
                    S198::Extends {}.into(),
                    mismatch("number", "string"),
                    mismatch("string", "number"),
                    T015::MissingField {
                        record: "Admin",
                        field: "role",
                    }
                    .into(),
                ],
            )],
        },
        LostPart {
            what: "a case of a union",
            path: LR,
            head: "",
            lost: vec![(
                concat!(
                    "union Shape = Circle(number r) | «\"dot\"» | Square\n",
                    "function Shape f() { return Dot }\n",
                    "function Shape g() { return Shape.Dot }\n",
                    "function boolean h(Shape s) { return s is Dot }\n",
                ),
                vec![S204::Values {}.into()],
            )],
            there_and_wrong: vec![(
                concat!(
                    "union Shape = Circle(number r) | Dot(number r) | Square\n",
                    "function Shape f() { return Dot(«\"a\"») }\n",
                    "function Shape g() { return Shape.Dot(r: «\"a\"») }\n",
                ),
                vec![mismatch("number", "string"), mismatch("number", "string")],
            )],
            left_out: vec![(
                concat!(
                    "union Shape = Circle(number r) | Square\n",
                    "function Shape f() { return «Dot» }\n",
                    "function Shape g() { return «Shape.Dot» }\n",
                ),
                vec![
                    mismatch("Shape", "Dot"),
                    T014::FieldNotOnUnion {
                        r#type: "Shape",
                        name: "Dot",
                    }
                    .into(),
                ],
            )],
            lost_beside_another_mistake: vec![(
                concat!(
                    "union Shape = Circle(number r) | «\"dot\"» | Square\n",
                    "function Shape f() { return Circle(«\"a\"») }\n",
                    "function Shape g() { return Shape.Circle(r: «\"a\"») }\n",
                ),
                vec![
                    S204::Values {}.into(),
                    mismatch("number", "string"),
                    mismatch("number", "string"),
                ],
            )],
        },
        LostPart {
            what: "the one case of a union that doesn't lead back to it",
            path: LR,
            head: "",
            lost: vec![(
                "union Tree = Node(Tree left) | «\"leaf\"»\n",
                vec![S204::Values {}.into()],
            )],
            there_and_wrong: vec![(
                "union «Tree» = Node(Tree left) | Leaf(Tree only)\n",
                vec![T008::Union { name: "Tree" }.into()],
            )],
            left_out: vec![(
                "union «Tree» = Node(Tree left)\n",
                vec![T008::Union { name: "Tree" }.into()],
            )],
            lost_beside_another_mistake: vec![(
                "union Tree = Node(Tree left, «Pii<string?>» note) | «\"leaf\"»\n",
                vec![L001 { inner: "string" }.into(), S204::Values {}.into()],
            )],
        },
        LostPart {
            what: "a method that an `impl` of an interface needs",
            path: LR,
            head: NAMED,
            lost: vec![
                (
                    "impl Named for A {\n  «get» name() { return self.x }\n  function string label() { return self.x }\n}\n",
                    vec![leftover("`get`")],
                ),
                (
                    "impl Named for A {\n  function string label() { return self.x }\n  «name»: () => self.x\n}\n",
                    vec![leftover("`name`")],
                ),
                (
                    "impl Comparable for A {\n  «compare»: (A other) => 0\n}\n",
                    vec![leftover("`compare`")],
                ),
            ],
            there_and_wrong: vec![(
                "impl Named for A {\n  function string name() { return «1» }\n  function string label() { return self.x }\n}\n",
                vec![mismatch("string", "number")],
            )],
            left_out: vec![
                (
                    "«impl Named for A { function string label() { return self.x } }»\n",
                    vec![no_function("Named", "A", "name")],
                ),
                (
                    "«impl Comparable for A { }»\n",
                    vec![no_function("Comparable", "A", "compare")],
                ),
            ],
            lost_beside_another_mistake: vec![(
                "impl Named for A {\n  «get» name() { return self.x }\n  function string label() { return «1» }\n}\n",
                vec![leftover("`get`"), mismatch("string", "number")],
            )],
        },
        LostPart {
            what: "a method that's called",
            path: LR,
            head: "record A { string x }\n",
            lost: vec![(
                "impl A {\n  «get» shout() { return self.x }\n}\nfunction string f(A a) { return a.shout() }\n",
                vec![leftover("`get`")],
            )],
            there_and_wrong: vec![(
                "impl A {\n  function number shout() { return 1 }\n}\nfunction string f(A a) { return «a.shout()» }\n",
                vec![mismatch("string", "number")],
            )],
            left_out: vec![(
                "impl A { }\nfunction string f(A a) { return «a.shout»() }\n",
                vec![
                    T014::NoSuchMember {
                        ty: "A",
                        name: "shout",
                    }
                    .into(),
                ],
            )],
            lost_beside_another_mistake: vec![(
                "impl A {\n  «get» shout() { return self.x }\n}\nfunction number f(A a) { return «a.x» }\n",
                vec![leftover("`get`"), mismatch("number", "string")],
            )],
        },
    ]
}
