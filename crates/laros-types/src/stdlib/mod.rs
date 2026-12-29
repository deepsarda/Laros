//! Declarative standard library signature table and lookup APIs.
//!
//! Uses a compile-time-checked Rust macro DSL so `laros-types` never depends on `laros-syntax`.

mod dsl;
mod members;
mod types;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use laros_hir::{StdId, StdKind};

pub use dsl::{
    ForeignAlias, ForeignReplacement, MemberFlags, MemberKind, MemberSig, SpecialMember, StdParam,
    StdTyExpr, StdTypeDef, StdTypeEntry,
};

use members::{CORE_5_SLICES, GLOBAL_FOREIGN_GUIDANCE};
use types::STD_TYPES;

/// Immutable, deterministic index over all registered built-in types, member signatures, and
/// foreign-language member aliases.
#[derive(Debug)]
pub struct StdLib {
    types_by_id: BTreeMap<StdId, &'static StdTypeEntry>,
    types_by_name: BTreeMap<&'static str, StdTypeDef>,
    members: BTreeMap<(&'static str, &'static str), &'static MemberSig>,
    members_by_owner: BTreeMap<&'static str, Vec<&'static MemberSig>>,
    foreign_aliases: BTreeMap<(&'static str, &'static str), ForeignAlias>,
}

impl StdLib {
    /// Returns the lazily initialized global [`StdLib`] table.
    #[must_use]
    pub fn get() -> &'static Self {
        static INSTANCE: OnceLock<StdLib> = OnceLock::new();
        INSTANCE.get_or_init(Self::build)
    }

    fn build() -> Self {
        let mut types_by_id = BTreeMap::new();
        let mut types_by_name = BTreeMap::new();

        for entry in STD_TYPES {
            assert!(
                entry.min_arity <= entry.max_arity,
                "stdlib type `{}` has min_arity {} > max_arity {}",
                entry.name,
                entry.min_arity,
                entry.max_arity
            );
            assert_eq!(
                usize::from(entry.max_arity),
                entry.type_params.len(),
                "stdlib type `{}` max_arity ({}) must match type_params.len() ({})",
                entry.name,
                entry.max_arity,
                entry.type_params.len()
            );
            assert_eq!(
                entry.default_args.len(),
                usize::from(entry.max_arity - entry.min_arity),
                "stdlib type `{}` default_args.len() ({}) must equal max_arity - min_arity ({})",
                entry.name,
                entry.default_args.len(),
                entry.max_arity - entry.min_arity
            );
            let id = StdId::of(entry.name, StdKind::Type)
                .or_else(|| StdId::of(entry.name, StdKind::Api))
                .unwrap_or_else(|| {
                    panic!(
                        "stdlib type `{}` is missing from laros_hir::StdId",
                        entry.name
                    )
                });
            let prev = types_by_id.insert(id, entry);
            assert!(
                prev.is_none(),
                "duplicate stdlib type registration for `{}`",
                entry.name
            );
            types_by_name.insert(entry.name, StdTypeDef { id, entry });
        }

        for entry in STD_TYPES {
            for default_arg in entry.default_args {
                validate_ty_expr(default_arg, &types_by_name, 0, 0, entry.name, "<default>");
            }
        }

        let mut members = BTreeMap::new();
        let mut members_by_owner: BTreeMap<&'static str, Vec<&'static MemberSig>> = BTreeMap::new();
        let mut foreign_aliases = BTreeMap::new();

        for slice in CORE_5_SLICES {
            for sig in *slice {
                let owner_def = types_by_name.get(sig.owner).unwrap_or_else(|| {
                    panic!(
                        "stdlib member `{}.{}` references unregistered owner type `{}`",
                        sig.owner, sig.name, sig.owner
                    )
                });
                let owner_param_count = owner_def.entry.type_params.len();
                let method_param_count = sig.type_params.len();

                validate_ty_expr(
                    &sig.ret,
                    &types_by_name,
                    owner_param_count,
                    method_param_count,
                    sig.owner,
                    sig.name,
                );
                for param in sig.params {
                    validate_ty_expr(
                        &param.ty,
                        &types_by_name,
                        owner_param_count,
                        method_param_count,
                        sig.owner,
                        sig.name,
                    );
                    if let Some(alt) = &param.alt_ty {
                        validate_ty_expr(
                            alt,
                            &types_by_name,
                            owner_param_count,
                            method_param_count,
                            sig.owner,
                            sig.name,
                        );
                    }
                }

                let prev = members.insert((sig.owner, sig.name), sig);
                assert!(
                    prev.is_none(),
                    "duplicate stdlib member `{}.{}`",
                    sig.owner,
                    sig.name
                );
                members_by_owner.entry(sig.owner).or_default().push(sig);
                for &foreign in sig.replaces {
                    foreign_aliases
                        .entry((sig.owner, foreign))
                        .or_insert(ForeignAlias {
                            owner: sig.owner,
                            foreign,
                            replacement: ForeignReplacement::Member(sig.name),
                        });
                }
            }
        }

        for &(owner, foreign, guidance) in GLOBAL_FOREIGN_GUIDANCE {
            assert!(
                types_by_name.contains_key(owner),
                "foreign alias `{owner}.{foreign}` references unregistered owner type `{owner}`"
            );
            foreign_aliases
                .entry((owner, foreign))
                .or_insert(ForeignAlias {
                    owner,
                    foreign,
                    replacement: ForeignReplacement::Guidance(guidance),
                });
        }

        // Verify copy_twin references and ensure no foreign alias collides with a real member.
        for sig in members.values() {
            if let Some(twin) = sig.flags.copy_twin {
                let target = members.get(&(sig.owner, twin)).unwrap_or_else(|| {
                    panic!(
                        "stdlib member `{}.{}` specifies missing copy_twin `{twin}`",
                        sig.owner, sig.name
                    )
                });
                assert_eq!(
                    target.kind,
                    MemberKind::Method,
                    "stdlib copy_twin `{}.{twin}` for `{}` must be MemberKind::Method",
                    sig.owner,
                    sig.name
                );
            }
        }

        for &(owner, foreign) in foreign_aliases.keys() {
            assert!(
                !members.contains_key(&(owner, foreign)),
                "foreign alias `{owner}.{foreign}` collides with a real stdlib member"
            );
        }

        Self {
            types_by_id,
            types_by_name,
            members,
            members_by_owner,
            foreign_aliases,
        }
    }

    /// Looks up type metadata by [`StdId`].
    #[must_use]
    pub fn lookup_type(&self, id: StdId) -> Option<&'static StdTypeEntry> {
        self.types_by_id.get(&id).copied()
    }

    /// Looks up type metadata by its declared name (e.g. `"List"`, `"Async"`).
    #[must_use]
    pub fn lookup_type_by_name(&self, name: &str) -> Option<StdTypeDef> {
        self.types_by_name.get(name).copied()
    }

    /// Iterates over every registered built-in type in deterministic [`StdId`] order.
    pub fn all_type_defs(
        &self,
    ) -> impl ExactSizeIterator<Item = (StdId, &'static StdTypeEntry)> + '_ {
        self.types_by_id.iter().map(|(&id, &entry)| (id, entry))
    }

    /// Looks up an instance property, method, or static function on `owner` (e.g. `"List"`, `"map"`).
    #[must_use]
    pub fn lookup_member(&self, owner: &str, name: &str) -> Option<&'static MemberSig> {
        self.members.get(&(owner, name)).copied()
    }

    /// Iterates over all registered members on `owner` in declaration order.
    #[must_use]
    pub fn members_of(&self, owner: &str) -> &[&'static MemberSig] {
        self.members_by_owner.get(owner).map_or(&[], Vec::as_slice)
    }

    /// Iterates over every registered member signature in deterministic `(owner, name)` order.
    pub fn all_members(&self) -> impl ExactSizeIterator<Item = &'static MemberSig> + '_ {
        self.members.values().copied()
    }

    /// Looks up a foreign-language member alias on `owner` (e.g. `("List", "push")` -> `Member("append")`).
    #[must_use]
    pub fn lookup_foreign_alias(&self, owner: &str, foreign: &str) -> Option<ForeignAlias> {
        self.foreign_aliases.get(&(owner, foreign)).copied()
    }

    /// Iterates over all registered foreign-language member aliases in deterministic order.
    pub fn all_foreign_aliases(&self) -> impl ExactSizeIterator<Item = ForeignAlias> + '_ {
        self.foreign_aliases.values().copied()
    }
}

