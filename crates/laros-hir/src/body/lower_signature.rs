//! Lowering of signature code (attribute arguments, parameter/field defaults) and type references.

use laros_base::Name;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::item_tree::{ItemKind, first_identifier_text, is_type_node};

use super::model::{
    Block, BlockRole, Body, BodySourceMap, CallArg, Local, LocalId, LocalOrigin, Path, Stmt,
    TypeRef, TypeRefId,
};
use super::{LowerCtx, is_expr_node};

/// Lowers code standing outside a declaration's block into a position-free signature [`Body`]
/// (`docs/design.md:28908-28920`): attribute arguments, parameter/prop defaults, and record/collection
/// field defaults + field check arguments.
#[must_use]
pub fn lower_signature_body(kind: ItemKind, decl_node: &SyntaxNode) -> (Body, BodySourceMap) {
    let mut ctx = LowerCtx::new();
    let mut stmts = Vec::new();

    // Register type parameters so attribute args / defaults can mention `<T>`.
    if let Some(tp_list) = decl_node
        .children()
        .find(|c| c.kind() == SyntaxKind::TYPE_PARAM_LIST)
    {
        for tp in tp_list
            .children()
            .filter(|c| c.kind() == SyntaxKind::TYPE_PARAM)
        {
            let name = first_identifier_text(&tp);
            if !name.is_empty() {
                ctx.type_params.push(Name::from(name));
            }
        }
    }

    // Register parameters as locals so attribute args (`@reads(Todos(owner: owner))`) and
    // parameter defaults can resolve to them.
    if let Some(param_list) = decl_node
        .children()
        .find(|c| c.kind() == SyntaxKind::PARAM_LIST)
    {
        for p in param_list
            .children()
            .filter(|c| c.kind() == SyntaxKind::PARAM)
        {
            let (local_id, ty_id) = ctx.lower_param(&p);
            ctx.params.push((local_id, ty_id));
            if let Some(default_expr_node) = p.children().find(|c| is_expr_node(c.kind())) {
                let expr_id = ctx.lower_expr(&default_expr_node, BlockRole::Value);
                ctx.signature_entries
                    .param_defaults
                    .push((local_id, expr_id));
                let s = ctx.alloc_stmt(Stmt::Expr(expr_id), Some(&default_expr_node));
                stmts.push(s);
            }
        }
    }

    // Declaration-level attributes (`@reads(...)`, `@maxAge(...)`, etc.).
    for attr in decl_node
        .children()
        .filter(|c| c.kind() == SyntaxKind::ATTRIBUTE)
    {
        let attr_name = attr
            .children()
            .find(|c| c.kind() == SyntaxKind::NAME_REF)
            .map(|n| Name::from(first_identifier_text(&n)))
            .unwrap_or_else(|| Name::new("<missing>"));
        let args = ctx.lower_attr_arg_list(&attr);
        if !args.is_empty() {
            for a in &args {
                let s = ctx.alloc_stmt(Stmt::Expr(a.value), None);
                stmts.push(s);
            }
            ctx.signature_entries.attr_args.push((attr_name, args));
        }
    }

    // Record / Collection field defaults and field check attribute arguments.
    if matches!(kind, ItemKind::Record | ItemKind::Collection) {
        for field in decl_node
            .children()
            .filter(|c| c.kind() == SyntaxKind::FIELD_DECL)
        {
            let field_name = field
                .children()
                .find(|c| c.kind() == SyntaxKind::NAME_DEF)
                .map(|n| Name::from(first_identifier_text(&n)))
                .unwrap_or_else(|| Name::new("<missing>"));
            let ty = field
                .children()
                .find(|c| is_type_node(c.kind()))
                .map(|t| ctx.lower_type(&t))
                .unwrap_or_else(|| ctx.alloc_type(TypeRef::Missing, None));
            let local_id = ctx.alloc_local(
                Local {
                    name: field_name.clone(),
                    origin: LocalOrigin::Param,
                },
                field
                    .children()
                    .find(|c| c.kind() == SyntaxKind::NAME_DEF)
                    .as_ref(),
            );
            ctx.params.push((local_id, ty));

            for attr in field
                .children()
                .filter(|c| c.kind() == SyntaxKind::ATTRIBUTE)
            {
                let attr_name = attr
                    .children()
                    .find(|c| c.kind() == SyntaxKind::NAME_REF)
                    .map(|n| Name::from(first_identifier_text(&n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let args = ctx.lower_attr_arg_list(&attr);
                if !args.is_empty() {
                    for a in &args {
                        let s = ctx.alloc_stmt(Stmt::Expr(a.value), None);
                        stmts.push(s);
                    }
                    ctx.signature_entries.field_attr_args.push((
                        field_name.clone(),
                        attr_name,
                        args,
                    ));
                }
            }

            if let Some(def_node) = field.children().find(|c| is_expr_node(c.kind())) {
                let expr_id = ctx.lower_expr(&def_node, BlockRole::Value);
                ctx.signature_entries
                    .field_defaults
                    .push((local_id, expr_id));
                let s = ctx.alloc_stmt(Stmt::Expr(expr_id), Some(&def_node));
                stmts.push(s);
            }
        }
    }

    let root = ctx.blocks.alloc(Block {
        stmts,
        role: BlockRole::Value,
    });
    ctx.finish(root)
}

impl LowerCtx {
    pub(super) fn lower_attr_arg_list(&mut self, attr_node: &SyntaxNode) -> Vec<CallArg> {
        let Some(arg_list) = attr_node
            .children()
            .find(|c| c.kind() == SyntaxKind::ATTR_ARG_LIST)
        else {
            return Vec::new();
        };
        arg_list
            .children()
            .filter(|c| c.kind() == SyntaxKind::ARG)
            .map(|a| self.lower_call_arg(&a))
            .collect()
    }

    pub(super) fn lower_param(&mut self, param_node: &SyntaxNode) -> (LocalId, TypeRefId) {
        let name_node = param_node
            .children()
            .find(|c| c.kind() == SyntaxKind::NAME_DEF);
        let name = name_node
            .as_ref()
            .map(|n| Name::from(first_identifier_text(n)))
            .unwrap_or_else(|| Name::new("<missing>"));

        let base_ty = param_node
            .children()
            .find(|c| is_type_node(c.kind()))
            .map(|t| self.lower_type(&t))
            .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));

        // Function parameter signature shorthand: `void mark(boolean done)` has a child `PARAM_LIST`.
        let ty = if let Some(fn_params) = param_node
            .children()
            .find(|c| c.kind() == SyntaxKind::PARAM_LIST)
        {
            let param_tys: Vec<TypeRefId> = fn_params
                .children()
                .filter(|c| c.kind() == SyntaxKind::PARAM)
                .map(|p| {
                    p.children()
                        .find(|c| is_type_node(c.kind()))
                        .map(|t| self.lower_type(&t))
                        .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None))
                })
                .collect();
            self.alloc_type(
                TypeRef::Function {
                    params: param_tys,
                    ret: base_ty,
                },
                Some(param_node),
            )
        } else {
            base_ty
        };

        let local = self.alloc_local(
            Local {
                name,
                origin: LocalOrigin::Param,
            },
            name_node.as_ref(),
        );
        (local, ty)
    }

    pub(super) fn lower_type(&mut self, node: &SyntaxNode) -> TypeRefId {
        laros_base::maybe_grow(|| self.lower_type_inner(node))
    }

    fn lower_type_inner(&mut self, node: &SyntaxNode) -> TypeRefId {
        match node.kind() {
            SyntaxKind::NAME_TYPE => {
                let mut segments = Vec::new();
                for tok in node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                {
                    if !tok.kind().is_trivia() && tok.kind() != SyntaxKind::DOT {
                        segments.push(Name::new(tok.text()));
                    }
                }
                let args = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::TYPE_ARG_LIST)
                    .map(|list| {
                        list.children()
                            .filter(|c| is_type_node(c.kind()))
                            .map(|t| self.lower_type(&t))
                            .collect()
                    })
                    .unwrap_or_default();
                self.alloc_type(
                    TypeRef::Named {
                        path: Path { segments },
                        args,
                    },
                    Some(node),
                )
            }
            SyntaxKind::NULLABLE_TYPE => {
                let inner = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                self.alloc_type(TypeRef::Nullable(inner), Some(node))
            }
            SyntaxKind::FUNCTION_TYPE => {
                let mut all_tys: Vec<TypeRefId> = node
                    .children()
                    .filter(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .collect();
                let ret = all_tys
                    .pop()
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                self.alloc_type(
                    TypeRef::Function {
                        params: all_tys,
                        ret,
                    },
                    Some(node),
                )
            }
            SyntaxKind::PAREN_TYPE => {
                if let Some(inner) = node.children().find(|c| is_type_node(c.kind())) {
                    self.lower_type(&inner)
                } else {
                    self.alloc_type(TypeRef::Missing, Some(node))
                }
            }
            _ => self.alloc_type(TypeRef::Missing, Some(node)),
        }
    }
}
