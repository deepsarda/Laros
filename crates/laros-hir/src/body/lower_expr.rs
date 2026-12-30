//! Expression CST-to-HIR lowering (`Expr`, `if` and `match` values, literals, operators).
//! Lambdas are in `lower_fn`.

use laros_base::Name;
use laros_diagnostics::{BodyNode, Message, messages::S094};
use laros_syntax::lexer::Unit;
use laros_syntax::{
    SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken,
    ast::{self, AstNode},
};

use crate::item_tree::{has_token, is_extra_comma};
use crate::literal::{Literal, decode_number_token};

use super::LowerCtx;
use super::lower_shared::{name_of, parts_of, types_by_place};
use super::model::{
    Block, BlockRole, BodyDiagnostic, ElseBranch, Expr, ExprId, LocalOrigin, MapKey, MatchArm,
    MatchArmBody, Pat, Path, Stmt, StmtId, TimerKind, TypeRefId, UnaryOp,
};
use super::ops::{binary_op, lower_literal, unary_op};

impl LowerCtx {
    pub(super) fn lower_expr(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        laros_base::maybe_grow(|| self.lower_expr_inner(node, role))
    }

    fn lower_expr_inner(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        let Some(expr) = ast::Expr::cast(node.clone()) else {
            return self.alloc_expr(Expr::Missing, Some(node));
        };
        let lowered = match &expr {
            ast::Expr::PathExpr(_) => Expr::Path(Path::single(name_of(Some(node)))),
            ast::Expr::LiteralExpr(literal) => literal.literal().map_or(Expr::Missing, |token| {
                Expr::Lit(lower_literal(&token, false))
            }),
            ast::Expr::RateExpr(rate) => lower_rate(rate),
            ast::Expr::StringExpr(_) => return self.lower_string_expr(node, None),
            ast::Expr::TaggedStringExpr(tagged) => {
                let name = node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .find(|t| t.kind() == SyntaxKind::TAGGED_STRING_NAME);
                let tag_name = name
                    .as_ref()
                    .map_or_else(Name::missing, |t| Name::new(t.text()));
                let tag = self.alloc_expr(Expr::Path(Path::single(tag_name)), Some(node));
                if let Some(name) = name {
                    self.source_map.record_expr_token(tag, name.text_range());
                }
                // A name and a one-line string that broke off at its line is almost always a
                // hole missing its `}` (`b">Hi</p>` in `"a @{b">Hi</p>`): it's the name
                // alone, so the parser's one error isn't followed by a tag's
                // (Compiler → 10. The front end → The lexers → How one mode is built).
                if tagged
                    .string_expr()
                    .is_some_and(|s| broke_off_at_line(s.syntax()))
                {
                    return tag;
                }
                match tagged.string_expr() {
                    Some(string) => return self.lower_string_expr(string.syntax(), Some(tag)),
                    None => Expr::Str {
                        parts: Vec::new(),
                        tag: Some(tag),
                    },
                }
            }
            ast::Expr::ParenExpr(paren) => match paren.expr() {
                Some(inner) => return self.lower_expr(inner.syntax(), role),
                None => Expr::Missing,
            },
            ast::Expr::CallExpr(call) => {
                let callee = self.lower_chain_start(call.callee());
                let type_args = self.lower_type_args(call.type_arg_list());
                let args = call
                    .arg_list()
                    .map(|list| self.lower_call_args(list.syntax()))
                    .unwrap_or_default();
                Expr::Call {
                    callee,
                    type_args,
                    args,
                }
            }
            ast::Expr::FieldExpr(field) => {
                let base = self.lower_chain_start(field.base());
                let name = field_name_token(field)
                    .map_or_else(Name::missing, |token| Name::new(token.text()));
                Expr::Field {
                    base,
                    name,
                    optional: is_optional(field),
                }
            }
            ast::Expr::IndexExpr(index) => {
                let base = self.lower_chain_start(index.base());
                let index = self.lower_child_expr(index.index(), BlockRole::Value);
                Expr::Index { base, index }
            }
            ast::Expr::PrefixExpr(prefix) => {
                let op = unary_op(prefix.op());
                let operand = self.lower_child_expr(prefix.operand(), BlockRole::Value);
                Expr::Unary { op, operand }
            }
            ast::Expr::BinExpr(bin) => {
                let lhs = self.lower_child_expr(bin.lhs(), BlockRole::Value);
                let rhs = self.lower_tested(bin.rhs(), node);
                let op = binary_op(bin.op());
                Expr::Binary { op, lhs, rhs }
            }
            ast::Expr::IsExpr(is) => {
                let value = self.lower_child_expr(is.value(), BlockRole::Value);
                let target = self.lower_child_type(is.ty());
                let test = Expr::Is { value, target };
                if is.is_negated() {
                    // `x is not Admin` is `!(x is Admin)`, whose two values both stand here.
                    let operand = self.alloc_expr(test, Some(node));
                    let op = UnaryOp::Not;
                    Expr::Unary { op, operand }
                } else {
                    test
                }
            }
            ast::Expr::TryExpr(try_expr) => Expr::Try(self.lower_chain_start(try_expr.operand())),
            ast::Expr::IfExpr(if_expr) => self.lower_if_expr(if_expr, role),
            ast::Expr::MatchExpr(_) => return self.lower_match_expr(node, role),
            ast::Expr::LambdaExpr(lambda) => {
                return self.lower_lambda_expr(lambda);
            }
            ast::Expr::ListExpr(_) => Expr::List(
                parts_of(node)
                    .map(|item| self.lower_child_expr(item, BlockRole::Value))
                    .collect(),
            ),
            ast::Expr::MapExpr(_) => Expr::Map(
                parts_of(node)
                    .map(|entry| {
                        let field = match entry {
                            Some(ast::BraceEntry::MapEntry(entry)) => {
                                let key = self.lower_child_expr(entry.key(), BlockRole::Value);
                                let value = self.lower_child_expr(entry.value(), BlockRole::Value);
                                return (MapKey::Value(key), value);
                            }
                            Some(ast::BraceEntry::RecordField(field)) => Some(field),
                            None => None,
                        };
                        let (name, value) = self.lower_record_field(field);
                        (MapKey::Name(name), value)
                    })
                    .collect(),
            ),
            ast::Expr::EmptyBracesExpr(_) => Expr::EmptyBraces,
            ast::Expr::RecordExpr(record) => {
                let ty = self.lower_child_type(record.ty());
                let fields = parts_of(node)
                    .map(|field| self.lower_record_field(field))
                    .collect();
                Expr::Record { ty, fields }
            }
            ast::Expr::TimerExpr(timer) => self.lower_timer(timer),
            ast::Expr::RaiseExpr(raise) => Expr::Raise(
                raise
                    .expr()
                    .map(|e| self.lower_expr(e.syntax(), BlockRole::Value)),
            ),
            ast::Expr::NotFoundExpr(_) => Expr::NotFound,
            ast::Expr::NothingExpr(_) => Expr::Nothing,
            ast::Expr::NullExpr(_) => Expr::Null,
            ast::Expr::SelfExpr(_) => Expr::SelfValue,
            ast::Expr::InsertionExpr(_) => return self.lower_insertion_expr(node),
            ast::Expr::Element(_) => Expr::Element(self.lower_element(node)),
        };
        self.alloc_expr(lowered, Some(node))
    }

