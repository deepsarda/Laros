//! A body's source map: the side table from each node of a [`super::Body`] to the syntax it
//! was lowered from, kept apart so an edit that moves code changes only the map (Compiler →
//! 10. The front end → Bodies).

use std::collections::BTreeMap;

use laros_base::{Idx, TextRange};
use laros_diagnostics::BodyNode;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr};

use crate::body::lower_expr::field_name_token;
use crate::body::lower_pat::case_segments;
use crate::body::lower_shared::parts_of;

use super::{BlockId, ElementId, ExprId, InnerBodyId, LocalId, PatId, StmtId, StyleId, TypeRefId};

/// Side table mapping every [`Body`](super::Body) arena ID to its CST [`SyntaxNodePtr`], and the
/// pointer of an expression, a pattern, an element or a name the body declares back to its ID
/// (Compiler → 10. The front end → Bodies).
///
/// Kept completely separate from [`Body`](super::Body) so comment/whitespace edits only change
/// `BodySourceMap`, while `Body` backdates cleanly!
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BodySourceMap {
    pub expr_map: BTreeMap<ExprId, SyntaxNodePtr>,
    pub pat_map: BTreeMap<PatId, SyntaxNodePtr>,
    pub stmt_map: BTreeMap<StmtId, SyntaxNodePtr>,
    pub type_map: BTreeMap<TypeRefId, SyntaxNodePtr>,
    pub block_map: BTreeMap<BlockId, SyntaxNodePtr>,
    pub element_map: BTreeMap<ElementId, SyntaxNodePtr>,
    pub local_map: BTreeMap<LocalId, SyntaxNodePtr>,
    pub inner_map: BTreeMap<InnerBodyId, SyntaxNodePtr>,
    pub style_map: BTreeMap<StyleId, SyntaxNodePtr>,
    /// Where an expression stands that's one token of its node and no node of its own, like the
    /// `sql` of `sql"select"`, whose node in [`Self::expr_map`] is the whole tagged string.
    expr_tokens: BTreeMap<ExprId, TextRange>,
    /// Where each part of a type's name stands: `Stripe`, `Checkout` and `Session` in
    /// `Stripe.Checkout.Session`.
    ///
    /// These and [`Self::element_names`] are written down here, since finding a node takes longer the
    /// deeper it stands: with an error at each of many types inside each other, that adds up.
    type_names: BTreeMap<TypeRefId, Vec<TextRange>>,
    /// Where an element's name stands in its opening tag.
    element_names: BTreeMap<ElementId, TextRange>,
    /// Where each attribute's name stands in an element's opening tag, aligned with
    /// `Element::attrs`.
    attr_names: BTreeMap<ElementId, Vec<Option<TextRange>>>,
    /// Where each text between an element's tags stands, by its place among `Element::children`. One that's
    /// all white space isn't here.
    texts: BTreeMap<(ElementId, u32), TextRange>,
    /// [`Self::expr_map`] read backwards; a node several expressions share names the first.
    expr_by_ptr: BTreeMap<SyntaxNodePtr, ExprId>,
    /// [`Self::pat_map`] read backwards.
    pat_by_ptr: BTreeMap<SyntaxNodePtr, PatId>,
    /// [`Self::element_map`] read backwards.
    element_by_ptr: BTreeMap<SyntaxNodePtr, ElementId>,
    /// [`Self::local_map`] read backwards.
    local_by_ptr: BTreeMap<SyntaxNodePtr, LocalId>,
}

impl BodySourceMap {
    /// The expression lowered from the node `ptr` names: the first, if several were.
    #[must_use]
    pub fn expr_for_ptr(&self, ptr: SyntaxNodePtr) -> Option<ExprId> {
        self.expr_by_ptr.get(&ptr).copied()
    }

    /// The pattern lowered from the node `ptr` names. An argument that broke off, as in
    /// `Failed( =>`, is recorded at its case's node, which is the case.
    #[must_use]
    pub fn pat_for_ptr(&self, ptr: SyntaxNodePtr) -> Option<PatId> {
        self.pat_by_ptr.get(&ptr).copied()
    }

    /// The parameter, the variable, the inner function or the other name that the body declares
    /// at the node `ptr` names: its name's own node, or the pattern that is one name alone.
    #[must_use]
    pub fn local_for_ptr(&self, ptr: SyntaxNodePtr) -> Option<LocalId> {
        self.local_by_ptr.get(&ptr).copied()
    }

