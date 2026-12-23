//! Long chains with no counted nesting (Compiler → 10. The front end → The parser → Recovery,
//! the table "Deep with no counted opening"): a 100,000-term sum, a 100,000-fold `!`, `await`
//! and `- - -`, 100,000 method calls or field reads, 100,000 `else if`s as statements and as a
//! value, an `if` value nested 100,000 deep in its then-branches, and a lambda returning a
//! lambda 100,000 deep go through every front-end stage (parse, item tree, body lowering,
//! resolution, the file's diagnostics) and are dropped, on a plain thread with a 1 MiB stack and
//! no stack growth of the test's own. So do 100,000 nested parentheses, which nest past the
//! limit: one error, and the code past it is one error node. The lambda chain, and a component
//! whose K initializers each start a chain of K functions (the initializer-order check,
//! Components, pages and layouts → The body, rule 4), also take time linear in their size.

use std::time::{Duration, Instant};

use laros_base::FilePath;
use laros_db::{
    ItemId, LarosDb, body, body_kinds, body_resolution, file_items, front_end_diagnostics, parse,
};
use laros_diagnostics::Code;
use laros_hir::{Expr, Stmt};

const N: usize = 100_000;

/// What each deep input lowers to, counted over the whole body.
#[derive(Debug, PartialEq, Eq)]
struct Counts {
    exprs: usize,
    binary: usize,
    unary: usize,
    calls: usize,
    fields: usize,
    ifs: usize,
    if_values: usize,
    lambdas: usize,
    resolved_names: usize,
}

fn run_every_stage(src: String) -> Counts {
    run_every_stage_reporting(src, &[])
}

/// Runs every stage over `src`, whose syntax errors, and so the file's diagnostics, are
/// exactly `codes`.
fn run_every_stage_reporting(src: String, codes: &'static [Code]) -> Counts {
    let handle = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || {
            let mut db = LarosDb::new();
            let file = db.set_file(FilePath::new("lib/deep.lr").unwrap(), src.as_str());
            assert_eq!(
                parse(&db, file.laros(&db).expect("a Laros file"))
                    .errors()
                    .iter()
                    .map(|d| d.code)
                    .collect::<Vec<_>>(),
                codes
            );
            assert_eq!(
                front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"))
                    .iter()
                    .map(|d| d.code)
                    .collect::<Vec<_>>(),
                codes
            );
            let items = file_items(&db, file.laros(&db).expect("a Laros file"));
            assert_eq!(items.items.len(), 1);
            let item = ItemId::new(&db, items.items[0].key.clone());
            let lowered = body(&db, item);
            assert_eq!(lowered.diagnostics, vec![]);
            let resolution = body_resolution(&db, item);
            assert_eq!(resolution.diagnostics, vec![]);
            let _ = body_kinds(&db, item);
            let count = |f: fn(&Expr) -> bool| lowered.exprs.iter().filter(|(_, e)| f(e)).count();
            let counts = Counts {
                exprs: lowered.exprs.len(),
                binary: count(|e| matches!(e, Expr::Binary { .. })),
                unary: count(|e| matches!(e, Expr::Unary { .. })),
                calls: count(|e| matches!(e, Expr::Call { .. })),
                fields: count(|e| matches!(e, Expr::Field { .. })),
                ifs: lowered
                    .stmts
                    .iter()
                    .filter(|(_, s)| matches!(s, Stmt::If { .. }))
                    .count(),
                if_values: count(|e| matches!(e, Expr::If { .. })),
                lambdas: lowered.inner.len(),
                resolved_names: resolution.expr_resolutions.len(),
            };
            drop(lowered);
            drop(resolution);
            drop(db);
            counts
        })
        .expect("spawn a 1 MiB thread");
    handle.join().expect("a deep input overflowed or panicked")
}

#[test]
fn a_sum_of_100000_terms() {
    let src = format!(
        "function number f() {{\n  return 1{}\n}}\n",
        " + 1".repeat(N - 1)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: 2 * N - 1,
            binary: N - 1,
            unary: 0,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 0,
        }
    );
}

