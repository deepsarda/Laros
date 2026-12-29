//! What the check says of a project, as text: each misfit on a line, and each shape as an outline.

use std::sync::Arc;

use laros_base::FilePath;
use laros_db::{
    ItemId, LarosDb, body, body_source_map, file_items, front_end_diagnostics, infer,
    signature_body, signature_body_source_map,
};
use laros_diagnostics::Diagnostic;
use laros_hir::{Body, BodySourceMap, MarkupChild};
use laros_parse_back::{
    MarkupShape, Misfit, MisfitKind, Origin, ShapeId, ShapeKind, ShapeOrigins, misfits,
};

use crate::shapes::shapes_of;

/// A component that has `markup` as its content, and a value of each kind to insert.
pub(crate) fn component(markup: &str) -> String {
    format!(
        "union Mode = Dark | Light

component Shown(Markup children, SafeHtml html, string x, boolean b, Mode mode, List<string> xs) {{
  {markup}
}}
"
    )
}

/// The misfits of `markup`, the content of a component.
pub(crate) fn misfits_of(markup: &str) -> Vec<String> {
    misfits_in(&[("components/shown.component.lr", &component(markup))])
}

/// The misfits of each declaration of a project, in written order. Only its markup may be wrong.
pub(crate) fn misfits_in(files: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    let errors = for_each_markup(files, |markup| found.extend(markup.misfits()));
    assert_eq!(errors, vec![], "{files:#?}");
    found
}

/// The misfits of `markup`, the content of a component, which has another error too.
pub(crate) fn misfits_beside_an_error(markup: &str) -> Vec<String> {
    let mut found = Vec::new();
    let files = [("components/shown.component.lr", &*component(markup))];
    let errors = for_each_markup(&files, |markup| found.extend(markup.misfits()));
    assert_ne!(errors, vec![], "{markup}");
    found
}

/// The shape of each body of a project that has markup.
pub(crate) fn shapes_in(files: &[(&str, &str)]) -> Vec<MarkupShape> {
    let mut found = Vec::new();
    let errors = for_each_markup(files, |markup| found.push(markup.shape.clone()));
    assert_eq!(errors, vec![], "{files:#?}");
    found
}

/// An outline of each shape of a project, with everything that's in it.
pub(crate) fn outlines_in(files: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let errors = for_each_markup(files, |markup| {
        for roots in &markup.shape.templates {
            out += "template\n";
            markup.outline(roots, 1, &mut out);
        }
    });
    assert_eq!(errors, vec![], "{files:#?}");
    out
}

/// The markup of one body, and what it's written as.
struct Written<'a> {
    text: &'a str,
    body: &'a Body,
    places: &'a BodySourceMap,
    shape: &'a MarkupShape,
    origins: &'a ShapeOrigins,
}

/// Calls `f` with the shape of each body of a project that has markup. Gives the project's errors, those of its types
/// too.
fn for_each_markup(files: &[(&str, &str)], mut f: impl FnMut(&Written<'_>)) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    let mut db = LarosDb::new();
    for &(path, text) in files {
        db.set_file(FilePath::new(path).expect("a valid path"), text);
    }
    for &(path, text) in files {
        let file = db.laros_file(&FilePath::new(path).expect("a valid path"));
        let file = file.expect("a Laros file");
        errors.extend_from_slice(&front_end_diagnostics(&db, file));
        for item in file_items(&db, file).all_items() {
            let item = ItemId::new(&db, item.key.clone());
            let [own, signature] = shapes_of(&db, item);
            errors.extend_from_slice(&infer(&db, item).diagnostics);
            for (body, places, (shape, origins)) in both_bodies(&db, item, own, signature) {
                assert_eq!(origins.iter().count(), shape.nodes.len(), "{text}");
                if shape.nodes.is_empty() {
                    assert_eq!(
                        shape,
                        MarkupShape {
                            templates: vec![vec![]],
                            ..Default::default()
                        }
                    );
                    continue;
                }
                f(&Written {
                    text,
                    body: &body,
                    places: &places,
                    shape: &shape,
                    origins: &origins,
                });
            }
        }
    }
    errors
}

type Shaped = (MarkupShape, ShapeOrigins);
type OfABody = (Arc<Body>, Arc<BodySourceMap>, Shaped);

fn both_bodies(db: &LarosDb, item: ItemId<'_>, own: Shaped, signature: Shaped) -> [OfABody; 2] {
    [
        (
            signature_body(db, item),
            signature_body_source_map(db, item),
            signature,
        ),
        (body(db, item), body_source_map(db, item), own),
    ]
}

impl Written<'_> {
    fn misfits(&self) -> Vec<String> {
        let found = misfits(self.shape);
        found.iter().map(|misfit| self.misfit(misfit)).collect()
    }

    fn misfit(&self, misfit: &Misfit) -> String {
        let nodes: Vec<String> = misfit.nodes.iter().map(|&node| self.source(node)).collect();
        let kind = if let MisfitKind::Added(names) = &misfit.kind {
            format!("Added {}", names.join(", "))
        } else {
            format!("{:?}", misfit.kind)
        };
        let blamed = self.source(misfit.blamed);
        format!("{kind}: {}, by {blamed}", nodes.join(" + "))
    }

    fn outline(&self, nodes: &[ShapeId], depth: usize, out: &mut String) {
        for &id in nodes {
            let node = &self.shape.nodes[id];
            let kind = if let ShapeKind::Element {
                name,
                class,
                parse_attrs,
            } = &node.kind
            {
                let attrs = parse_attrs
                    .iter()
                    .map(|(name, value)| format!(" {name}={value:?}"));
                format!("{name} {class:?}{}", attrs.collect::<String>())
            } else {
                format!("{:?}", node.kind)
            };
            *out += &format!(
                "{:indent$}{kind}: {}\n",
                "",
                self.source(id),
                indent = depth * 2
            );
            self.outline(&node.children, depth + 1, out);
        }
    }

    /// What a node was written as: an element by its opening tag, what has blocks by what's before the first, and a
    /// value in `@{ }`, also where it stands without.
    fn source(&self, id: ShapeId) -> String {
        match *self.origins.get(id).expect("an origin for each node") {
            Origin::Element(element) => {
                let tag = &self.text[self.places.element_map[&element].text_range()];
                // Not the `>` of a handler's `=>`.
                let end = tag
                    .match_indices('>')
                    .find(|(at, _)| !tag[..*at].ends_with('='));
                tag[..=end.expect("the end of the tag").0].to_owned()
            }
            Origin::Text { parent, child } => {
                let child = &self.body.elements[parent].children[child];
                let MarkupChild::Text(text) = child else {
                    panic!("{child:?} isn't text");
                };
                format!("{text:?}")
            }
            Origin::Expr(value) => {
                let value = before_a_block(&self.text[self.places.expr_map[&value].text_range()]);
                if value.starts_with('@') {
                    value.to_owned()
                } else {
                    format!("@{{{value}}}")
                }
            }
            Origin::Stmt(stmt) => {
                let stmt = &self.text[self.places.stmt_map[&stmt].text_range()];
                before_a_block(stmt).to_owned()
            }
        }
    }
}

fn before_a_block(text: &str) -> &str {
    text.split_once(" {").map_or(text, |(before, _)| before)
}