    /// The element lowered from the node `ptr` names.
    #[must_use]
    pub fn element_for_ptr(&self, ptr: SyntaxNodePtr) -> Option<ElementId> {
        self.element_by_ptr.get(&ptr).copied()
    }

    /// Records that `id` was lowered from `ptr`'s node, both ways.
    pub(in crate::body) fn record_expr(&mut self, id: ExprId, ptr: SyntaxNodePtr) {
        self.expr_map.insert(id, ptr);
        self.expr_by_ptr.entry(ptr).or_insert(id);
    }

    /// Records that `id`, already [recorded](Self::record_expr) at its node, is only the token
    /// there at `range`.
    pub(in crate::body) fn record_expr_token(&mut self, id: ExprId, range: TextRange) {
        self.expr_tokens.insert(id, range);
    }

    /// Records that `id` was lowered from `ptr`'s node, both ways. A pattern is recorded after its
    /// arguments, so of two at one node it's the later.
    pub(in crate::body) fn record_pat(&mut self, id: PatId, ptr: SyntaxNodePtr) {
        self.pat_map.insert(id, ptr);
        self.pat_by_ptr.insert(ptr, id);
    }

    /// Records that `id` is declared at `ptr`'s node, both ways.
    pub(in crate::body) fn record_local(&mut self, id: LocalId, ptr: SyntaxNodePtr) {
        self.local_map.insert(id, ptr);
        self.local_by_ptr.entry(ptr).or_insert(id);
    }

    /// Records that `id` was lowered from `ptr`'s node, both ways, with its name at `name` and
    /// its attributes' names at `attr_names`.
    pub(in crate::body) fn record_element(
        &mut self,
        id: ElementId,
        ptr: SyntaxNodePtr,
        name: Option<TextRange>,
        attr_names: Vec<Option<TextRange>>,
    ) {
        self.element_map.insert(id, ptr);
        self.element_by_ptr.entry(ptr).or_insert(id);
        self.element_names.extend(name.map(|name| (id, name)));
        if attr_names.iter().any(Option::is_some) {
            self.attr_names.insert(id, attr_names);
        }
    }

    /// Records that the child `child` of the element `id` is a text, whose words stand at `range`.
    pub(in crate::body) fn record_text(&mut self, id: ElementId, child: u32, range: TextRange) {
        self.texts.insert((id, child), range);
    }

    /// Records where the `parts` of the name of the type `id` stand, in written order.
    pub(in crate::body) fn record_type_name(&mut self, id: TypeRefId, parts: Vec<TextRange>) {
        self.type_names.insert(id, parts);
    }

