//! Lowering of a declaration's signature (its attribute arguments, defaults and written types)
//! and of type references.

use laros_base::Name;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::lower_shared::{name_of, names_refused_in, type_param_names, types_by_place};
use super::model::{
    AttrArgs, BlockRole, Body, BodySourceMap, ClauseTypes, ConstraintTypes, EnvAttrArgs, ExprId,
    Local, LocalId, LocalOrigin, MemberAttrArgs, MemberTypes, Path, TypeRef, TypeRefId,
    UnionAttrArgs,
};
use super::{BodyOwner, LowerCtx};
use crate::item_tree::{constraints, env_decls, param_places, standard_error_written_bare};

/// Lowers what stands outside a declaration's block into its position-free signature [`Body`]
/// (Compiler → 10. The front end → Bodies), in written order: its attribute arguments; its
/// return type; its parameters, each a local with its type and its default, then, for a
/// `tag`'s, their attributes' arguments; its clauses' types; a record's or a collection's
/// fields, each a local with its type, its attributes' arguments and its default; a union's
/// members' types and their fields', each with its attributes' arguments; the interface and
/// the type an `impl`'s head names; a newtype's, a constant's, a cookie's or a metric's type,
/// or the record a `session` names; and a config's `env` entries' types, likewise.
///
/// An attribute where none can stand is a syntax error, and nothing written in one is lowered,
/// so its names are no second error: on a function in an `interface`, which is a signature
/// (Types → Interfaces, rule 7), and on any parameter but a `tag`'s.
///
/// The code is held in [`Body::signature_entries`] and the types in
/// [`Body::signature_types`]: each type the signature writes is lowered here once, and the
/// block body's parameters refer to theirs. The root block is empty; a walk of the body
/// reaches both through `visit::walk_body`.
///
/// `refused_around` is as in [`lower_body`](super::lower_body).
#[must_use]
pub fn lower_signature_body(owner: &BodyOwner, refused_around: &[Name]) -> (Body, BodySourceMap) {
    let decl_node = owner.syntax();
    let mut ctx = LowerCtx::new();

    // Type parameters, so attribute arguments and defaults can name `T`.
    ctx.body.type_params = type_param_names(decl_node);
    ctx.body.refused_names = [refused_around, &names_refused_in(decl_node)].concat();

    // The declaration's own attributes (`@reads(...)`, `@maxAge(...)`, …), written first.
    if !in_interface(decl_node) {
        let attributes = decl_node.children().filter_map(ast::Attribute::cast);
        ctx.body.signature_entries.attr_args = ctx.lower_attributes(attributes);
    }

    let written = WrittenTypes::of(owner);

    // A function's return type, written before its parameters.
    ctx.body.signature_types.returns = written.returns.map(|ty| ctx.lower_type(ty.syntax()));

    // Parameters are locals, so attribute arguments (`@reads(Todos(owner: owner))`) and
    // defaults can name them.
    let list = decl_node.children().find_map(ast::ParamList::cast);
    let params = ctx.lower_written_params(list.as_ref());
    (ctx.body.params, ctx.body.signature_types.params) = params.locals.into_iter().unzip();
    ctx.body.signature_entries.param_defaults = params.defaults;
    if let BodyOwner::Declaration(ast::Item::TagDecl(tag)) = owner {
        ctx.body.signature_entries.param_attr_args = ctx.lower_tag_param_attributes(tag);
    }

    ctx.body.signature_types.clauses = ctx.lower_clauses(written.clauses);

    // A record's or a collection's fields: each a local, with its checks' arguments and
    // its default.
    if owner.has_fields() {
        for field in decl_node.children().filter_map(ast::FieldDecl::cast) {
            let name_node = field.name_def();
            let ty = ctx.lower_child_type(field.ty());
            let local = ctx.alloc_local(
                Local {
                    name: name_of(name_node.as_ref().map(AstNode::syntax)),
                    origin: LocalOrigin::Field,
                },
                name_node.as_ref().map(AstNode::syntax),
            );
            ctx.body.fields.push(local);
            ctx.body.signature_types.fields.push(ty);
            let attr_args = ctx.lower_member_attributes(field.attributes(), local);
            ctx.body.signature_entries.field_attr_args.extend(attr_args);
            let default = ctx.lower_value_after_eq(field.syntax(), field.expr());
            let default = default.map(|default| (local, default));
            ctx.body.signature_entries.field_defaults.extend(default);
        }
    }

    for (n, member) in written.members.iter().enumerate() {
        ctx.lower_union_attributes(member.attributes(), n, None);
        let ty = match member.ty() {
            Some(ty) => Some(ctx.lower_type(ty.syntax())),
            None => standard_error_written_bare(member).map(|name| ctx.lower_bare_type(&name)),
        };
        let mut fields = Vec::new();
        for place in param_places(member.param_list().as_ref()) {
            if let Some(field) = place.written() {
                ctx.lower_union_attributes(field.attributes(), n, Some(fields.len()));
            }
            let ty = ctx.lower_param_type(&place);
            let name = place.written().and_then(ast::Param::name_def);
            fields.push((name_of(name.as_ref().map(AstNode::syntax)), ty));
        }
        ctx.body
            .signature_types
            .members
            .push(MemberTypes { ty, fields });
    }

    ctx.body.signature_types.interface = written.interface.map(|ty| ctx.lower_type(ty.syntax()));
    ctx.body.signature_types.declared = written.declared.map(|ty| ctx.lower_type(ty.syntax()));

    for (n, entry) in written.env.iter().enumerate() {
        for AttrArgs { attr, args } in ctx.lower_attributes(entry.attributes()) {
            let entry = EnvAttrArgs {
                entry: n,
                attr,
                args,
            };
            ctx.body.signature_entries.env_attr_args.push(entry);
        }
        let ty = ctx.lower_child_type(entry.ty());
        ctx.body.signature_types.env.push(ty);
    }

    let root = ctx.alloc_empty_block(BlockRole::Unused);
    ctx.finish(root)
}

