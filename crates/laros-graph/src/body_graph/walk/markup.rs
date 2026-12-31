//! What's shown: elements, and the values, branches and arms that produce markup.

use laros_base::Name;
use laros_hir::{
    Attr, AttrPrefix, AttrValue, BinaryOp, BlockId, Element, ElementId, ElseBranch, Expr, ExprId,
    LocalId, MarkupChild, MatchArm, MatchArmBody, Resolution, StdId,
};
use laros_types::Ty;

use super::super::model::{
    BodyPlace, Branch, Callee, LinkKind, NodeKind, Origin, PartKind, SinkKind, Taker,
};
use super::bodies::{Making, Source, is_markup};
use super::handed::When;
use super::reads::{Read, inserted};
use super::{Around, Cause, Context, Region, Walk, number};

impl Walk<'_> {
    /// Walks a value that stands where markup is produced, like a component's last line or an arm without braces, and adds
    /// what it's made from to `reads`, for a function that gives it.
    pub(super) fn shown(&mut self, expr: ExprId, reads: &mut Vec<Read>) {
        laros_base::maybe_grow(|| self.shown_value(expr, reads));
    }

    fn shown_value(&mut self, expr: ExprId, reads: &mut Vec<Read>) {
        let of = self.of;
        match &of.body.exprs[expr] {
            Expr::Match { value, arms, .. } => self.shown_match(expr, *value, arms, reads),
            &Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                let cause = self.enter(Origin::Expr(expr));
                self.part(PartKind::If, cause, |this, part| {
                    this.shown_by(cond, part, reads);
                    this.branch(part, Branch::Then, |this| this.shown(then_expr, reads));
                    this.branch(part, Branch::Else, |this| this.shown(else_expr, reads));
                });
            }
            Expr::Block(block) => self.block(*block, true, reads),
            // They show nothing themselves.
            _ if of.types.expr_ty.get(expr) == Some(&Ty::Void) => self.read(expr, reads),
            Expr::Element(_)
            | Expr::Timer { .. }
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::Missing => self.read(expr, reads),
            Expr::Refused { .. }
            | Expr::Path(_)
            | Expr::Lit(_)
            | Expr::Call { .. }
            | Expr::Field { .. }
            | Expr::Index { .. }
            | Expr::ChainEnd(_)
            | Expr::Unary { .. }
            | Expr::Binary { .. }
            | Expr::Is { .. }
            | Expr::Try(_)
            | Expr::Lambda(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
            | Expr::Str { .. }
            | Expr::SelfValue => {
                let mut value = expr;
                let mut other = None;
                if let Expr::Binary { op, lhs, rhs } = of.body.exprs[expr]
                    && op == BinaryOp::Nullish
                    && self.is_markup(expr)
                {
                    (value, other) = (lhs, Some(rhs));
                }
                let cause = self.enter(Origin::Expr(value));
                let kind = if self.is_markup(value) {
                    PartKind::Insertion
                } else {
                    PartKind::Text
                };
                self.part(kind, cause, |this, part| {
                    let shown = this.reads(value);
                    this.uses(&shown, part);
                    reads.extend(shown);
                    if let Some(other) = other {
                        this.branch(part, Branch::Else, |this| this.shown(other, reads));
                    }
                });
            }
        }
    }

    /// Makes a part, and walks what stands in it.
    fn part(&mut self, kind: PartKind, cause: Cause, walk: impl FnOnce(&mut Self, u32)) {
        let region = Some(self.region(Region::Fixed(Context::Pure)));
        let around = Around {
            region,
            ..self.around
        };
        let part = self.within(around, |this| this.node(NodeKind::Part(kind), cause, None));
        let around = Around {
            region,
            part: Some(part),
            ..self.around
        };
        self.within(around, |this| walk(this, part));
    }

    /// Walks a branch of a part. The part decides alone about what's in there, since the code around decides about it.
    fn branch(&mut self, part: u32, branch: Branch, walk: impl FnOnce(&mut Self)) {
        let around = Around {
            decided_from: self.deciding.len(),
            ..self.around
        };
        self.within(around, |this| this.decided(&[part], branch, walk));
    }

    pub(super) fn shown_if(
        &mut self,
        cond: ExprId,
        then: BlockId,
        other: Option<&ElseBranch>,
        cause: Cause,
        reads: &mut Vec<Read>,
    ) {
        self.part(PartKind::If, cause, |this, part| {
            this.shown_by(cond, part, reads);
            this.branch(part, Branch::Then, |this| this.block(then, true, reads));
            this.branch(part, Branch::Else, |this| this.other(other, true, reads));
        });
    }

    /// Walks the `value` that picks which branch of the `part` is shown.
    fn shown_by(&mut self, value: ExprId, part: u32, reads: &mut Vec<Read>) -> Vec<Read> {
        let by = self.reads(value);
        self.uses(&by, part);
        reads.extend(by.iter().map(Read::picking));
        by
    }

    pub(super) fn shown_for(&mut self, local: LocalId, items: ExprId, body: BlockId, cause: Cause) {
        self.part(PartKind::For, cause, |this, part| {
            let list = this.items(local, items);
            this.uses(&list, part);
            this.branch(part, Branch::Row, |this| {
                this.block(body, true, &mut Vec::new())
            });
        });
    }

    fn shown_match(
        &mut self,
        expr: ExprId,
        value: ExprId,
        arms: &[MatchArm],
        reads: &mut Vec<Read>,
    ) {
        let cause = self.enter(Origin::Expr(expr));
        self.part(PartKind::Match, cause, |this, part| {
            let matched = this.shown_by(value, part, reads);
            let term = this.term_of(value);
            for (at, arm) in arms.iter().enumerate() {
                this.bind(arm.pat, &matched, &term);
                this.branch(part, Branch::Arm(number(at)), |this| match arm.body {
                    MatchArmBody::Expr(value) => this.shown(value, reads),
                    MatchArmBody::Block(block) => this.block(block, true, reads),
                });
            }
        });
    }

    /// An element is a part of its own where something in it isn't fixed. Any other belongs to the part around it, and so
    /// does a `<slot>`, which only names the prop that it fills.
    pub(super) fn element(&mut self, id: ElementId) {
        let of = self.of;
        let element = &of.body.elements[id];
        let cause = self.enter(Origin::Element(id));
        if element.is_component {
            self.component(id, element, cause);
        } else if element.tag.as_str() == "slot"
            && let Some(prop) = element.attrs.first()
        {
            self.passed(&prop.name, |this| this.children(element, None));
        } else if self.isnt_fixed(element) {
            self.part(PartKind::Element, cause, |this, part| {
                for (at, attr) in (0..).zip(&element.attrs) {
                    this.attribute((id, at), attr, element.tag.as_str(), part);
                }
                this.children(element, Some(part));
            });
        } else {
            self.children(element, None);
        }
    }

    /// The tag of a component is a part, and a call that gets the props. What stands between the tags is inside the part:
    /// where it shows is up to the component.
    fn component(&mut self, id: ElementId, element: &Element, cause: Cause) {
        let names = self.of.names;
        let boundary = Resolution::Std(StdId::BOUNDARY);
        let is_boundary = names.element_resolutions.get(id) == Some(&boundary);
        let kind = if is_boundary {
            PartKind::Boundary
        } else {
            PartKind::Use
        };
        self.part(kind, cause, |this, part| {
            let called = match laros_types::component_of(names, id) {
                Some(key) if key.file.in_library().is_some() => Callee::Api(key),
                Some(key) if key.kind.has_component_body() => Callee::Item(key),
                Some(_) | None => Callee::Unknown,
            };
            // What the library's components call to show something, like the `row=` of a `<VirtualList>`, shows markup.
            let shows = matches!(called, Callee::Api(_)).then_some(Context::Pure);
            let props = this.params_of(&called).unwrap_or_default();
            let given = this.given_props(&props, element);
            let call = (!is_boundary).then(|| this.call_node(called, given, cause, None));
            for (at, attr) in (0..).zip(&element.attrs) {
                let is_key = attr.prefix == AttrPrefix::Plain && attr.name.as_str() == "key";
                let reads = this.passed(&attr.name, |this| this.reads_of((id, at), attr, shows));
                if let Some(call) = call.filter(|_| !is_key) {
                    let prop = props.iter().position(|(name, _)| *name == attr.name);
                    let taker = prop.map(|at| Taker::Param(number(at)));
                    this.take(LinkKind::Uses, &reads, call, taker);
                } else {
                    this.uses(&reads, part);
                }
            }
            this.passed(&Name::new("children"), |this| this.children(element, None));
        });
    }

    /// Walks what a component gets as its `prop`. Each part straight in there says so, if no `<slot>` does already.
    fn passed<T>(&mut self, prop: &Name, walk: impl FnOnce(&mut Self) -> T) -> T {
        let body = self.here;
        let from = self.bodies[body].links.len();
        let result = walk(self);
        let Some(node) = self.around.part else {
            return result;
        };
        let Making { graph, links, .. } = &mut self.bodies[body];
        if graph.nodes[node as usize].kind == NodeKind::Part(PartKind::Use) {
            let part = Source::Node { body, node };
            let straight = links[from..].iter_mut().filter(|it| {
                it.link.kind == LinkKind::Inside && it.from == part && it.link.fields.is_empty()
            });
            straight.for_each(|it| it.link.fields = [prop.clone()].into());
        }
        result
    }

    /// Walks what stands between the tags of `element`. If it's the part `part`, that one shows the texts in there.
    fn children(&mut self, element: &Element, part: Option<u32>) {
        let mut texts = 0;
        for child in &element.children {
            match *child {
                MarkupChild::Element(child) => laros_base::maybe_grow(|| self.element(child)),
                MarkupChild::Insertion(value) => match part {
                    Some(part) if !self.is_markup(value) => {
                        let reads = self.reads(value);
                        self.take(LinkKind::Uses, &reads, part, Some(Taker::Text(texts)));
                        texts += 1;
                    }
                    Some(_) | None => self.shown(value, &mut Vec::new()),
                },
                MarkupChild::Stmt(stmt) => {
                    let mut unused = Vec::new();
                    laros_base::maybe_grow(|| self.stmt(stmt, true, &mut unused));
                }
                MarkupChild::Text(_) => {}
            }
        }
    }

    fn attribute(&mut self, at: (ElementId, u32), attr: &Attr, tag: &str, part: u32) {
        let is_address = attr.prefix == AttrPrefix::Plain
            && laros_types::takes_an_address(tag, attr.name.as_str());
        let sink = is_address.then(|| {
            let ty = match attr.value {
                AttrValue::Value(value) => self.of.types.expr_ty.get(value).cloned(),
                AttrValue::Bare
                | AttrValue::Text(_)
                | AttrValue::TextWithHoles(_)
                | AttrValue::Missing => None,
            };
            let cause = self.enter(Origin::Attr(at.0, at.1));
            self.node(NodeKind::Sink(SinkKind::Href), cause, ty)
        });
        let mut reads = self.reads_of(at, attr, None);
        let mut taker = Some(Taker::Attr(at.1));
        if attr.prefix == AttrPrefix::On {
            // The part doesn't show the function, and depends only on what picks it.
            reads.retain(|read| read.is_condition);
            taker = None;
        }
        self.take(LinkKind::Uses, &reads, part, taker);
        if let Some(sink) = sink {
            self.uses(&reads, sink);
        }
    }

    /// Walks the value of an attribute. A function in an `on:` runs when its event comes. Any other runs in the context
    /// `shows`, if that's known.
    fn reads_of(&mut self, at: (ElementId, u32), attr: &Attr, shows: Option<Context>) -> Vec<Read> {
        let mut reads = Vec::new();
        match &attr.value {
            &AttrValue::Value(value) => {
                if attr.prefix == AttrPrefix::On {
                    let place = BodyPlace::Event(at.0, at.1);
                    self.read_handed(value, place, When::In(Context::Handler), &mut reads);
                } else if let Some(context) = shows {
                    let place = BodyPlace::Handed(value);
                    self.read_handed(value, place, When::In(context), &mut reads);
                } else if attr.name.as_str() == "ref"
                    && let Some(&Resolution::Local(named)) =
                        self.of.names.expr_resolutions.get(value)
                {
                    // It gives the element its name, and uses nothing of the page.
                    let cause = self.enter(Origin::Expr(value));
                    self.read_local(named, cause, &mut reads);
                } else {
                    self.read(value, &mut reads);
                }
            }
            AttrValue::TextWithHoles(parts) => self.made_from(inserted(parts), &mut reads),
            AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => {}
        }
        reads
    }

    /// Whether something in the opening tag of `element` is code, or a text between its tags. Markup that's inserted there
    /// is a part of its own, or has some.
    fn isnt_fixed(&self, element: &Element) -> bool {
        let is_code = |attr: &Attr| match &attr.value {
            AttrValue::Value(_) => true,
            AttrValue::TextWithHoles(parts) => inserted(parts).next().is_some(),
            AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => false,
        };
        let is_text = |child: &MarkupChild| matches!(child, MarkupChild::Insertion(value) if !self.is_markup(*value));
        element.attrs.iter().any(is_code) || element.children.iter().any(is_text)
    }

    fn is_markup(&self, value: ExprId) -> bool {
        let ty = self.of.types.expr_ty.get(value);
        ty.is_some_and(is_markup)
    }
}
