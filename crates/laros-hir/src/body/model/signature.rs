//! What a declaration's signature holds besides its names: the code standing in it (attribute
//! arguments and defaults) and the types it writes.

use laros_base::Name;

use super::{CallArg, ExprId, LocalId, TypeRefId};

/// One attribute, as written: `@reads(Todos(owner: owner))`, or `@shared`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AttrArgs {
    /// The attribute's name, without its `@`.
    pub attr: Name,
    /// Its arguments, or `None` when it has no parentheses: `@reads()` means data with no tags,
    /// and a bare `@reads` is an error (Attributes → Syntax, rule 5).
    pub args: Option<Vec<CallArg>>,
}

/// An attribute on a parameter or a field: `@check(min(1)) number count`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MemberAttrArgs {
    /// The parameter's or the field's local, in [`Body::params`](super::Body::params) or
    /// [`Body::fields`](super::Body::fields).
    pub member: LocalId,
    /// The attribute's name, without its `@`.
    pub attr: Name,
    /// As [`AttrArgs::args`].
    pub args: Option<Vec<CallArg>>,
}

/// An attribute on a member of a union, or on a field of one of its cases:
/// `@status(402) OverQuota`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnionAttrArgs {
    /// The member's position in [`SignatureTypes::members`].
    pub member: usize,
    /// For an attribute on a field of the case, the field's position in
    /// [`MemberTypes::fields`].
    pub field: Option<usize>,
    /// The attribute's name, without its `@`.
    pub attr: Name,
    /// As [`AttrArgs::args`].
    pub args: Option<Vec<CallArg>>,
}

/// An attribute on an `env` entry of a config.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvAttrArgs {
    /// The entry's position in [`SignatureTypes::env`].
    pub entry: usize,
    /// The attribute's name, without its `@`.
    pub attr: Name,
    /// As [`AttrArgs::args`].
    pub args: Option<Vec<CallArg>>,
}

/// Position-free signature-code entries attached to a signature body (Compiler → 10. The front end
/// → Bodies). Every attribute is here, in written order, whether it has arguments or not.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SignatureEntries {
    /// The declaration's own attributes.
    pub attr_args: Vec<AttrArgs>,
    /// The attributes on a `tag`'s parameters. No other parameter takes any.
    pub param_attr_args: Vec<MemberAttrArgs>,
    /// The attributes on a record's or a collection's fields.
    pub field_attr_args: Vec<MemberAttrArgs>,
    /// The attributes on a union's members and on their fields.
    pub union_attr_args: Vec<UnionAttrArgs>,
    /// The attributes on a config's `env` entries.
    pub env_attr_args: Vec<EnvAttrArgs>,
    /// Each parameter's default, with the parameter's local.
    pub param_defaults: Vec<(LocalId, ExprId)>,
    /// Each field's default, with the field's local.
    pub field_defaults: Vec<(LocalId, ExprId)>,
}

/// The types a declaration's signature writes, each lowered once, into its signature body, where
/// name resolution resolves it (Compiler → 10. The front end → Bodies). A block body holds
/// none: its parameters' types are its signature body's. The fields are in written order, as
/// one declaration writes them: a function's return type, then its parameters, then its clauses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SignatureTypes {
    /// A function's return type.
    pub returns: Option<TypeRefId>,
    /// The type of each parameter, in [`Body::params`](super::Body::params)'s order.
    pub params: Vec<TypeRefId>,
    /// Each `requires`, `uses`, `reports` or `where` clause after the parameters.
    pub clauses: Vec<ClauseTypes>,
    /// The type of each field of a record or a collection, in
    /// [`Body::fields`](super::Body::fields)'s order.
    pub fields: Vec<TypeRefId>,
    /// Each member of a union.
    pub members: Vec<MemberTypes>,
    /// The interface an `impl` is of: `Comparable` of `impl Comparable for Version`.
    pub interface: Option<TypeRefId>,
    /// The one type a declaration is of: the type an `impl` is for, the one a newtype wraps, a
    /// constant's, a cookie's or a metric's type, or the record a `session` names.
    pub declared: Option<TypeRefId>,
    /// The type of each `env` entry of a config, in the order of
    /// [`Signature::env_entries`](crate::Signature::env_entries).
    pub env: Vec<TypeRefId>,
}

