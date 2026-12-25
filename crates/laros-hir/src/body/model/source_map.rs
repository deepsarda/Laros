//! A body's source map: the side table from each node of a [`super::Body`] to the syntax it
//! was lowered from, kept apart so an edit that moves code changes only the map (Compiler →
//! 10. The front end → Bodies).

use std::collections::BTreeMap;

use laros_base::{Idx, TextRange};
use laros_diagnostics::BodyNode;
use laros_syntax::ast::{self, AstNode, NameType};
use laros_syntax::{SyntaxKind, SyntaxNode, SyntaxNodePtr};

use crate::body::lower_expr::field_name_token;
use crate::body::lower_pat::case_segments;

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

    /// Records that `id` was lowered from `ptr`'s node, both ways.
    pub(in crate::body) fn record_element(&mut self, id: ElementId, ptr: SyntaxNodePtr) {
        self.element_map.insert(id, ptr);
        self.element_by_ptr.entry(ptr).or_insert(id);
    }

    /// The source range of `node` in the tree under `root`, the one this map was lowered
    /// from, or `None` when lowering recorded no node for it. A name that is part of another
    /// node, like a part of a dotted type, is read from that node there.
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
                let ty = self.type_map.get(&Idx::from_raw(ty))?.try_to_node(root)?;
                return type_segment_range(&ty, segment);
            }
            BodyNode::TypePath { ty, last } => {
                let ty = self.type_map.get(&Idx::from_raw(ty))?.try_to_node(root)?;
                return Some(type_segment_range(&ty, 0)?.cover(type_segment_range(&ty, last)?));
            }
            BodyNode::ExprName { expr, name } => {
                let expr = self.expr_map.get(&Idx::from_raw(expr))?.try_to_node(root)?;
                return expr_name_range(&expr, name);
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
            BodyNode::Stmt(raw) => self.stmt_map.get(&Idx::from_raw(raw)),
            BodyNode::StmtWord(raw) => {
                let stmt = self.stmt_map.get(&Idx::from_raw(raw))?.try_to_node(root)?;
                return Some(stmt.first_token()?.text_range());
            }
        };
        ptr.map(|p| p.text_range())
    }

    /// Where each lambda that the call `call` is given has what stands before its body, in the tree
    /// under `root`, the one this map was lowered from.
    #[must_use]
    pub fn lambda_heads(&self, root: &SyntaxNode, call: ExprId) -> Vec<TextRange> {
        let node = self
            .expr_map
            .get(&call)
            .and_then(|ptr| ptr.try_to_node(root));
        let args = node
            .and_then(ast::CallExpr::cast)
            .and_then(|call| call.arg_list());
        args.iter()
            .flat_map(ast::ArgList::args)
            .filter_map(|arg| head_of_lambda(&arg))
            .collect()
    }
}

/// What stands before the body of the lambda that is `arg`: its parameters, and an `async` before
/// them. JavaScript's `function (x) { … }` is one error node, whose one error is about its form, so
/// that's all of it.
fn head_of_lambda(arg: &ast::Arg) -> Option<TextRange> {
    let start = arg.syntax().text_range().start();
    let value = arg.syntax().children().last()?;
    if value.kind() == SyntaxKind::ERROR {
        let is_function = value.first_token()?.kind() == SyntaxKind::KW_FUNCTION;
        return is_function.then(|| value.text_range());
    }
    let body = ast::LambdaExpr::cast(value)?.syntax().children().last()?;
    (body.kind() != SyntaxKind::PARAM_LIST)
        .then(|| TextRange::new(start, body.text_range().start()))
}

/// The range of the `segment`th part of the named type `ty`, read from the same
/// [`NameType::segments`] its path is lowered from.
fn type_segment_range(ty: &SyntaxNode, segment: u32) -> Option<TextRange> {
    let segments = NameType::cast(ty.clone())?.segments();
    nth(segments, segment).map(|token| token.text_range())
}

/// The range of the `name`th name the expression `expr` writes: a field expression's one name,
/// the one after its `.`, a field of a record literal, or the name of a call's argument.
fn expr_name_range(expr: &SyntaxNode, name: u32) -> Option<TextRange> {
    if let Some(field) = ast::FieldExpr::cast(expr.clone()) {
        let only = field_name_token(&field).filter(|_| name == 0)?;
        return Some(only.text_range());
    }
    if let Some(call) = ast::CallExpr::cast(expr.clone()) {
        let arg = nth(call.arg_list()?.args(), name)?;
        return Some(arg.name_ref()?.syntax().text_range());
    }
    let fields = expr.children().filter_map(ast::RecordField::cast);
    let name = nth(fields, name)?.name_ref()?;
    Some(name.syntax().text_range())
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
