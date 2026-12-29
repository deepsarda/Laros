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
    run_every_stage_reporting("lib/deep.lr", src, &[])
}

/// Runs every stage over `src`, the file at `path`, whose syntax errors, and so the file's
/// diagnostics, are exactly `codes`.
fn run_every_stage_reporting(path: &'static str, src: String, codes: &'static [Code]) -> Counts {
    let handle = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || {
            let mut db = LarosDb::new();
            let file = db.set_file(FilePath::new(path).unwrap(), src.as_str());
            assert_eq!(
                parse(&db, file.laros(&db).expect("a Laros file"))
                    .errors()
                    .iter()
                    .map(|d| d.code())
                    .collect::<Vec<_>>(),
                codes
            );
            assert_eq!(
                front_end_diagnostics(&db, file.laros(&db).expect("a Laros file"))
                    .iter()
                    .map(|d| d.code())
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
        "component C(number y) {{\n  derived number z = {}y\n}}\n",
        "await ".repeat(N)
    );
    assert_eq!(
        run_every_stage_reporting("ui/deep.component.lr", src, &[]),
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
        run_every_stage_reporting("lib/deep.lr", src, &[Code::S019]),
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

/// How many times larger the larger of two inputs is.
const GROWTH: usize = 4;

/// How many pairs of sizes are compared, each [`GROWTH`] times the one before.
const STEPS: u32 = 3;

/// The most a [`Turn::ratio`] may be. It's 1 for linear work, and [`GROWTH`] for work that grows
/// with the square of the size.
const MOST: f64 = 2.0;

/// How many turns are taken at first, and at least when those look slow and it's timed again.
const FEWEST_TURNS: usize = 3;

/// How many turns are taken again, unless they've taken as long as [`SURE_AFTER`]: slow work takes
/// long, and shows in a few turns.
const MOST_TURNS: usize = 11;
const SURE_AFTER: Duration = Duration::from_secs(5);

/// The time of [`GROWTH`] runs on the smaller input, and of the one run on the larger just after
/// them. Linear work takes as long on both, so a machine that's busy for long slows both alike, and
/// one that gets busy in between spoils this turn alone.
#[derive(Debug, Clone, Copy)]
struct Turn {
    small: Duration,
    large: Duration,
}

impl Turn {
    /// How many times longer the larger input took than linear work would have.
    fn ratio(&self) -> f64 {
        self.large.as_secs_f64() / self.small.as_secs_f64().max(1e-6)
    }
}

/// The turn with the middle ratio, of work that `time` takes the time of at a size, `n` or
/// [`GROWTH`] times that. Work that looks slow is timed again, with more turns: other programs may
/// be why, while work that grows with the square of the size is slow every time.
fn middle_turn(n: usize, mut time: impl FnMut(usize) -> Duration) -> Turn {
    let mut middle_of = |most: usize| {
        let mut turns = Vec::new();
        let mut spent = Duration::ZERO;
        while turns.len() < FEWEST_TURNS || turns.len() < most && spent < SURE_AFTER {
            let turn = Turn {
                small: (0..GROWTH).map(|_| time(n)).sum(),
                large: time(n * GROWTH),
            };
            spent += turn.small + turn.large;
            turns.push(turn);
        }
        turns.sort_by(|a, b| a.ratio().total_cmp(&b.ratio()));
        turns[turns.len() / 2]
    };
    let turn = middle_of(FEWEST_TURNS);
    if turn.ratio() <= MOST {
        turn
    } else {
        middle_of(MOST_TURNS)
    }
}

/// Asserts that every stage over `make(size)` takes time linear in the size, up to `most`: over an
/// input [`GROWTH`] times as large, no more than [`MOST`] times what as many runs over the smaller one
/// take.
///
/// It goes up to the largest size in [`STEPS`], so that slow work fails within seconds. Work that grows
/// with the square would take minutes on the largest input, but shows on a small one. What has passed
/// the step before can only be a few times slower than linear work on the next one.
fn assert_linear(what: &str, path: &'static str, most: usize, make: impl Fn(usize) -> String) {
    for step in (1..=STEPS).rev() {
        let n = most / GROWTH.pow(step);
        let (small, large) = (make(n), make(n * GROWTH));
        let turn = middle_turn(n, |size| {
            let src = if size == n { &small } else { &large };
            timed_run(path, src, 0)
        });
        println!(
            "{what}: {:.2} times as long as linear work up to size {}",
            turn.ratio(),
            n * GROWTH
        );
        assert!(
            turn.ratio() <= MOST,
            "{what}: {:.1} times as long as linear work, {:?} at size {} and {:?} for {GROWTH} runs at \
             size {n}",
            turn.ratio(),
            turn.large,
            n * GROWTH,
            turn.small
        );
    }
}

/// The middle ratio of work that takes `step` times its size to the power of `power`, on a machine
/// that's busy from the work's run number `from` to before number `to`, and then 4.2 times as slow.
fn ratio_beside_load(step: Duration, power: u32, (from, to): (usize, usize)) -> f64 {
    let mut runs = 0..;
    let turn = middle_turn(10, |size| {
        let run = runs.next().expect("another run");
        let steps = u32::try_from(size).expect("a small size").pow(power);
        let alone = step * steps;
        if (from..to).contains(&run) {
            alone * 42 / 10
        } else {
            alone
        }
    });
    turn.ratio()
}

/// No clock is read here: the times are made up. When one size was timed after the other, load that
/// started in between made linear work look like work that grows with the square.
#[test]
fn linear_work_is_told_from_quadratic_work_whenever_other_programs_start_or_stop() {
    let runs = (FEWEST_TURNS + MOST_TURNS) * (GROWTH + 1);
    // Work that's done at once, and work that takes so long that few turns are taken again.
    for step in [Duration::from_micros(1), Duration::from_secs(1)] {
        for from in 0..=runs {
            for to in from..=runs {
                let load = (from, to);
                let [linear, quadratic] = [1, 2].map(|power| ratio_beside_load(step, power, load));
                assert!(
                    linear <= MOST && MOST < quadratic,
                    "{linear} and {quadratic} beside load in runs {from}..{to} of {step:?}"
                );
            }
        }
    }
}

#[test]
fn a_lambda_chain_takes_time_linear_in_its_depth() {
    assert_linear("a lambda chain", "lib/deep.lr", N, lambda_chain);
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
        8_000,
        initializers_over_a_call_chain,
    );
}
