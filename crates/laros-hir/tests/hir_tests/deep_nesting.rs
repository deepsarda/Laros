//! Nesting at and past the parser's 1,000-level limit through lowering and resolution, on a
//! plain thread with a 1 MiB stack and no stack growth of the test's own: lowering and
//! resolution must not recurse once per level without `maybe_grow`.

use laros_base::{ArenaMap, Idx, Name};
use laros_diagnostics::Code;
use laros_hir::{Expr, FileKind, Path, Resolution};
use laros_syntax::parse_file;

use crate::resolve::resolve_first_item;
use crate::{fp, syntax_range};

fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .expect("spawn a test thread")
        .join()
        .expect("the test thread overflowed or panicked");
}

fn build_deep_expr_and_markup(depth: usize) -> (String, String) {
    let mut deep_expr = String::with_capacity(depth * 2 + 100);
    deep_expr.push_str("function number deep(number x) {\n  return ");
    for _ in 0..depth {
        deep_expr.push('(');
    }
    deep_expr.push('x');
    for _ in 0..depth {
        deep_expr.push(')');
    }
    deep_expr.push_str("\n}\n");

    let mut deep_markup = String::with_capacity(depth * 11 + 100);
    deep_markup.push_str("component DeepMarkup(string s) {\n  ");
    for _ in 0..depth {
        deep_markup.push_str("<div>");
    }
    deep_markup.push_str("@{s}");
    for _ in 0..depth {
        deep_markup.push_str("</div>");
    }
    deep_markup.push_str("\n}\n");

    (deep_expr, deep_markup)
}

fn path_use(body: &laros_hir::Body, name: &str) -> Option<laros_hir::ExprId> {
    body.exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new(name))))
        .map(|(id, _)| id)
}

#[test]
fn a_500_level_expression_lowers_and_resolves_cleanly() {
    on_small_stack(|| {
        let (deep_expr, _) = build_deep_expr_and_markup(500);
        let (body, res) =
            resolve_first_item("lib/deep-expr.lr", FileKind::Ordinary, &deep_expr, false);
        assert_eq!(body.diagnostics, vec![]);
        assert_eq!(res.diagnostics, vec![]);
        // Parentheses leave no node of their own: the one expression is the innermost `x`.
        assert_eq!(body.exprs.len(), 1);
        let x = path_use(&body, "x").expect("innermost x");
        assert_eq!(
            res.expr_resolutions,
            ArenaMap::from_iter([(x, Resolution::Local(Idx::from_raw(0)))])
        );
    });
}

#[test]
fn a_500_level_element_tree_lowers_and_resolves_cleanly() {
    on_small_stack(|| {
        let (_, deep_markup) = build_deep_expr_and_markup(500);
        let (body, res) = resolve_first_item(
            "components/deep.component.lr",
            FileKind::Component,
            &deep_markup,
            false,
        );
        assert_eq!(body.diagnostics, vec![]);
        assert_eq!(res.diagnostics, vec![]);
        assert_eq!(body.elements.len(), 500);
        let s = path_use(&body, "s").expect("innermost s");
        assert_eq!(
            res.expr_resolutions,
            ArenaMap::from_iter([(s, Resolution::Local(Idx::from_raw(0)))])
        );
    });
}

#[test]
fn an_expression_past_the_limit_is_one_syntax_error_and_lowers_to_a_missing_value() {
    on_small_stack(|| {
        let (deep_expr, _) = build_deep_expr_and_markup(1_005);
        let errors: Vec<_> = parse_file(&fp("lib/deep-expr.lr"), &deep_expr)
            .errors()
            .iter()
            .map(|e| (e.code(), usize::from(syntax_range(e).start())))
            .collect();
        // The body's `{` is level 1, so the 1,000th `(` is the opening past the limit.
        let first_over = "function number deep(number x) {\n  return ".len() + 999;
        assert_eq!(errors, [(Code::S019, first_over)]);
        let (body, res) =
            resolve_first_item("lib/deep-expr.lr", FileKind::Ordinary, &deep_expr, true);
        assert_eq!(body.diagnostics, vec![]);
        assert_eq!(res.diagnostics, vec![]);
        // The error node holds `x`: what's left is one missing value, and no name to resolve.
        assert_eq!(
            body.exprs
                .iter()
                .map(|(_, e)| e.clone())
                .collect::<Vec<_>>(),
            [Expr::Missing]
        );
        assert_eq!(res.expr_resolutions, ArenaMap::default());
    });
}

#[test]
fn an_element_past_the_limit_is_one_syntax_error_and_the_999_around_it_lower() {
    on_small_stack(|| {
        let (_, deep_markup) = build_deep_expr_and_markup(1_005);
        let errors: Vec<_> = parse_file(&fp("components/deep.component.lr"), &deep_markup)
            .errors()
            .iter()
            .map(|e| (e.code(), usize::from(syntax_range(e).start())))
            .collect();
        // The body's `{` is level 1, so the 1,000th `<div>` is the opening past the limit.
        let first_over = "component DeepMarkup(string s) {\n  ".len() + 999 * "<div>".len();
        assert_eq!(errors, [(Code::S019, first_over)]);
        let (body, res) = resolve_first_item(
            "components/deep.component.lr",
            FileKind::Component,
            &deep_markup,
            true,
        );
        assert_eq!(body.diagnostics, vec![]);
        assert_eq!(res.diagnostics, vec![]);
        assert_eq!(body.elements.len(), 999);
        assert_eq!(path_use(&body, "s"), None);
        assert_eq!(res.expr_resolutions, ArenaMap::default());
    });
}
