//! Random components that show each other. The check finds a mistake exactly when a browser builds another page than the
//! one that's written, once every component is written out where it's used.

use laros_base::FilePath;
use laros_db::{LarosDb, parse};
use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use super::mistakes_of;
use crate::finished_page::differs_in_file;
use crate::shown::markup_of;

/// The parts of a `<select>` aren't here: some of their rules take two elements, which can stand in two bodies. That's
/// known, and left alone.
const NAMES: &[&str] = &[
    "a", "article", "b", "button", "caption", "code", "dd", "div", "dl", "dt", "em", "form", "h1",
    "h2", "hr", "i", "img", "input", "label", "li", "p", "section", "small", "span", "strong",
    "table", "tbody", "td", "th", "thead", "tr", "ul",
];

const CASES: usize = 600;

const PATH: &str = "components/shown.component.lr";

#[test]
fn a_mistake_is_found_exactly_when_a_browser_builds_another_page() {
    let summary =
        Fuzz::new("random components", CASES).run(components, |input| check(&input.files[0].1));
    summary.assert_share("fits", 8);
    summary.assert_share("has a mistake between two bodies", 6);
}

/// Each component may show those above it, and what it's handed.
fn components(rng: &mut Rng) -> Input {
    let names: Vec<&str> = (0..rng.between(2, 5)).map(|_| *rng.pick(NAMES)).collect();
    let mut out = String::new();
    for part in 0..3 {
        out += &format!("component Part{part}(Markup children) {{\n  ");
        let start = out.len();
        element(rng, &names, part, 2, &mut out);
        // No browser gets what a component is handed and doesn't show.
        if !out[start..].contains("@{children}") {
            out += "\n  children";
        }
        out += "\n}\n\n";
    }
    out += "component Shown() {\n  ";
    element(rng, &names, 3, 2, &mut out);
    out += "\n}\n";
    Input::one(PATH, out)
}

/// An element or a component. The first `parts` components can stand here.
fn element(rng: &mut Rng, names: &[&str], parts: usize, depth: usize, out: &mut String) {
    let (name, is_used) = if parts > 0 && rng.one_in(3) {
        (format!("Part{}", rng.below(parts)), true)
    } else {
        ((*rng.pick(names)).to_owned(), false)
    };
    *out += &format!("<{name}");
    if laros_hir::is_void_element(&name) {
        *out += " />";
        return;
    }
    *out += ">";
    if is_used && depth == 0 {
        // What a component is handed can't be left out.
        *out += "text";
    }
    if depth > 0 {
        for _ in 0..rng.between(1, 3) {
            match rng.below(8) {
                0 => *out += "text",
                // `Shown` isn't handed anything.
                1 | 2 if parts < 3 => *out += "@{children}",
                _ => element(rng, names, parts, depth - 1, out),
            }
        }
    }
    *out += &format!("</{name}>");
}

fn is_between_two(mistake: &str) -> bool {
    mistake.contains(", which ") || mistake.contains("> of ")
}

/// `file` is random, or what's left of it when a failure is made smaller. If it isn't one that the tests can read any
/// more, there's nothing to check.
fn check(file: &str) -> Result<Exercised, Failure> {
    let Some(is_other) = differs_in_file(file) else {
        return Ok(vec![]);
    };
    let mut db = LarosDb::new();
    let path = FilePath::new(PATH).expect("a valid path");
    db.set_file(path.clone(), file);
    let parsed = parse(&db, db.laros_file(&path).expect("a Laros file"));
    if !parsed.errors().is_empty() {
        return Ok(vec![]);
    }
    let found = mistakes_of(&markup_of(&[(PATH, file)]).0);
    match (found.is_empty(), is_other) {
        (true, false) => Ok(vec!["fits"]),
        (false, true) if found.iter().any(|found| is_between_two(found)) => {
            Ok(vec!["has a mistake between two bodies"])
        }
        (false, true) => Ok(vec!["has a mistake"]),
        (is_fitting, _) => Err(Failure::new(
            "a mistake exactly when a browser builds another page",
            if is_fitting {
                "no mistake, and another page"
            } else {
                "a mistake, and the page as it's written"
            },
            format!("{found:?}"),
        )),
    }
}