impl SignatureTypes {
    /// Every type the signature writes at its top, in written order; each one's own
    /// arguments are reached through it.
    pub fn roots(&self) -> impl Iterator<Item = TypeRefId> + '_ {
        let clauses = self.clauses.iter().flat_map(ClauseTypes::written);
        let members = self.members.iter().flat_map(|member| {
            member
                .ty
                .iter()
                .chain(member.fields.iter().map(|(_, ty)| ty))
        });
        self.returns
            .iter()
            .chain(&self.params)
            .chain(clauses)
            .chain(&self.fields)
            .chain(members)
            .chain(&self.interface)
            .chain(&self.declared)
            .chain(&self.env)
            .copied()
    }
}

/// The types of one clause, by its word: `Viewer` of `requires Viewer`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClauseTypes {
    Requires(Vec<TypeRefId>),
    Uses(Vec<TypeRefId>),
    Reports(Vec<TypeRefId>),
    Where(Vec<ConstraintTypes>),
}

/// The types of one constraint of a `where`: `T` and `Comparable` of `T is Comparable`. A half
/// lost to an error is [`TypeRef::Missing`](super::TypeRef::Missing), and the other is still its
/// own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConstraintTypes {
    /// The name it constrains: a type of its own here, since it names one of the function's own
    /// type parameters.
    pub param: TypeRefId,
    /// The interface that parameter's type must fit.
    pub interface: TypeRefId,
}

impl ClauseTypes {
    /// Every type the clause writes, in written order: `T`, `A`, `U` and `B` of
    /// `where T is A, U is B`.
    pub(crate) fn written(&self) -> impl Iterator<Item = &TypeRefId> {
        let (types, constraints): (&[TypeRefId], &[ConstraintTypes]) = match self {
            Self::Requires(types) | Self::Uses(types) | Self::Reports(types) => (types, &[]),
            Self::Where(constraints) => (&[], constraints),
        };
        let halves = constraints
            .iter()
            .flat_map(|constraint| [&constraint.param, &constraint.interface]);
        types.iter().chain(halves)
    }
}

/// The types of one member of a union: the member written as a type (`string`), or a case's
/// fields (`number radius` of `Circle(number radius)`). A case with no fields has neither. A field
/// lost to an error keeps its place, with a missing name and a
/// [`TypeRef::Missing`](super::TypeRef::Missing).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MemberTypes {
    pub ty: Option<TypeRefId>,
    pub fields: Vec<(Name, TypeRefId)>,
}

impl SignatureEntries {
    /// The name and the arguments of every attribute.
    pub fn attributes(&self) -> impl Iterator<Item = (&Name, &Option<Vec<CallArg>>)> {
        let own = self.attr_args.iter().map(|it| (&it.attr, &it.args));
        let of_params = self.param_attr_args.iter().map(|it| (&it.attr, &it.args));
        let of_fields = self.field_attr_args.iter().map(|it| (&it.attr, &it.args));
        let of_members = self.union_attr_args.iter().map(|it| (&it.attr, &it.args));
        let of_env = self.env_attr_args.iter().map(|it| (&it.attr, &it.args));
        let all = own.chain(of_params).chain(of_fields);
        all.chain(of_members).chain(of_env)
    }

    /// Returns `true` if the signature holds no attribute and no default.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.attr_args.is_empty()
            && self.param_attr_args.is_empty()
            && self.field_attr_args.is_empty()
            && self.union_attr_args.is_empty()
            && self.env_attr_args.is_empty()
            && self.param_defaults.is_empty()
            && self.field_defaults.is_empty()
    }
}
