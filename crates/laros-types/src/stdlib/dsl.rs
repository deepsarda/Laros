//! Declarative Rust macro DSL data types for standard library signatures
//! (`crates/laros-types/src/stdlib/`).
//!
//! No `laros-syntax` dependency is needed: signatures are expressed directly as compact,
//! compile-time-checked static structs built by `std_ty!` and `define_std_members!`.

use laros_hir::StdId;

use crate::ty::{Prim, Ty, TypeDefId, TypeParamId};

/// Compile-time type expression inside stdlib signatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdTyExpr {
    /// `string`, `number`, or `boolean`.
    Prim(Prim),
    /// `void`.
    Void,
    /// `never`.
    Never,
    /// `Self` (the receiver type).
    SelfTy,
    /// Receiver's generic type parameter by index (`T = 0`, `K = 0`, `V = 1`, `E = 1`, ...).
    OwnerParam(u32),
    /// Method's own generic type parameter by index (`U = 0`, `K = 0`, ...).
    MethodParam(u32),
    /// `T?`.
    Nullable(&'static StdTyExpr),
    /// `Name<Args...>` referring to a built-in type.
    Adt {
        name: &'static str,
        args: &'static [StdTyExpr],
    },
    /// `(Params...) => Ret`.
    Fn {
        params: &'static [StdTyExpr],
        ret: &'static StdTyExpr,
    },
    /// `Pii<T>`.
    Pii(&'static StdTyExpr),
}

impl StdTyExpr {
    /// Materializes this static type expression into a Salsa-free [`Ty`], substituting `self_ty`
    /// for [`Self::SelfTy`] and offsetting owner and method type parameters cleanly.
    #[must_use]
    pub fn to_ty(
        &self,
        self_ty: Option<&Ty>,
        owner_param_offset: u32,
        method_param_offset: u32,
    ) -> Ty {
        match *self {
            Self::Prim(p) => Ty::Prim(p),
            Self::Void => Ty::Void,
            Self::Never => Ty::Never,
            Self::SelfTy => self_ty.cloned().unwrap_or(Ty::Unknown),
            Self::OwnerParam(i) => Ty::Param(TypeParamId(owner_param_offset + i)),
            Self::MethodParam(i) => Ty::Param(TypeParamId(method_param_offset + i)),
            Self::Nullable(inner) => {
                Ty::nullable(inner.to_ty(self_ty, owner_param_offset, method_param_offset))
            }
            Self::Adt { name, args } => {
                let Some(id) = StdId::of(name, laros_hir::StdKind::Type)
                    .or_else(|| StdId::of(name, laros_hir::StdKind::Api))
                else {
                    return Ty::Unknown;
                };
                let mut lowered: Vec<Ty> = args
                    .iter()
                    .map(|a| a.to_ty(self_ty, owner_param_offset, method_param_offset))
                    .collect();
                if let Some(entry) = super::StdLib::get().lookup_type(id) {
                    let min = usize::from(entry.min_arity);
                    let max = usize::from(entry.max_arity);
                    if lowered.len() >= min && lowered.len() < max {
                        let start = lowered.len() - min;
                        for default_arg in &entry.default_args[start..] {
                            lowered.push(default_arg.to_ty(
                                self_ty,
                                owner_param_offset,
                                method_param_offset,
                            ));
                        }
                    }
                }
                if name == "Pii" {
                    return Ty::pii(lowered.into_iter().next().unwrap_or(Ty::Unknown));
                }
                if name == "Owned" {
                    return Ty::owned(lowered.into_iter().next().unwrap_or(Ty::Unknown));
                }
                Ty::adt(TypeDefId::Std(id), lowered)
            }
            Self::Fn { params, ret } => {
                let lowered_params: Box<[Ty]> = params
                    .iter()
                    .map(|p| p.to_ty(self_ty, owner_param_offset, method_param_offset))
                    .collect();
                Ty::func(
                    lowered_params,
                    ret.to_ty(self_ty, owner_param_offset, method_param_offset),
                )
            }
            Self::Pii(inner) => {
                Ty::pii(inner.to_ty(self_ty, owner_param_offset, method_param_offset))
            }
        }
    }
}

/// Kind of built-in member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MemberKind {
    /// Property read with no parentheses (e.g. `list.length`, `map.keys`).
    Property,
    /// Instance method that returns a value without mutating the receiver (e.g. `list.appended(x)`).
    Method,
    /// Instance method that updates a `mut` variable in place (e.g. `list.append(x)`).
    MutatingMethod,
    /// Static/associated function on the type name (e.g. `List.range(from, to)`, `number.parse(text)`).
    StaticFn,
}

