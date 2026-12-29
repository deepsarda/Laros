//! What `+`, `-`, `*`, `/`, `%` and the comparisons give for numbers, units, money, dates and times: every pair of
//! kinds with every operator (Language specification → Types, under Unit types, Money and Currency, and Dates and
//! times; Expressions, under Arithmetic and Comparison and equality).

use laros_diagnostics::Code;
use laros_diagnostics::messages::T011;

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, types_of_all_expressions, wrong_errors,
};

/// The kinds, each as a parameter and its type. The tables below call them by these names.
const KINDS: [(&str, &str); 13] = [
    ("n", "number"),
    ("dur", "Duration"),
    ("size", "Size"),
    ("pct", "Percent"),
    ("rate", "Rate"),
    ("inr", "Money<Inr>"),
    ("usd", "Money<Usd>"),
    ("any", "Money<Currency>"),
    ("at", "Instant"),
    ("zoned", "ZonedDateTime"),
    ("date", "PlainDate"),
    ("clock", "PlainTime"),
    ("wall", "PlainDateTime"),
];

// In a table, a cell is what `row operator column` gives: the type of the kind with that name, or one of these.

/// A `boolean`.
const YES: &str = "yes";
/// An error: the two kinds don't go together.
const NONE: &str = "-";
/// An error: two currencies that the compiler knows differ.
const TWO_CURRENCIES: &str = "2";
/// An error: an amount whose currency is known only while the app runs.
const OPEN_CURRENCY: &str = "*";
/// An error: a calendar value moves with `.plus(...)` and `.minus(...)`.
const CALENDAR: &str = "+";
/// An error: a part of an amount says how it rounds.
const ROUNDS: &str = "/";
/// An error, and nobody writes it, so any will do.
const SOME_ERROR: &str = "!";

const PLUS: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      n     -     -     -     -     -     -     -     -     -     -     -     -
    dur    -     dur   -     -     -     -     -     -     at    !     !     !     !
    size   -     -     size  -     -     -     -     -     -     -     -     -     -
    pct    -     -     -     pct   -     -     -     -     -     -     -     -     -
    rate   -     -     -     -     rate  -     -     -     -     -     -     -     -
    inr    -     -     -     -     -     inr   2     *     -     -     -     -     -
    usd    -     -     -     -     -     2     usd   *     -     -     -     -     -
    any    -     -     -     -     -     *     *     *     -     -     -     -     -
    at     -     at    -     -     -     -     -     -     -     -     -     -     -
    zoned  -     +     -     -     -     -     -     -     -     -     -     -     -
    date   -     +     -     -     -     -     -     -     -     -     -     -     -
    clock  -     +     -     -     -     -     -     -     -     -     -     -     -
    wall   -     +     -     -     -     -     -     -     -     -     -     -     -
";

const MINUS: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      n     -     -     -     -     -     -     -     -     -     -     -     -
    dur    -     dur   -     -     -     -     -     -     -     !     !     !     !
    size   -     -     size  -     -     -     -     -     -     -     -     -     -
    pct    -     -     -     pct   -     -     -     -     -     -     -     -     -
    rate   -     -     -     -     rate  -     -     -     -     -     -     -     -
    inr    -     -     -     -     -     inr   2     *     -     -     -     -     -
    usd    -     -     -     -     -     2     usd   *     -     -     -     -     -
    any    -     -     -     -     -     *     *     *     -     -     -     -     -
    at     -     at    -     -     -     -     -     -     dur   -     -     -     -
    zoned  -     +     -     -     -     -     -     -     -     -     -     -     -
    date   -     +     -     -     -     -     -     -     -     -     -     -     -
    clock  -     +     -     -     -     -     -     -     -     -     -     -     -
    wall   -     +     -     -     -     -     -     -     -     -     -     -     -
";

