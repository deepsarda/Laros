//! What the check says of a project, as text: each misfit on a line, and each shape as an outline.

use std::sync::Arc;

use laros_base::{FilePath, ItemKey};
use laros_db::{
    ItemId, LarosDb, body, body_source_map, file_items, front_end_diagnostics, infer,
    signature_body, signature_body_source_map,
};
use laros_diagnostics::{Code, Diagnostic, NoSource};
use laros_hir::{Body, BodySourceMap, MarkupChild};
use laros_parse_back::{
    FillTo, MarkupShape, Misfit, MisfitKind, Origin, ShapeId, ShapeKind, ShapeOrigins, misfits,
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
    markup_without_errors(files)
        .iter()
        .flat_map(Written::misfits)
        .collect()
}

/// The misfits of `markup`, the content of a component, which has another error too.
pub(crate) fn misfits_beside_an_error(markup: &str) -> Vec<String> {
    let files = [("components/shown.component.lr", &*component(markup))];
    let (written, errors) = markup_of(&files);
    assert_ne!(errors, vec![], "{markup}");
    written.iter().flat_map(Written::misfits).collect()
}

/// The shape of each body of a project that has markup.
pub(crate) fn shapes_in(files: &[(&str, &str)]) -> Vec<MarkupShape> {
    let written = markup_without_errors(files).into_iter();
    written.map(|written| written.shape).collect()
}

/// An outline of each shape of a project, with everything that's in it.
pub(crate) fn outlines_in(files: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for written in markup_without_errors(files) {
        for (id, roots) in written.shape.templates.iter().enumerate() {
            out += &format!("template {id}\n");
            written.outline(roots, 1, &mut out);
        }
    }
    out
}

/// The markup of one body, and what it's written as.
pub(crate) struct Written<'a> {
    /// The declaration.
    pub(crate) item: ItemKey,
    /// What it shows, and not a prop's default.
    pub(crate) is_own: bool,
    pub(crate) shape: MarkupShape,
    text: &'a str,
    body: Arc<Body>,
    places: Arc<BodySourceMap>,
    origins: ShapeOrigins,
}

/// Each body of a project that has markup. Only the markup may be wrong.
pub(crate) fn markup_without_errors<'a>(files: &[(&'a str, &'a str)]) -> Vec<Written<'a>> {
    let (written, mut errors) = markup_of(files);
    // `infer` doesn't take what stands between the tags of a component for its `children` yet.
    errors.retain(|error| !is_missing_children(error));
    assert_eq!(errors, vec![], "{files:#?}");
    written
}

fn is_missing_children(error: &Diagnostic) -> bool {
    error.message.code() == Code::T023 && error.message.text(&NoSource).contains("`children`")
}

/// Each body of a project that has markup, and the project's errors, those of its types too.
pub(crate) fn markup_of<'a>(files: &[(&'a str, &'a str)]) -> (Vec<Written<'a>>, Vec<Diagnostic>) {
    let mut all = Vec::new();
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
            let key = &item.key;
            let item = ItemId::new(&db, key.clone());
            let [own, signature] = shapes_of(&db, item);
            errors.extend_from_slice(&infer(&db, item).diagnostics);
            let bodies = both_bodies(&db, item, own, signature);
            for (is_own, (body, places, (shape, origins))) in [false, true].into_iter().zip(bodies)
            {
                assert_eq!(origins.iter().count(), shape.nodes.len(), "{text}");
                if shape.nodes.is_empty() {
                    let none = MarkupShape {
                        templates: vec![vec![]],
                        ..Default::default()
                    };
                    assert_eq!(shape, none);
                    continue;
                }
                all.push(Written {
                    item: key.clone(),
                    is_own,
                    shape,
                    text,
                    body,
                    places,
                    origins,
                });
            }
        }
    }
    (all, errors)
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
    pub(crate) fn misfits(&self) -> Vec<String> {
        let found = misfits(&self.shape);
        found.iter().map(|misfit| self.misfit(misfit)).collect()
    }

    fn misfit(&self, misfit: &Misfit) -> String {
        let what = self.what(&misfit.kind, &misfit.nodes);
        format!("{what}, by {}", self.source(misfit.blamed))
    }

    /// `Closed: <div>`: what a browser does, and to what.
    pub(crate) fn what(&self, kind: &MisfitKind, nodes: &[ShapeId]) -> String {
        let nodes: Vec<String> = nodes.iter().map(|&node| self.source(node)).collect();
        let kind = if let MisfitKind::Added(names) = kind {
            format!("Added {}", names.join(", "))
        } else {
            format!("{kind:?}")
        };
        format!("{kind}: {}", nodes.join(" + "))
    }

    fn outline(&self, nodes: &[ShapeId], depth: usize, out: &mut String) {
        for &id in nodes {
            let node = &self.shape.nodes[id];
            let kind = match &node.kind {
                ShapeKind::Element {
                    name,
                    class,
                    parse_attrs,
                } => {
                    let attrs = parse_attrs
                        .iter()
                        .map(|(name, value)| format!(" {name}={value:?}"));
                    format!("{name} {class:?}{}", attrs.collect::<String>())
                }
                ShapeKind::Use { item, fills } => {
                    let fills = fills.iter().map(|fill| {
                        let to = match &fill.to {
                            FillTo::Name(name) => name.to_string(),
                            FillTo::Place(place) => place.to_string(),
                        };
                        format!(" {to}=template {}", fill.template)
                    });
                    let name = item.name.ident().expect("a name");
                    format!("Use {name}{}", fills.collect::<String>())
                }
                ShapeKind::Insert(param) => format!("Insert {} {}", param.place, param.name),
                other @ (ShapeKind::Text { .. }
                | ShapeKind::TextHole
                | ShapeKind::Shown(_)
                | ShapeKind::Unchecked
                | ShapeKind::Branch(_)) => format!("{other:?}"),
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