/// Per-entry metadata flags (Language specification → Types → Generics → Where a type parameter can't go).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MemberFlags {
    /// Masks values by their real type (e.g. `log.info`).
    pub masks_by_type: bool,
    /// Decodes values by their real type (e.g. `json.parse<T>`).
    pub decodes_by_type: bool,
    /// Sends values outside Laros code (e.g. `http`, npm packages).
    pub leaves_laros_code: bool,
    /// Requires a pure callback argument (e.g. `filter`, `sortedBy`).
    pub pure_callback: bool,
    /// Whether the callback may take an optional second `number` index parameter
    /// (e.g. `List.map((T x, number i) => ...)`).
    pub optional_index_param: bool,
    /// Mutating method paired with a copying twin name (e.g. `append` <-> `appended`).
    pub copy_twin: Option<&'static str>,
}

/// Marker for built-in members whose typing cannot be expressed as a single static signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpecialMember {
    /// `List.sum()` — works on `number`, units, and `Money<C>` of one known currency; rejects
    /// `List<Money<Currency>>` pointing to `sumIn`.
    ListSum,
    /// `List.join(separator)` — works on `List<string>` or `List<number>`.
    ListJoin,
    /// `List.sorted()` / `min()` / `max()` — requires `T is Comparable`.
    RequiresComparable,
    /// `record.with(field: value, ...)` — typed from the record's fields.
    RecordWith,
    /// `newtype.value` — returns the newtype's inner type.
    NewtypeValue,
}

/// One parameter of a stdlib member signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StdParam {
    pub name: &'static str,
    pub ty: StdTyExpr,
    /// Optional parameter with a default value (passed by name or omitted).
    pub has_default: bool,
    /// Alternative accepted type (e.g. `string or Regex` on `string.includes`).
    pub alt_ty: Option<StdTyExpr>,
}

/// One member signature attached to a built-in type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberSig {
    pub owner: &'static str,
    pub name: &'static str,
    pub kind: MemberKind,
    /// Names of this member's own generic type parameters (e.g. `["U"]` for `List.map`).
    pub type_params: &'static [&'static str],
    pub params: &'static [StdParam],
    pub ret: StdTyExpr,
    /// Foreign-language names that map to this member (from the spec's "Replaces" column).
    pub replaces: &'static [&'static str],
    pub flags: MemberFlags,
    pub special: Option<SpecialMember>,
}

/// What a foreign-language member alias points to in Laros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForeignReplacement {
    /// Direct Laros member name on the same owner (e.g. `"append"` for `List.push`).
    Member(&'static str),
    /// Human-readable prose guidance when no single member name replaces it (e.g. `toString`, `clone`).
    Guidance(&'static str),
}

/// A foreign-language member alias mapped back to its Laros owner and replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForeignAlias {
    pub owner: &'static str,
    pub foreign: &'static str,
    pub replacement: ForeignReplacement,
}

/// Static registration entry for a built-in type's arity, defaults, and interface metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StdTypeEntry {
    pub name: &'static str,
    /// Type parameter names in declaration order.
    pub type_params: &'static [&'static str],
    /// Minimum number of type arguments required when written.
    pub min_arity: u8,
    /// Maximum number of type arguments accepted when written.
    pub max_arity: u8,
    /// Default types for omitted trailing type arguments (length == `max_arity - min_arity`).
    pub default_args: &'static [StdTyExpr],
    /// Whether this entry is a built-in `interface` (`Comparable`, `Live`).
    pub is_interface: bool,
    /// Whether this interface can appear in a `where T is I` clause (`Comparable` = true,
    /// `Live` = false).
    pub is_constraint: bool,
    /// Whether this entry ships in a later version (`Component`, `Breaker`, `Locale`).
    pub is_later: bool,
}

