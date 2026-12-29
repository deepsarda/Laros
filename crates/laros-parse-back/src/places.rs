//! Where the markup of a body is shown: which elements are around each of its templates, around
//! each use of another body, and around each place where the body inserts what it's handed.
//!
//! What stands between a component's tags is shown where that component inserts it, which may be
//! in a third one that it hands it on to. So the elements around it come from several bodies.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use laros_base::{ItemKey, Name, maybe_grow};

use crate::ancestry::{Ancestry, Around, natural_ancestry};
use crate::fits::Bodies;
use crate::shape::{MarkupShape, Param, ShapeId, ShapeKind, TemplateId};

/// At how many places a template is checked, and a parameter is followed. Components that hand on
/// what they're given twice, one to the next, would double the places with each one.
const MAX_PLACES: usize = 100;

/// A template at a place where it's shown.
#[derive(Debug)]
pub(crate) struct Place {
    pub(crate) template: TemplateId,
    pub(crate) around: Ancestry,
    pub(crate) uses: Vec<PlacedUse>,
}

/// The use of another body in a template that's shown.
#[derive(Debug)]
pub(crate) struct PlacedUse {
    pub(crate) node: ShapeId,
    pub(crate) item: ItemKey,
    pub(crate) around: Ancestry,
}

impl PlacedUse {
    /// The names of the elements around it, outermost first, each once.
    pub(crate) fn names(&self) -> Vec<&Name> {
        let around = self.around.written.iter();
        around.map(|around| &around.name).collect()
    }
}

/// Every place at which a template of the body `shape` is shown where the body is used.
pub(crate) fn places_in_body(shape: &MarkupShape, bodies: &dyn Bodies) -> Vec<Place> {
    let mut known = BTreeMap::new();
    let mut walk = Walk::new(shape, bodies, &mut known);
    walk.show(MarkupShape::BODY, Ancestry::default());
    walk.places
}

/// The same, and then every template that the body itself doesn't show, like the markup in a
/// record. Nothing is known to be around those.
pub(crate) fn all_places(shape: &MarkupShape, bodies: &dyn Bodies) -> Vec<Place> {
    let mut known = BTreeMap::new();
    let mut walk = Walk::new(shape, bodies, &mut known);
    for template in 0..shape.templates.len() {
        if walk.places.iter().all(|place| place.template != template) {
            walk.show(template, Ancestry::default());
        }
    }
    walk.places
}

/// Where a body inserts what it's handed: each parameter with the elements around it there.
type Inserts = Rc<[(Param, Ancestry)]>;

/// The inserts of each body that was read so far.
type Known = BTreeMap<ItemKey, Inserts>;

struct Walk<'a> {
    shape: &'a MarkupShape,
    bodies: &'a dyn Bodies,
    known: &'a mut Known,
    /// The templates that the walk is in now.
    open: Vec<TemplateId>,
    /// The names around each template where it was shown so far.
    seen: BTreeMap<TemplateId, BTreeSet<Vec<Name>>>,
    places: Vec<Place>,
    inserts: Vec<(Param, Ancestry)>,
}

impl<'a> Walk<'a> {
    fn new(shape: &'a MarkupShape, bodies: &'a dyn Bodies, known: &'a mut Known) -> Self {
        Self {
            shape,
            bodies,
            known,
            open: Vec::new(),
            seen: BTreeMap::new(),
            places: Vec::new(),
            inserts: Vec::new(),
        }
    }

    fn show(&mut self, template: TemplateId, around: Ancestry) {
        // Twice is enough for a local function that shows itself: whatever its markup puts around
        // it is around it then.
        if self.open.iter().filter(|&&open| open == template).count() > 1 {
            return;
        }
        let mut around = around.reduced();
        let names = around.written.iter().map(|around| around.name.clone());
        let seen = self.seen.entry(template).or_default();
        if seen.len() == MAX_PLACES || !seen.insert(names.collect()) {
            return;
        }
        let place = self.places.len();
        self.places.push(Place {
            template,
            around: around.clone(),
            uses: Vec::new(),
        });
        self.open.push(template);
        self.nodes(&self.shape.templates[template], &mut around, place);
        self.open.pop();
    }

    fn nodes(&mut self, nodes: &'a [ShapeId], around: &mut Ancestry, place: usize) {
        maybe_grow(|| {
            for &node in nodes {
                self.node(node, around, place);
            }
        });
    }

    fn node(&mut self, id: ShapeId, around: &mut Ancestry, place: usize) {
        let node = &self.shape.nodes[id];
        match &node.kind {
            ShapeKind::Element { name, .. } => {
                if around.written.is_empty() {
                    around.natural = natural_ancestry(self.shape, id);
                }
                around.written.push(Around {
                    name: name.clone(),
                    written_in: None,
                });
                self.nodes(&node.children, around, place);
                around.written.pop();
            }
            ShapeKind::Branch(_) => self.nodes(&node.children, around, place),
            ShapeKind::Shown(template) => self.show(*template, around.clone()),
            ShapeKind::Insert(param) => {
                let same = self.inserts.iter().filter(|(known, _)| known == param);
                if same.count() < MAX_PLACES {
                    let insert = (param.clone(), around.clone().reduced());
                    if !self.inserts.contains(&insert) {
                        self.inserts.push(insert);
                    }
                }
            }
            ShapeKind::Use { item, fills } => {
                self.places[place].uses.push(PlacedUse {
                    node: id,
                    item: item.clone(),
                    around: around.clone().reduced(),
                });
                if fills.is_empty() {
                    return;
                }
                for (param, inner) in &*self.inserts_of(item) {
                    for fill in fills.iter().filter(|fill| fill.to.is(param)) {
                        self.show(fill.template, around.with(inner, Some(item)));
                    }
                }
            }
            ShapeKind::Text { .. } | ShapeKind::TextHole | ShapeKind::Unchecked => {}
        }
    }

    fn inserts_of(&mut self, item: &ItemKey) -> Inserts {
        if let Some(inserts) = self.known.get(item) {
            return Rc::clone(inserts);
        }
        let mut inserts: Inserts = Rc::new([]);
        // A body can hand its markup on to itself. The first time that inserts nothing, and the
        // second time what it inserted the first time.
        for _ in 0..2 {
            self.known.insert(item.clone(), inserts);
            let Some(shape) = self.bodies.shape(item) else {
                return Rc::new([]);
            };
            let mut walk = Walk::new(&shape, self.bodies, self.known);
            walk.show(MarkupShape::BODY, Ancestry::default());
            inserts = walk.inserts.into();
        }
        self.known.insert(item.clone(), Rc::clone(&inserts));
        inserts
    }
}