fn validate_ty_expr(
    ty: &StdTyExpr,
    types_by_name: &BTreeMap<&'static str, StdTypeDef>,
    owner_param_count: usize,
    method_param_count: usize,
    owner: &str,
    member: &str,
) {
    match *ty {
        StdTyExpr::Prim(_) | StdTyExpr::Void | StdTyExpr::Never | StdTyExpr::SelfTy => {}
        StdTyExpr::OwnerParam(idx) => {
            assert!(
                (idx as usize) < owner_param_count,
                "stdlib `{owner}.{member}` references out-of-bounds OwnerParam({idx}) (owner has {owner_param_count})"
            );
        }
        StdTyExpr::MethodParam(idx) => {
            assert!(
                (idx as usize) < method_param_count,
                "stdlib `{owner}.{member}` references out-of-bounds MethodParam({idx}) (method has {method_param_count})"
            );
        }
        StdTyExpr::Nullable(inner) | StdTyExpr::Pii(inner) => {
            validate_ty_expr(
                inner,
                types_by_name,
                owner_param_count,
                method_param_count,
                owner,
                member,
            );
        }
        StdTyExpr::Adt { name, args } => {
            let def = types_by_name.get(name).unwrap_or_else(|| {
                panic!("stdlib `{owner}.{member}` references unknown type `{name}`")
            });
            let min = usize::from(def.entry.min_arity);
            let max = usize::from(def.entry.max_arity);
            assert!(
                args.len() >= min && args.len() <= max,
                "stdlib `{owner}.{member}` passes {} args to `{name}` (expects {min}..={max})",
                args.len()
            );
            for arg in args {
                validate_ty_expr(
                    arg,
                    types_by_name,
                    owner_param_count,
                    method_param_count,
                    owner,
                    member,
                );
            }
        }
        StdTyExpr::Fn { params, ret } => {
            for p in params {
                validate_ty_expr(
                    p,
                    types_by_name,
                    owner_param_count,
                    method_param_count,
                    owner,
                    member,
                );
            }
            validate_ty_expr(
                ret,
                types_by_name,
                owner_param_count,
                method_param_count,
                owner,
                member,
            );
        }
    }
}