#[test]
fn a_100000_fold_negation() {
    let src = format!(
        "function boolean f() {{\n  return {}true\n}}\n",
        "!".repeat(N)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: N + 1,
            binary: 0,
            unary: N,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 0,
        }
    );
}

#[test]
fn a_chain_of_100000_method_calls() {
    let src = format!(
        "function number f(string y) {{\n  return y{}\n}}\n",
        ".f()".repeat(N)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: 2 * N + 1,
            binary: 0,
            unary: 0,
            calls: N,
            fields: N,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 1,
        }
    );
}

#[test]
fn a_chain_of_100000_field_reads() {
    let src = format!(
        "function number f(string y) {{\n  return y{}\n}}\n",
        ".a".repeat(N)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: N + 1,
            binary: 0,
            unary: 0,
            calls: 0,
            fields: N,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 1,
        }
    );
}

#[test]
fn an_if_with_100000_else_ifs() {
    let src = format!(
        "function void f(boolean a) {{\n  if (a) {{}}{} else {{}}\n}}\n",
        " else if (a) {}".repeat(N)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: N + 1,
            binary: 0,
            unary: 0,
            calls: 0,
            fields: 0,
            ifs: N + 1,
            if_values: 0,
            lambdas: 0,
            resolved_names: N + 1,
        }
    );
}

fn lambda_chain(n: usize) -> String {
    format!(
        "function number f() {{\n  return {}1\n}}\n",
        "() => ".repeat(n)
    )
}

#[test]
fn a_lambda_returning_a_lambda_100000_deep() {
    assert_eq!(
        run_every_stage(lambda_chain(N)),
        Counts {
            exprs: N + 1,
            binary: 0,
            unary: 0,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: 0,
            lambdas: N,
            resolved_names: 0,
        }
    );
}

/// An `else if` chain used as a value: each `if` is a value whose `else` is the next one.
#[test]
fn an_if_value_with_100000_else_ifs() {
    let src = format!(
        "function number f(boolean a) {{\n  return if (a) 1{} else 0\n}}\n",
        " else if (a) 1".repeat(N - 1)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: 3 * N + 1,
            binary: 0,
            unary: 0,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: N,
            lambdas: 0,
            resolved_names: N,
        }
    );
}

/// An `if` value whose then-branch is another `if` with no braces, 100,000 deep.
#[test]
fn an_if_value_nested_100000_deep_in_its_then_branches() {
    let src = format!(
        "function number f(boolean a) {{\n  return {}1{}\n}}\n",
        "if (a) ".repeat(N),
        " else 2".repeat(N)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: 3 * N + 1,
            binary: 0,
            unary: 0,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: N,
            lambdas: 0,
            resolved_names: N,
        }
    );
}

#[test]
fn a_100000_fold_await() {
    let src = format!(
        "function number f(number y) {{\n  return {}y\n}}\n",
        "await ".repeat(N)
    );
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: N + 1,
            binary: 0,
            unary: N,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 1,
        }
    );
}

/// Two `-` that touch are `--`, refused, so each stands apart.
#[test]
fn a_100000_fold_minus() {
    let src = format!("function number f() {{\n  return {}1\n}}\n", "- ".repeat(N));
    assert_eq!(
        run_every_stage(src),
        Counts {
            exprs: N + 1,
            binary: 0,
            unary: N,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 0,
        }
    );
}

/// 100,000 nested parentheses nest past the 1,000-level limit: the one error is at the
/// 1,001st, whose code is one error node, so the body holds the 1,000 parentheses around a
/// missing value, which lower to that one value (a parenthesis is no node of a body).
#[test]
fn parentheses_nested_100000_deep_are_one_error_through_every_stage() {
    let src = format!(
        "function number f() {{\n  return {}1{}\n}}\n",
        "(".repeat(N),
        ")".repeat(N)
    );
    assert_eq!(
        run_every_stage_reporting(src, &[Code::S019]),
        Counts {
            exprs: 1,
            binary: 0,
            unary: 0,
            calls: 0,
            fields: 0,
            ifs: 0,
            if_values: 0,
            lambdas: 0,
            resolved_names: 0,
        }
    );
}

