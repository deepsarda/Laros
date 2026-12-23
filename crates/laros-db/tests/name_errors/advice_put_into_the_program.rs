//! "Its advice is what works in Laros" (Language specification → Declarations → Scope): what an
//! error says to write, written there, leaves a program with no error at all. So each line here is a
//! mistake, the code its advice shows, and the same place with that advice followed.

use crate::compare;

/// A mistake in a place, and what its one error says to write.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Advised<'a> {
    /// The file's path, and its text with `§` for the mistake.
    pub(crate) place: (&'a str, &'a str),
    pub(crate) written: &'a str,
    /// The code that the error's advice shows.
    pub(crate) advice: &'a str,
    /// What stands in the mistake's place once the advice is followed.
    pub(crate) followed: &'a str,
}

/// What's wrong with `row`, if anything: its mistake isn't one error, that error's advice doesn't
/// show the code, or the program still has an error once it's followed.
fn wrong_with(row: &Advised<'_>) -> Option<String> {
    let (path, text) = row.place;
    let errors_of = |filled: &str| {
        let (found, _) = compare(&[(path, &text.replace('§', filled))], &[]);
        found
    };
    let found = errors_of(row.written);
    let shows = match &found[..] {
        [(_, _, said)] => said
            .split_once('\n')
            .is_some_and(|(_, advice)| shows(advice, row.advice)),
        _ => false,
    };
    let left = errors_of(row.followed);
    (!shows || !left.is_empty()).then(|| {
        format!(
            "{path}: {}\n  its advice isn't {:?}: {found:?}\n  followed, it has {left:?}",
            row.written, row.advice
        )
    })
}

/// Whether `advice` shows the whole of `code`: `mut number a = 1` doesn't show `number a = 1`, which
/// is another declaration.
fn shows(advice: &str, code: &str) -> bool {
    advice.match_indices(code).any(|(at, _)| {
        ["`", "like ", ": ", "=> ", "Write "]
            .iter()
            .any(|b| advice[..at].ends_with(b))
    })
}

/// Asserts that each of `rows` is one error, that its advice shows the code the row says, and that
/// the program has no error at all once it's followed. It lists every row that isn't so.
#[track_caller]
pub(crate) fn assert_advice_works(rows: &[Advised<'_>]) {
    let wrong: Vec<String> = rows.iter().filter_map(wrong_with).collect();
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        rows.len(),
        wrong.join("\n\n")
    );
}

/// The rows of one `place`: what's written, the code of the advice, and what's written then.
fn rows<'a>(place: (&'a str, &'a str), of: &[[&'a str; 3]]) -> Vec<Advised<'a>> {
    of.iter()
        .map(|&[written, advice, followed]| Advised {
            place,
            written,
            advice,
            followed,
        })
        .collect()
}

const LR: &str = "lib/a.lr";
const SERVER: &str = "lib/a.server.lr";
const COMPONENT: &str = "components/a.component.lr";

/// An arm holds "an expression, or an `if` or a `for` statement. … Anything else goes in braces"
/// (Patterns → Arms, rule 3), so what's written there in Laros has them.
#[test]
fn a_declaration_or_an_assignment_as_an_arm() {
    let place = (
        LR,
        concat!(
            "record R { number b }\n",
            "function number one() { return 1 }\n",
            "function void f(number n) {\n",
            "  mut R a = R { b: one() }\n",
            "  mut List<number> l = [1]\n",
            "  match (n) {\n",
            "    1 => §\n",
            "    _ => { log.info(a.b, l) }\n",
            "  }\n",
            "}\n",
        ),
    );
    assert_advice_works(&rows(
        place,
        &[
            ["x := 2", "{ number x = 2 }", "{ number x = 2 }"],
            ["x := \"b\"", "{ string x = \"b\" }", "{ string x = \"b\" }"],
            ["a.b := 2", "{ a.b = 2 }", "{ a.b = 2 }"],
            ["l[0] := 2", "{ l[0] = 2 }", "{ l[0] = 2 }"],
            ["a.b = 2", "{ a.b = 2 }", "{ a.b = 2 }"],
            ["l[0] = 2", "{ l[0] = 2 }", "{ l[0] = 2 }"],
            ["l[0] += 2", "{ l[0] += 2 }", "{ l[0] += 2 }"],
            ["let x = 2", "{ mut number x = 2 }", "{ mut number x = 2 }"],
            ["var x = 2", "{ mut number x = 2 }", "{ mut number x = 2 }"],
            ["const x = 2", "{ number x = 2 }", "{ number x = 2 }"],
            ["number x = 2", "{ number x = 2 }", "{ number x = 2 }"],
        ],
    ));
}