    /// `base`, which a member, a call, an index or a postfix `?` follows. Parentheses around it
    /// that end a chain with a `?.` or a `?` in it are kept, as [`Expr::ChainEnd`].
    fn lower_chain_start(&mut self, base: Option<ast::Expr>) -> ExprId {
        let lowered = self.lower_child_expr(base.clone(), BlockRole::Value);
        if let Some(ast::Expr::ParenExpr(parens)) = base
            && has_question(&parens)
        {
            self.alloc_expr(Expr::ChainEnd(lowered), Some(parens.syntax()))
        } else {
            lowered
        }
    }

    /// `if (c) a else b` as a value: each branch is a block or a value. A branch gives the
    /// `if`'s own value, so it has the role `role` of the `if`'s place: whether the value of
    /// `() => if (a) { … } else { … }` is used is for the lambda's type to say (Compiler →
    /// 10. The front end → Bodies).
    fn lower_if_expr(&mut self, if_expr: &ast::IfExpr, role: BlockRole) -> Expr {
        let cond = self.lower_condition(if_expr.condition());
        let then_expr = match (if_expr.then_block(), if_expr.then_value()) {
            (Some(block), _) => self.lower_block_expr(&block, role),
            (None, value) => self.lower_child_expr(value, role),
        };
        let else_branch = if_expr.else_branch();
        let else_expr = match (
            else_branch.as_ref().and_then(ast::ElseBranch::block),
            else_branch.as_ref().and_then(ast::ElseBranch::expr),
        ) {
            (Some(block), _) => self.lower_block_expr(&block, role),
            (None, value) => self.lower_child_expr(value, role),
        };
        Expr::If {
            cond,
            then_expr,
            else_expr,
        }
    }

    fn lower_block_expr(&mut self, block: &ast::Block, role: BlockRole) -> ExprId {
        let blk = self.lower_block(block.syntax(), role);
        self.alloc_expr(Expr::Block(blk), Some(block.syntax()))
    }

