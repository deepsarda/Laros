//! What's shown: elements, and the values, branches and arms that produce markup.

use laros_hir::{
    Attr, AttrPrefix, AttrValue, BlockId, BlockRole, Element, ElementId, ElseBranch, Expr, ExprId,
    LocalId, MarkupChild, MatchArm, MatchArmBody,
};

use super::super::model::{BodyPlace, NodeKind, Origin, PartKind, SinkKind};
use super::reads::inserted;
use super::{Around, Cause, Context, Region, Walk};

impl Walk<'_> {
    /// Walks a value that stands where markup is produced, like a component's last line or an arm without braces.
    pub(super) fn shown(&mut self, expr: ExprId) {
        let of = self.of;
        match &of.body.exprs[expr] {
            Expr::Match { value, arms, .. } => self.shown_match(expr, *value, arms),
            &Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                let cause = self.enter(Origin::Expr(expr));
                self.part(PartKind::If, cause, |this, part| {
                    let tested = this.reads(cond);
                    this.uses(&tested, part);
                    this.branches(part, |this| {
                        this.shown(then_expr);
                        this.shown(else_expr);
                    });
                });
            }
            Expr::Block(block) => self.block(*block, &mut Vec::new()),
            // They show nothing themselves.
            Expr::Element(_)
            | Expr::Raise(_)
            | Expr::NotFound
            | Expr::Nothing
            | Expr::Null
            | Expr::Missing => {
                self.reads(expr);
            }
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
            | Expr::Timer { .. }
            | Expr::SelfValue => {
                let cause = self.enter(Origin::Expr(expr));
                self.part(PartKind::Text, cause, |this, text| {
                    let reads = this.reads(expr);
                    this.uses(&reads, text);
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

    /// Walks the branches of a part. It decides alone about what they hold, since the code around decides about it.
    fn branches(&mut self, part: u32, walk: impl FnOnce(&mut Self)) {
        let around = Around {
            decided_from: self.deciding.len(),
            ..self.around
        };
        self.within(around, |this| this.decided([part], walk));
    }

    pub(super) fn shown_if(
        &mut self,
        cond: ExprId,
        then: BlockId,
        other: Option<&ElseBranch>,
        cause: Cause,
    ) {
        self.part(PartKind::If, cause, |this, part| {
            let tested = this.reads(cond);
            this.uses(&tested, part);
            this.branches(part, |this| {
                this.block(then, &mut Vec::new());
                this.other(other, BlockRole::Markup, &mut Vec::new());
            });
        });
    }

    pub(super) fn shown_for(&mut self, local: LocalId, items: ExprId, body: BlockId, cause: Cause) {
        self.part(PartKind::For, cause, |this, part| {
            let list = this.items(local, items);
            this.uses(&list, part);
            this.branches(part, |this| this.block(body, &mut Vec::new()));
        });
    }

    fn shown_match(&mut self, expr: ExprId, value: ExprId, arms: &[MatchArm]) {
        let cause = self.enter(Origin::Expr(expr));
        self.part(PartKind::Match, cause, |this, part| {
            let matched = this.reads(value);
            this.uses(&matched, part);
            this.branches(part, |this| {
                for arm in arms {
                    this.bind(arm.pat, &matched);
                    match arm.body {
                        MatchArmBody::Expr(value) => {
                            laros_base::maybe_grow(|| this.shown(value));
                        }
                        MatchArmBody::Block(block) => this.block(block, &mut Vec::new()),
                    }
                }
            });
        });
    }

    /// An element is a part of its own where something in it isn't fixed. Any other belongs to the part around it.
    pub(super) fn element(&mut self, id: ElementId) {
        let of = self.of;
        let element = &of.body.elements[id];
        let cause = self.enter(Origin::Element(id));
        if isnt_fixed(element) {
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

    /// Walks what stands between the tags of `element`, which is the part `part` where it's one.
    fn children(&mut self, element: &Element, part: Option<u32>) {
        for child in &element.children {
            match *child {
                MarkupChild::Element(child) => laros_base::maybe_grow(|| self.element(child)),
                MarkupChild::Insertion(value) => {
                    let reads = self.reads(value);
                    if let Some(part) = part {
                        self.uses(&reads, part);
                    }
                }
                MarkupChild::Stmt(stmt) => {
                    let mut unused = Vec::new();
                    laros_base::maybe_grow(|| self.stmt(stmt, BlockRole::Markup, &mut unused));
                }
                MarkupChild::Text(_) => {}
            }
        }
    }

    fn attribute(&mut self, at: (ElementId, u32), attr: &Attr, tag: &str, part: u32) {
        let cause = self.enter(Origin::Attr(at.0, at.1));
        if attr.prefix == AttrPrefix::On
            && let AttrValue::Value(value) = attr.value
        {
            self.event(at, value, part);
            return;
        }
        let ty = match attr.value {
            AttrValue::Value(value) => self.of.types.expr_ty.get(value).cloned(),
            AttrValue::Bare
            | AttrValue::Text(_)
            | AttrValue::TextWithHoles(_)
            | AttrValue::Missing => None,
        };
        let is_address = attr.prefix == AttrPrefix::Plain
            && laros_types::takes_an_address(tag, attr.name.as_str());
        let sink = is_address.then(|| self.node(NodeKind::Sink(SinkKind::Href), cause, ty));
        let reads = match &attr.value {
            AttrValue::Value(value) => self.reads(*value),
            AttrValue::TextWithHoles(parts) => inserted(parts)
                .flat_map(|value| self.reads(value))
                .collect(),
            AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => Vec::new(),
        };
        for node in [part].into_iter().chain(sink) {
            self.uses(&reads, node);
        }
    }
}

impl Walk<'_> {
    /// Walks what an event calls. The part doesn't show it, and depends only on what picks it.
    fn event(&mut self, at: (ElementId, u32), value: ExprId, part: u32) {
        let of = self.of;
        let mut reads = self.reads(value);
        reads.retain(|read| read.is_condition);
        self.uses(&reads, part);
        let is_lambda = |value: &ExprId| matches!(of.body.exprs[*value], Expr::Lambda(_));
        let mut named = of.body.values_of(value);
        named.retain(|value| !is_lambda(value));
        if !named.is_empty() {
            let place = BodyPlace::Event(at.0, at.1);
            self.block_at(place, Context::Handler, None, |this| {
                for function in named {
                    let cause = this.enter(Origin::Expr(function));
                    this.call(function, function, &[], cause, &mut Vec::new());
                }
            });
        }
    }
}

/// Whether something in the opening tag of `element` is code, or a value stands straight between its tags.
fn isnt_fixed(element: &Element) -> bool {
    let is_code = |attr: &Attr| match &attr.value {
        AttrValue::Value(_) => true,
        AttrValue::TextWithHoles(parts) => inserted(parts).next().is_some(),
        AttrValue::Bare | AttrValue::Text(_) | AttrValue::Missing => false,
    };
    let is_value = |child: &MarkupChild| matches!(child, MarkupChild::Insertion(_));
    element.attrs.iter().any(is_code) || element.children.iter().any(is_value)
}
