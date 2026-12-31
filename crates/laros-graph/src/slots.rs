//! A layout's page, through the components that get it (Language specification → Markup → Slots, rule 6). Each of
//! them has to show it once, outside of every `if`, `match` and `for`.
//!
//! It refuses only what it's sure about. A function, a component of the library and a ring are left alone, and so is a
//! body that names the page somewhere else than where it shows it.

use std::iter::successors;
use std::sync::Arc;

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_diagnostics::messages::S208;
use laros_diagnostics::{Anchor, Arg, BodyPart, BodyRef, Diagnostic, ItemPart, Message};
use laros_hir::{Body, Expr, ExprId};

use crate::body_graph::{ItemGraph, NodeKind, Origin};
use crate::skeleton::{
    Handed, Inserted, ShapePart, SkeletonKind, SkeletonShape, StepKind, UseCallee,
};

/// A component or a layout.
#[derive(Debug)]
pub struct Markup {
    pub shape: Arc<SkeletonShape>,
    pub body: Arc<Body>,
    pub graph: Arc<ItemGraph>,
}

/// How often the page shows, going by what one body or one place does with it.
enum Shows {
    Once,
    Unsure,
    Never(Message),
    /// In a branch, or more than once.
    Wrong(Message),
}

impl Shows {
    /// The two together: what's wrong first, then what isn't sure.
    fn join(self, next: Self) -> Self {
        match (self, next) {
            (found @ (Self::Never(_) | Self::Wrong(_)), _)
            | (_, found @ (Self::Never(_) | Self::Wrong(_))) => found,
            (Self::Unsure, _) | (_, Self::Unsure) => Self::Unsure,
            (Self::Once, Self::Once) => Self::Once,
        }
    }
}

/// A place where a body shows the value, or hands it to another component as an attribute.
struct Site<'a> {
    part: u32,
    handed: Option<(&'a UseCallee, &'a Name)>,
}

/// What's wrong with the page of `layout` in the components that it goes to. `code_of` gives `None` for what shows
/// nothing.
pub fn page_errors(
    layout: &ItemKey,
    code_of: &dyn Fn(&ItemKey) -> Option<Markup>,
) -> Vec<Diagnostic> {
    let name = Name::new("children");
    let Some(code) = code_of(layout) else {
        return Vec::new();
    };
    let Some(mention) = mentions(&code.body, &name).next() else {
        return Vec::new();
    };
    let mut walk = Walk {
        code_of,
        visiting: Vec::new(),
    };
    let marked = anchor_in(layout, Origin::Expr(mention));
    // The layout's own `if`s and second places have their errors already, from the syntax.
    let sites = sites(&code.shape, &name).into_iter();
    let found = sites.filter_map(|site| match walk.handed_on(&code.shape, &site) {
        Shows::Never(message) | Shows::Wrong(message) => {
            Some(Diagnostic::new(message, marked.clone()))
        }
        Shows::Once | Shows::Unsure => None,
    });
    found.collect()
}

struct Walk<'a> {
    code_of: &'a dyn Fn(&ItemKey) -> Option<Markup>,
    visiting: Vec<(ItemKey, Name)>,
}

impl Walk<'_> {
    /// What the component `item` does with its prop `prop`.
    fn follow(&mut self, item: &ItemKey, prop: &Name) -> Shows {
        let asked = (item.clone(), prop.clone());
        let (ItemKind::Component, ItemName::Ident(component)) = (item.kind, &item.name) else {
            return Shows::Unsure;
        };
        let code = (self.code_of)(item);
        let takes_it = |code: &Markup| code.shape.bound.iter().any(|bound| bound.name == *prop);
        let Some(code) = code.filter(takes_it) else {
            return Shows::Unsure;
        };
        if self.visiting.contains(&asked) {
            return Shows::Unsure;
        }
        self.visiting.push(asked);
        let sites = sites(&code.shape, prop);
        // A mention that's no site may show it too: held in a variable, or given to a function.
        let named = mentions(&code.body, prop).count();
        let mut all = if named > sites.len() {
            Shows::Unsure
        } else {
            Shows::Once
        };
        let (mut once, mut never) = (0, None);
        for site in &sites {
            let place = || Arg::At(place_of(item, &code, site.part));
            let (component, prop) = (component.clone(), prop.clone());
            let shows = if !is_in_own_block(&code.shape, site.part) {
                Shows::Unsure
            } else if let Some(branch) = branch_around(&code.shape, site.part) {
                Shows::Wrong(
                    S208::ComponentHidesChildren {
                        component,
                        prop,
                        branch,
                        place: place(),
                    }
                    .into(),
                )
            } else {
                match self.handed_on(&code.shape, site) {
                    Shows::Once if once == 1 => Shows::Wrong(
                        S208::ComponentRepeatsChildren {
                            component,
                            prop,
                            place: place(),
                        }
                        .into(),
                    ),
                    Shows::Once => {
                        once += 1;
                        Shows::Once
                    }
                    // Another site may still show it.
                    Shows::Never(message) => {
                        never.get_or_insert(message);
                        continue;
                    }
                    other @ (Shows::Unsure | Shows::Wrong(_)) => other,
                }
            };
            all = all.join(shows);
        }
        self.visiting.pop();
        let never = never.or_else(|| {
            let (component, prop) = (component.clone(), prop.clone());
            let message = S208::ComponentLosesChildren { component, prop };
            (sites.is_empty() && named == 0).then(|| message.into())
        });
        match (all, never) {
            (Shows::Once, Some(message)) if once == 0 => Shows::Never(message),
            (all, _) => all,
        }
    }

    /// What the components that `site` goes through do with it: the one that it's handed to, and each one that it
    /// stands between the tags of.
    fn handed_on(&mut self, shape: &SkeletonShape, site: &Site<'_>) -> Shows {
        if !is_in_own_block(shape, site.part) {
            return Shows::Unsure;
        }
        let mut shows = Shows::Once;
        if let Some((callee, prop)) = site.handed {
            shows = self.follow_callee(callee, prop);
        }
        for at in around(shape, site.part) {
            let part = &shape.parts[at as usize];
            let parent = part.parent;
            if let Some(used) = shape.uses.iter().find(|used| Some(used.part) == parent) {
                let filled = part.fills.clone();
                let filled = filled.unwrap_or_else(|| Name::new("children"));
                shows = shows.join(self.follow_callee(&used.callee, &filled));
            }
        }
        shows
    }

    fn follow_callee(&mut self, callee: &UseCallee, prop: &Name) -> Shows {
        match callee {
            UseCallee::Item(item) => self.follow(item, prop),
            UseCallee::Library(_)
            | UseCallee::Bound(_)
            | UseCallee::Inner(_)
            | UseCallee::Unknown => Shows::Unsure,
        }
    }
}

