//! The lowering every construct shares: an optional child block, value or type (with
//! its `Missing` stand-in), a name, a declaration's type parameters, and its attributes.

use laros_base::Name;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::item_tree::{first_identifier_text, has_token, refused_names};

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
    /// `None` where it has no `=`. One lost to an error there is `Expr::Missing`, and so is the
    /// `undefined` of `let x = undefined`, whose declaration's error already writes it as `null`.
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

    /// The type `ty` of a declaration, as one that may be no type where that `lacks_value`: it
    /// stops before its `=`, as [a value's](lacks_its_value) and a `mount`'s may.
    pub(super) fn lower_type_of_value(&mut self, ty: &ast::Type, lacks_value: bool) -> TypeRefId {
        let written = self.lower_type(ty.syntax());
        if lacks_value {
            self.alloc_type(TypeRef::Valueless(written), Some(ty.syntax()))
        } else {
            written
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
                    .map(|list| list.args().map(|arg| self.lower_call_arg(&arg)).collect()),
            })
            .collect()
    }

    /// One call or attribute argument: `name: value` or `value`.
    pub(super) fn lower_call_arg(&mut self, arg: &ast::Arg) -> CallArg {
        let name = arg.name_ref().map(|n| name_of(Some(n.syntax())));
        let value = self.lower_child_expr(arg.expr(), BlockRole::Value);
        CallArg { name, value }
    }
}

/// Whether `decl` stops before its `=`, though it needs a value: only a `url mut` field of a
/// nullable type starts without one (Language specification → Declarations → Values).
pub(super) fn lacks_its_value(decl: &ast::ValueDecl) -> bool {
    let has_eq = has_token(decl.syntax(), SyntaxKind::EQ);
    let needs_none = decl.modifier() == Some(ast::ValueModifier::UrlMut)
        && matches!(decl.ty(), Some(ast::Type::NullableType(_)));
    !has_eq && !needs_none
}

/// The names of the type parameters of `decl` (`component Picker<T>`, `function T first<T>`), in
/// written order. One that error recovery lost is missing here, so nothing else is reported for
/// its uses: one with no name, like `if` in `<if>`; and, last, one for a place in the list where
/// no parameter was read at all, as in `<>`, `<, T>` or, where the list broke off, `<T U>`.
pub(super) fn type_param_names(decl: &SyntaxNode) -> Vec<Name> {
    let Some(list) = decl.children().find_map(ast::TypeParamList::cast) else {
        return Vec::new();
    };
    let mut names: Vec<Name> = list
        .type_params()
        .map(|param| name_of(param.name_def().as_ref().map(AstNode::syntax)))
        .collect();
    if lost_an_entry(list.syntax()) {
        names.push(Name::missing());
    }
    names
}

/// The names a syntax error refuses to declare for the code in `decl`: those its own error nodes
/// hold.
///
/// Most are type parameters written where none can stand, like the `T` of `page P<T>`,
/// `interface Box<T>` or `impl Page<T>`. One that error recovery lost is missing, as in
/// [`type_param_names`]. After an `impl`'s type they're read as type arguments, so each type
/// named in them counts. One that exists, like the `Todo` of `impl Page<Todo>`, resolves as it
/// does anywhere: these names only say which unknown ones are no second error. The names that a
/// parameter takes apart are that parameter's own ([`LocalOrigin::LostParam`]).
///
/// [`LocalOrigin::LostParam`]: super::model::LocalOrigin::LostParam
pub(crate) fn names_refused_in(decl: &SyntaxNode) -> Vec<Name> {
    let mut names = Vec::new();
    for error in decl
        .children()
        .filter(|node| node.kind() == SyntaxKind::ERROR)
    {
        names.extend(refused_names(&error));
        names.extend(type_param_names(&error));
        if let Some(args) = error.children().find_map(ast::TypeArgList::cast) {
            names.extend(plain_type_names(args.syntax()));
            if lost_an_entry(args.syntax()) {
                names.push(Name::missing());
            }
        }
    }
    names
}

/// The name of each type written in `node` with no dot, the only ones a type parameter can be.
fn plain_type_names(node: &SyntaxNode) -> impl Iterator<Item = Name> {
    let types = node.descendants().filter_map(ast::NameType::cast);
    types.filter_map(|ty| {
        let mut segments = ty.segments();
        let only = segments.next().filter(|_| segments.next().is_none())?;
        (only.kind() == SyntaxKind::NAME).then(|| Name::new(only.text()))
    })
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
            refused = element.into_node().filter(|error| {
                // Commas too many take up no place.
                error.first_token().map(|token| token.kind()) != Some(SyntaxKind::COMMA)
            });
        }
    }
    types.extend(refused.filter(|_| types.len() == before));
    types
}

/// Whether `list`, of type parameters or type arguments, is empty or broke off before its `>`,
/// or has a `,` with nothing before it.
fn lost_an_entry(list: &SyntaxNode) -> bool {
    let mut is_empty = true;
    // Whether an entry stands since the last `,`.
    let mut has_one = false;
    for element in list.children_with_tokens() {
        let kind = element.kind();
        if kind == SyntaxKind::GT {
            return is_empty;
        } else if kind == SyntaxKind::ERROR {
            return true;
        } else if kind == SyntaxKind::COMMA {
            if !has_one {
                return true;
            }
            has_one = false;
        } else if element.as_node().is_some() {
            is_empty = false;
            has_one = true;
        }
    }
    true
}

/// The name a `NAME_DEF` or `NAME_REF` holds, or the missing name.
pub(super) fn name_of(node: Option<&SyntaxNode>) -> Name {
    node.map_or_else(Name::missing, |n| Name::from(first_identifier_text(n)))
}
