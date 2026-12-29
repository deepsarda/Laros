//! Very deep markup, and more mistakes than are looked for.

use std::thread;

use laros_base::Name;
use laros_parse_back::{
    BranchKind, MAX_MISFITS, MarkupShape, NameClass, ShapeId, ShapeKind, ShapeNode, misfits,
};

use crate::shown::{component, misfits_in, misfits_of};

fn add(shape: &mut MarkupShape, kind: ShapeKind, children: Vec<ShapeId>) -> ShapeId {
    shape.nodes.alloc(ShapeNode { kind, children })
}

fn html(name: &str) -> ShapeKind {
    ShapeKind::Element {
        name: Name::new(name),
        class: NameClass::Html,
        parse_attrs: vec![],
    }
}

/// `innermost`, inside `depth` of what `around` gives.
fn nested(depth: usize, innermost: ShapeKind, around: impl Fn() -> ShapeKind) -> MarkupShape {
    let mut shape = MarkupShape::default();
    let mut top = add(&mut shape, innermost, vec![]);
    for _ in 0..depth {
        top = add(&mut shape, around(), vec![top]);
    }
    shape.templates = vec![vec![top]];
    shape
}

/// On a thread with a stack of 1 MiB, as the main thread of Windows has.
fn on_a_small_stack(check: impl FnOnce() + Send + 'static) {
    let thread = thread::Builder::new().stack_size(1 << 20).spawn(check);
    thread.expect("a thread").join().expect("no panic");
}

#[test]
fn very_deep_elements_are_checked() {
    on_a_small_stack(|| {
        let shape = nested(1_000, html("p"), || html("div"));
        assert_eq!(misfits(&shape), vec![]);

        // The mistake is around the innermost one.
        let mut shape = nested(1_000, html("p"), || html("div"));
        let innermost = shape.nodes.iter().next().expect("a node").0;
        let inside = add(&mut shape, html("ul"), vec![]);
        shape.nodes[innermost].children.push(inside);
        let found = misfits(&shape);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (&found[0].nodes, found[0].blamed),
            (&vec![inside], innermost)
        );
    });
}

#[test]
fn very_deep_branches_are_checked() {
    on_a_small_stack(|| {
        let shape = nested(200_000, html("tr"), || ShapeKind::Branch(BranchKind::If));
        assert_eq!(misfits(&shape), vec![]);

        let mut shape = nested(200_000, html("td"), || ShapeKind::Branch(BranchKind::If));
        let top = shape.templates[0].clone();
        let around = add(&mut shape, html("div"), top);
        shape.templates = vec![vec![around]];
        let found = misfits(&shape);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].blamed, around);
    });
}

fn mistakes(count: usize) -> String {
    let mistakes = (0..count).map(|nth| format!("<p><div class=\"n{nth}\"></div></p>\n"));
    mistakes.collect()
}

fn found(count: usize) -> Vec<String> {
    let found = (0..count).map(|nth| format!("Closed: <div class=\"n{nth}\">, by <p>"));
    found.collect()
}

/// Each misfit takes another parse, so a file where everything is wrong would take minutes.
#[test]
fn a_body_reports_its_first_hundred_misfits_the_same_ones_each_time() {
    assert_eq!(MAX_MISFITS, 100);
    assert_eq!(misfits_of(&mistakes(99)), found(99));
    assert_eq!(misfits_of(&mistakes(100)), found(100));
    for _ in 0..2 {
        assert_eq!(misfits_of(&mistakes(130)), found(100));
    }
    // The hundred are those of a body, and not of each template in it.
    let markup = format!("<Card>\n{}</Card>\n{}", mistakes(70), mistakes(60));
    let card = "component Card(Markup? children = null) {\n  children\n}\n";
    let source = format!("{card}\n{}", component(&markup));
    let found = misfits_in(&[("components/shown.component.lr", &source)]);
    assert_eq!(found, [self::found(60), self::found(40)].concat());
}