const TIMES: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      n     dur   size  pct   rate  inr   usd   any   -     -     -     -     -
    dur    dur   -     -     -     -     -     -     -     -     -     -     -     -
    size   size  -     -     -     -     -     -     -     -     -     -     -     -
    pct    pct   -     -     -     -     -     -     -     -     -     -     -     -
    rate   rate  -     -     -     -     -     -     -     -     -     -     -     -
    inr    inr   -     -     -     -     -     -     -     -     -     -     -     -
    usd    usd   -     -     -     -     -     -     -     -     -     -     -     -
    any    any   -     -     -     -     -     -     -     -     -     -     -     -
    at     -     -     -     -     -     -     -     -     -     -     -     -     -
    zoned  -     -     -     -     -     -     -     -     -     -     -     -     -
    date   -     -     -     -     -     -     -     -     -     -     -     -     -
    clock  -     -     -     -     -     -     -     -     -     -     -     -     -
    wall   -     -     -     -     -     -     -     -     -     -     -     -     -
";

// An amount of money isn't divided by a number: `split` and `allocate` share it out, `times` says how it rounds.
const DIVIDED: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      n     -     -     -     -     -     -     -     -     -     -     -     -
    dur    dur   n     -     -     -     -     -     -     -     -     -     -     -
    size   size  -     n     -     -     -     -     -     -     -     -     -     -
    pct    pct   -     -     n     -     -     -     -     -     -     -     -     -
    rate   rate  -     -     -     n     -     -     -     -     -     -     -     -
    inr    /     -     -     -     -     n     2     *     -     -     -     -     -
    usd    /     -     -     -     -     2     n     *     -     -     -     -     -
    any    /     -     -     -     -     *     *     *     -     -     -     -     -
    at     -     -     -     -     -     -     -     -     -     -     -     -     -
    zoned  -     -     -     -     -     -     -     -     -     -     -     -     -
    date   -     -     -     -     -     -     -     -     -     -     -     -     -
    clock  -     -     -     -     -     -     -     -     -     -     -     -     -
    wall   -     -     -     -     -     -     -     -     -     -     -     -     -
";

const REMAINDER: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      n     -     -     -     -     -     -     -     -     -     -     -     -
    dur    -     -     -     -     -     -     -     -     -     -     -     -     -
    size   -     -     -     -     -     -     -     -     -     -     -     -     -
    pct    -     -     -     -     -     -     -     -     -     -     -     -     -
    rate   -     -     -     -     -     -     -     -     -     -     -     -     -
    inr    -     -     -     -     -     -     -     -     -     -     -     -     -
    usd    -     -     -     -     -     -     -     -     -     -     -     -     -
    any    -     -     -     -     -     -     -     -     -     -     -     -     -
    at     -     -     -     -     -     -     -     -     -     -     -     -     -
    zoned  -     -     -     -     -     -     -     -     -     -     -     -     -
    date   -     -     -     -     -     -     -     -     -     -     -     -     -
    clock  -     -     -     -     -     -     -     -     -     -     -     -     -
    wall   -     -     -     -     -     -     -     -     -     -     -     -     -
";

/// `<`, `<=`, `>` and `>=`.
const ORDERED: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      yes   -     -     -     -     -     -     -     -     -     -     -     -
    dur    -     yes   -     -     -     -     -     -     -     -     -     -     -
    size   -     -     yes   -     -     -     -     -     -     -     -     -     -
    pct    -     -     -     yes   -     -     -     -     -     -     -     -     -
    rate   -     -     -     -     yes   -     -     -     -     -     -     -     -
    inr    -     -     -     -     -     yes   2     *     -     -     -     -     -
    usd    -     -     -     -     -     2     yes   *     -     -     -     -     -
    any    -     -     -     -     -     *     *     *     -     -     -     -     -
    at     -     -     -     -     -     -     -     -     yes   -     -     -     -
    zoned  -     -     -     -     -     -     -     -     -     yes   -     -     -
    date   -     -     -     -     -     -     -     -     -     -     yes   -     -
    clock  -     -     -     -     -     -     -     -     -     -     -     yes   -
    wall   -     -     -     -     -     -     -     -     -     -     -     -     yes
";

