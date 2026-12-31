//! Automated `explain` compilation checks for all `T` and `L` codes.
//!
//! For each of them, verifies:
//! 1. Its `explain` text is non-empty.
//! 2. A breaking example emits that exact code (and nothing else) across declaration/inference
//!    checks.
//! 3. Its corrected passing example emits zero diagnostics across both declaration and inference
//!    checks.

use laros_db::{ItemId, LarosDb, file_items, infer, match_report};
use laros_diagnostics::Code;

use crate::{fp, make_db, placed_codes};

struct ExplainCase {
    code: Code,
    path: &'static str,
    breaking: &'static str,
    passing: &'static str,
}

/// What the checks of the bodies find: their types, and what each `match` covers.
fn body_codes(db: &LarosDb, path: &str) -> Vec<Code> {
    let mut codes = Vec::new();
    if let Some(lf) = db.laros_file(&fp(path)) {
        for item in file_items(db, lf).all_items() {
            let item = ItemId::new(db, item.key.clone());
            codes.extend(infer(db, item).diagnostics.iter().map(|d| d.code()));
            codes.extend(match_report(db, item).diagnostics.iter().map(|d| d.code()));
        }
    }
    codes
}

const CASES: &[ExplainCase] = &[
    ExplainCase {
        code: Code::T001,
        path: "lib/a.lr",
        breaking: "function void f(List items) {}\n",
        passing: "function void f(List<string> items) {}\n",
    },
    ExplainCase {
        code: Code::T002,
        path: "components/a.component.lr",
        breaking: concat!(
            "component Badge() { <span>ok</span> }\n",
            "function void f(Badge x) {}\n",
        ),
        passing: concat!(
            "record Score { number n }\n",
            "function void f(Score x) {}\n",
        ),
    },
    ExplainCase {
        code: Code::T003,
        path: "lib/a.lr",
        breaking: concat!(
            "record User { string id }\n",
            "function void f<T>(T x) where T is User {}\n",
        ),
        passing: concat!(
            "interface Named { function string name() }\n",
            "function void f<T>(T x) where T is Named {}\n",
        ),
    },
    ExplainCase {
        code: Code::T004,
        path: "lib/a.lr",
        breaking: concat!(
            "interface Marker {}\n",
            "record User { string id }\n",
            "impl Marker for User {}\n",
            "impl Marker for User {}\n",
        ),
        passing: concat!(
            "interface Marker {}\n",
            "record User { string id }\n",
            "impl Marker for User {}\n",
        ),
    },
    ExplainCase {
        code: Code::T005,
        path: "lib/a.lr",
        breaking: concat!(
            "interface Named { function string name() }\n",
            "impl Named {}\n",
        ),
        passing: concat!(
            "record User { string id }\n",
            "impl User { function string label() { return self.id } }\n",
        ),
    },
    ExplainCase {
        code: Code::T006,
        path: "lib/a.lr",
        breaking: concat!(
            "record User { string name }\n",
            "impl User { function string name() { return self.name } }\n",
        ),
        passing: concat!(
            "record User { string name }\n",
            "impl User { function string displayName() { return self.name } }\n",
        ),
    },
    ExplainCase {
        code: Code::T007,
        path: "lib/a.lr",
        breaking: "function number add(number a = 1, number b) { return a + b }\n",
        passing: "function number add(number b, number a = 1) { return a + b }\n",
    },
    ExplainCase {
        code: Code::T008,
        path: "lib/a.lr",
        breaking: "record Category { Category parent }\n",
        passing: "record Category { Category? parent }\n",
    },
    ExplainCase {
        code: Code::T009,
        path: "lib/a.lr",
        breaking: concat!(
            "interface Named { function string name() }\n",
            "record User { string id }\n",
            "impl Named for User {}\n",
        ),
        passing: concat!(
            "interface Named { function string name() }\n",
            "record User { string id }\n",
            "impl Named for User { function string name() { return self.id } }\n",
        ),
    },
    ExplainCase {
        code: Code::T010,
        path: "lib/a.lr",
        breaking: "function number f() { return \"oops\" }\n",
        passing: "function number f() { return 1 }\n",
    },
    ExplainCase {
        code: Code::T011,
        path: "lib/a.lr",
        breaking: "function string greet(string name) { return \"Hi, \" + name }\n",
        passing: "function string greet(string name) { return \"Hi, @{name}\" }\n",
    },
    ExplainCase {
        code: Code::T012,
        path: "lib/a.lr",
        breaking: "function boolean f(number a) { return a is number }\n",
        passing: "function boolean f(number a, number b) { return a == b }\n",
    },
    ExplainCase {
        code: Code::T013,
        path: "lib/a.lr",
        breaking: concat!(
            "record User { string id }\n",
            "function T pick<T>(T a) where T is Comparable { return a }\n",
            "function User f(User u) { return pick(u) }\n",
        ),
        passing: concat!(
            "function T pick<T>(T a) where T is Comparable { return a }\n",
            "function number f(number n) { return pick(n) }\n",
        ),
    },
    ExplainCase {
        code: Code::T014,
        path: "lib/a.lr",
        breaking: concat!(
            "record User { string name }\n",
            "function string f(User? u) { return u.name }\n",
        ),
        passing: concat!(
            "record User { string name }\n",
            "function string? f(User? u) { return u?.name }\n",
        ),
    },
    ExplainCase {
        code: Code::T015,
        path: "lib/a.lr",
        breaking: concat!(
            "record Point { number x; number y }\n",
            "function Point f() { return Point(1, 2) }\n",
        ),
        passing: concat!(
            "record Point { number x; number y }\n",
            "function Point f() { return Point { x: 1, y: 2 } }\n",
        ),
    },
    ExplainCase {
        code: Code::T016,
        path: "lib/a.lr",
        breaking: "function number f() { number x = 1; x = 2; return x }\n",
        passing: "function number f() { mut number x = 1; x = 2; return x }\n",
    },
    ExplainCase {
        code: Code::T017,
        path: "lib/a.lr",
        breaking: "function void f() { 1 + 2 }\n",
        passing: "function number f() { return 1 + 2 }\n",
    },
    ExplainCase {
        code: Code::T018,
        path: "lib/a.lr",
        breaking: "function void f() { break }\n",
        passing: "function void f() { while (true) { break } }\n",
    },
    ExplainCase {
        code: Code::T019,
        path: "lib/a.lr",
        breaking: "function number f(number? x) { return x? }\n",
        passing: "function number f(number? x) { return x ?? 0 }\n",
    },
    ExplainCase {
        code: Code::T020,
        path: "lib/a.lr",
        breaking: "function void f(Map<string, number> m) { for (string k of m) { log.info(\"seen\", k: k) } }\n",
        passing: "function void f(Map<string, number> m) { for (string k of m.keys) { log.info(\"seen\", k: k) } }\n",
    },
    ExplainCase {
        code: Code::T021,
        path: "lib/a.client.lr",
        breaking: "function number init() { return 1 }\ninit()\n",
        passing: "import { Chart } from \"chart.js\"\nChart.register()\n",
    },
    ExplainCase {
        code: Code::T022,
        path: "lib/a.lr",
        breaking: "function boolean f(string? s) { return s == None }\n",
        passing: "function boolean f(string? s) { return s == null }\n",
    },
    ExplainCase {
        code: Code::T023,
        path: "components/a.component.lr",
        breaking: concat!(
            "component Badge(string label) { <span>@{label}</span> }\n",
            "component Page() { <Badge /> }\n",
        ),
        passing: concat!(
            "component Badge(string label) { <span>@{label}</span> }\n",
            "component Page() { <Badge label=\"ok\" /> }\n",
        ),
    },
    ExplainCase {
        code: Code::T024,
        path: "lib/a.lr",
        breaking: "function string? f(List<string> names) { return names[\"first\"] }\n",
        passing: "function string? f(List<string> names) { return names[0] }\n",
    },
    ExplainCase {
        code: Code::T025,
        path: "lib/a.lr",
        breaking: concat!(
            "union Plan = Free | Pro | Team\n",
            "function number f(Plan plan) {\n",
            "  return match (plan) {\n",
            "    Free => 0\n",
            "    Pro  => 5\n",
            "  }\n",
            "}\n",
        ),
        passing: concat!(
            "union Plan = Free | Pro | Team\n",
            "function number f(Plan plan) {\n",
            "  return match (plan) {\n",
            "    Free       => 0\n",
            "    Pro | Team => 5\n",
            "  }\n",
            "}\n",
        ),
    },
    ExplainCase {
        code: Code::T026,
        path: "components/a.component.lr",
        breaking: "component Label(boolean open) { <span title=@{open}>a</span> }\n",
        passing: "component Label(boolean open) { <span aria-hidden=@{open}>a</span> }\n",
    },
    ExplainCase {
        code: Code::T027,
        path: "components/a.component.lr",
        breaking: "component Edit() {\n  mut boolean done = false\n  <label>Done <input field=@{done} /></label>\n}\n",
        passing: "component Edit() {\n  mut boolean done = false\n  <label>Done <input type=\"checkbox\" field=@{done} /></label>\n}\n",
    },
    ExplainCase {
        code: Code::T028,
        path: "components/a.component.lr",
        breaking: "component A(boolean done) { <p>@{done}</p> }\n",
        passing: "component A(boolean done) { <p>@{if (done) \"yes\" else \"no\"}</p> }\n",
    },
    ExplainCase {
        code: Code::T029,
        path: "components/a.component.lr",
        breaking: "component Save() { <buton>Save</buton> }\n",
        passing: "component Save() { <button>Save</button> }\n",
    },
    ExplainCase {
        code: Code::T031,
        path: "lib/a.server.lr",
        breaking: "expose function string greeting() { return \"Hello\" }\n",
        passing: "@public\nexpose function string greeting() { return \"Hello\" }\n",
    },
    ExplainCase {
        code: Code::T032,
        path: "components/a.component.lr",
        breaking: concat!(
            "component A(number count) {\n",
            "  number doubled = count * 2\n",
            "  <p>@{doubled}</p>\n",
            "}\n",
        ),
        passing: concat!(
            "component A(number count) {\n",
            "  derived number doubled = count * 2\n",
            "  <p>@{doubled}</p>\n",
            "}\n",
        ),
    },
    ExplainCase {
        code: Code::T033,
        path: "lib/a.server.lr",
        breaking: concat!(
            "record Rollout { boolean newCheckout }\n",
            "@provides\n",
            "function Rollout rollout() { return Rollout { newCheckout: true } }\n",
            "@public\n",
            "expose function string label() uses Rollout? { return \"a\" }\n",
        ),
        passing: concat!(
            "record Rollout { boolean newCheckout }\n",
            "@provides\n",
            "function Rollout rollout() { return Rollout { newCheckout: true } }\n",
            "@public\n",
            "expose function string label() uses Rollout { return \"a\" }\n",
        ),
    },
    ExplainCase {
        code: Code::T034,
        path: "lib/a.lr",
        breaking: "union Text = string | type Markup\n",
        passing: "union Text = Plain(string text) | Rich(Markup markup)\n",
    },
    ExplainCase {
        code: Code::T035,
        path: "db/notes.lr",
        breaking: "function number count() { return 1 }\n",
        passing: "@reads()\nfunction number count() { return 1 }\n",
    },
    ExplainCase {
        code: Code::T036,
        path: "components/a.component.lr",
        breaking: concat!(
            "component A() {\n",
            "  function number send(number n) { return n }\n",
            "  Action<number, number> sending = action(send)\n",
            "  <button on:click=@{() => log.info(\"sent\", n: send(1))}>Send</button>\n",
            "}\n",
        ),
        passing: concat!(
            "component A() {\n",
            "  function number send(number n) { return n }\n",
            "  Action<number, number> sending = action(send)\n",
            "  <button on:click=@{() => sending.run(1)}>Send</button>\n",
            "}\n",
        ),
    },
    ExplainCase {
        code: Code::T037,
        path: "identity.server.lr",
        breaking: "record SessionData { string id }\nsession SessionData\n",
        passing: concat!(
            "record SessionData { string id }\n",
            "@maxAge(30d, renew: 1d)\n",
            "session SessionData\n",
        ),
    },
    ExplainCase {
        code: Code::T038,
        path: "lib/a.lr",
        breaking: concat!(
            "function List<T> firstN<T>(List<T> items) {\n",
            "  log.info(\"taking\", items: items)\n",
            "  return items.take(10)\n",
            "}\n",
        ),
        passing: concat!(
            "function List<T> firstN<T>(List<T> items) {\n",
            "  log.info(\"taking\", length: items.length)\n",
            "  return items.take(10)\n",
            "}\n",
        ),
    },
    ExplainCase {
        code: Code::T039,
        path: "routes/orders/page.lr",
        breaking: "page Orders() { <a href=\"../orders\">Again</a> }\n",
        passing: "page Orders() { <a href=\"/orders\">Again</a> }\n",
    },
    ExplainCase {
        code: Code::T040,
        path: "lib/a.lr",
        breaking: "PlainDate due = \"2026-13-03\"\n",
        passing: "PlainDate due = \"2026-03-13\"\n",
    },
    ExplainCase {
        code: Code::T041,
        path: "lib/a.lr",
        breaking: "Money<Bgn> fee = Money(500, Bgn)\n",
        passing: "Money<Eur> fee = Money(500, Eur)\n",
    },
    ExplainCase {
        code: Code::T042,
        path: "lib/a.lr",
        breaking: concat!(
            "record SignIn { string name; Password password }\n",
            "function string f(SignIn signIn) { return json.stringify(signIn) }\n",
        ),
        passing: concat!(
            "record SignIn { string name; Password password }\n",
            "function string f(SignIn signIn) { return json.stringify(signIn.name) }\n",
        ),
    },
    ExplainCase {
        code: Code::T043,
        path: "components/a.component.lr",
        breaking: concat!(
            "component Pin() {\n",
            "  mut Password? pin = null\n",
            "  <button on:click=@{() => pin = null}>Clear</button>\n",
            "}\n",
        ),
        passing: concat!(
            "component Pin() {\n",
            "  mut string? pin = null\n",
            "  <button on:click=@{() => pin = null}>Clear</button>\n",
            "}\n",
        ),
    },
    ExplainCase {
        code: Code::T044,
        path: "routes/blog/[slug]/page.lr",
        breaking: "page BlogPost(string id) { <p>@{id}</p> }\n",
        passing: "page BlogPost(string slug) { <p>@{slug}</p> }\n",
    },
    ExplainCase {
        code: Code::T045,
        path: "lib/a.lr",
        breaking: concat!(
            "record Two<A, B> { A a; B b }\n",
            "function Two<T, T> pair<T>(T it) { return Two { a: it, b: it } }\n",
            "function void take<T>(T it) {}\n",
            "function void f() {\n",
            "  take(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(1))))))))))))))\n",
            "}\n",
        ),
        passing: concat!(
            "record Two<A> { A a; A b }\n",
            "function Two<T> pair<T>(T it) { return Two { a: it, b: it } }\n",
            "function void take<T>(T it) {}\n",
            "function void f() {\n",
            "  take(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(pair(1))))))))))))))\n",
            "}\n",
        ),
    },
    ExplainCase {
        code: Code::T046,
        path: "lib/a.server.lr",
        breaking: concat!(
            "record Lang { string code }\n",
            "@provides function Lang lang() { return Lang { code: \"en\" } }\n",
            "@provides function Lang german() { return Lang { code: \"de\" } }\n",
        ),
        passing: concat!(
            "record Lang { string code }\n",
            "@provides function Lang lang() { return Lang { code: \"en\" } }\n",
            "function Lang german() { return Lang { code: \"de\" } }\n",
        ),
    },
    ExplainCase {
        code: Code::T047,
        path: "lib/a.lr",
        breaking: "function string dashed(string text) {\n  return text.replaceAll(regex(\" \"), with: \"$1-\")\n}\n",
        passing: "function string dashed(string text) {\n  return text.replaceAll(\" \", with: \"-\")\n}\n",
    },
    ExplainCase {
        code: Code::L001,
        path: "lib/a.lr",
        breaking: "function void f(Pii<string?> email) {}\n",
        passing: "function void f(Pii<string>? email) {}\n",
    },
    ExplainCase {
        code: Code::L002,
        path: "lib/user.server.lr",
        breaking: concat!(
            "record User { string name; Pii<string> email }\n",
            "@public\n",
            "expose function User me() {\n",
            "  return User { name: \"Ann\", email: \"ann@example.com\" }\n",
            "}\n",
        ),
        passing: concat!(
            "record User { string name }\n",
            "@public\n",
            "expose function User me() { return User { name: \"Ann\" } }\n",
        ),
    },
    ExplainCase {
        code: Code::L003,
        path: "lib/a.lr",
        breaking: "function string key() { return \"sk_live_51NabcdEFGH\" }\n",
        passing: "function string key() { return \"sk_test_51NabcdEFGH\" }\n",
    },
];

#[test]
fn every_t_and_l_code_has_explain_text_exact_breaking_example_and_clean_passing_example() {
    let expected_codes: Vec<Code> = Code::ALL
        .iter()
        .copied()
        .filter(|c| c.as_str().starts_with('T') || c.as_str().starts_with('L'))
        .collect();
    let covered: Vec<Code> = CASES.iter().map(|c| c.code).collect();
    assert_eq!(
        covered, expected_codes,
        "explain cases must cover every T-code and L-code in Code::ALL"
    );

    for case in CASES {
        assert!(
            !case.code.row().explain.trim().is_empty(),
            "{:?} has empty explain text",
            case.code
        );

        let broken_db = make_db(&[(case.path, case.breaking)]);
        let broken_codes = if case.code == Code::T021 {
            body_codes(&broken_db, case.path)
        } else {
            placed_codes(&broken_db)
        };
        assert_eq!(
            broken_codes,
            vec![case.code],
            "{:?} breaking example must emit exact code alone",
            case.code
        );

        let ok_db = make_db(&[(case.path, case.passing)]);
        assert_eq!(
            placed_codes(&ok_db),
            vec![],
            "{:?} passing example must emit zero diagnostics",
            case.code
        );
    }
}