fn sites<'a>(shape: &'a SkeletonShape, prop: &Name) -> Vec<Site<'a>> {
    // Only what the declaration's own block takes: a function in it has parameters of its own.
    let is_it = |value: u32| {
        let bound = &shape.bound[value as usize];
        bound.root == 0 && bound.name == *prop
    };
    let inserted = shape.inserts.iter().filter_map(|insert| {
        let Inserted::Bound(value) = insert.value else {
            return None;
        };
        let part = insert.part;
        is_it(value).then_some(Site { part, handed: None })
    });
    let passed = shape.uses.iter().flat_map(|used| {
        let passed = used
            .passed
            .iter()
            .filter(|passed| matches!(passed.value, Handed::Bound(value) if is_it(value)));
        passed.map(|passed| Site {
            part: used.part,
            handed: Some((&used.callee, &passed.prop)),
        })
    });
    let mut sites: Vec<_> = inserted.chain(passed).collect();
    sites.sort_by_key(|site| site.part);
    sites
}

/// The part and each one around it.
fn around(shape: &SkeletonShape, part: u32) -> impl Iterator<Item = u32> {
    successors(Some(part), |&at| shape.parts[at as usize].parent)
}

/// Whether the part is one of the declaration's block, and not of a function in it, which shows when it's called.
fn is_in_own_block(shape: &SkeletonShape, part: u32) -> bool {
    around(shape, part).last() == Some(0)
}

/// The `if`, `match` or `for` that the part stands in, with its article.
fn branch_around(shape: &SkeletonShape, part: u32) -> Option<&'static str> {
    let mut steps = around(shape, part).flat_map(|at| shape.parts[at as usize].steps.iter().rev());
    steps.find_map(|step| match step.kind {
        StepKind::If => Some("an `if`"),
        StepKind::Arm => Some("a `match`"),
        StepKind::For => Some("a `for`"),
        StepKind::Use
        | StepKind::Insert
        | StepKind::Children
        | StepKind::Body
        // The page only waits there, and then shows.
        | StepKind::Await
        | StepKind::Boundary
        | StepKind::Part => None,
    })
}

/// Where the part is written. The skeleton names no node, but its parts of this kind are the graph's, in their order.
/// The others, like a root or what waits for a value, are no node.
fn place_of(item: &ItemKey, code: &Markup, part: u32) -> Anchor {
    let is_node = |it: &ShapePart| matches!(it.kind, SkeletonKind::Part(_));
    let before = code.shape.parts.iter().take(part as usize);
    let at = before.filter(|it| is_node(it)).count();
    let nodes = code.graph.bodies.iter().flat_map(|body| &body.nodes);
    let mut parts = nodes.filter(|node| matches!(node.kind, NodeKind::Part(_)));
    parts.nth(at).map_or_else(
        || Anchor::Item {
            item: item.clone(),
            part: ItemPart::Name,
        },
        |node| anchor_in(item, node.origin),
    )
}

fn anchor_in(item: &ItemKey, origin: Origin) -> Anchor {
    let body = BodyRef {
        item: item.clone(),
        part: BodyPart::Block,
    };
    let node = origin.anchor();
    Anchor::Body { body, node }
}

/// Each expression that's the name `prop`.
fn mentions(body: &Body, prop: &Name) -> impl Iterator<Item = ExprId> {
    let named = body.exprs.iter().filter(|(_, expr)| {
        matches!(expr, Expr::Path(path) if path.segments.len() == 1 && path.segments[0] == *prop)
    });
    named.map(|(id, _)| id)
}
