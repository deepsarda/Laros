//! Expression CST-to-HIR lowering (`Expr`, `if` and `match` values, literals, operators).
//! Lambdas are in `lower_fn`.

use laros_base::Name;
use laros_diagnostics::{BodyNode, Code};
use laros_syntax::lexer::Unit;
use laros_syntax::{
    SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr, SyntaxToken,
    ast::{self, AstNode},
};

use crate::item_tree::refused_names;
use crate::literal::{Literal, decode_number_token};
use crate::std_lib::{InLaros, WrittenAs, name_from_elsewhere};

use super::lower_shared::{name_of, types_by_place};
use super::model::{
    Block, BlockRole, BodyDiagnostic, ElseBranch, Expr, ExprId, InnerBodyOrigin, LocalOrigin,
    MatchArm, MatchArmBody, Pat, Path, Stmt, StmtId, TimerKind, TypeRefId, UnaryOp,
};
use super::ops::{binary_op, lower_literal, unary_op};
use super::{LowerCtx, is_expr_node};

impl LowerCtx {
    pub(super) fn lower_expr(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        laros_base::maybe_grow(|| self.lower_expr_inner(node, role))
    }

    fn lower_expr_inner(&mut self, node: &SyntaxNode, role: BlockRole) -> ExprId {
        let Some(expr) = ast::Expr::cast(node.clone()) else {
            return self.alloc_expr(Expr::Missing, Some(node));
        };
        let lowered = match &expr {
            ast::Expr::PathExpr(_) => {
                let name = name_of(Some(node));
                let corrected = is_corrected(&name, node);
                let path = self.alloc_expr(Expr::Path(Path::single(name)), Some(node));
                if corrected {
                    self.corrected_values.insert(path);
                }
                return path;
            }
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
                    .map(|list| list.args().map(|a| self.lower_call_arg(&a)).collect())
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
                if let Some(names) = declared_before_op(node) {
                    let value = self.lower_child_expr(bin.lhs(), BlockRole::Value);
                    return self.alloc_expr(Expr::Refused { names, value }, Some(node));
                }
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
                return self.lower_lambda_expr(lambda, InnerBodyOrigin::Lambda);
            }
            ast::Expr::ListExpr(list) => Expr::List(
                list.exprs()
                    .map(|e| self.lower_expr(e.syntax(), BlockRole::Value))
                    .collect(),
            ),
            ast::Expr::MapExpr(map) => Expr::Map(
                map.map_entries()
                    .map(|entry| {
                        let key = self.lower_child_expr(entry.key(), BlockRole::Value);
                        let value = self.lower_child_expr(entry.value(), BlockRole::Value);
                        (key, value)
                    })
                    .collect(),
            ),
            ast::Expr::EmptyBracesExpr(_) => Expr::EmptyBraces,
            ast::Expr::RecordExpr(record) => {
                let ty = self.lower_child_type(record.ty());
                let fields = self.lower_record_fields(record.record_fields());
                Expr::Record { ty, fields }
            }
            ast::Expr::BracesExpr(braces) => {
                Expr::Braces(self.lower_record_fields(braces.record_fields()))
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
            ast::Expr::InsertionExpr(_) => return self.lower_insertion_expr(node, false),
            ast::Expr::Element(_) => Expr::Element(self.lower_element(node)),
        };
        self.alloc_expr(lowered, Some(node))
    }