    fn lower_timer(&mut self, timer: &ast::TimerExpr) -> Expr {
        // The parser builds a timer only at its word, so `None` never comes.
        let kind = match timer.kind() {
            Some(ast::TimerKind::After) | None => TimerKind::After,
            Some(ast::TimerKind::Every) => TimerKind::Every,
            Some(ast::TimerKind::EveryFrame) => TimerKind::EveryFrame,
        };
        let arg = timer
            .expr()
            .map(|e| self.lower_expr(e.syntax(), BlockRole::Value));
        // `everyFrame (Duration step)`; `after` and `every` take a value instead.
        let param = match (timer.ty(), timer.name_def()) {
            (None, None) => None,
            (ty, name) => {
                let (ty, local) = self.lower_typed_local(ty, name, LocalOrigin::Param);
                Some((local, ty))
            }
        };
        let block = self.lower_child_block(timer.block(), BlockRole::Unused);
        Expr::Timer {
            kind,
            arg,
            param,
            block,
        }
    }

    pub(super) fn lower_type_args(&mut self, list: Option<ast::TypeArgList>) -> Vec<TypeRefId> {
        list.into_iter()
            .flat_map(|list| types_by_place(list.syntax()))
            .map(|ty| self.lower_type(&ty))
            .collect()
    }

    pub(super) fn lower_insertion_expr(&mut self, node: &SyntaxNode) -> ExprId {
        let child_stmts: Vec<SyntaxNode> = node.children().collect();
        // One value alone, `@{ expr }`, is that value.
        if let [only] = child_stmts.as_slice()
            && let Some(ast::Stmt::ExprStmt(expr_stmt)) = ast::Stmt::cast(only.clone())
            && let Some(expr) = expr_stmt.expr()
        {
            return self.lower_expr(expr.syntax(), BlockRole::Value);
        }

        // `@{ consts…; value }` is a value block.
        let stmts = self.lower_stmts(&child_stmts, BlockRole::Value);
        let blk = self.body.blocks.alloc(Block {
            stmts,
            role: BlockRole::Value,
        });
        self.source_map
            .block_map
            .insert(blk, SyntaxNodePtr::new(node));
        self.alloc_expr(Expr::Block(blk), Some(node))
    }

    /// A `match` value or an `@match`: the value, then each arm's pattern and body.
    pub(super) fn lower_match_expr(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        let (scrutinee, arms) = if let Some(m) = ast::MatchExpr::cast(node.clone()) {
            (m.scrutinee(), m.match_arms().collect::<Vec<_>>())
        } else if let Some(m) = ast::MarkupMatch::cast(node.clone()) {
            (m.scrutinee(), m.match_arms().collect())
        } else {
            (None, Vec::new())
        };
        let value = self.lower_child_expr(scrutinee, BlockRole::Value);
        let has_lost_arms = has_lost_arms(node, &arms);
        let mut arms: Vec<MatchArm> = arms
            .iter()
            .map(|arm| self.lower_match_arm(arm, role))
            .collect();
        if has_lost_arms {
            arms.push(MatchArm {
                pat: self.alloc_pat(Pat::Missing, None),
                body: MatchArmBody::Expr(self.alloc_expr(Expr::Missing, None)),
            });
        }
        self.alloc_expr(Expr::Match { value, arms, role }, Some(node))
    }

    fn lower_match_arm(&mut self, arm: &ast::MatchArm, role: BlockRole) -> MatchArm {
        let pat = match arm.pat() {
            Some(pat) => self.lower_pat(pat.syntax()),
            None => self.alloc_pat(Pat::Missing, None),
        };
        let body = if let Some(block) = arm.block() {
            MatchArmBody::Block(self.lower_block(block.syntax(), role))
        } else if let Some(expr) = arm.expr() {
            MatchArmBody::Expr(self.lower_expr(expr.syntax(), role))
        } else if let Some(stmt) = arm.stmt() {
            // `=> for (…) { … }` and `=> if (…) { … }`: a block of that one statement.
            let mut stmts = Vec::new();
            self.lower_stmt_into(stmt.syntax(), role, &mut stmts);
            MatchArmBody::Block(self.body.blocks.alloc(Block { stmts, role }))
        } else {
            MatchArmBody::Expr(self.alloc_expr(Expr::Missing, None))
        };
        // Every arm of a `match` used as a value gives a value; one of a `match` that shows
        // markup, or whose value nothing uses, needn't (Language specification → Patterns →
        // Arms, rule 3). Whether a lambda's value is used is its type's to say, so a `match` in
        // a `Lambda` place is type checking's.
        if role == BlockRole::Value
            && let Some((message, stmt)) = self.arm_with_no_value(arm, &body)
        {
            self.body.diagnostics.push(BodyDiagnostic {
                message,
                node: BodyNode::StmtWord(stmt.into_raw()),
            });
        }
        MatchArm { pat, body }
    }