/// Whether the function `decl` is one an `interface` lists.
fn in_interface(decl: &SyntaxNode) -> bool {
    decl.parent()
        .is_some_and(|parent| ast::InterfaceDecl::can_cast(parent.kind()))
}

/// The parameters a signature writes, a declaration's or a nested function's, with the code
/// standing in them.
pub(super) struct WrittenParams {
    /// Each parameter's local, with its type.
    pub(super) locals: Vec<(LocalId, TypeRefId)>,
    /// Each default, with its parameter's local.
    pub(super) defaults: Vec<(LocalId, ExprId)>,
}

/// The types a declaration writes beside its parameters and fields, by its kind.
#[derive(Default)]
struct WrittenTypes {
    returns: Option<ast::Type>,
    clauses: Vec<ast::Clause>,
    members: Vec<ast::UnionMember>,
    /// The interface an `impl` is of.
    interface: Option<ast::Type>,
    /// The type an `impl` is for, a newtype's base, a constant's, a cookie's or a metric's
    /// type, or the record a `session` names.
    declared: Option<ast::Type>,
    /// A config's `env` entries.
    env: Vec<ast::EnvDecl>,
}

impl WrittenTypes {
    fn of(owner: &BodyOwner) -> Self {
        match owner {
            BodyOwner::Function(decl) => Self {
                returns: decl.return_type(),
                clauses: decl.clauses().collect(),
                ..Self::default()
            },
            BodyOwner::Component(decl) => Self {
                clauses: decl.clauses().collect(),
                ..Self::default()
            },
            BodyOwner::Page(decl) => Self {
                clauses: decl.clauses().collect(),
                ..Self::default()
            },
            BodyOwner::Layout(decl) => Self {
                clauses: decl.clauses().collect(),
                ..Self::default()
            },
            BodyOwner::Constant(decl) => Self {
                declared: decl.ty(),
                ..Self::default()
            },
            BodyOwner::Config(decl) => Self {
                env: env_decls(decl),
                ..Self::default()
            },
            BodyOwner::Declaration(ast::Item::UnionDecl(decl)) => Self {
                members: decl.union_members().collect(),
                ..Self::default()
            },
            // Its functions are items of their own, and each lowers the types it writes.
            BodyOwner::Declaration(ast::Item::ImplDecl(decl)) => Self {
                interface: decl.interface(),
                declared: decl.target(),
                ..Self::default()
            },
            BodyOwner::Declaration(ast::Item::SessionDecl(decl)) => Self {
                declared: decl.ty(),
                ..Self::default()
            },
            BodyOwner::Declaration(ast::Item::NewtypeDecl(decl)) => Self {
                declared: decl.ty(),
                ..Self::default()
            },
            BodyOwner::Declaration(ast::Item::CookieDecl(decl)) => Self {
                declared: decl.ty(),
                ..Self::default()
            },
            BodyOwner::Declaration(ast::Item::MetricDecl(decl)) => Self {
                declared: decl.ty(),
                ..Self::default()
            },
            // A tag's parameters and a record's or a collection's fields are read as such, an
            // interface's functions are items of their own, and the rest write no type.
            BodyOwner::Store(_)
            | BodyOwner::Test(_)
            | BodyOwner::Setup(_)
            | BodyOwner::Declaration(
                ast::Item::FunctionDecl(_)
                | ast::Item::ComponentDecl(_)
                | ast::Item::PageDecl(_)
                | ast::Item::LayoutDecl(_)
                | ast::Item::StoreDecl(_)
                | ast::Item::RecordDecl(_)
                | ast::Item::InterfaceDecl(_)
                | ast::Item::CollectionDecl(_)
                | ast::Item::TagDecl(_)
                | ast::Item::ConfigDecl(_)
                | ast::Item::TokensDecl(_)
                | ast::Item::ThemeDecl(_)
                | ast::Item::TestDecl(_)
                | ast::Item::ValueDecl(_)
                | ast::Item::SetupStmt(_),
            ) => Self::default(),
        }
    }
}