    /// The source range of `node` in the tree under `root`, the one this map was lowered
    /// from, or `None` when lowering recorded no node for it. A name that is part of another
    /// node, like a call's argument's, is read from that node there, or was recorded by itself.
    #[must_use]
    pub fn node_range(&self, root: &SyntaxNode, node: BodyNode) -> Option<TextRange> {
        let ptr = match node {
            BodyNode::Expr(raw) => {
                let id = Idx::from_raw(raw);
                if let Some(&token) = self.expr_tokens.get(&id) {
                    return Some(token);
                }
                self.expr_map.get(&id)
            }
            BodyNode::Local(raw) => self.local_map.get(&Idx::from_raw(raw)),
            BodyNode::Type(raw) => self.type_map.get(&Idx::from_raw(raw)),
            BodyNode::TypeSegment { ty, segment } => {
                return nth(self.type_names.get(&Idx::from_raw(ty))?, segment).copied();
            }
            BodyNode::TypePath { ty, last } => {
                let parts = self.type_names.get(&Idx::from_raw(ty))?;
                return Some(parts.first()?.cover(*nth(parts, last)?));
            }
            BodyNode::ExprName { expr, name } => {
                let expr = self.expr_map.get(&Idx::from_raw(expr))?.try_to_node(root)?;
                return expr_name_range(&expr, name);
            }
            BodyNode::HeadField(raw) => {
                let value = self.expr_map.get(&Idx::from_raw(raw))?.try_to_node(root)?;
                let entry = value.ancestors().find_map(ast::HeadEntry::cast)?;
                return Some(entry.name_ref()?.syntax().text_range());
            }
            BodyNode::Pat(raw) => self.pat_map.get(&Idx::from_raw(raw)),
            BodyNode::PatSegment { pat, segment } => {
                let pat = self.pat_map.get(&Idx::from_raw(pat))?.try_to_node(root)?;
                return nth(case_segments(&pat), segment).map(|(_, range)| range);
            }
            BodyNode::PatPath { pat, last } => {
                let pat = self.pat_map.get(&Idx::from_raw(pat))?.try_to_node(root)?;
                let (_, first) = case_segments(&pat).next()?;
                let (_, last) = nth(case_segments(&pat), last)?;
                return Some(first.cover(last));
            }
            BodyNode::TypeParam { function, param } => {
                let function = self.inner_map.get(&Idx::from_raw(function))?;
                return type_param_range(&function.try_to_node(root)?, param);
            }
            BodyNode::Element(raw) => self.element_map.get(&Idx::from_raw(raw)),
            BodyNode::ElementName(raw) => {
                return self.element_names.get(&Idx::from_raw(raw)).copied();
            }
            BodyNode::ElementEndName(raw) => {
                let element = self.element_map.get(&Idx::from_raw(raw))?;
                let element = ast::Element::cast(element.try_to_node(root)?)?;
                return Some(element.end_tag()?.name_token()?.text_range());
            }
            BodyNode::AttrName { element, attr } => {
                return nth(self.attr_names.get(&Idx::from_raw(element))?, attr)
                    .copied()
                    .flatten();
            }
            BodyNode::Text { element, child } => {
                return self.texts.get(&(Idx::from_raw(element), child)).copied();
            }
            BodyNode::Stmt(raw) => self.stmt_map.get(&Idx::from_raw(raw)),
            BodyNode::StmtWord(raw) => {
                let stmt = self.stmt_map.get(&Idx::from_raw(raw))?.try_to_node(root)?;
                return Some(stmt.first_token()?.text_range());
            }
            BodyNode::StmtHead(raw) => {
                let stmt = self.stmt_map.get(&Idx::from_raw(raw))?.try_to_node(root)?;
                let start = stmt.children_with_tokens().find(|part| {
                    !part.kind().is_trivia() && part.kind() != SyntaxKind::ATTRIBUTE
                })?;
                let name = stmt.children().find_map(ast::NameDef::cast)?;
                return Some(start.text_range().cover(name.syntax().text_range()));
            }
        };
        ptr.map(|p| p.text_range())
    }
}

/// The range of the `name`th name the expression `expr` writes: a field expression's one name,
/// the one after its `.` or `?.`, which is its name `1`, a field of a record literal or of braces, or the
/// name of a call's argument. The one of an expression with two sides is the sign between them, and its
/// name `1` is all that's behind the first side. The one of `save()?` is its `?`.
fn expr_name_range(expr: &SyntaxNode, name: u32) -> Option<TextRange> {
    if let Some(field) = ast::FieldExpr::cast(expr.clone()) {
        let mut parts = expr
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token);
        let sign = parts.find(|it| matches!(it.kind(), SyntaxKind::DOT | SyntaxKind::QUESTION_DOT));
        let part = nth([field_name_token(&field), sign], name)??;
        return Some(part.text_range());
    }
    if let Some(both) = ast::BinExpr::cast(expr.clone()) {
        let left = both.lhs()?.syntax().text_range();
        let sign = both.op_token()?.text_range();
        let behind = TextRange::new(left.end(), expr.text_range().end());
        return nth([sign, behind], name);
    }
    if ast::TryExpr::can_cast(expr.kind()) {
        let sign = expr.last_token()?;
        return (name == 0).then(|| sign.text_range());
    }
    if let Some(call) = ast::CallExpr::cast(expr.clone()) {
        let arg: ast::Arg = nth(parts_of(call.arg_list()?.syntax()), name)??;
        return Some(arg.name_ref()?.syntax().text_range());
    }
    // A package's object may have a name in quotes.
    match nth(parts_of(expr), name)?? {
        ast::BraceEntry::RecordField(field) => Some(field.name_ref()?.syntax().text_range()),
        ast::BraceEntry::MapEntry(entry) => Some(entry.key()?.syntax().text_range()),
    }
}

/// The range of the name of the `param`th type parameter of the function `function`.
fn type_param_range(function: &SyntaxNode, param: u32) -> Option<TextRange> {
    let list = function.children().find_map(ast::TypeParamList::cast)?;
    let name = nth(list.type_params(), param)?.name_def()?;
    Some(name.syntax().text_range())
}

/// The `n`th of `parts`, counted from `0`.
fn nth<P>(parts: impl IntoIterator<Item = P>, n: u32) -> Option<P> {
    parts.into_iter().nth(usize::try_from(n).ok()?)
}