/// "A `@{ }` block holds constants and then its value" (Markup → Inserting values), so a
/// declaration alone in one goes above the markup, and its name in the braces.
#[test]
fn a_declaration_alone_in_an_insertion() {
    let place = (COMPONENT, "component A() {\n  §\n}\n");
    let above = "number a = 1\n  <p>@{a}</p>";
    assert_advice_works(&rows(
        place,
        &[
            ["<p>@{a := 1}</p>", "number a = 1", above],
            ["<p>@{const a = 1}</p>", "number a = 1", above],
            ["<p>@{a: number = 1}</p>", "number a = 1", above],
            [
                "<p title=@{a := \"x\"}>b</p>",
                "string a = \"x\"",
                "string a = \"x\"\n  <p title=@{a}>b</p>",
            ],
            [
                "<p title=\"b @{const a = \"x\"}\">b</p>",
                "string a = \"x\"",
                "string a = \"x\"\n  <p title=\"b @{a}\">b</p>",
            ],
        ],
    ));
}

/// With its value after it a constant may stay. What changes may not, since "code inside markup can't
/// change variables", so it goes above the markup.
#[test]
fn a_declaration_before_an_insertions_value() {
    let place = (COMPONENT, "component A() {\n  §\n}\n");
    let constant = "number a = 1";
    let stays = "<p>@{number a = 1; a + 1}</p>";
    let changes = "mut number a = 1";
    let above = "mut number a = 1\n  <p>@{a + 1}</p>";
    assert_advice_works(&rows(
        place,
        &[
            ["<p>@{a := 1; a + 1}</p>", constant, stays],
            ["<p>@{const a = 1; a + 1}</p>", constant, stays],
            ["<p>@{a: number = 1; a + 1}</p>", "number a", stays],
            ["<p>@{let a = 1; a + 1}</p>", changes, above],
            ["<p>@{var a = 1; a + 1}</p>", changes, above],
        ],
    ));
}

#[test]
fn a_colon_equals_that_gives_a_value() {
    let in_a_function = (
        LR,
        concat!(
            "record R { number b }\n",
            "function void each(() => void run) { run() }\n",
            "function void f() {\n",
            "  mut number n = 0\n",
            "  mut R a = R { b: n }\n",
            "  mut List<number> l = [1]\n",
            "  §\n",
            "  log.info(n, a.b, l)\n",
            "}\n",
        ),
    );
    let in_a_file = (
        COMPONENT,
        "import { app } from \"some-package\"\n§\ncomponent A() { <p>a</p> }\n",
    );
    let in_config = (
        "app.config.lr",
        "config {\n  §\n  coordination: Memory\n}\n",
    );
    let all = [
        rows(
            in_a_function,
            &[
                ["a.b := 1", "=", "a.b = 1"],
                ["l[0] := 1", "=", "l[0] = 1"],
                ["each(() => n := 1)", "=", "each(() => n = 1)"],
                ["each(() => a.b := 1)", "=", "each(() => a.b = 1)"],
                ["x := 1", "number x = 1", "number x = 1"],
                ["mut number x := 1", "mut number x = 1", "mut number x = 1"],
            ],
        ),
        rows(
            in_a_file,
            &[["app.title := \"x\"", "=", "app.title = \"x\""]],
        ),
        rows(
            in_config,
            &[[
                "target := Vercel(plan: Pro)",
                ":",
                "target: Vercel(plan: Pro)",
            ]],
        ),
    ];
    assert_advice_works(&all.concat());
}

