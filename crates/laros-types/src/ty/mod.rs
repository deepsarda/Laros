//! Salsa-free, lifetime-free, deterministic type representation for Laros
//! (Compiler → 11. Type checking → Types, as data).

mod def_id;
mod label;
mod print;

use std::cell::Cell;
use std::sync::Arc;

use laros_hir::StdId;

pub use def_id::TypeDefId;
pub(crate) use def_id::library_type;
pub(crate) use print::print_known;
pub use print::{as_written, print_ty, print_ty_with};

/// Primitive scalar types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Prim {
    String,
    Number,
    Boolean,
}

impl Prim {
    /// The Laros keyword spelling of this primitive.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Number => "number",
            Self::Boolean => "boolean",
        }
    }
}

/// Index of a declaration's generic type parameter (`0`, `1`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeParamId(pub u32);

/// Body-local inference variable used while inferring a single body.
/// Must never escape `infer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InferVar(pub u32);

/// The most parts a type can have. A declaration that passes its type parameter on twice, as in `Next<Two<T, T>>`, has
/// twice as many at each step, so a short text can make a type that no walk gets to the end of.
const MOST_PARTS: u32 = 10_000;

/// What a type holds at any depth, as bits.
type Holds = u8;
const UNKNOWN: Holds = 1;
const PARAM: Holds = 1 << 1;
const VAR: Holds = 1 << 2;
const SELF_TY: Holds = 1 << 3;
const LABEL: Holds = 1 << 4;
const TOO_LARGE: Holds = 1 << 5;

/// What's inside a type. Inference asks for it at each level it builds a type up by, so [`AdtTy`] and [`FnTy`] keep
/// the answer. Walking the type each time takes time quadratic in its depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Inside {
    holds: Holds,
    /// How many types it's made of, together with itself.
    size: u32,
}

impl Inside {
    /// Of a type made of those `parts`.
    fn of<'a>(parts: impl IntoIterator<Item = &'a Ty>) -> Self {
        let alone = Self { holds: 0, size: 1 };
        parts
            .into_iter()
            .map(Ty::inside)
            .fold(alone, |all, part| Self {
                holds: all.holds | part.holds,
                size: all.size.saturating_add(part.size),
            })
    }

    /// Of a type that had more than [`MOST_PARTS`], and has `count` times `Unknown` in their place.
    const fn of_a_cut_one(count: usize) -> Self {
        Self {
            holds: UNKNOWN | TOO_LARGE,
            size: 1 + count as u32,
        }
    }
}

/// Applied nominal type (`List<string>`, `User`, `Money<Inr>`, `Result<T, E>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AdtTy {
    pub def: TypeDefId,
    pub args: Box<[Ty]>,
    inside: Inside,
}

/// Whose function it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FnOf {
    Laros,
    /// One of JavaScript, which a package calls or hands out. One that `waits` gives a promise of its value, and only
    /// one that's marked `@nothrow` never `throws`.
    Package {
        waits: bool,
        throws: bool,
    },
}

/// Function type (`(number, string) => boolean`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FnTy {
    pub params: Box<[Ty]>,
    pub ret: Ty,
    pub of: FnOf,
    inside: Inside,
}

impl FnTy {
    /// Whether it's one of JavaScript.
    pub(crate) fn is_foreign(&self) -> bool {
        self.of != FnOf::Laros
    }

    /// Whether it gives a promise of its value, as only one of JavaScript does.
    pub(crate) fn waits(&self) -> bool {
        matches!(self.of, FnOf::Package { waits: true, .. })
    }

    /// Whether Laros code that's handed it gets a `Result` from it, though its type doesn't say so.
    pub(crate) fn throws(&self) -> bool {
        matches!(self.of, FnOf::Package { throws: true, .. })
    }
}

/// Position-free, Salsa-free Laros type.
///
/// Compound/recursive variants are wrapped in `Arc` so cloning a `Ty` is cheap and the enum stays
/// compact. No byte offsets, spans, lifetimes, or global interners exist anywhere in `Ty`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ty {
    Prim(Prim),
    Void,
    Never,
    Unknown,
    /// A value from JavaScript that Laros doesn't know the shape of (API reference → 7.3 → `JsValue`).
    JsValue,
    SelfTy,
    Param(TypeParamId),
    Var(InferVar),
    /// Always constructed via [`Ty::nullable`], which flattens `T??` to `T?` and preserves
    /// `Unknown` and `Never`.
    Nullable(Arc<Ty>),
    Adt(Arc<AdtTy>),
    Fn(Arc<FnTy>),
    /// Always constructed via [`Ty::pii`], which writes each labeled type in one way.
    Pii(Arc<Ty>),
    Owned(Arc<Ty>),
}

impl Ty {
    pub const STRING: Self = Self::Prim(Prim::String);
    pub const NUMBER: Self = Self::Prim(Prim::Number);
    pub const BOOLEAN: Self = Self::Prim(Prim::Boolean);

