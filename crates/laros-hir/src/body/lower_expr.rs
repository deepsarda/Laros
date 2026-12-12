//! Expression CST-to-HIR lowering (`Expr`, lambdas, match expressions, literals, operators).

use laros_base::Name;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr};

use crate::item_tree::{first_identifier_text, is_type_node};
use crate::literal::{Literal, decode_duration_token, decode_number_token};

use super::model::{
    Block, BlockRole, CallArg, Expr, ExprId, InnerBody, InnerBodyOrigin, Local, LocalOrigin,
    MatchArm, MatchArmBody, Pat, Path, Stmt, TimerKind, TypeRef,
};
use super::ops::{extract_binary_op, extract_unary_op, lower_literal_expr};
use super::{LowerCtx, is_expr_node, is_pat_node, is_stmt_node};

impl LowerCtx {
    pub(super) fn lower_expr(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        laros_base::maybe_grow(|| self.lower_expr_inner(node, role))
    }

    fn lower_expr_inner(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        match node.kind() {
            SyntaxKind::ERROR => self.alloc_expr(Expr::Missing, Some(node)),
            SyntaxKind::PATH_EXPR => {
                let text = first_identifier_text(node);
                self.alloc_expr(Expr::Path(Path::single(Name::from(text))), Some(node))
            }
            SyntaxKind::LITERAL_EXPR => {
                let lit = lower_literal_expr(node);
                self.alloc_expr(Expr::Lit(lit), Some(node))
            }
            SyntaxKind::RATE_EXPR => {
                let tokens: Vec<_> = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .filter(|t| !t.kind().is_trivia())
                    .collect();
                let count = tokens
                    .first()
                    .map(|t| decode_number_token(t.text()))
                    .unwrap_or_else(|| decode_number_token("0"));
                let (per, unit) = tokens
                    .last()
                    .map(|t| decode_duration_token(t.text()))
                    .unwrap_or_else(|| decode_duration_token("1s"));
                self.alloc_expr(Expr::Lit(Literal::Rate { count, per, unit }), Some(node))
            }
            SyntaxKind::STRING_EXPR => self.lower_string_expr(node, None),
            SyntaxKind::TAGGED_STRING_EXPR => {
                let tag_name = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .find(|t| t.kind() == SyntaxKind::TAGGED_STRING_NAME)
                    .map(|t| Name::new(t.text()))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let tag_expr = self.alloc_expr(Expr::Path(Path::single(tag_name)), Some(node));
                if let Some(str_node) = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::STRING_EXPR)
                {
                    self.lower_string_expr(&str_node, Some(tag_expr))
                } else {
                    self.alloc_expr(
                        Expr::Str {
                            parts: Vec::new(),
                            tag: Some(tag_expr),
                        },
                        Some(node),
                    )
                }
            }
            SyntaxKind::PAREN_EXPR => {
                if let Some(inner) = node.children().find(|c| is_expr_node(c.kind())) {
                    self.lower_expr(&inner, role)
                } else {
                    self.alloc_expr(Expr::Missing, Some(node))
                }
            }
            SyntaxKind::CALL_EXPR => {
                let callee = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let type_args = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::TYPE_ARG_LIST)
                    .map(|list| {
                        list.children()
                            .filter(|c| is_type_node(c.kind()))
                            .map(|t| self.lower_type(&t))
                            .collect()
                    })
                    .unwrap_or_default();
                let args = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::ARG_LIST)
                    .map(|list| {
                        list.children()
                            .filter(|c| c.kind() == SyntaxKind::ARG)
                            .map(|a| self.lower_call_arg(&a))
                            .collect()
                    })
                    .unwrap_or_default();
                self.alloc_expr(
                    Expr::Call {
                        callee,
                        type_args,
                        args,
                    },
                    Some(node),
                )
            }
            SyntaxKind::FIELD_EXPR => {
                let base = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let tokens: Vec<_> = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .filter(|t| !t.kind().is_trivia())
                    .collect();
                let optional = tokens.iter().any(|t| t.kind() == SyntaxKind::QUESTION_DOT);
                let name = tokens
                    .last()
                    .filter(|t| !matches!(t.kind(), SyntaxKind::DOT | SyntaxKind::QUESTION_DOT))
                    .map(|t| Name::new(t.text()))
                    .unwrap_or_else(|| Name::new("<missing>"));
                self.alloc_expr(
                    Expr::Field {
                        base,
                        name,
                        optional,
                    },
                    Some(node),
                )
            }
            SyntaxKind::INDEX_EXPR => {
                let exprs: Vec<SyntaxNode> =
                    node.children().filter(|c| is_expr_node(c.kind())).collect();
                let base = exprs
                    .first()
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let index = exprs
                    .get(1)
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                self.alloc_expr(Expr::Index { base, index }, Some(node))
            }
            SyntaxKind::PREFIX_EXPR => {
                let op = extract_unary_op(node);
                let operand = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                self.alloc_expr(Expr::Unary { op, operand }, Some(node))
            }
            SyntaxKind::BIN_EXPR => {
                let exprs: Vec<SyntaxNode> =
                    node.children().filter(|c| is_expr_node(c.kind())).collect();
                let lhs = exprs
                    .first()
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let rhs = exprs
                    .get(1)
                    .map(|e| self.lower_expr(e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let op = extract_binary_op(node);
                self.alloc_expr(Expr::Binary { op, lhs, rhs }, Some(node))
            }
            SyntaxKind::IS_EXPR => {
                let value = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let target = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                self.alloc_expr(Expr::Is { value, target }, Some(node))
            }
            SyntaxKind::TRY_EXPR => {
                let operand = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                self.alloc_expr(Expr::Try(operand), Some(node))
            }
            SyntaxKind::IF_EXPR => {
                // `if (c) then_val else else_val` (expression form; branches can be Expr or Block).
                let children: Vec<SyntaxNode> = node
                    .children()
                    .filter(|c| is_expr_node(c.kind()) || c.kind() == SyntaxKind::BLOCK)
                    .collect();
                let cond = children
                    .first()
                    .map(|n| self.lower_expr_or_block(n, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let then_expr = children
                    .get(1)
                    .map(|n| self.lower_expr_or_block(n, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                let else_expr = children
                    .get(2)
                    .map(|n| self.lower_expr_or_block(n, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                self.alloc_expr(
                    Expr::If {
                        cond,
                        then_expr,
                        else_expr,
                    },
                    Some(node),
                )
            }
            SyntaxKind::MATCH_EXPR => self.lower_match_expr(node, role),
            SyntaxKind::LAMBDA_EXPR => self.lower_lambda_expr(node, InnerBodyOrigin::Lambda),
            SyntaxKind::LIST_EXPR => {
                let items = node
                    .children()
                    .filter(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .collect();
                self.alloc_expr(Expr::List(items), Some(node))
            }
            SyntaxKind::MAP_EXPR => {
                let entries = node
                    .children()
                    .filter(|c| c.kind() == SyntaxKind::MAP_ENTRY)
                    .map(|entry| {
                        let exprs: Vec<SyntaxNode> = entry
                            .children()
                            .filter(|c| is_expr_node(c.kind()))
                            .collect();
                        let k = exprs
                            .first()
                            .map(|e| self.lower_expr(e, BlockRole::Value))
                            .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                        let v = exprs
                            .get(1)
                            .map(|e| self.lower_expr(e, BlockRole::Value))
                            .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                        (k, v)
                    })
                    .collect();
                self.alloc_expr(Expr::Map(entries), Some(node))
            }
            SyntaxKind::EMPTY_BRACES_EXPR => self.alloc_expr(Expr::EmptyBraces, Some(node)),
            SyntaxKind::RECORD_EXPR => {
                let ty = node
                    .children()
                    .find(|c| is_type_node(c.kind()))
                    .map(|t| self.lower_type(&t))
                    .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                let fields = self.lower_record_fields(node);
                self.alloc_expr(Expr::Record { ty, fields }, Some(node))
            }
            SyntaxKind::BRACES_EXPR => {
                let fields = self.lower_record_fields(node);
                self.alloc_expr(Expr::Braces(fields), Some(node))
            }
            SyntaxKind::TIMER_EXPR => {
                let kind_name = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .find(|t| !t.kind().is_trivia())
                    .map(|t| t.text().to_owned())
                    .unwrap_or_default();
                let kind = match kind_name.as_str() {
                    "every" => TimerKind::Every,
                    "everyFrame" => TimerKind::EveryFrame,
                    _ => TimerKind::After,
                };
                let arg = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value));
                let param = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::NAME_DEF)
                    .map(|nd| {
                        let ty = node
                            .children()
                            .find(|c| is_type_node(c.kind()))
                            .map(|t| self.lower_type(&t))
                            .unwrap_or_else(|| self.alloc_type(TypeRef::Missing, None));
                        let local = self.alloc_local(
                            Local {
                                name: Name::from(first_identifier_text(&nd)),
                                origin: LocalOrigin::Param,
                            },
                            Some(&nd),
                        );
                        (local, ty)
                    });
                let block = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, BlockRole::Unused))
                    .unwrap_or_else(|| self.alloc_empty_block(BlockRole::Unused));
                self.alloc_expr(
                    Expr::Timer {
                        kind,
                        arg,
                        param,
                        block,
                    },
                    Some(node),
                )
            }
            SyntaxKind::RAISE_EXPR => {
                let val = node
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value));
                self.alloc_expr(Expr::Raise(val), Some(node))
            }
            SyntaxKind::NOT_FOUND_EXPR => self.alloc_expr(Expr::NotFound, Some(node)),
            SyntaxKind::NOTHING_EXPR => self.alloc_expr(Expr::Nothing, Some(node)),
            SyntaxKind::NULL_EXPR => self.alloc_expr(Expr::Null, Some(node)),
            SyntaxKind::SELF_EXPR => self.alloc_expr(Expr::SelfValue, Some(node)),
            SyntaxKind::BLOCK_EXPR => {
                let blk = node
                    .children()
                    .find(|c| c.kind() == SyntaxKind::BLOCK)
                    .map(|b| self.lower_block(&b, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_empty_block(BlockRole::Value));
                self.alloc_expr(Expr::Block(blk), Some(node))
            }
            SyntaxKind::INSERTION_EXPR => self.lower_insertion_expr(node, false),
            SyntaxKind::ELEMENT => {
                let el = self.lower_element(node);
                self.alloc_expr(Expr::Element(el), Some(node))
            }
            _ => self.alloc_expr(Expr::Missing, Some(node)),
        }
    }

    fn lower_expr_or_block(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        if node.kind() == SyntaxKind::BLOCK {
            let blk = self.lower_block(node, role);
            self.alloc_expr(Expr::Block(blk), Some(node))
        } else {
            self.lower_expr(node, role)
        }
    }

    pub(super) fn lower_insertion_expr(
        &mut self,
        node: &SyntaxNode,
        is_event_handler: bool,
    ) -> ExprId {
        let child_stmts: Vec<SyntaxNode> = node.children().collect();
        // Fast path: single expression inside `@{ expr }` collapses directly to `expr`!
        if child_stmts.len() == 1
            && child_stmts[0].kind() == SyntaxKind::EXPR_STMT
            && let Some(expr_node) = child_stmts[0].children().find(|c| is_expr_node(c.kind()))
        {
            if is_event_handler && expr_node.kind() == SyntaxKind::LAMBDA_EXPR {
                return self.lower_lambda_expr(&expr_node, InnerBodyOrigin::EventHandlerLambda);
            }
            return self.lower_expr(&expr_node, BlockRole::Value);
        }

        // Multi-statement `@{ consts...; value }` lowers to a `BlockRole::Value` block expression.
        let mut stmts = Vec::new();
        for ch in &child_stmts {
            self.lower_stmt_into(ch, BlockRole::Value, &mut stmts);
        }
        let blk = self.blocks.alloc(Block {
            stmts,
            role: BlockRole::Value,
        });
        self.source_map
            .block_map
            .insert(blk, SyntaxNodePtr::new(node));
        self.alloc_expr(Expr::Block(blk), Some(node))
    }

    fn lower_lambda_expr(&mut self, node: &SyntaxNode, origin: InnerBodyOrigin) -> ExprId {
        let mut params = Vec::new();
        if let Some(pl) = node.children().find(|c| c.kind() == SyntaxKind::PARAM_LIST) {
            for p in pl.children().filter(|c| c.kind() == SyntaxKind::PARAM) {
                params.push(self.lower_param(&p));
            }
        }

        let block = if let Some(blk_node) = node.children().find(|c| c.kind() == SyntaxKind::BLOCK)
        {
            self.lower_block(&blk_node, BlockRole::Value)
        } else if let Some(assign_node) = node
            .children()
            .find(|c| c.kind() == SyntaxKind::ASSIGN_STMT)
        {
            let mut stmts = Vec::new();
            self.lower_stmt_into(&assign_node, BlockRole::Unused, &mut stmts);
            let b = self.blocks.alloc(Block {
                stmts,
                role: BlockRole::Unused,
            });
            self.source_map
                .block_map
                .insert(b, SyntaxNodePtr::new(&assign_node));
            b
        } else if let Some(body_expr) = node.children().find(|c| is_expr_node(c.kind())) {
            let e = self.lower_expr(&body_expr, BlockRole::Value);
            let s = self.alloc_stmt(Stmt::Expr(e), Some(&body_expr));
            let b = self.blocks.alloc(Block {
                stmts: vec![s],
                role: BlockRole::Value,
            });
            self.source_map
                .block_map
                .insert(b, SyntaxNodePtr::new(&body_expr));
            b
        } else {
            self.alloc_empty_block(BlockRole::Value)
        };

        let ib = self.inner.alloc(InnerBody {
            name: None,
            local: None,
            origin,
            params,
            return_type: None,
            block,
        });
        self.source_map
            .inner_map
            .insert(ib, SyntaxNodePtr::new(node));
        self.alloc_expr(Expr::Lambda(ib), Some(node))
    }

    pub(super) fn lower_match_expr(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        let value = node
            .children()
            .find(|c| is_expr_node(c.kind()))
            .map(|e| self.lower_expr(&e, BlockRole::Value))
            .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));

        let mut arms = Vec::new();
        for arm_node in node
            .children()
            .filter(|c| c.kind() == SyntaxKind::MATCH_ARM)
        {
            let pat = arm_node
                .children()
                .find(|c| is_pat_node(c.kind()))
                .map(|p| self.lower_pat(&p))
                .unwrap_or_else(|| self.alloc_pat(Pat::Missing, None));

            let body = if let Some(blk) =
                arm_node.children().find(|c| c.kind() == SyntaxKind::BLOCK)
            {
                MatchArmBody::Block(self.lower_block(&blk, role))
            } else if let Some(expr_node) = arm_node.children().find(|c| is_expr_node(c.kind())) {
                MatchArmBody::Expr(self.lower_expr(&expr_node, role))
            } else if let Some(stmt_node) = arm_node.children().find(|c| is_stmt_node(c.kind())) {
                let mut stmts = Vec::new();
                self.lower_stmt_into(&stmt_node, role, &mut stmts);
                let blk = self.blocks.alloc(Block { stmts, role });
                MatchArmBody::Block(blk)
            } else {
                MatchArmBody::Expr(self.alloc_expr(Expr::Missing, None))
            };
            arms.push(MatchArm { pat, body });
        }

        self.alloc_expr(Expr::Match { value, arms, role }, Some(node))
    }

    pub(super) fn lower_call_arg(&mut self, arg_node: &SyntaxNode) -> CallArg {
        let name = arg_node
            .children()
            .find(|c| c.kind() == SyntaxKind::NAME_REF)
            .map(|n| Name::from(first_identifier_text(&n)));
        let value = arg_node
            .children()
            .find(|c| is_expr_node(c.kind()))
            .map(|e| self.lower_expr(&e, BlockRole::Value))
            .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
        CallArg { name, value }
    }

    fn lower_record_fields(&mut self, node: &SyntaxNode) -> Vec<(Name, ExprId)> {
        node.children()
            .filter(|c| c.kind() == SyntaxKind::RECORD_FIELD)
            .map(|rf| {
                let name = rf
                    .children()
                    .find(|c| c.kind() == SyntaxKind::NAME_REF)
                    .map(|n| Name::from(first_identifier_text(&n)))
                    .unwrap_or_else(|| Name::new("<missing>"));
                let value = rf
                    .children()
                    .find(|c| is_expr_node(c.kind()))
                    .map(|e| self.lower_expr(&e, BlockRole::Value))
                    .unwrap_or_else(|| self.alloc_expr(Expr::Missing, None));
                (name, value)
            })
            .collect()
    }
}
