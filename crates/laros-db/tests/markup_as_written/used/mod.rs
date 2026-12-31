//! Markup that doesn't fit where a component is used (Language specification → Markup → Tags, rule 10, and Compiler →
//! The parse-back check → Where two pieces of markup meet).
//!
//! - `components.rs`: a component in the elements around its tag.
//! - `handed_over.rs`: what's written between a component's tags, in a slot or in a prop, where the component shows it.
//! - `in_one_body.rs`: a constant and the functions that give markup.
//! - `showing_themselves.rs`: components that show themselves, or each other.
//! - `layouts_in_layouts.rs`: a page in many layouts, one in the other.
//! - `once_each.rs`: one error for each mistake, no matter how many components are between.
//! - `random_components.rs`: a mistake is found exactly when a browser builds another page, whichever body is asked first.

mod components;
mod handed_over;
mod in_one_body;
mod layouts_in_layouts;
mod once_each;
mod random_components;
mod showing_themselves;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{ItemKey, Name};
use laros_parse_back::{
    Bodies, FitMisfit, MarkupShape, Misfit, ShapeKind, Unfit, fit_checks, misfits, unfit_in,
};

use crate::finished_page::differs_in_file;
use crate::shown::{Written, component, markup_without_errors};

type Question = (ItemKey, Name);

/// The markup of each declaration, and the answers of [`unfit_in`] so far. Bodies can show each other, so an answer is
/// none while it's worked out, and all are asked for again until none changes any more.
struct Project {
    shapes: BTreeMap<ItemKey, (Arc<MarkupShape>, Arc<[Misfit]>)>,
    answers: RefCell<BTreeMap<Question, Arc<[Unfit]>>>,
    /// Asks the last question first.
    is_backwards: bool,
}

impl Bodies for Project {
    fn shape(&self, item: &ItemKey) -> Option<Arc<MarkupShape>> {
        self.shapes.get(item).map(|(shape, _)| shape.clone())
    }

    fn misfits(&self, item: &ItemKey) -> Arc<[Misfit]> {
        self.shapes
            .get(item)
            .map_or_else(|| Arc::from([]), |(_, misfits)| misfits.clone())
    }

    fn unfit_in(&self, item: &ItemKey, element: &Name) -> Arc<[Unfit]> {
        let question = (item.clone(), element.clone());
        let known = self.answers.borrow().get(&question).cloned();
        known.unwrap_or_else(|| {
            let none = Arc::from([]);
            self.answers.borrow_mut().insert(question.clone(), none);
            self.ask(question)
        })
    }
}

/// More rounds than any project of the tests needs.
const ROUNDS: usize = 100;

impl Project {
    fn new<'w>(written: impl Iterator<Item = &'w Written<'w>>, is_backwards: bool) -> Self {
        let shapes = written.map(|written| {
            let own = misfits(&written.shape).into();
            (written.item.clone(), (Arc::new(written.shape.clone()), own))
        });
        Self {
            shapes: shapes.collect(),
            answers: RefCell::default(),
            is_backwards,
        }
    }

    fn ask(&self, question: Question) -> Arc<[Unfit]> {
        let answer: Arc<[Unfit]> = unfit_in(&question.0, &question.1, self).into();
        self.answers.borrow_mut().insert(question, answer.clone());
        answer
    }

    fn fit_checks(&self, item: &ItemKey) -> Vec<FitMisfit> {
        for _ in 0..ROUNDS {
            let before = self.answers.borrow().clone();
            let found = fit_checks(item, self);
            let asked = self.answers.borrow().clone();
            let mut questions: Vec<&Question> = asked.keys().collect();
            if self.is_backwards {
                questions.reverse();
            }
            for question in questions {
                self.ask(question.clone());
            }
            if *self.answers.borrow() == before {
                return found;
            }
        }
        panic!("the answers still change after {ROUNDS} rounds");
    }
}

/// The mistakes in the markup of each declaration of a project, in written order: first its own, then those between it
/// and others. For example, `Card: Closed: <Badge />, which starts with <div>, by <p>`.
fn mistakes_in(files: &[(&str, &str)]) -> Vec<String> {
    mistakes_of(&markup_without_errors(files))
}

fn mistakes_of(all: &[Written<'_>]) -> Vec<String> {
    let [found, backwards] = [false, true].map(|is_backwards| {
        let own = || all.iter().filter(|written| written.is_own);
        let project = Project::new(own(), is_backwards);
        if is_backwards {
            let items: Vec<&ItemKey> = own().map(|written| &written.item).collect();
            for item in items.into_iter().rev() {
                project.fit_checks(item);
            }
        }
        let mistakes = own().flat_map(|written| {
            let name = name_of(&written.item);
            let mut lines = written.misfits();
            let between = project.fit_checks(&written.item);
            lines.extend(between.iter().map(|misfit| between_bodies(written, misfit)));
            lines.into_iter().map(move |line| format!("{name}: {line}"))
        });
        mistakes.collect::<Vec<String>>()
    });
    assert_eq!(found, backwards, "it depends on what's asked first");
    found
}

fn name_of(item: &ItemKey) -> &str {
    item.name.ident().expect("a name").as_str()
}

fn between_bodies(written: &Written<'_>, misfit: &FitMisfit) -> String {
    let of = |item: &Option<ItemKey>| {
        let name = item.as_ref().map(name_of);
        name.map_or_else(String::new, |name| format!(" of {name}"))
    };
    let mut line = written.what(&misfit.kind, &misfit.nodes);
    if let Some(unfit) = &misfit.unfit {
        let what = match &unfit.node {
            ShapeKind::Element {
                name, parse_attrs, ..
            } => {
                let attrs = parse_attrs
                    .iter()
                    .map(|(name, value)| format!(" {name}={value:?}"));
                format!("<{name}{}>", attrs.collect::<String>())
            }
            ShapeKind::Text { .. } | ShapeKind::TextHole => "text".to_owned(),
            other @ (ShapeKind::Use { .. }
            | ShapeKind::Shown(_)
            | ShapeKind::Insert(_)
            | ShapeKind::Unchecked
            | ShapeKind::Branch(_)) => panic!("{other:?} is no element and no text"),
        };
        let verb = if unfit.at_top { "starts with" } else { "holds" };
        line += &format!(", which {verb} {what}{}", of(&unfit.written_in));
    }
    let blamed = &misfit.blamed;
    format!("{line}, by <{}>{}", blamed.name, of(&blamed.written_in))
}

/// A mistake, what's wrong in it, and the correct markup that looks most like it. Each is what `Shown` holds, beside
/// the `components`.
type Row<'t> = (&'t str, &'t [&'t str], &'t str);

/// Checks each mistake and that the correct markup has none, and that a browser says the same of both when everything
/// is written out where it's shown.
fn assert_uses(components: &str, rows: &[Row<'_>]) {
    let mut wrong = String::new();
    for &(mistake, expected, right) in rows {
        assert!(!expected.is_empty(), "no mistake in {mistake}");
        for (markup, expected) in [(mistake, expected), (right, &[][..])] {
            let file = format!("{components}\n{}", component(markup));
            let found = mistakes_in(&[("components/shown.component.lr", &file)]);
            if found != expected {
                wrong += &format!("{markup}\n  has {found:#?},\n  not {expected:#?}\n");
            }
            let built = match differs_in_file(&file) {
                Some(is_other) if is_other != expected.is_empty() => continue,
                Some(true) => "is built another way than it's written",
                Some(false) => "is built as it's written",
                None => "isn't markup that the tests can write out",
            };
            wrong += &format!("{markup}\n  {built}\n");
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}