/// The advice is the header, "with a parameter for each prop" (Declarations → The order of parts),
/// and the markup stands in the body with no `return`.
#[test]
fn a_component_as_in_react_or_with_its_props_taken_apart() {
    let place = (COMPONENT, "§\ncomponent B() { <Card title=\"b\" /> }\n");
    let card = "component Card(string title) { <p>@{title}</p> }";
    let exported = "export component Card(string title) { <p>@{title}</p> }";
    assert_advice_works(&rows(
        place,
        &[
            [
                "function Card({ title }) { return <p>@{title}</p> }",
                "component Card(string title)",
                card,
            ],
            [
                "export default function Card({ title }) {\n  return (\n    <p>@{title}</p>\n  );\n}",
                "export component Card(string title)",
                exported,
            ],
            [
                "const Card = ({ title }) => <p>@{title}</p>",
                "component Card(string title)",
                card,
            ],
            [
                "export const Card: React.FC<{ title: string }> = ({ title }) => {\n  return <p>@{title}</p>;\n};",
                "export component Card(string title)",
                exported,
            ],
            [
                "function Card({ title, size = 2, onSave }) { return <p>@{title} @{size}</p> }",
                "component Card(string title, number size = 2, void onSave())",
                "component Card(string title, number size = 2, void onSave()) { <p>@{title} @{size}</p> }",
            ],
            [
                "component Card({ title }) { <p>@{title}</p> }",
                "component Card(string title)",
                card,
            ],
            [
                "component Card({ title, size = 2 }) { <p>@{title} @{size}</p> }",
                "component Card(string title, number size = 2)",
                "component Card(string title, number size = 2) { <p>@{title} @{size}</p> }",
            ],
            [
                "component Card({ title, note }: { title: string; note?: string }) {\n  <p>@{title}</p>\n}",
                "component Card(string title, string? note)",
                "component Card(string title, string? note) {\n  <p>@{title}</p>\n}",
            ],
        ],
    ));
}

#[test]
fn a_default_value_where_none_goes() {
    let all = [
        rows(
            (
                SERVER,
                "cookie string? a§\nfunction string? f() { return a.get() }\n",
            ),
            &[[" = \"x\"", "= \"x\"", ""], [" := \"x\"", ":= \"x\"", ""]],
        ),
        rows(
            (
                SERVER,
                "metric Counter a§\nfunction void f() { a.add(1) }\n",
            ),
            &[[" = 1", "= 1", ""], [" := 1", ":= 1", ""]],
        ),
        rows(
            (
                LR,
                "union U = One(number a§) | Two\nfunction U f() { return One(a: 1) }\n",
            ),
            &[[" = 1", "= 1", ""], [" := 1", ":= 1", ""]],
        ),
        rows(
            (
                "db/a.lr",
                "tag T(string a§)\n@reads(T(a: \"b\"))\nfunction number all() { return 1 }\n",
            ),
            &[[" = \"x\"", "= \"x\"", ""], [" := \"x\"", ":= \"x\"", ""]],
        ),
    ];
    assert_advice_works(&all.concat());
}

/// What has to be declared first is a line of its own in the program that follows the advice.
#[test]
fn a_parameter_with_no_type_of_its_own() {
    let place = (LR, "§\nfunction number one() { return 1 }\n");
    let record = "record Value { string id }";
    assert_advice_works(&rows(
        place,
        &[
            [
                "function string f({ id: string } user) { return user.id }",
                record,
                "record Value { string id }\nfunction string f(Value user) { return user.id }",
            ],
            [
                "function void f({ id: string }[] users) { log.info(users) }",
                "List<Value>",
                "record Value { string id }\nfunction void f(List<Value> users) { log.info(users) }",
            ],
            [
                "function number f({ x }) { return x }",
                "Point point",
                "record Point { number x }\nfunction number f(Point point) { return point.x }",
            ],
            [
                "function string? f([a, b]) { return a }",
                "List<string> items",
                "function string? f(List<string> items) { return items[0] }",
            ],
        ],
    ));
}