/// Resolved built-in type definition pairing its [`StdId`] with its metadata entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StdTypeDef {
    pub id: StdId,
    pub entry: &'static StdTypeEntry,
}

/// Builds a [`StdTyExpr`] concisely inside stdlib signature tables.
#[macro_export]
macro_rules! std_ty {
    (( $($inner:tt)+ )) => {
        $crate::std_ty!($($inner)+)
    };
    (string) => {
        $crate::stdlib::StdTyExpr::Prim($crate::ty::Prim::String)
    };
    (number) => {
        $crate::stdlib::StdTyExpr::Prim($crate::ty::Prim::Number)
    };
    (boolean) => {
        $crate::stdlib::StdTyExpr::Prim($crate::ty::Prim::Boolean)
    };
    (void) => {
        $crate::stdlib::StdTyExpr::Void
    };
    (never) => {
        $crate::stdlib::StdTyExpr::Never
    };
    (Self) => {
        $crate::stdlib::StdTyExpr::SelfTy
    };
    (@owner $idx:expr) => {
        $crate::stdlib::StdTyExpr::OwnerParam($idx)
    };
    (@meth $idx:expr) => {
        $crate::stdlib::StdTyExpr::MethodParam($idx)
    };
    (? $inner:tt) => {
        $crate::stdlib::StdTyExpr::Nullable(&$crate::std_ty!($inner))
    };
    (Pii < $($inner:tt)+ >) => {
        $crate::stdlib::StdTyExpr::Pii(&$crate::std_ty!($($inner)+))
    };
    (fn ( $($param:tt),* $(,)? ) -> $ret:tt) => {
        $crate::stdlib::StdTyExpr::Fn {
            params: &[$($crate::std_ty!($param)),*],
            ret: &$crate::std_ty!($ret),
        }
    };
    ($name:ident < $($arg:tt),+ $(,)? >) => {
        $crate::stdlib::StdTyExpr::Adt {
            name: stringify!($name),
            args: &[$($crate::std_ty!($arg)),+],
        }
    };
    ($name:ident) => {
        $crate::stdlib::StdTyExpr::Adt {
            name: stringify!($name),
            args: &[],
        }
    };
}

/// Declares a grouped slice of [`MemberSig`] entries sharing one `owner`.
macro_rules! define_std_members {
    (
        owner: $owner:expr,
        members: [
            $(
                {
                    name: $name:expr,
                    kind: $kind:ident,
                    $(tparams: [$($tp:literal),* $(,)?],)?
                    params: [$(($pname:literal : $pty:tt $(= $def:ident)? $(| $alt:tt)?)),* $(,)?],
                    ret: $ret:tt,
                    $(replaces: [$($rep:literal),* $(,)?],)?
                    $(flags: { $($fk:ident : $fv:expr),* $(,)? },)?
                    $(special: $special:ident,)?
                }
            ),* $(,)?
        ]
    ) => {
        &[$(
            $crate::stdlib::MemberSig {
                owner: $owner,
                name: $name,
                kind: $crate::stdlib::MemberKind::$kind,
                type_params: &[$($($tp),*)?],
                params: &[$(
                    $crate::stdlib::StdParam {
                        name: $pname,
                        ty: $crate::std_ty!($pty),
                        has_default: define_std_members!(@is_default $($def)?),
                        alt_ty: define_std_members!(@opt_ty $($alt)?),
                    }
                ),*],
                ret: $crate::std_ty!($ret),
                replaces: &[$($($rep),*)?],
                flags: $crate::stdlib::MemberFlags {
                    $($($fk: $fv,)*)?
                    ..define_std_members!(@default_flags)
                },
                special: define_std_members!(@opt_special $($special)?),
            }
        ),*]
    };
    (@is_default) => { false };
    (@is_default default) => { true };
    (@opt_ty) => { None };
    (@opt_ty $alt:tt) => { Some($crate::std_ty!($alt)) };
    (@opt_special) => { None };
    (@opt_special $s:ident) => { Some($crate::stdlib::SpecialMember::$s) };
    (@default_flags) => {
        $crate::stdlib::MemberFlags {
            masks_by_type: false,
            decodes_by_type: false,
            leaves_laros_code: false,
            pure_callback: false,
            optional_index_param: false,
            copy_twin: None,
        }
    };
}

pub(crate) use define_std_members;
