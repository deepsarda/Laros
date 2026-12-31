//! `send({ "to": row.id, "count": 1, "tags": [] })`, where the package takes an `unknown`: the list or the map "goes in
//! its JSON form", with "nothing to check it against" (API reference → 7.3 → Building a package's object). So its items
//! need no one type, and an empty one needs none written. What can't leave the app is an error at the part itself.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T013, T038};

use crate::programs::{Program, does_not_fit, wrong_errors};
use crate::rows_in_a_project::InProject;

const EVENTS: &str = r#"
export interface Mail { to: string; extra: unknown }
export interface Entry<T = unknown> { name: string; data: T }
export function send(value: unknown): Promise<void> { return Promise.resolve(); }
export function sendAll(values: unknown[]): Promise<void> { return Promise.resolve(); }
export function sendEach(...values: unknown[]): Promise<void> { return Promise.resolve(); }
export function named(values: { [name: string]: unknown }): Promise<void> { return Promise.resolve(); }
export function post(mail: Mail): Promise<void> { return Promise.resolve(); }
export function add(entry: Entry): Promise<void> { return Promise.resolve(); }
export function take<T>(entry: Entry<T>): Promise<void> { return Promise.resolve(); }
"#;

/// A row is a whole function `work`.
const WORK: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Entry, send, sendAll, sendEach, named, post, add, take } from \"~/bindings/events.ts\"
record Row { string id; number age }
record User { string id; Pii<string> email }
record Login { string name; Password password }
union Plan = Free | Paid",
    after: "",
    beside: &[("bindings/events.ts", EVENTS)],
    without_a_type: &[],
};

/// `work` with a call of the package.
macro_rules! gives {
    ($call:literal) => {
        concat!(
            "function Result<void, JsError> work(Row row, List<number> ages, User user, Login login) { return ",
            $call,
            " }"
        )
    };
}

/// A place that takes anything, with the types of what's in front of the value, which is at the `§`, and of what's
/// around it.
type Place = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

/// The calls that hand the value to the package.
const CALLS: &[Place] = &[
    (gives!("send(§)"), &[], &["send(§): Result<void, JsError>"]),
    (
        gives!("sendAll([§])"),
        &[],
        &["[§]: List<JsValue>", "sendAll([§]): Result<void, JsError>"],
    ),
    (
        gives!("sendEach(1, §)"),
        &["1: number"],
        &["sendEach(1, §): Result<void, JsError>"],
    ),
    (
        gives!("named({ a: § })"),
        &[],
        &[
            "{ a: § }: Map<string, JsValue>",
            "named({ a: § }): Result<void, JsError>",
        ],
    ),
    (
        gives!("post({ to: \"a\", extra: § })"),
        &["\"a\": string"],
        &[
            "{ to: \"a\", extra: § }: Mail",
            "post({ to: \"a\", extra: § }): Result<void, JsError>",
        ],
    ),
    // Without its type argument, an `Entry` holds anything.
    (
        gives!("add({ name: \"a\", data: § })"),
        &["\"a\": string"],
        &[
            "{ name: \"a\", data: § }: Entry<JsValue>",
            "add({ name: \"a\", data: § }): Result<void, JsError>",
        ],
    ),
];

/// Where it's only held, as what a package takes.
const HELD: &[Place] = &[
    (
        "function Entry work(Row row, List<number> ages, User user, Login login) { return Entry { name: \"a\", data: § } }",
        &["\"a\": string"],
        &["Entry { name: \"a\", data: § }: Entry<JsValue>"],
    ),
    (
        "function JsValue work(Row row, List<number> ages, User user, Login login) { return § }",
        &[],
        &[],
    ),
];

/// Checks that each of the `values` is right at every place, and has its types there.
#[track_caller]
fn assert_types_at_each_place(values: &[(&str, &[&str])]) {
    let mut rows = Vec::new();
    for (place, in_front, around) in CALLS.iter().chain(HELD) {
        for (value, types) in values {
            let types = in_front.iter().chain(*types).chain(*around);
            let types: Vec<String> = types.map(|line| line.replace('§', value)).collect();
            rows.push((place.replace('§', value), types));
        }
    }
    let rows: Vec<(&str, Vec<&str>)> = rows
        .iter()
        .map(|(row, types)| (row.as_str(), types.iter().map(String::as_str).collect()))
        .collect();
    let rows: Vec<(&str, &[&str])> = rows
        .iter()
        .map(|(row, types)| (*row, types.as_slice()))
        .collect();
    WORK.assert_types(&rows);
}

