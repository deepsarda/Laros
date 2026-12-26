//! Nested functions, lambdas and parameters: the inner bodies of a [`super::Body`].

use laros_syntax::{
    SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

use crate::item_tree::{ParamPlace, param_places};

use super::LowerCtx;
use super::lower_shared::{name_of, type_param_names};
use super::model::{
    Block, BlockId, BlockRole, Expr, ExprId, InnerBody, InnerBodyId, InnerBodyOrigin, Local,
    LocalId, LocalOrigin, Stmt, TypeRef, TypeRefId,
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
        let params = self.lower_written_params(decl.param_list().as_ref());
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
        let id = self.body.inner.alloc(body);
        self.source_map
            .inner_map
            .insert(id, SyntaxNodePtr::new(function));
        id
    }

    pub(super) fn lower_lambda_expr(
        &mut self,
        lambda: &ast::LambdaExpr,
        origin: InnerBodyOrigin,
    ) -> ExprId {
        let params = param_places(lambda.param_list().as_ref())
            .into_iter()
            .map(|place| self.lower_param(&place))
            .collect();

        // The body: a block, an assignment (`() => count += 1`), or one value. Its role is
        // `Lambda` whichever it is: a role goes by where a block sits, and whether a lambda's
        // body gives a value is for the lambda's type to say (Compiler → 10. The front end
        // → Bodies).
        let block = if let Some(block) = lambda.block() {
            self.lower_block(block.syntax(), BlockRole::Lambda)
        } else if let Some(assign) = lambda.assign_stmt() {
            let mut stmts = Vec::new();
            self.lower_stmt_into(assign.syntax(), BlockRole::Lambda, &mut stmts);
            self.body.all_that_a_lambda_does.extend(&stmts);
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
        let b = self.body.blocks.alloc(Block { stmts, role });
        self.source_map
            .block_map
            .insert(b, SyntaxNodePtr::new(node));
        b
    }

    /// What stands at one place of a parameter list: a local, and its type.
    pub(super) fn lower_param(&mut self, place: &ParamPlace) -> (LocalId, TypeRefId) {
        let ty = self.lower_param_type(place);
        (self.lower_param_local(place), ty)
    }

    /// A parameter's type, or a missing one for a parameter lost to an error.
    pub(super) fn lower_param_type(&mut self, place: &ParamPlace) -> TypeRefId {
        match place {
            ParamPlace::Written(param) => self.lower_written_param_type(param),
            ParamPlace::Lost(_) => self.alloc_type(TypeRef::Missing, None),
        }
    }

    /// The type of `param`: its written type, or for one written as a function,
    /// `void mark(boolean done)`, the function type it spells. That one's own parameters may
    /// be written as functions too (Language specification → Declarations → Functions): the
    /// type of `void each(void visit(Todo todo))` is `((Todo) => void) => void`.
    fn lower_written_param_type(&mut self, param: &ast::Param) -> TypeRefId {
        laros_base::maybe_grow(|| {
            let written = self.lower_child_type(param.ty());
            let Some(list) = param.param_list() else {
                return written;
            };
            let params: Vec<TypeRefId> = param_places(Some(&list))
                .iter()
                .map(|inner| self.lower_param_type(inner))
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
    pub(super) fn lower_param_local(&mut self, place: &ParamPlace) -> LocalId {
        let (name_node, origin) = match place {
            ParamPlace::Written(param) => (param.name_def(), LocalOrigin::Param),
            ParamPlace::Lost(names) => {
                let names = names.clone();
                (None, LocalOrigin::LostParam { names })
            }
        };
        let name_node = name_node.as_ref().map(AstNode::syntax);
        self.alloc_local(
            Local {
                name: name_of(name_node),
                origin,
            },
            name_node,
        )
    }
}
