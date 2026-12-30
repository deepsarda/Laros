//! A constant of a Laros file that's imported whole, `hooks.last` after `import * as hooks from "~/lib/hooks"`. A test
//! says of it what it says of an imported `last`: it's a field path (Language specification → Expressions → is, rule 5),
//! and "a value that never changes stays narrowed to the end of the code the test covers, lambdas written there included"
//! (How long a narrowing lasts, rule 1).

use laros_diagnostics::messages::{T010, T014, T015};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

const HOOKS: (&str, &str) = (
    "lib/hooks.lr",
    "\
record User { string name; string? mail; ((number) => string)? label }
union Plan = Free | Paid(number price)
((number) => void)? last = null
((number) => string)? word = null
string? title = null
User? admin = null
User owner = User { name: \"Asha\", mail: null, label: null }
Plan plan = Free
() => number roll = () => 3
number size = 3
",
);

/// It has a `last` of its own.
const OTHER: (&str, &str) = ("lib/other.lr", "((number) => void)? last = null\n");

/// A row is a whole function `go`.
const FILE: InProject<'static> = InProject {
    path: "lib/use.lr",
    item: "go",
    before: "\
import * as hooks from \"~/lib/hooks\"
import * as others from \"~/lib/other\"
import { last } from \"~/lib/hooks\"
function void each(((number) => void) what) { what(1) }
function string greet(string name) { return name }",
    after: "",
    beside: &[HOOKS, OTHER],
    // The file, in front of the dot.
    without_a_type: &["hooks"],
};

/// A row is what the component `Card` shows.
const CARD: InProject<'static> = InProject {
    path: "components/card.component.lr",
    item: "Card",
    before: "\
import * as hooks from \"~/lib/hooks\"

component Card() {",
    after: "}\n",
    ..FILE
};

fn may_be_null() -> Says {
    let found = "((number) => void)?";
    T010::MaybeNull { found }.into()
}

#[test]
fn a_test_of_a_constant_counts_behind_the_name_of_its_file() {
    FILE.assert_types(&[
        (
            "function void go() { if (hooks.last != null) { hooks.last(3) } }",
            &[
                "hooks.last: ((number) => void)?",
                "null: ((number) => void)?",
                "hooks.last != null: boolean",
                "3: number",
                "hooks.last(3): void",
            ],
        ),
        (
            "function string go() { return if (hooks.title != null) greet(hooks.title) else \"\" }",
            &[
                "hooks.title: string?",
                "null: string?",
                "hooks.title != null: boolean",
                "hooks.title: string",
                "greet(hooks.title): string",
                "\"\": string",
                "if (hooks.title != null) greet(hooks.title) else \"\": string",
            ],
        ),
    ]);
    FILE.assert_right(&[
        "function void go() { if (hooks.last != null) { each(hooks.last) } }",
        "function void go() {\n  if (hooks.last == null) { return }\n  hooks.last(3)\n}",
        // A path that goes on behind the constant.
        "function string go() { return if (hooks.admin != null) hooks.admin.name else \"\" }",
        "function string go() { return if (hooks.owner.mail != null) greet(hooks.owner.mail) else \"\" }",
        "function string go() { return if (hooks.owner.label != null) hooks.owner.label(3) else \"\" }",
        "function number go() { return if (hooks.plan is Paid) hooks.plan.price else 0 }",
        // It never changes, so the test counts in what runs later too.
        "function void go() { if (hooks.last != null) { each((number n) => hooks.last(n)) } }",
    ]);
    CARD.assert_right(&[
        "<button on:click=@{() => { if (hooks.last != null) { hooks.last(3) } }}>a</button>",
        "if (hooks.last != null) { <button on:click=@{() => hooks.last(3)}>a</button> }",
        "if (hooks.word != null) { <b>@{hooks.word(3)}</b> }",
    ]);
}

/// One constant with two names, where a file has both imports.
#[test]
fn a_test_counts_for_the_same_constant_under_its_own_name() {
    FILE.assert_right(&[
        "function void go() { if (hooks.last != null) { last(3) } }",
        "function void go() { if (last != null) { hooks.last(3) } }",
    ]);
}

#[test]
fn a_constant_that_was_not_tested_may_be_null() {
    let before_name = T014::NullableReceiver {
        inner: "User",
        name: "name",
    };
    let of_a_case = T014::FieldNotInEachCase {
        r#type: "Plan",
        name: "price",
        none: "Free",
        value: "hooks.plan",
        case: "Paid",
    };
    FILE.assert_mistakes(vec![
        (
            "function void go() { «hooks.last»(3) }",
            may_be_null(),
            "function void go() { if (hooks.last != null) { hooks.last(3) } }",
        ),
        (
            "function void go() { each(«hooks.last») }",
            may_be_null(),
            "function void go() { if (hooks.last != null) { each(hooks.last) } }",
        ),
        (
            "function string go() { return «hooks.admin.name» }",
            before_name.into(),
            "function string go() { return hooks.owner.name }",
        ),
        (
            "function number go() { return «hooks.plan.price» }",
            of_a_case.into(),
            "function number go() { return if (hooks.plan is Paid) hooks.plan.price else 0 }",
        ),
        // Another constant was tested, or one of another file with the same name.
        (
            "function void go() { if (hooks.word != null) { «hooks.last»(3) } }",
            may_be_null(),
            "function void go() { if (hooks.word != null) { log.info(\"word\", word: hooks.word(3)) } }",
        ),
        (
            "function void go() { if (others.last != null) { «hooks.last»(3) } }",
            may_be_null(),
            "function void go() { if (others.last != null) { others.last(3) } }",
        ),
        (
            "function void go() { if (hooks.last == null) { «hooks.last»(3) } }",
            may_be_null(),
            "function void go() { if (hooks.last == null) { log.info(\"none\") } else { hooks.last(3) } }",
        ),
        (
            "function void go() {\n  if (hooks.last != null) { log.info(\"one\") }\n  «hooks.last»(3)\n}",
            may_be_null(),
            "function void go() {\n  if (hooks.last == null) { return }\n  hooks.last(3)\n}",
        ),
    ]);
}

#[test]
fn a_constant_is_called_like_any_other_function() {
    FILE.assert_types(&[(
        "function number go() { return hooks.roll() + hooks.size }",
        &[
            "hooks.roll(): number",
            "hooks.size: number",
            "hooks.roll() + hooks.size: number",
        ],
    )]);
    let count = T015::WrongArgCount {
        callee: "roll",
        expected: "0 arguments",
        found: 1,
    };
    let right = "function number go() { return hooks.roll() }";
    FILE.assert_mistakes(vec![
        (
            "function number go() { return «hooks.roll(3)» }",
            count.into(),
            right,
        ),
        (
            "function number go() { return «hooks.size()» }",
            T015::NotCallable { found: "number" }.into(),
            "function number go() { return hooks.size }",
        ),
        (
            "function void go() { if (hooks.last != null) { hooks.last(«\"3\"») } }",
            does_not_fit("string", "number").into(),
            "function void go() { if (hooks.last != null) { hooks.last(3) } }",
        ),
    ]);
}