impl LowerCtx {
    /// The parameters of a declaration, or of a function declared inside a body, in written
    /// order.
    pub(super) fn lower_written_params(&mut self, list: Option<&ast::ParamList>) -> WrittenParams {
        let mut written = WrittenParams {
            locals: Vec::new(),
            defaults: Vec::new(),
        };
        for place in param_places(list) {
            let (local, ty) = self.lower_param(&place);
            written.locals.push((local, ty));
            let default = place
                .written()
                .and_then(|param| self.lower_value_after_eq(param.syntax(), param.expr()));
            written
                .defaults
                .extend(default.map(|default| (local, default)));
        }
        written
    }

    /// The types of a function's clauses, in written order: a declaration's, or those of a
    /// function declared inside a body.
    pub(super) fn lower_clauses(
        &mut self,
        clauses: impl IntoIterator<Item = ast::Clause>,
    ) -> Vec<ClauseTypes> {
        clauses
            .into_iter()
            .filter_map(|clause| {
                // The item tree leaves out a clause with no word, and so does a body.
                Some(match clause.keyword()? {
                    ast::ClauseKeyword::Requires => {
                        ClauseTypes::Requires(self.lower_types(clause.types()))
                    }
                    ast::ClauseKeyword::Uses => ClauseTypes::Uses(self.lower_types(clause.types())),
                    ast::ClauseKeyword::Reports => {
                        ClauseTypes::Reports(self.lower_types(clause.types()))
                    }
                    ast::ClauseKeyword::Where => ClauseTypes::Where(
                        constraints(&clause)
                            .into_iter()
                            .map(|(param, interface)| ConstraintTypes {
                                param: self.lower_constrained(param),
                                interface: self.lower_child_type(interface),
                            })
                            .collect(),
                    ),
                })
            })
            .collect()
    }

    fn lower_types(&mut self, types: impl Iterator<Item = ast::Type>) -> Vec<TypeRefId> {
        types.map(|ty| self.lower_type(ty.syntax())).collect()
    }

    /// The name before the `is` of a constraint, a type like any other.
    fn lower_constrained(&mut self, name: Option<ast::NameRef>) -> TypeRefId {
        let node = name.as_ref().map(AstNode::syntax);
        let Some(name) = node else {
            return self.alloc_type(TypeRef::Missing, None);
        };
        let ty = TypeRef::Named {
            path: Path::single(name_of(node)),
            args: Vec::new(),
        };
        let id = self.alloc_type(ty, node);
        self.source_map
            .record_type_name(id, vec![name.text_range()]);
        id
    }