    /// The error of an arm that is a statement and so gives no value, with that statement: a
    /// `for`, or an `if` with no `else`. The parser reads an `if` as a value only when it has its
    /// `else`, so one that lacks it is a statement. The error is at the last `if` of its chain of
    /// `else if`s, the one the `else` would follow. It's at the word alone, since what's in the
    /// statement's block may have errors of its own. `None` for any other arm, and for a chain that
    /// ends in an `else` or in an `if` that [`ast::IfStmt::lacks_else`] says isn't missing one.
    fn arm_with_no_value(
        &self,
        arm: &ast::MatchArm,
        body: &MatchArmBody,
    ) -> Option<(Message, StmtId)> {
        let MatchArmBody::Block(block) = *body else {
            return None;
        };
        let mut stmt = *self.body.blocks[block].stmts.first()?;
        let written = arm.stmt()?;
        if let ast::Stmt::ForStmt(_) = written {
            return Some((S094::Loop {}.into(), stmt));
        }
        let ast::Stmt::IfStmt(mut if_stmt) = written else {
            return None;
        };
        while let Some(next) = if_stmt.else_if() {
            let Stmt::If {
                else_branch: Some(ElseBranch::ElseIf(next_stmt)),
                ..
            } = self.body.stmts[stmt]
            else {
                return None;
            };
            (if_stmt, stmt) = (next, next_stmt);
        }
        if_stmt.lacks_else().then(|| (S094::If {}.into(), stmt))
    }

    /// The name and the value of `field`, both missing where it was lost to an error.
    fn lower_record_field(&mut self, field: Option<ast::RecordField>) -> (Name, ExprId) {
        let (name, value) = field.map_or((None, None), |it| (it.name_ref(), it.expr()));
        let name = name_of(name.as_ref().map(AstNode::syntax));
        (name, self.lower_child_expr(value, BlockRole::Value))
    }
}

/// The name a field expression writes after its `.` or `?.`, or `None` where it broke off.
pub(super) fn field_name_token(field: &ast::FieldExpr) -> Option<SyntaxToken> {
    field
        .syntax()
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
        .last()
        .filter(|token| !matches!(token.kind(), SyntaxKind::DOT | SyntaxKind::QUESTION_DOT))
}

/// `5 per 1m`: the count and the period. The parser builds a rate only from both.
fn lower_rate(rate: &ast::RateExpr) -> Expr {
    let count = rate
        .count()
        .and_then(|token| token.digits().map(decode_number_token));
    let period = rate.period().and_then(|token| {
        let ast::LiteralKind::Number(Some(Unit::Duration(unit))) = token.kind() else {
            return None;
        };
        Some((decode_number_token(token.digits()?), unit))
    });
    if let (Some(count), Some((per, unit))) = (count, period) {
        Expr::Lit(Literal::Rate { count, per, unit })
    } else {
        Expr::Missing
    }
}

/// Whether a one-line string's text ran to the end of its line with no closing `"`.
fn broke_off_at_line(string: &SyntaxNode) -> bool {
    let mut tokens = string
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token);
    tokens
        .next()
        .is_some_and(|open| open.kind() == SyntaxKind::STRING_OPEN)
        && !tokens.any(|t| t.kind() == SyntaxKind::STRING_CLOSE)
}

/// Whether the chain in the parentheses `parens` has a `?.` or a `?` of its own. One in parentheses
/// further inside ended there.
fn has_question(parens: &ast::ParenExpr) -> bool {
    let mut link = parens.expr();
    while let Some(ast::Expr::ParenExpr(inner)) = link {
        link = inner.expr();
    }
    loop {
        link = match link {
            Some(ast::Expr::TryExpr(_)) => return true,
            Some(ast::Expr::FieldExpr(field)) if is_optional(&field) => return true,
            Some(ast::Expr::FieldExpr(field)) => field.base(),
            Some(ast::Expr::CallExpr(call)) => call.callee(),
            Some(ast::Expr::IndexExpr(index)) => index.base(),
            _ => return false,
        };
    }
}

/// Whether `field` is read with `?.`.
fn is_optional(field: &ast::FieldExpr) -> bool {
    field
        .syntax()
        .children_with_tokens()
        .any(|element| element.kind() == SyntaxKind::QUESTION_DOT)
}

/// Whether an error may have taken arms out of the `match` at `node`: it has no `}`, something in it is no
/// arm, or an arm without a `=>` broke off, like `Pro -> "b"`, with those behind it.
fn has_lost_arms(node: &SyntaxNode, arms: &[ast::MatchArm]) -> bool {
    let is_no_arm = |part: SyntaxNode| part.kind() == SyntaxKind::ERROR && !is_extra_comma(&part);
    !has_token(node, SyntaxKind::R_BRACE)
        || node.children().any(is_no_arm)
        || arms
            .iter()
            .any(|arm| !has_token(arm.syntax(), SyntaxKind::FAT_ARROW))
}