    /// `base`, which a member, a call, an index or a postfix `?` follows. Parentheses around it
    /// that end a chain with a `?.` in it are kept, as [`Expr::ChainEnd`].
    fn lower_chain_start(&mut self, base: Option<ast::Expr>) -> ExprId {
        let lowered = self.lower_child_expr(base.clone(), BlockRole::Value);
        if let Some(ast::Expr::ParenExpr(parens)) = base
            && has_optional_link(&parens)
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
        // `everyFrame(number dt)`; `after` and `every` take a value instead.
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

    pub(super) fn lower_insertion_expr(
        &mut self,
        node: &SyntaxNode,
        is_event_handler: bool,
    ) -> ExprId {
        let child_stmts: Vec<SyntaxNode> = node.children().collect();
        // One value alone, `@{ expr }`, is that value.
        if let [only] = child_stmts.as_slice()
            && let Some(ast::Stmt::ExprStmt(expr_stmt)) = ast::Stmt::cast(only.clone())
            && let Some(expr) = expr_stmt.expr()
        {
            if is_event_handler && let ast::Expr::LambdaExpr(lambda) = &expr {
                return self.lower_lambda_expr(lambda, InnerBodyOrigin::EventHandlerLambda);
            }
            return self.lower_expr(expr.syntax(), BlockRole::Value);
        }

        // `@{ consts…; value }` is a value block.
        let stmts = self.lower_stmts(&child_stmts, BlockRole::Value);
        let blk = self.blocks.alloc(Block {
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
        let arms = arms
            .iter()
            .map(|arm| self.lower_match_arm(arm, role))
            .collect();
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
            MatchArmBody::Block(self.blocks.alloc(Block { stmts, role }))
        } else {
            MatchArmBody::Expr(self.alloc_expr(Expr::Missing, None))
        };
        // Every arm of a `match` used as a value gives a value; one of a `match` that shows
        // markup, or whose value nothing uses, needn't (Language specification → Patterns →
        // Arms, rule 3). Whether a lambda's value is used is its type's to say, so a `match` in
        // a `Lambda` place is type checking's.
        if role == BlockRole::Value
            && let Some((code, stmt)) = self.arm_with_no_value(arm, &body)
        {
            self.diagnostics.push(BodyDiagnostic {
                code,
                node: BodyNode::Stmt(stmt.into_raw()),
                args: Vec::new(),
            });
        }
        MatchArm { pat, body }
    }

    /// The error of an arm that is a statement and so gives no value, with that statement: a
    /// `for`, or an `if` with no `else`. The parser reads an `if` as a value only when it has its
    /// `else`, so one that lacks it is a statement. The error is at the last `if` of its chain of
    /// `else if`s, the one the `else` would follow. `None` for any other arm, and for a chain that
    /// ends in an `else` or in an `if` that [`ast::IfStmt::lacks_else`] says isn't missing one.
    fn arm_with_no_value(
        &self,
        arm: &ast::MatchArm,
        body: &MatchArmBody,
    ) -> Option<(Code, StmtId)> {
        let MatchArmBody::Block(block) = *body else {
            return None;
        };
        let mut stmt = *self.blocks[block].stmts.first()?;
        let written = arm.stmt()?;
        if let ast::Stmt::ForStmt(_) = written {
            return Some((Code::S099, stmt));
        }
        let ast::Stmt::IfStmt(mut if_stmt) = written else {
            return None;
        };
        while let Some(next) = if_stmt.else_if() {
            let Stmt::If {
                else_branch: Some(ElseBranch::ElseIf(next_stmt)),
                ..
            } = self.stmts[stmt]
            else {
                return None;
            };
            (if_stmt, stmt) = (next, next_stmt);
        }
        if_stmt.lacks_else().then_some((Code::S093, stmt))
    }

    fn lower_record_fields(
        &mut self,
        fields: ast::AstChildren<ast::RecordField>,
    ) -> Vec<(Name, ExprId)> {
        fields
            .map(|field| {
                let name = name_of(field.name_ref().as_ref().map(AstNode::syntax));
                let value = self.lower_child_expr(field.expr(), BlockRole::Value);
                (name, value)
            })
            .collect()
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

/// Whether the error at the declaration whose whole value is `value`, the name `name`, already
/// writes it as Laros does ([`Body::corrected_values`](super::model::Body::corrected_values)): in
/// `let x = undefined` it's the word `let`'s (API reference → 3.10 JavaScript globals and what
/// replaces them).
fn is_corrected(name: &Name, value: &SyntaxNode) -> bool {
    let in_laros = name_from_elsewhere(name.as_str(), WrittenAs::Value);
    if !matches!(in_laros, Some(InLaros::Code(_))) {
        return false;
    }
    let declaration = value
        .parent()
        .filter(|parent| parent.kind() == SyntaxKind::VALUE_DECL);
    declaration.is_some_and(|declaration| {
        declaration
            .children()
            .filter(|child| child.kind() == SyntaxKind::ERROR)
            .flat_map(|error| error.children_with_tokens())
            .filter_map(SyntaxElement::into_token)
            .any(|word| matches!(word.text(), "let" | "const" | "var"))
    })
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

/// The names that the left side of the binary node `bin` would have declared, when it's one:
/// `x` of `x := 1` where a value stands. The error node before the operator holds nothing else.
fn declared_before_op(bin: &SyntaxNode) -> Option<Vec<Name>> {
    let first = bin.children().next()?;
    if first.kind() != SyntaxKind::ERROR || first.children().any(|c| is_expr_node(c.kind())) {
        return None;
    }
    let names: Vec<Name> = refused_names(&first).collect();
    (!names.is_empty()).then_some(names)
}

/// Whether the chain in the parentheses `parens` has a `?.` of its own. One in parentheses
/// further inside ended there.
fn has_optional_link(parens: &ast::ParenExpr) -> bool {
    let mut link = parens.expr();
    while let Some(ast::Expr::ParenExpr(inner)) = link {
        link = inner.expr();
    }
    loop {
        link = match link {
            Some(ast::Expr::FieldExpr(field)) if is_optional(&field) => return true,
            Some(ast::Expr::FieldExpr(field)) => field.base(),
            Some(ast::Expr::CallExpr(call)) => call.callee(),
            Some(ast::Expr::IndexExpr(index)) => index.base(),
            Some(ast::Expr::TryExpr(tried)) => tried.operand(),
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
