//! Random markup. The check has a misfit exactly when a browser builds another page than the one that's written, for
//! some choice of its branches (`finished_page`).

use laros_base::FilePath;
use laros_db::{ItemId, LarosDb, file_items, parse};
use laros_parse_back::misfits;
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::finished_page::differs;
use crate::shapes::shapes_of;
use crate::shown::component;

/// What a random element is one of. `<template>` isn't here: in one, a `<tr>` behind a closed `<div>` is dropped, so
/// one branch can disturb the next. That's known, and left alone.
const NAMES: &[&str] = &[
    "a",
    "article",
    "b",
    "br",
    "button",
    "caption",
    "circle",
    "code",
    "col",
    "colgroup",
    "dd",
    "details",
    "div",
    "dl",
    "dt",
    "em",
    "fieldset",
    "foreignObject",
    "form",
    "g",
    "h1",
    "h2",
    "hr",
    "i",
    "iframe",
    "image",
    "img",
    "input",
    "label",
    "li",
    "noscript",
    "option",
    "optgroup",
    "p",
    "pre",
    "rect",
    "section",
    "select",
    "selectedcontent",
    "small",
    "span",
    "strong",
    "summary",
    "svg",
    "table",
    "tbody",
    "td",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "ul",
];

/// Elements that go inside each other in any order. Of the others, a few with a branch among them hardly ever fit.
const IN_ANY_ORDER: &[&str] = &[
    "article", "div", "fieldset", "img", "input", "section", "span",
];

const CASES: usize = 3_000;

#[test]
fn a_misfit_is_found_exactly_when_a_browser_builds_another_page() {
    let summary = Fuzz::new("random markup", CASES).run(markup, |input| {
        let markup = &input.files[0].1;
        check(markup)
    });
    summary.assert_share("fits", 4);
    summary.assert_share("has a misfit", 4);
    summary.assert_share("fits, with a branch", 20);
}

fn markup(rng: &mut Rng) -> Input {
    let all = if rng.one_in(6) { IN_ANY_ORDER } else { NAMES };
    // Few names at a time, so that they meet each other.
    let names: Vec<&str> = (0..rng.between(2, 6)).map(|_| *rng.pick(all)).collect();
    let mut out = String::new();
    element(rng, &names, 4, &mut out);
    Input::one("the content of a component", out)
}

fn element(rng: &mut Rng, names: &[&str], depth: usize, out: &mut String) {
    let name = *rng.pick(names);
    *out += &format!("<{name}");
    if name == "input" && rng.one_in(2) {
        *out += r#" type="hidden""#;
    }
    if laros_hir::is_void_element(name) {
        *out += " />";
        return;
    }
    *out += ">";
    if depth > 0 {
        for _ in 0..rng.below(4) {
            match rng.below(10) {
                0 => *out += *rng.pick(&["text", " ", "@{x}", "@{children}", "@{html}"]),
                1..=3 => branch(rng, names, depth - 1, out),
                _ => element(rng, names, depth - 1, out),
            }
        }
    }
    *out += &format!("</{name}>");
}

fn branch(rng: &mut Rng, names: &[&str], depth: usize, out: &mut String) {
    let block = |rng: &mut Rng, out: &mut String| {
        *out += " { ";
        element(rng, names, depth, out);
        if rng.one_in(2) {
            *out += "; ";
            element(rng, names, depth, out);
        }
        *out += " }";
    };
    match rng.below(4) {
        0 => {
            *out += "@if (b)";
            block(rng, out);
        }
        1 => {
            *out += "@if (b)";
            block(rng, out);
            *out += " else";
            block(rng, out);
        }
        2 => {
            *out += "@for (string s of xs; key s)";
            block(rng, out);
        }
        _ => {
            *out += "@match (mode) { Dark =>";
            block(rng, out);
            *out += "; Light =>";
            block(rng, out);
            *out += " }";
        }
    }
}

/// `markup` is random, or what's left of it when a failure is made smaller. If it isn't markup any more, there's
/// nothing to check.
fn check(markup: &str) -> Result<Exercised, Failure> {
    let Some(is_other) = differs(markup) else {
        return Ok(vec![]);
    };
    let mut db = LarosDb::new();
    let path = FilePath::new("components/shown.component.lr").expect("a valid path");
    db.set_file(path.clone(), component(markup).as_str());
    let file = db.laros_file(&path).expect("a Laros file");
    if !parse(&db, file).errors().is_empty() {
        return Ok(vec![]);
    }
    let items = file_items(&db, file);
    let shapes = items
        .all_items()
        .flat_map(|item| shapes_of(&db, ItemId::new(&db, item.key.clone())));
    let found: Vec<_> = shapes.flat_map(|(shape, _)| misfits(&shape)).collect();
    match (found.is_empty(), is_other) {
        (true, false) if markup.contains(" { ") => Ok(vec!["fits", "fits, with a branch"]),
        (true, false) => Ok(vec!["fits"]),
        (false, true) => Ok(vec!["has a misfit"]),
        (is_fitting, _) => Err(Failure::new(
            "a misfit exactly when a browser builds another page",
            if is_fitting {
                "no misfit, and another page"
            } else {
                "a misfit, and the page as it's written"
            },
            format!("{found:?}"),
        )),
    }
}