    /// The attributes of a `tag`'s parameters. Its parameters are lowered.
    fn lower_tag_param_attributes(&mut self, tag: &ast::TagDecl) -> Vec<MemberAttrArgs> {
        let places = param_places(tag.param_list().as_ref());
        let mut attributes = Vec::new();
        for (place, local) in places.iter().zip(self.body.params.clone()) {
            if let Some(param) = place.written() {
                attributes.extend(self.lower_member_attributes(param.attributes(), local));
            }
        }
        attributes
    }

    /// The attributes on a parameter or a field.
    fn lower_member_attributes(
        &mut self,
        attributes: impl Iterator<Item = ast::Attribute>,
        member: LocalId,
    ) -> Vec<MemberAttrArgs> {
        self.lower_attributes(attributes)
            .into_iter()
            .map(|AttrArgs { attr, args }| MemberAttrArgs { member, attr, args })
            .collect()
    }

    /// The attributes on the union's `member`th member, or on that case's `field`th field.
    fn lower_union_attributes(
        &mut self,
        attributes: impl Iterator<Item = ast::Attribute>,
        member: usize,
        field: Option<usize>,
    ) {
        for AttrArgs { attr, args } in self.lower_attributes(attributes) {
            self.body
                .signature_entries
                .union_attr_args
                .push(UnionAttrArgs {
                    member,
                    field,
                    attr,
                    args,
                });
        }
    }

    /// The type that `name` alone names, where no `type` stands before it: the `NotFound` of a union.
    fn lower_bare_type(&mut self, name: &ast::NameDef) -> TypeRefId {
        let node = name.syntax();
        let path = Path {
            segments: vec![name_of(Some(node))],
        };
        let args = Vec::new();
        let id = self.alloc_type(TypeRef::Named { path, args }, Some(node));
        let places = vec![node.text_range()];
        self.source_map.record_type_name(id, places);
        id
    }

    pub(super) fn lower_type(&mut self, node: &SyntaxNode) -> TypeRefId {
        let ty = laros_base::maybe_grow(|| self.lower_type_inner(node));
        // The `?` of another language stands in front of the type, `title?: string`, or behind the name, `string title?`.
        let behind = node.next_sibling().and_then(|name| name.next_sibling());
        let is_optional = [node.prev_sibling(), behind]
            .into_iter()
            .flatten()
            .any(|it| {
                let sign = it.first_token().map(|token| token.kind());
                it.kind() == SyntaxKind::ERROR && sign == Some(SyntaxKind::QUESTION)
            });
        if !is_optional || matches!(self.body.types[ty], TypeRef::Nullable(_)) {
            return ty;
        }
        self.alloc_type(TypeRef::Nullable(ty), Some(node))
    }

    fn lower_type_inner(&mut self, node: &SyntaxNode) -> TypeRefId {
        let Some(ty) = ast::Type::cast(node.clone()) else {
            return self.alloc_type(TypeRef::Missing, Some(node));
        };
        let lowered = match ty {
            ast::Type::NameType(name_type) => {
                let parts = name_type.segments();
                let (segments, places) = parts
                    .map(|token| (Name::new(token.text()), token.text_range()))
                    .unzip();
                let args = self.lower_type_args(name_type.type_arg_list());
                let path = Path { segments };
                let id = self.alloc_type(TypeRef::Named { path, args }, Some(node));
                self.source_map.record_type_name(id, places);
                return id;
            }
            ast::Type::NullableType(nullable) => {
                TypeRef::Nullable(self.lower_child_type(nullable.ty()))
            }
            ast::Type::FunctionType(function) => {
                let params: Vec<TypeRefId> = types_by_place(function.syntax())
                    .iter()
                    .map(|ty| self.lower_type(ty))
                    .collect();
                let ret = self.lower_child_type(function.return_type());
                TypeRef::Function { params, ret }
            }
            ast::Type::ParenType(paren) => match paren.ty() {
                Some(inner) => return self.lower_type(inner.syntax()),
                None => TypeRef::Missing,
            },
        };
        self.alloc_type(lowered, Some(node))
    }
}
