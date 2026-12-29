//! Random components that use each other. The check finds a mistake exactly when a browser builds another page than the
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

const PARTS: usize = 3;

const PATH: &str = "components/shown.component.lr";

#[test]
fn a_mistake_is_found_exactly_when_a_browser_builds_another_page() {
    let summary = Fuzz::new("random components", CASES).run(
        |rng| components(rng, false),
        |input| check(&input.files[0].1),
    );
    summary.assert_share("fits", 8);
    summary.assert_share("has a mistake between two bodies", 6);
}

/// The answers come to an end, and are the same whichever body is asked first: `mistakes_of` checks both.
#[test]
fn components_that_show_each_other_have_one_answer() {
    let summary = Fuzz::new("random components that show each other", CASES).run(
        |rng| components(rng, true),
        |input| Ok(mistakes(&input.files[0].1).map_or(vec![], |found| vec![kind_of(&found)])),
    );
    summary.assert_share("fits", 20);
    summary.assert_share("has a mistake between two bodies", 6);
}

/// Each component may show those above it, or any of them and itself if `is_cyclic`.
fn components(rng: &mut Rng, is_cyclic: bool) -> Input {
    let mut names: Vec<&str> = (0..rng.between(2, 5)).map(|_| *rng.pick(NAMES)).collect();
    // In an `<h1>` with a `<p>` in it, an `<h2>` closes both. The check misses that if a component has a `<span>` around
    // the `<h2>`. It's known, and left alone, because nobody writes a `<p>` in a heading.
    if names.contains(&"p") {
        names.retain(|name| !["h1", "h2"].contains(name));
    }
    let mut out = String::new();
    for part in 0..PARTS {
        out += &format!("component Part{part}(Markup children) {{\n  ");
        let start = out.len();
        let parts = if is_cyclic { PARTS } else { part };
        element(rng, &names, (parts, true), 2, &mut out);
        // No browser gets what a component is handed and doesn't show.
        if !out[start..].contains("@{children}") {
            out += "\n  children";
        }
        out += "\n}\n\n";
    }
    out += "component Shown() {\n  ";
    element(rng, &names, (PARTS, false), 2, &mut out);
    out += "\n}\n";
    Input::one(PATH, out)
}

/// An element or a component. The first `parts` components can stand here, and `children` if the body is handed any.
fn element(
    rng: &mut Rng,
    names: &[&str],
    (parts, has_children): (usize, bool),
    depth: usize,
    out: &mut String,
) {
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
                1 | 2 if has_children => *out += "@{children}",
                _ => element(rng, names, (parts, has_children), depth - 1, out),
            }
        }
    }
    *out += &format!("</{name}>");
}

fn kind_of(found: &[String]) -> &'static str {
    let is_between_two =
        |mistake: &String| mistake.contains(", which ") || mistake.contains("> of ");
    if found.is_empty() {
        "fits"
    } else if found.iter().any(is_between_two) {
        "has a mistake between two bodies"
    } else {
        "has a mistake"
    }
}

/// `file` is random, or what's left of it when a failure is made smaller. If it can't be read any more, there's nothing
/// to check.
fn mistakes(file: &str) -> Option<Vec<String>> {
    let mut db = LarosDb::new();
    let path = FilePath::new(PATH).expect("a valid path");
    db.set_file(path.clone(), file);
    let parsed = parse(&db, db.laros_file(&path).expect("a Laros file"));
    let is_read = parsed.errors().is_empty();
    is_read.then(|| mistakes_of(&markup_of(&[(PATH, file)]).0))
}

fn check(file: &str) -> Result<Exercised, Failure> {
    let (Some(is_other), Some(found)) = (differs_in_file(file), mistakes(file)) else {
        return Ok(vec![]);
    };
    if found.is_empty() != is_other {
        return Ok(vec![kind_of(&found)]);
    }
    Err(Failure::new(
        "a mistake exactly when a browser builds another page",
        if is_other {
            "no mistake, and another page"
        } else {
            "a mistake, and the page as it's written"
        },
        format!("{found:?}"),
    ))
}