/// `==` and `!=`. An amount whose currency isn't known is never equal to one of another currency, so it compiles.
const EQUAL: &str = "
           n     dur   size  pct   rate  inr   usd   any   at    zoned date  clock wall
    n      yes   -     -     -     -     -     -     -     -     -     -     -     -
    dur    -     yes   -     -     -     -     -     -     -     -     -     -     -
    size   -     -     yes   -     -     -     -     -     -     -     -     -     -
    pct    -     -     -     yes   -     -     -     -     -     -     -     -     -
    rate   -     -     -     -     yes   -     -     -     -     -     -     -     -
    inr    -     -     -     -     -     yes   2     yes   -     -     -     -     -
    usd    -     -     -     -     -     2     yes   yes   -     -     -     -     -
    any    -     -     -     -     -     yes   yes   yes   -     -     -     -     -
    at     -     -     -     -     -     -     -     -     yes   -     -     -     -
    zoned  -     -     -     -     -     -     -     -     -     yes   -     -     -
    date   -     -     -     -     -     -     -     -     -     -     yes   -     -
    clock  -     -     -     -     -     -     -     -     -     -     -     yes   -
    wall   -     -     -     -     -     -     -     -     -     -     -     -     yes
";

fn type_of(kind: &str) -> &'static str {
    let found = KINDS.iter().find(|(name, _)| *name == kind);
    found.unwrap_or_else(|| panic!("no kind `{kind}`")).1
}

/// A function with a value of every kind, what it returns, and its body.
fn function(returns: &str, body: &str) -> String {
    let params: Vec<String> = KINDS
        .iter()
        .map(|(name, ty)| format!("{ty} {name}"))
        .collect();
    format!(
        "function {returns} work({}) {{\n{body}\n}}\n",
        params.join(", ")
    )
}

fn in_work(source: &str) -> Program<'_> {
    Program {
        path: "lib/a.lr",
        item: "work",
        source,
        beside: &[],
    }
}

/// The cells of a table with their row and column, in its order.
fn cells(table: &'static str) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut lines = table.lines().filter(|l| !l.trim().is_empty());
    let columns: Vec<&str> = lines
        .next()
        .expect("the kinds")
        .split_whitespace()
        .collect();
    assert!(
        columns
            .iter()
            .copied()
            .eq(KINDS.iter().map(|(name, _)| *name))
    );
    let mut cells = Vec::new();
    for (line, (kind, _)) in lines.by_ref().zip(KINDS) {
        let mut words = line.split_whitespace();
        assert_eq!(words.next(), Some(kind));
        let row: Vec<&str> = words.collect();
        assert_eq!(row.len(), KINDS.len(), "the row of `{kind}`");
        cells.extend(
            columns
                .iter()
                .zip(row)
                .map(|(column, cell)| (kind, *column, cell)),
        );
    }
    assert_eq!(cells.len(), KINDS.len() * KINDS.len());
    cells
}

fn compares(operator: &str) -> bool {
    matches!(operator, "<" | "<=" | ">" | ">=" | "==" | "!=")
}

/// The error of a pair without a result.
fn error_of(cell: &str, operator: &'static str, left: &'static str, right: &'static str) -> Says {
    match cell {
        NONE if compares(operator) => T011::Comparison {
            op: operator,
            left,
            right,
        }
        .into(),
        NONE => T011::NoResult {
            op: operator,
            left,
            right,
        }
        .into(),
        TWO_CURRENCIES => {
            let currency = |ty: &'static str| ty.trim_start_matches("Money<").trim_end_matches('>');
            T011::TwoCurrencies {
                op: operator,
                left: currency(left),
                right: currency(right),
            }
            .into()
        }
        OPEN_CURRENCY => T011::OpenCurrency {
            op: operator,
            method: match operator {
                "+" => "plusSame",
                "-" => "minusSame",
                "/" => "ratioSame",
                _ => "compareSame",
            },
        }
        .into(),
        CALENDAR => T011::CalendarMove {
            calendar: left,
            method: if operator == "+" { "plus" } else { "minus" },
        }
        .into(),
        ROUNDS => T011::MoneyDivided {}.into(),
        SOME_ERROR => Says::Something(Code::T011),
        _ => panic!("no error is written `{cell}`"),
    }
}