/// One run of every stage over `src` (a file at `path`), on a 1 MiB thread, with the file's
/// diagnostics `expected`, and how long it took.
fn timed_run(path: &'static str, src: &str, expected: usize) -> Duration {
    let src = src.to_owned();
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || {
            let start = Instant::now();
            let mut db = LarosDb::new();
            let file = db.set_file(FilePath::new(path).unwrap(), src.as_str());
            assert_eq!(
                front_end_diagnostics(&db, file.laros(&db).expect("a Laros file")).len(),
                expected
            );
            let items = file_items(&db, file.laros(&db).expect("a Laros file"));
            for item in &items.items {
                let item = ItemId::new(&db, item.key.clone());
                let _ = body_resolution(&db, item);
                let _ = body_kinds(&db, item);
            }
            let elapsed = start.elapsed();
            drop(db);
            elapsed
        })
        .expect("spawn a 1 MiB thread")
        .join()
        .expect("a large input overflowed or panicked")
}

/// Asserts that every stage over `make(n)` takes time linear in `n`, from `n` to `4n`: each
/// doubling takes under three times as long, where linear work takes twice as long and work
/// that grows with the square of the size four times. Each size's time is the shortest of five
/// runs, and a doubling that looks too slow is measured again, up to three times, keeping the
/// shortest time of each size: a busy machine slows some runs, rarely the shortest of many,
/// while work that grows with the square of the size is too slow every time.
fn assert_linear(what: &str, path: &'static str, n: usize, make: impl Fn(usize) -> String) {
    let sizes = [n, 2 * n, 4 * n];
    let sources: Vec<String> = sizes.iter().map(|&size| make(size)).collect();
    let mut best = [Duration::MAX; 3];
    let measure = |i: usize, best: &mut [Duration; 3]| {
        for _ in 0..5 {
            best[i] = best[i].min(timed_run(path, &sources[i], 0));
        }
    };
    for i in 0..3 {
        measure(i, &mut best);
    }
    for doubling in 0..2 {
        let ratio = |best: &[Duration; 3]| {
            best[doubling + 1].as_secs_f64() / best[doubling].as_secs_f64().max(1e-6)
        };
        for _ in 0..2 {
            if ratio(&best) < 3.0 {
                break;
            }
            measure(doubling, &mut best);
            measure(doubling + 1, &mut best);
        }
        assert!(
            ratio(&best) < 3.0,
            "{what}: {:?} at size {} and {:?} at size {}, {:.1} times as long",
            best[doubling],
            sizes[doubling],
            best[doubling + 1],
            sizes[doubling + 1],
            ratio(&best)
        );
    }
}

#[test]
fn a_lambda_chain_takes_time_linear_in_its_depth() {
    assert_linear("a lambda chain", "lib/deep.lr", N / 4, lambda_chain);
}

/// A component whose `k` initializers each call the first of `k` functions that call each
/// other in a chain, the last reading a value above every initializer: correct code, so the
/// check finds nothing, and works each function's reads out once rather than once per
/// initializer.
fn initializers_over_a_call_chain(k: usize) -> String {
    let mut src = String::from("component C() {\n  number base = 1\n");
    for i in 0..k - 1 {
        src.push_str(&format!(
            "  function number f{i}() {{ return f{}() }}\n",
            i + 1
        ));
    }
    src.push_str(&format!(
        "  function number f{}() {{ return base }}\n",
        k - 1
    ));
    for i in 0..k {
        src.push_str(&format!("  number v{i} = f0()\n"));
    }
    src.push_str("  <p>a</p>\n}\n");
    src
}

#[test]
fn the_initializer_order_check_takes_time_linear_in_the_body() {
    assert_linear(
        "K initializers over K chained functions",
        "components/c.component.lr",
        2_000,
        initializers_over_a_call_chain,
    );
}
