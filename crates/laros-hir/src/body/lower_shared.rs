//! The lowering every construct shares: an optional child block, value or type (with
//! its `Missing` stand-in), a name, a declaration's type parameters, and its attributes.

use laros_base::Name;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::item_tree::{first_identifier_text, has_token, is_extra_comma, refused_names};

use super::LowerCtx;
use super::model::{AttrArgs, BlockId, BlockRole, CallArg, Expr, ExprId, TypeRef, TypeRefId};

impl LowerCtx {
    /// A child block, or an empty block of `role` where the parser found none.
    pub(super) fn lower_child_block(
        &mut self,
        block: Option<ast::Block>,
        role: BlockRole,
    ) -> BlockId {
        match block {
            Some(block) => self.lower_block(block.syntax(), role),
            None => self.alloc_empty_block(role),
        }
    }

    /// A child value, or `Expr::Missing` where the parser found none.
    pub(super) fn lower_child_expr(&mut self, expr: Option<ast::Expr>, role: BlockRole) -> ExprId {
        match expr {
            Some(expr) => self.lower_expr(expr.syntax(), role),
            None => self.alloc_expr(Expr::Missing, None),
        }
    }

    /// The value that `owner`, a declaration, a parameter or a field, gives after its `=`, or
    /// `None` where it has no `=`. One lost to an error there is `Expr::Missing`.
    pub(super) fn lower_value_after_eq(
        &mut self,
        owner: &SyntaxNode,
        value: Option<ast::Expr>,
    ) -> Option<ExprId> {
        (value.is_some() || has_token(owner, SyntaxKind::EQ))
            .then(|| self.lower_child_expr(value, BlockRole::Value))
    }

    /// A child type, or `TypeRef::Missing` where the parser found none.
    pub(super) fn lower_child_type(&mut self, ty: Option<ast::Type>) -> TypeRefId {
        match ty {
            Some(ty) => self.lower_type(ty.syntax()),
            None => self.alloc_type(TypeRef::Missing, None),
        }
    }

    /// Every attribute, in written order, with its arguments when it has parentheses.
    pub(super) fn lower_attributes(
        &mut self,
        attributes: impl Iterator<Item = ast::Attribute>,
    ) -> Vec<AttrArgs> {
        attributes
            .map(|attribute| AttrArgs {
                attr: name_of(attribute.name_ref().as_ref().map(AstNode::syntax)),
                args: attribute
                    .attr_arg_list()
                    .map(|list| self.lower_call_args(list.syntax())),
            })
            .collect()
    }

    /// The arguments of the call or the attribute whose parentheses are `list`: each `name: value` or
    /// `value`. One with neither is lost, like the `...rest` of `sum(...rest)`, and may have had any name.
    pub(super) fn lower_call_args(&mut self, list: &SyntaxNode) -> Vec<CallArg> {
        parts_of(list)
            .map(|arg: Option<ast::Arg>| {
                let (name, value) = arg.map_or((None, None), |it| (it.name_ref(), it.expr()));
                let name = (name.is_some() || value.is_none())
                    .then(|| name_of(name.as_ref().map(AstNode::syntax)));
                let value = self.lower_child_expr(value, BlockRole::Value);
                CallArg { name, value }
            })
            .collect()
    }
}

/// The parts of the kind `N` that `list` holds, in written order. `None` stands for an error node, like
/// the `...todo` of `{ ...todo, done: true }`. The body keeps a part with no name and no value there, so
/// type checking doesn't report what was lost as missing. [A `,` too many](is_extra_comma) is none.
/// A list with no closing bracket was cut short, so one more may be lost behind the others: `save(1, "abc, 2)`.
pub(in crate::body) fn parts_of<N: AstNode>(list: &SyntaxNode) -> impl Iterator<Item = Option<N>> {
    let is_closed = list.children_with_tokens().any(|part| {
        use SyntaxKind::{GT, R_BRACE, R_BRACKET, R_PAREN, SLASH_GT};
        matches!(part.kind(), R_PAREN | R_BRACKET | R_BRACE | GT | SLASH_GT)
    });
    list.children()
        .filter(|part| {
            N::can_cast(part.kind()) || (part.kind() == SyntaxKind::ERROR && !is_extra_comma(part))
        })
        .map(N::cast)
        .chain((!is_closed).then_some(None))
}

/// The names of the type parameters of `decl` (`component Picker<T>`, `function T first<T>`), in
/// written order. One that error recovery lost, like the `if` in `<if>`, is missing here, so nothing
/// else is reported for its uses.
pub(super) fn type_param_names(decl: &SyntaxNode) -> Vec<Name> {
    let Some(list) = decl.children().find_map(ast::TypeParamList::cast) else {
        return Vec::new();
    };
    list.type_params()
        .map(|param| name_of(param.name_def().as_ref().map(AstNode::syntax)))
        .collect()
}

/// The names a syntax error refuses to declare for the code in `decl`: those its own error nodes
/// hold, and its parameters'.
///
/// Most are type parameters written where none can stand, like the `T` of `page P<T>` or
/// `interface Box<T>`, or the words that a `-` joins to a name, like the `name` of `first-name`. The names that
/// a parameter takes apart are that parameter's own ([`LocalOrigin::LostParam`]).
///
/// [`LocalOrigin::LostParam`]: super::model::LocalOrigin::LostParam
pub(crate) fn names_refused_in(decl: &SyntaxNode) -> Vec<Name> {
    let mut names = Vec::new();
    let params = decl
        .children()
        .filter(|node| node.kind() == SyntaxKind::PARAM_LIST)
        .flat_map(|list| list.children())
        .filter(|node| node.kind() == SyntaxKind::PARAM);
    for error in std::iter::once(decl.clone())
        .chain(params)
        .flat_map(|node| node.children())
        .filter(|node| node.kind() == SyntaxKind::ERROR)
    {
        names.extend(refused_names(&error));
        names.extend(type_param_names(&error));
    }
    names
}

/// The type at each place of `list`, which holds type arguments or is a function type, whose
/// parameters stand before its `=>`. One that the parser refused, like the `int[]` of
/// `Map<string, int[]>`, still takes up its place: it's the error node there.
pub(super) fn types_by_place(list: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut types = Vec::new();
    // How many of them stand before this place, and what was refused in it.
    let mut before = 0;
    let mut refused = None;
    for element in list.children_with_tokens() {
        let kind = element.kind();
        if kind == SyntaxKind::FAT_ARROW {
            break;
        } else if kind == SyntaxKind::COMMA {
            types.extend(refused.take().filter(|_| types.len() == before));
            before = types.len();
        } else if ast::Type::can_cast(kind) {
            types.extend(element.into_node());
        } else if kind == SyntaxKind::ERROR && refused.is_none() {
            refused = element.into_node().filter(|error| !is_extra_comma(error));
        }
    }
    types.extend(refused.filter(|_| types.len() == before));
    types
}

/// The name a `NAME_DEF` or `NAME_REF` holds, or the missing name.
pub(super) fn name_of(node: Option<&SyntaxNode>) -> Name {
    node.map_or_else(Name::missing, |n| Name::from(first_identifier_text(n)))
}