/// Checks each pair of kinds with each of the operators: the types of the operands and of the result with no error,
/// or the one error that stands at the whole `left operator right`.
fn assert_table(operators: &[&'static str], table: &'static str) {
    let mut wrong = Vec::new();
    let cells = cells(table);
    let pairs = operators
        .iter()
        .flat_map(|op| cells.iter().map(move |cell| (*op, *cell)));
    for (operator, (left, right, cell)) in pairs {
        let whole = format!("{left} {operator} {right}");
        let (l, r) = (type_of(left), type_of(right));
        let gives = match cell {
            YES => "boolean",
            _ if KINDS.iter().any(|(name, _)| *name == cell) => type_of(cell),
            _ => {
                // What it would give without the error, so that the error stands alone.
                let returns = if compares(operator) {
                    "boolean"
                } else {
                    "number"
                };
                let source = function(returns, &format!("return «{whole}»"));
                let says = error_of(cell, operator, l, r);
                if let Some(difference) = wrong_errors(in_work(&source), &[says]) {
                    wrong.push(format!("{whole}\n{difference}"));
                }
                continue;
            }
        };
        let source = function(gives, &format!("return {whole}"));
        let expected = [
            format!("{left}: {l}"),
            format!("{right}: {r}"),
            format!("{whole}: {gives}"),
        ];
        match types_of_all_expressions(in_work(&source)) {
            Ok(found) if found == expected => {}
            Ok(found) => wrong.push(format!("{whole} gives a {gives}, and has {found:?}")),
            Err(errors) => wrong.push(format!("{whole} gives a {gives}, and has:\n{errors}")),
        }
    }
    assert_no_row_is_wrong(operators.len() * cells.len(), &wrong);
}

#[test]
fn a_sum_needs_one_unit_or_one_known_currency_or_an_instant_and_a_duration() {
    assert_table(&["+"], PLUS);
}

#[test]
fn a_difference_needs_one_unit_or_one_known_currency_or_starts_at_an_instant() {
    assert_table(&["-"], MINUS);
}

#[test]
fn a_product_is_of_a_number_and_a_number_a_unit_or_an_amount() {
    assert_table(&["*"], TIMES);
}

#[test]
fn a_unit_is_divided_by_a_number_or_by_its_own_unit_and_an_amount_only_by_an_amount() {
    assert_table(&["/"], DIVIDED);
}

#[test]
fn a_remainder_is_only_of_two_numbers() {
    assert_table(&["%"], REMAINDER);
}

#[test]
fn an_order_needs_two_values_of_one_kind() {
    assert_table(&["<", "<=", ">", ">="], ORDERED);
}

#[test]
fn equality_needs_one_kind_and_no_two_known_currencies() {
    assert_table(&["==", "!="], EQUAL);
}

/// Checks right bodies with the types of all their expressions, and adds what's wrong to `wrong`.
fn check_types(rows: &[(&str, &[&str])], wrong: &mut Vec<String>) {
    for (body, types) in rows {
        match types_of_all_expressions(in_work(&function("void", body))) {
            Ok(found) if found == *types => {}
            Ok(found) => wrong.push(format!("{body}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{body}\n  is right, and has:\n{errors}")),
        }
    }
}

/// Checks bodies with one error each, and adds what's wrong to `wrong`.
fn check_errors(rows: Vec<(&str, Says)>, wrong: &mut Vec<String>) {
    for (body, says) in rows {
        if let Some(difference) = wrong_errors(in_work(&function("void", body)), &[says]) {
            wrong.push(format!("{body}\n{difference}"));
        }
    }
}

#[test]
fn the_negative_of_a_number_a_unit_or_an_amount_has_its_type() {
    let mut wrong = Vec::new();
    for kind in ["n", "dur", "size", "pct", "rate", "inr", "usd", "any"] {
        let ty = type_of(kind);
        check_types(
            &[(
                &format!("{ty} opposite = -{kind}"),
                &[&format!("{kind}: {ty}"), &format!("-{kind}: {ty}")],
            )],
            &mut wrong,
        );
    }
    for kind in ["at", "zoned", "date", "clock", "wall"] {
        let found = type_of(kind);
        let says = T011::Arithmetic { op: "-", found }.into();
        check_errors(
            vec![(&format!("number opposite = -«{kind}»"), says)],
            &mut wrong,
        );
    }
    assert_no_row_is_wrong(KINDS.len(), &wrong);
}

#[test]
fn units_and_amounts_go_through_a_whole_calculation() {
    let mut wrong = Vec::new();
    let rows: [(&str, &[&str]); 4] = [
        (
            "Duration wait = n * 500ms + dur / 2",
            &[
                "n: number",
                "500ms: Duration",
                "n * 500ms: Duration",
                "dur: Duration",
                "2: number",
                "dur / 2: Duration",
                "n * 500ms + dur / 2: Duration",
            ],
        ),
        (
            "Percent done = size / 5MB * 100pct",
            &[
                "size: Size",
                "5MB: Size",
                "size / 5MB: number",
                "100pct: Percent",
                "size / 5MB * 100pct: Percent",
            ],
        ),
        (
            "number seconds = (at - (at - dur)) / 1s",
            &[
                "at: Instant",
                "at: Instant",
                "dur: Duration",
                "at - dur: Instant",
                "at - (at - dur): Duration",
                "1s: Duration",
                "(at - (at - dur)) / 1s: number",
            ],
        ),
        (
            "boolean isOver = inr * 2 - inr > inr",
            &[
                "inr: Money<Inr>",
                "2: number",
                "inr * 2: Money<Inr>",
                "inr: Money<Inr>",
                "inr * 2 - inr: Money<Inr>",
                "inr: Money<Inr>",
                "inr * 2 - inr > inr: boolean",
            ],
        ),
    ];
    check_types(&rows, &mut wrong);
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn an_operator_with_an_assignment_works_like_the_operator() {
    let mut wrong = Vec::new();
    let right: [(&str, &[&str]); 5] = [
        (
            "mut Duration total = dur\ntotal += 500ms",
            &["dur: Duration", "total: Duration", "500ms: Duration"],
        ),
        (
            "mut Duration total = dur\ntotal *= 2",
            &["dur: Duration", "total: Duration", "2: number"],
        ),
        (
            "mut Instant next = at\nnext += 1h",
            &["at: Instant", "next: Instant", "1h: Duration"],
        ),
        (
            "mut Money<Inr> total = inr\ntotal += inr",
            &["inr: Money<Inr>", "total: Money<Inr>", "inr: Money<Inr>"],
        ),
        (
            "mut number left = n\nleft %= 7",
            &["n: number", "left: number", "7: number"],
        ),
    ];
    check_types(&right, &mut wrong);
    let refused: Vec<(&str, Says)> = vec![
        (
            "mut Duration total = dur\n«total += n»",
            T011::NoResult {
                op: "+",
                left: "Duration",
                right: "number",
            }
            .into(),
        ),
        (
            "mut Money<Inr> total = inr\n«total += usd»",
            T011::TwoCurrencies {
                op: "+",
                left: "Inr",
                right: "Usd",
            }
            .into(),
        ),
        (
            "mut ZonedDateTime next = zoned\n«next += 24h»",
            T011::CalendarMove {
                calendar: "ZonedDateTime",
                method: "plus",
            }
            .into(),
        ),
        (
            "mut string text = \"a\"\n«text += \"b\"»",
            T011::StringPlus {}.into(),
        ),
    ];
    let rows = right.len() + refused.len();
    check_errors(refused, &mut wrong);
    assert_no_row_is_wrong(rows, &wrong);
}

#[test]
fn a_pair_without_a_result_has_no_second_error_around_it() {
    let mut wrong = Vec::new();
    let rows: Vec<(&str, Says)> = vec![
        (
            "Money<Inr> total = «inr + usd»",
            T011::TwoCurrencies {
                op: "+",
                left: "Inr",
                right: "Usd",
            }
            .into(),
        ),
        (
            "Duration half = («dur + size») / 2",
            T011::NoResult {
                op: "+",
                left: "Duration",
                right: "Size",
            }
            .into(),
        ),
        (
            "boolean isLong = «dur + n» > dur",
            T011::NoResult {
                op: "+",
                left: "Duration",
                right: "number",
            }
            .into(),
        ),
    ];
    let count = rows.len();
    check_errors(rows, &mut wrong);
    assert_no_row_is_wrong(count, &wrong);
}
