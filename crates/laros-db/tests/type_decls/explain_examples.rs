//! Automated `explain` compilation checks for `T001`–`T009`.
//!
//! For every code `T001`–`T009`, verifies:
//! 1. Its `explain` text is non-empty.
//! 2. A breaking example compiles to that exact `T00x` code (and nothing else).
//! 3. Its corrected passing example compiles with zero diagnostics.

use laros_diagnostics::Code;

use crate::{make_db, placed_codes};

struct ExplainCase {
    code: Code,
    path: &'static str,
    breaking: &'static str,
    passing: &'static str,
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
];

#[test]
fn every_t001_to_t009_code_has_explain_text_exact_breaking_example_and_clean_passing_example() {
    let all_t_codes: Vec<Code> = Code::ALL
        .iter()
        .copied()
        .filter(|c| c.as_str().starts_with('T'))
        .collect();
    let covered: Vec<Code> = CASES.iter().map(|c| c.code).collect();
    assert_eq!(
        covered, all_t_codes,
        "explain cases must cover every T-code in Code::ALL"
    );

    for case in CASES {
        assert!(
            !case.code.row().explain.trim().is_empty(),
            "{:?} has empty explain text",
            case.code
        );

        let broken_db = make_db(&[(case.path, case.breaking)]);
        assert_eq!(
            placed_codes(&broken_db),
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
