//! Nested functions, lambdas and parameters: the inner bodies of a [`super::Body`].

use laros_syntax::{
    SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

use super::LowerCtx;
use super::lower_shared::{name_of, names_taken_apart, param_places, type_param_names};
use super::model::{
    Block, BlockId, BlockRole, Expr, ExprId, InnerBody, InnerBodyId, InnerBodyOrigin, Local,
    LocalId, LocalOrigin, ParamsOf, Stmt, TypeRef, TypeRefId,
};

impl LowerCtx {
    /// A function declared inside a body. It has no signature body of its own, so its
    /// attributes' arguments, its defaults and the types it writes are lowered here, as the
    /// code of the body it stands in (Compiler → 10. The front end → Bodies).
    pub(super) fn lower_nested_function(&mut self, decl: &ast::FunctionDecl) -> InnerBodyId {
        let attr_args = self.lower_attributes(decl.attributes());
        let name_node = decl.name_def();
        let name = name_of(name_node.as_ref().map(AstNode::syntax));
        let fn_local = self.alloc_local(
            Local {
                name: name.clone(),
                origin: LocalOrigin::Function,
            },
            name_node.as_ref().map(AstNode::syntax),
        );
        let type_params = type_param_names(decl.syntax());

        let is_void = decl.returns_void();
        let return_type = decl.return_type().map(|t| self.lower_type(t.syntax()));
        let params = self.lower_written_params(decl.param_list());
        let clauses = self.lower_clauses(decl.clauses());

        let block_role = if is_void {
            BlockRole::Unused
        } else {
            BlockRole::Value
        };
        let block = self.lower_child_block(decl.body(), block_role);

        self.alloc_inner(
            decl.syntax(),
            InnerBody {
                name: Some(name),
                local: Some(fn_local),
                origin: InnerBodyOrigin::NestedFunction { is_void },
                type_params,
                params: params.locals,
                return_type,
                clauses,
                attr_args,
                param_defaults: params.defaults,
                block,
            },
        )
    }

    /// The inner body `body`, written as `function`.
    fn alloc_inner(&mut self, function: &SyntaxNode, body: InnerBody) -> InnerBodyId {
        let id = self.inner.alloc(body);
        self.source_map
            .inner_map
            .insert(id, SyntaxNodePtr::new(function));
        let taken_apart = names_taken_apart(function);
        if !taken_apart.is_empty() {
            self.refused_params.insert(id, taken_apart);
        }
        let list = function.children().find_map(ast::ParamList::cast);
        self.record_lost_params(ParamsOf::Inner(id), list.as_ref());
        id
    }

    /// Records which parameters of `list` are lost to an error ([`Body::lost_params`]).
    ///
    /// [`Body::lost_params`]: super::Body::lost_params
    pub(super) fn record_lost_params(&mut self, of: ParamsOf, list: Option<&ast::ParamList>) {
        let places = list.map(param_places).unwrap_or_default();
        let lost = places.iter().enumerate();
        let lost: Vec<usize> = lost
            .filter_map(|(place, param)| param.is_none().then_some(place))
            .collect();
        if !lost.is_empty() {
            self.lost_params.insert(of, lost);
        }
    }

    pub(super) fn lower_lambda_expr(
        &mut self,
        lambda: &ast::LambdaExpr,
        origin: InnerBodyOrigin,
    ) -> ExprId {
        let params = self.lower_lambda_params(lambda.param_list());

        // The body: a block, an assignment (`() => count += 1`), or one value. Its role is
        // `Lambda` whichever it is: a role goes by where a block sits, and whether a lambda's
        // body gives a value is for the lambda's type to say (Compiler → 10. The front end
        // → Bodies).
        let block = if let Some(block) = lambda.block() {
            self.lower_block(block.syntax(), BlockRole::Lambda)
        } else if let Some(assign) = lambda.assign_stmt() {
            let mut stmts = Vec::new();
            self.lower_stmt_into(assign.syntax(), BlockRole::Lambda, &mut stmts);
            self.alloc_block_for(stmts, BlockRole::Lambda, assign.syntax())
        } else if let Some(body_expr) = lambda.expr() {
            let e = self.lower_expr(body_expr.syntax(), BlockRole::Lambda);
            let s = self.alloc_stmt(Stmt::Expr(e), Some(body_expr.syntax()));
            self.alloc_block_for(vec![s], BlockRole::Lambda, body_expr.syntax())
        } else {
            self.alloc_empty_block(BlockRole::Lambda)
        };

        let ib = self.alloc_inner(
            lambda.syntax(),
            InnerBody {
                name: None,
                local: None,
                origin,
                type_params: Vec::new(),
                params,
                return_type: None,
                clauses: Vec::new(),
                attr_args: Vec::new(),
                param_defaults: Vec::new(),
                block,
            },
        );
        self.alloc_expr(Expr::Lambda(ib), Some(lambda.syntax()))
    }

    fn alloc_block_for(
        &mut self,
        stmts: Vec<super::StmtId>,
        role: BlockRole,
        node: &SyntaxNode,
    ) -> BlockId {
        let b = self.blocks.alloc(Block { stmts, role });
        self.source_map
            .block_map
            .insert(b, SyntaxNodePtr::new(node));
        b
    }

    /// A lambda's parameters, each a local with its type, in written order.
    fn lower_lambda_params(&mut self, list: Option<ast::ParamList>) -> Vec<(LocalId, TypeRefId)> {
        list.into_iter()
            .flat_map(|list| list.params())
            .map(|param| self.lower_param(&param))
            .collect()
    }

    pub(super) fn lower_param(&mut self, param: &ast::Param) -> (LocalId, TypeRefId) {
        let ty = self.lower_param_type(param);
        (self.lower_param_local(param), ty)
    }

    /// A parameter's type: its written type, or for one written as a function,
    /// `void mark(boolean done)`, the function type it spells. That one's own parameters may
    /// be written as functions too (Language specification → Declarations → Functions): the
    /// type of `void each(void visit(Todo todo))` is `((Todo) => void) => void`. One of them lost
    /// to an error is a missing type at its place.
    pub(super) fn lower_param_type(&mut self, param: &ast::Param) -> TypeRefId {
        laros_base::maybe_grow(|| {
            let written = self.lower_child_type(param.ty());
            let Some(list) = param.param_list() else {
                return written;
            };
            let params: Vec<TypeRefId> = param_places(&list)
                .into_iter()
                .map(|inner| match inner {
                    Some(inner) => self.lower_param_type(&inner),
                    None => self.alloc_type(TypeRef::Missing, None),
                })
                .collect();
            let function = TypeRef::Function {
                params,
                ret: written,
            };
            self.alloc_type(function, Some(param.syntax()))
        })
    }

    /// A parameter's local, without its type: a declaration's block body lowers its
    /// parameters this way, since their types are its signature body's.
    pub(super) fn lower_param_local(&mut self, param: &ast::Param) -> LocalId {
        let name_node = param.name_def();
        self.alloc_local(
            Local {
                name: name_of(name_node.as_ref().map(AstNode::syntax)),
                origin: LocalOrigin::Param,
            },
            name_node.as_ref().map(AstNode::syntax),
        )
    }
}