    /// Constructs a nullable type, flattening nested `Nullable` (`T??` -> `T?`) and preserving
    /// `Unknown`. `Never` is wrapped as `Nullable(Never)` because `never?` is inhabited by `null`.
    #[must_use]
    pub fn nullable(inner: Self) -> Self {
        match inner {
            Self::Nullable(_) | Self::Unknown => inner,
            other @ (Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Adt(_)
            | Self::Fn(_)
            | Self::Pii(_)
            | Self::Owned(_)) => Self::Nullable(Arc::new(other)),
        }
    }

    /// The type without its `?`.
    #[must_use]
    pub fn behind_null(&self) -> &Self {
        if let Self::Nullable(inner) = self {
            inner
        } else {
            self
        }
    }

    /// Whether it's a live type, whose values change by themselves. An `Async<T>?`, which may be missing, isn't one.
    #[must_use]
    pub fn is_live(&self) -> bool {
        matches!(self, Self::Adt(adt) if matches!(adt.def, TypeDefId::Std(id) if id.is_live()))
    }

    /// Constructs an applied nominal type.
    #[must_use]
    pub fn adt(def: TypeDefId, args: impl Into<Box<[Self]>>) -> Self {
        let mut args: Box<[Self]> = args.into();
        let mut inside = Inside::of(&args);
        if inside.size > MOST_PARTS {
            args.fill(Self::Unknown);
            inside = Inside::of_a_cut_one(args.len());
        }
        Self::Adt(Arc::new(AdtTy { def, args, inside }))
    }

    /// Constructs a standard library nominal type with arguments.
    #[must_use]
    pub fn std_adt(id: StdId, args: impl Into<Box<[Self]>>) -> Self {
        Self::adt(TypeDefId::Std(id), args)
    }

    /// Constructs a function type.
    #[must_use]
    pub fn func(params: impl Into<Box<[Self]>>, ret: Self) -> Self {
        Self::function(params.into(), ret, FnOf::Laros)
    }

    pub(crate) fn function(mut params: Box<[Self]>, mut ret: Self, of: FnOf) -> Self {
        let mut inside = Inside::of(params.iter().chain([&ret]));
        if inside.size > MOST_PARTS {
            params.fill(Self::Unknown);
            ret = Self::Unknown;
            inside = Inside::of_a_cut_one(params.len() + 1);
        }
        Self::Fn(Arc::new(FnTy {
            params,
            ret,
            of,
            inside,
        }))
    }