/// The types come from the `Props` that the file declares, so nothing is left to fill in.
#[test]
fn a_component_as_in_react_whose_props_are_a_record_of_the_file() {
    let place = (
        COMPONENT,
        concat!(
            "record Props { string title; number? count; () => void onSave }\n",
            "§\n",
            "function void f(Props p) { p.onSave() }\n",
            "component B() { <Card title=\"b\" count=@{1} onSave=@{() => log.info(\"a\")} /> }\n",
        ),
    );
    let header = "component Card(string title, number? count, () => void onSave)";
    let markup = "<button title=@{title} on:click=@{() => onSave()}>@{count}</button>";
    let right = format!("{header} {{ {markup} }}");
    let props = "{ title, count, onSave }";
    let written = [
        format!("function Card({props}: Props) {{ return {markup} }}"),
        format!("const Card = ({props}: Props) => {markup}"),
        format!("const Card: React.FC<Props> = ({props}) => {{\n  return {markup};\n}};"),
        format!("component Card({props}: Props) {{ {markup} }}"),
    ];
    let rows: Vec<_> = written
        .iter()
        .map(|written| Advised {
            place,
            written,
            advice: header,
            followed: &right,
        })
        .collect();
    assert_advice_works(&rows);
}

#[test]
fn a_function_with_no_type_that_returns_markup() {
    let place = (COMPONENT, "§\ncomponent B() { <div>@{card()}</div> }\n");
    let right = "function Markup card()";
    assert_advice_works(&rows(
        place,
        &[
            [
                "function card() { return <p>a</p> }",
                right,
                "function Markup card() { return <p>a</p> }",
            ],
            [
                "function card() {\n  return (\n    <p>a</p>\n  );\n}",
                right,
                "function Markup card() {\n  return (\n    <p>a</p>\n  );\n}",
            ],
        ],
    ));
}

/// A caller passes the list itself, so only the parameter changes here.
#[test]
fn a_rest_parameter() {
    let all = [
        rows(
            (
                LR,
                "record Todo { string id }\nfunction void f(§) { log.info(rest) }\n",
            ),
            &[
                ["...rest", "List<string> rest", "List<string> rest"],
                [
                    "...rest: number[]",
                    "List<number> rest",
                    "List<number> rest",
                ],
                ["...rest: Array<Todo>", "List<Todo> rest", "List<Todo> rest"],
                [
                    "number n, ...rest: Todo[]",
                    "List<Todo> rest",
                    "number n, List<Todo> rest",
                ],
            ],
        ),
        rows(
            (
                LR,
                "function void f() { () => void g = () => log.info(1); log.info(g) }\n§",
            ),
            &[[
                "function string? first(...[a, b]) { return a }\n",
                "List<string> items",
                "function string? first(List<string> items) { return items[0] }\n",
            ]],
        ),
        rows(
            (COMPONENT, "component A(§) { <p>@{rest.length}</p> }\n"),
            &[["...rest", "List<string> rest", "List<string> rest"]],
        ),
        rows(
            (
                LR,
                "union U = One(§) | Two\nfunction U f() { return Two }\n",
            ),
            &[[
                "...rest: number[]",
                "List<number> rest",
                "List<number> rest",
            ]],
        ),
        rows(
            (LR, "interface I { function void f(§) }\n"),
            &[["...rest", "List<string> rest", "List<string> rest"]],
        ),
    ];
    assert_advice_works(&all.concat());
}

/// Advice that's one line to write has no quotes around it.
#[test]
fn an_item_deleted_as_in_javascript() {
    let place = (
        LR,
        concat!(
            "function void f() {\n",
            "  mut List<number> l = [1, 2]\n",
            "  mut Map<string, number> m = { \"a\": 1 }\n",
            "  §\n",
            "  log.info(l, m)\n",
            "}\n",
        ),
    );
    assert_advice_works(&rows(
        place,
        &[
            ["delete l[0]", "l.removeAt(0)", "l.removeAt(0)"],
            ["delete m[\"a\"]", "m.remove(\"a\")", "m.remove(\"a\")"],
        ],
    ));
}