/// Checks the `mistakes` at each of the `places`.
#[track_caller]
fn assert_mistakes_at(places: &[Place], mistakes: &[(&str, Message, &str)]) {
    let mut rows = Vec::new();
    for (place, ..) in places {
        for (wrong, says, right) in mistakes {
            rows.push((
                place.replace('§', wrong),
                says.clone(),
                place.replace('§', right),
            ));
        }
    }
    let rows = rows
        .iter()
        .map(|(wrong, says, right)| (wrong.as_str(), says.clone().into(), right.as_str()));
    WORK.assert_mistakes(rows.collect());
}

#[test]
fn an_empty_list_or_map_goes_as_it_is() {
    assert_types_at_each_place(&[
        ("[]", &["[]: List<JsValue>"]),
        ("{}", &["{}: Map<string, JsValue>"]),
        ("[[]]", &["[]: List<JsValue>", "[[]]: List<JsValue>"]),
        ("[{}]", &["{}: Map<string, JsValue>", "[{}]: List<JsValue>"]),
        (
            "{ \"a\": [] }",
            &[
                "\"a\": string",
                "[]: List<JsValue>",
                "{ \"a\": [] }: Map<string, JsValue>",
            ],
        ),
        (
            "{ \"a\": {} }",
            &[
                "\"a\": string",
                "{}: Map<string, JsValue>",
                "{ \"a\": {} }: Map<string, JsValue>",
            ],
        ),
        // In a branch, where `{}` alone would be an empty block.
        (
            "if (row.age == 1) [] else { \"a\": {} }",
            &[
                "row: Row",
                "row.age: number",
                "1: number",
                "row.age == 1: boolean",
                "[]: List<JsValue>",
                "\"a\": string",
                "{}: Map<string, JsValue>",
                "{ \"a\": {} }: Map<string, JsValue>",
                "if (row.age == 1) [] else { \"a\": {} }: JsValue",
            ],
        ),
    ]);
}

#[test]
fn the_items_and_the_values_need_no_one_type() {
    assert_types_at_each_place(&[
        (
            "[2, \"b\"]",
            &["2: number", "\"b\": string", "[2, \"b\"]: List<JsValue>"],
        ),
        (
            "[2, null]",
            &["2: number", "null: JsValue", "[2, null]: List<JsValue>"],
        ),
        ("[null]", &["null: JsValue", "[null]: List<JsValue>"]),
        (
            "{ \"a\": 2, \"b\": \"c\", \"d\": null }",
            &[
                "\"a\": string",
                "2: number",
                "\"b\": string",
                "\"c\": string",
                "\"d\": string",
                "null: JsValue",
                "{ \"a\": 2, \"b\": \"c\", \"d\": null }: Map<string, JsValue>",
            ],
        ),
        (
            "{ \"row\": row, \"all\": [row, ages], \"deep\": { \"a\": [2, { \"b\": null }] } }",
            &[
                "\"row\": string",
                "row: Row",
                "\"all\": string",
                "row: Row",
                "ages: List<number>",
                "[row, ages]: List<JsValue>",
                "\"deep\": string",
                "\"a\": string",
                "2: number",
                "\"b\": string",
                "null: JsValue",
                "{ \"b\": null }: Map<string, JsValue>",
                "[2, { \"b\": null }]: List<JsValue>",
                "{ \"a\": [2, { \"b\": null }] }: Map<string, JsValue>",
                "{ \"row\": row, \"all\": [row, ages], \"deep\": { \"a\": [2, { \"b\": null }] } }: Map<string, JsValue>",
            ],
        ),
    ]);
}

/// The error stands at the part, whatever its neighbors are, and not at the whole list or map.
#[test]
fn personal_data_and_passwords_stay_in_the_app() {
    let label = || Message::from(T010::LabelNeedsReveal { inner: "string" });
    let inside_user = || {
        let (ty, label, field) = ("User", "Pii<string>", "email");
        Message::from(T010::LabelInside { ty, label, field })
    };
    let labels = [
        ("[«user.email»]", label(), "[user.id]"),
        ("[2, «user.email»]", label(), "[2, user.id]"),
        (
            "{ \"a\": «user.email» }",
            label(),
            "{ \"a\": user.email.reveal(\"The bill goes there\") }",
        ),
        (
            "{ \"a\": 2, \"b\": [null, { \"c\": «user.email» }] }",
            label(),
            "{ \"a\": 2, \"b\": [null, { \"c\": user.id }] }",
        ),
        ("[«user»]", inside_user(), "[row]"),
        (
            "{ \"all\": [], \"user\": «user» }",
            inside_user(),
            "{ \"all\": [], \"user\": row }",
        ),
    ];
    assert_mistakes_at(CALLS, &labels);
    assert_mistakes_at(HELD, &labels);

    let passwords = |alone: Message, in_a_record: Message| {
        [
            ("[«login.password»]", alone.clone(), "[login.name]"),
            (
                "{ \"a\": 2, \"b\": «login.password» }",
                alone,
                "{ \"a\": 2, \"b\": login.name }",
            ),
            ("[row, «login»]", in_a_record, "[row, login.name]"),
        ]
    };
    let in_a_record = T010::PasswordInside {
        ty: "Login",
        field: "password",
        password: "login.password",
    };
    assert_mistakes_at(
        CALLS,
        &passwords(T010::PasswordLeaves {}.into(), in_a_record.into()),
    );
    // Nothing leaves the app there yet.
    assert_mistakes_at(
        HELD,
        &passwords(
            does_not_fit("Password", "JsValue"),
            does_not_fit("Login", "JsValue"),
        ),
    );
}