    /// Wraps a type in `Owned<T>`.
    #[must_use]
    pub fn owned(inner: Self) -> Self {
        match inner {
            Self::Unknown => Self::Unknown,
            other @ (Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_)
            | Self::Nullable(_)
            | Self::Adt(_)
            | Self::Fn(_)
            | Self::Pii(_)
            | Self::Owned(_)) => Self::Owned(Arc::new(other)),
        }
    }

    /// `UserId` of an `Owned<UserId>`, and `UserId?` where that may be `null`.
    #[must_use]
    pub fn without_owner(&self) -> Self {
        if let Self::Owned(inner) = self {
            inner.as_ref().clone()
        } else if let Self::Nullable(inner) = self {
            Self::nullable(inner.without_owner())
        } else {
            self.clone()
        }
    }

    /// Returns `true` if this type is directly `Unknown`.
    #[must_use]
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }

    fn inside(&self) -> Inside {
        let holds = match self {
            Self::Adt(adt) => return adt.inside,
            Self::Fn(fn_ty) => return fn_ty.inside,
            Self::Nullable(inner) | Self::Owned(inner) => {
                return laros_base::maybe_grow(|| Inside::of([&**inner]));
            }
            Self::Pii(inner) => {
                let mut inside = laros_base::maybe_grow(|| Inside::of([&**inner]));
                inside.holds |= LABEL;
                return inside;
            }
            Self::Unknown => UNKNOWN,
            Self::Param(_) => PARAM,
            Self::Var(_) => VAR,
            Self::SelfTy => SELF_TY,
            Self::Prim(_) | Self::Void | Self::Never | Self::JsValue => 0,
        };
        Inside { holds, size: 1 }
    }

    fn holds(&self) -> Holds {
        self.inside().holds
    }

    /// The type parameter that it mentions first, at any depth.
    pub(crate) fn first_param(&self) -> Option<TypeParamId> {
        let first = Cell::new(None);
        self.any_node(&|it| {
            if let Self::Param(param) = it {
                first.set(Some(*param));
            }
            first.get().is_some()
        });
        first.get()
    }

    pub(crate) fn any_node(&self, pred: &impl Fn(&Self) -> bool) -> bool {
        laros_base::maybe_grow(|| {
            if pred(self) {
                return true;
            }
            match self {
                Self::Prim(_)
                | Self::Void
                | Self::Never
                | Self::Unknown
                | Self::JsValue
                | Self::SelfTy
                | Self::Param(_)
                | Self::Var(_) => false,
                Self::Nullable(inner) | Self::Pii(inner) | Self::Owned(inner) => {
                    inner.any_node(pred)
                }
                Self::Adt(adt) => adt.args.iter().any(|a| a.any_node(pred)),
                Self::Fn(fn_ty) => {
                    fn_ty.params.iter().any(|p| p.any_node(pred)) || fn_ty.ret.any_node(pred)
                }
            }
        })
    }

    /// Returns `true` if `Unknown` appears anywhere inside this type at any depth
    /// (Compiler → 11. Type checking → Types, as data: no mismatch is reported when either side holds `Unknown`).
    #[must_use]
    pub fn contains_unknown(&self) -> bool {
        self.holds() & UNKNOWN != 0
    }

    /// Whether it or a part of it had too many parts, which are `Unknown` now.
    pub(crate) fn is_too_large(&self) -> bool {
        self.holds() & TOO_LARGE != 0
    }

    /// Returns `true` if this type mentions any generic `TypeParamId` at any depth.
    #[must_use]
    pub fn contains_param(&self) -> bool {
        self.holds() & PARAM != 0
    }

    /// Returns `true` if this type mentions the label `Pii` at any depth. The fields of a record aren't looked at.
    #[must_use]
    pub(crate) fn contains_label(&self) -> bool {
        self.holds() & LABEL != 0
    }

    /// Returns `true` if this type mentions any body-local `InferVar` at any depth.
    #[must_use]
    pub fn contains_var(&self) -> bool {
        self.holds() & VAR != 0
    }

    /// Returns `true` if this type mentions any `SelfTy` at any depth.
    #[must_use]
    pub fn contains_self(&self) -> bool {
        self.holds() & SELF_TY != 0
    }

    /// This type with a `change` of each of its parts: what stands behind a `?`, a label or an `Owned`, the type
    /// arguments, and what a function takes and gives. One without parts stays the same.
    pub(crate) fn map_parts(&self, change: impl Fn(&Self) -> Self) -> Self {
        laros_base::maybe_grow(|| match self {
            Self::Nullable(inner) => Self::nullable(change(inner)),
            Self::Pii(inner) => Self::pii(change(inner)),
            Self::Owned(inner) => Self::owned(change(inner)),
            Self::Adt(adt) => {
                let args: Box<[Self]> = adt.args.iter().map(change).collect();
                Self::adt(adt.def.clone(), args)
            }
            Self::Fn(function) => {
                let params = function.params.iter().map(&change).collect();
                Self::function(params, change(&function.ret), function.of)
            }
            Self::Prim(_)
            | Self::Void
            | Self::Never
            | Self::Unknown
            | Self::JsValue
            | Self::SelfTy
            | Self::Param(_)
            | Self::Var(_) => self.clone(),
        })
    }

    /// Substitutes `TypeParamId(i)` with `args[i]` when in range. A part without one stays the same.
    #[must_use]
    pub fn subst_params(&self, args: &[Self]) -> Self {
        if args.is_empty() || !self.contains_param() {
            return self.clone();
        }
        if let Self::Param(id) = self {
            return args.get(id.0 as usize).unwrap_or(self).clone();
        }
        self.map_parts(|part| part.subst_params(args))
            .or_its_stream()
    }

    /// The state of a run that gives a stream is that stream, with the run's errors: a `Stream<C, E>` for the
    /// `Async<T, E, S>` that the library declares, where `T` is a `Stream<C>` (API reference → 10.2).
    fn or_its_stream(self) -> Self {
        if let Self::Adt(state) = &self
            && state.def.is_std_named("Async")
            && let [Self::Adt(value), error, ..] = &state.args[..]
            && value.def.is_std_named("Stream")
            && let [chunk, ..] = &value.args[..]
        {
            return Self::adt(value.def.clone(), [chunk.clone(), error.clone()]);
        }
        self
    }

    /// Substitutes every occurrence of [`Self::SelfTy`] with `self_ty`. A part without one stays the same.
    #[must_use]
    pub fn subst_self(&self, self_ty: &Self) -> Self {
        if !self.contains_self() {
            return self.clone();
        }
        if matches!(self, Self::SelfTy) {
            return self_ty.clone();
        }
        self.map_parts(|part| part.subst_self(self_ty))
    }

    /// What the type of a member is in an `object`, which gives it type arguments and is what JavaScript calls `this`.
    #[must_use]
    pub(crate) fn in_object(&self, object: &Self) -> Self {
        let args: &[Self] = if let Self::Adt(adt) = object {
            &adt.args
        } else {
            &[]
        };
        self.subst_params(args).subst_self(object)
    }

    /// Substitutes body-local [`InferVar`]s using `resolve`. Used when finalizing `InferenceResult`
    /// so no `Ty::Var` escapes `infer`.
    #[must_use]
    pub fn subst_vars(&self, resolve: &impl Fn(InferVar) -> Option<Self>) -> Self {
        if !self.contains_var() {
            return self.clone();
        }
        if let Self::Var(var) = self {
            // What it stands for may be a variable again.
            let resolved = laros_base::maybe_grow(|| resolve(*var));
            return resolved.unwrap_or_else(|| self.clone());
        }
        self.map_parts(|part| part.subst_vars(resolve))
    }
}
