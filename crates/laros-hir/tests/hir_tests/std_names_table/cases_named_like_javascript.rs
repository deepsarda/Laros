//! "Laros's own unions have two such cases, `Error` of `LogLevel` and `Symbol` of `MoneyDisplay`.
//! Written bare …, each is a case …. `Error("x")` and `Symbol.iterator` still get this section's
//! error" (Language specification → Modules → Replaced JavaScript built-ins, rule 2). Which
//! cases there are is read from the names table, so a case it gains with the name of a
//! JavaScript global can't go unnoticed.

use std::collections::BTreeSet;

use laros_diagnostics::Code;
use laros_hir::{FileKind, Resolution, ResolveAnchor};

use super::{names_table, spec};
use crate::resolve::{Full, fixed, full, resolve_first_item, uses};

/// Every case of a union and every value of a setting or an option in the names table, as code
/// writes it bare, each with what it's a case of: `Error` of `LogLevel` for `LogLevel.Error`.
fn cases(spec: &str) -> BTreeSet<(&str, &str)> {
    let (rows, _) = names_table(spec);
    rows.iter()
        .filter_map(|row| {
            let of = row
                .kind
                .strip_prefix("case of `")
                .or_else(|| row.kind.strip_prefix("value of `"))?;
            let name = row.name.rsplit('.').next().expect("a name");
            Some((name, of.trim_end_matches('`')))
        })
        .collect()
}

/// The errors of `value`, an argument in a function's body, and what its name `name` is.
fn errors_of(name: &str, value: &str) -> (Vec<Full>, Resolution, ResolveAnchor) {
    let src = format!("function void f() {{ log.info({value}) }}\n");
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, &src, false);
    let [at] = uses(&body, name)[..] else {
        panic!("one `{name}` in {value}");
    };
    let resolution = res.expr_resolutions[at].clone();
    (full(&res), resolution, ResolveAnchor::Expr(at))
}

/// The error of the JavaScript name `name` at `at`.
#[track_caller]
fn replaced(at: ResolveAnchor, name: &str) -> Full {
    let (code, message, fix) = crate::replaced(name);
    (code, at, message, fix, None)
}

/// Called or read a member of, a name is no case, so there each one that's a JavaScript global
/// has its error: two do. So does the `None` of `@sameSite` before a member, which is Python's and Rust's.
/// Called, it may be a case with a value, of a union that this file never names.
#[test]
fn two_cases_of_the_names_table_are_named_like_a_replaced_javascript_global() {
    let spec = spec();
    let cases = cases(&spec);
    assert!(cases.len() > 300, "the table has {} cases", cases.len());
    let is_javascript = |use_of: fn(&str) -> String| {
        cases
            .iter()
            .copied()
            .filter(|(name, _)| {
                let (errors, ..) = errors_of(name, &use_of(name));
                errors.iter().any(|e| e.0 == Code::F008)
            })
            .collect::<Vec<_>>()
    };
    let both = [("Error", "LogLevel"), ("Symbol", "MoneyDisplay")];
    assert_eq!(is_javascript(|name| format!("{name}(\"x\")")), both);
    let [error, symbol] = both;
    assert_eq!(
        is_javascript(|name| format!("{name}.iterator")),
        [error, ("None", "@sameSite"), symbol]
    );
}

#[test]
fn a_case_of_the_names_table_written_bare_is_never_a_javascript_name() {
    let spec = spec();
    let wrong: Vec<_> = cases(&spec)
        .into_iter()
        .map(|case| (case, errors_of(case.0, case.0).0))
        .filter(|(_, errors)| errors.iter().any(|e| e.0 == Code::F008))
        .collect();
    assert_eq!(wrong, []);
}

#[test]
fn error_and_symbol_are_cases_bare_and_javascript_names_with_anything_after_them() {
    for name in ["Error", "Symbol"] {
        for value in [name.to_owned(), format!("[{name}]"), format!("({name})")] {
            let (errors, resolution, _) = errors_of(name, &value);
            assert_eq!(
                (errors, resolution),
                (vec![], Resolution::CaseWaiting),
                "{value}"
            );
        }
        for value in [format!("{name}(\"x\")"), format!("{name}.iterator")] {
            let (errors, resolution, at) = errors_of(name, &value);
            let expected = vec![replaced(at, name)];
            assert_eq!(
                (errors, resolution),
                (expected, Resolution::Unknown),
                "{value}"
            );
        }
    }
}

/// Every other capitalized global of API reference → 3.10 JavaScript globals and what replaces
/// them has its error written bare too.
#[test]
fn a_javascript_global_that_is_no_case_is_an_error_written_bare() {
    for name in [
        "Array",
        "Date",
        "Intl",
        "JSON",
        "Math",
        "Number",
        "Object",
        "Promise",
        "TextDecoder",
        "TextEncoder",
        "URL",
        "URLSearchParams",
        "BigInt",
        "Function",
        "Proxy",
        "Reflect",
        "WeakMap",
        "WeakRef",
    ] {
        let (errors, resolution, at) = errors_of(name, name);
        let expected = match name {
            "Math" => fixed(replaced(at, name), "safe: `math`"),
            _ => replaced(at, name),
        };
        assert_eq!(errors, [expected]);
        assert_eq!(resolution, Resolution::Unknown, "{name}");
    }
}

/// Where code writes them: a setting's value and a named argument.
#[test]
fn a_setting_and_an_argument_take_the_two_cases_bare() {
    for (path, kind, src, name) in [
        (
            "app.config.lr",
            FileKind::Config,
            "config {\n  observability { logLevel: Error }\n}\n",
            "Error",
        ),
        (
            "lib/a.lr",
            FileKind::Ordinary,
            "function string f(Money<Inr> total) {\n  return format.money(total, display: Symbol)\n}\n",
            "Symbol",
        ),
    ] {
        let (body, res) = resolve_first_item(path, kind, src, false);
        assert_eq!(full(&res), [], "{src}");
        let resolutions: Vec<_> = uses(&body, name)
            .into_iter()
            .map(|at| res.expr_resolutions[at].clone())
            .collect();
        assert_eq!(resolutions, [Resolution::CaseWaiting], "{src}");
    }
}