/// An error at one part hides none at another.
#[test]
fn each_part_has_its_own_error() {
    let row = gives!("send([«user.email», { \"a\": «login.password», \"b\": «user» }])");
    let source = format!("{}\n{row}\n", WORK.before);
    let program = Program {
        path: WORK.path,
        item: WORK.item,
        source: &source,
        beside: WORK.beside,
    };
    let (ty, label, field) = ("User", "Pii<string>", "email");
    let says = [
        T010::LabelNeedsReveal { inner: "string" }.into(),
        T010::PasswordLeaves {}.into(),
        T010::LabelInside { ty, label, field }.into(),
    ];
    assert_eq!(wrong_errors(program, &says), None, "{row}");
}

/// Nothing says which fields the braces are, nor which union has the case.
#[test]
fn a_bare_name_says_nothing_there() {
    let mistakes = [
        (
            "[{ «id»: 2 }]",
            T010::BareKey { name: "id" }.into(),
            "[{ \"id\": 2 }]",
        ),
        (
            "{ \"a\": { «id»: 2 } }",
            T010::BareKey { name: "id" }.into(),
            "{ \"a\": Row { id: \"a\", age: 2 } }",
        ),
        (
            "«Free»",
            T010::UnreadableBareCase { case: "Free" }.into(),
            "Plan.Free",
        ),
        (
            "[2, «Free»]",
            T010::UnreadableBareCase { case: "Free" }.into(),
            "[2, Plan.Free]",
        ),
        (
            "{ \"plan\": «Free» }",
            T010::UnreadableBareCase { case: "Free" }.into(),
            "{ \"plan\": Plan.Free }",
        ),
    ];
    assert_mistakes_at(CALLS, &mistakes);
    assert_mistakes_at(HELD, &mistakes);
}

/// "The compiler must know whether the value is labeled", so the error is at each item whose type is open.
#[test]
fn an_item_of_an_open_type_stays_in_the_function() {
    let leaves = |ty| -> Message {
        T038::Leaves {
            ty,
            function: "work",
            param: "T",
        }
        .into()
    };
    WORK.assert_mistakes(vec![
        (
            "function Result<void, JsError> work<T>(T value) { return send([2, «value»]) }",
            leaves("T").into(),
            "function Result<void, JsError> work(string value) { return send([2, value]) }",
        ),
        (
            "function Result<void, JsError> work<T>(T value) { return post({ to: \"a\", extra: { \"b\": «value», \"c\": [] } }) }",
            leaves("T").into(),
            "function Result<void, JsError> work(string value) { return post({ to: \"a\", extra: { \"b\": value, \"c\": [] } }) }",
        ),
        (
            "function Result<void, JsError> work<T>(List<T> values) { return send([«values»]) }",
            leaves("List<T>").into(),
            "function Result<void, JsError> work<T>(List<T> values) { return send([values.length]) }",
        ),
    ]);
}

/// Where the package says a list, a map or a type parameter, braces are no list and `[]` says nothing.
#[test]
fn a_place_that_takes_less_than_anything_says_so() {
    WORK.assert_mistakes(vec![
        (
            gives!("sendAll(«{}»)"),
            does_not_fit("Map", "List<JsValue>").into(),
            gives!("sendAll([])"),
        ),
        (
            gives!("named(«[]»)"),
            does_not_fit("List", "Map<string, JsValue>").into(),
            gives!("named({})"),
        ),
        (
            gives!("«take({ name: \"a\", data: [] })»"),
            T013::UninferredTypeParam {
                callee: "take",
                param: "T",
            }
            .into(),
            gives!("take({ name: \"a\", data: ages })"),
        ),
        // Its keys do have one type.
        (
            gives!("send(«{ \"a\": 1, 2: 2 }»)"),
            T010::MapKeyJoinMismatch {
                first: "string",
                second: "number",
            }
            .into(),
            gives!("send({ \"a\": 1, \"2\": 2 })"),
        ),
    ]);
}
