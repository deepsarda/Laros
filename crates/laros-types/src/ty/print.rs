//! Deterministic formatting of [`Ty`] into `Box<str>` for `laros_diagnostics::Arg::Ty` and
//! union type-case tag generation (Language specification → Types → Unions → Type cases).

use std::fmt::Write as _;

use laros_base::ItemKind;

use super::{Ty, TypeDefId, TypeParamId};
use crate::library::{input_of_start, is_caught, written_args};
use crate::packages::{type_declared_in, written};

/// Formats `ty` using canonical Laros type spelling (e.g. `List<string>`, `Map<string, number>`,
/// `(number) => void`, `Pii<string>?`). A live type is written as short as code writes it:
/// `Async<Stats>`.
#[must_use]
pub fn print_ty(ty: &Ty) -> Box<str> {
    print_ty_with(ty, |id| format!("#{}", id.0 + 1).into_boxed_str())
}

/// `ty` as code writes it. `None` where it isn't known, or where Laros has no name for a part of it, like for a union or
/// an object that a package writes out in place, and a type parameter.
#[must_use]
pub fn as_written(ty: &Ty) -> Option<Box<str>> {
    if ty.contains_unknown() || matches!(ty, Ty::Never | Ty::Void) {
        return None;
    }
    let text = print_ty(ty);
    let is_code = |c: char| c.is_alphanumeric() || "_.,<>()=? ".contains(c);
    (text.chars().all(is_code) && !text.contains("Promise<")).then_some(text)
}

/// Formats `ty` using `param_name` to render generic type parameters (e.g. `T` in diagnostics, or
/// `#1` in canonical union tags (Language specification → Types → Unions → Type cases).
#[must_use]
pub fn print_ty_with(ty: &Ty, param_name: impl Fn(TypeParamId) -> Box<str>) -> Box<str> {
    let names = Names {
        param_name: &param_name,
        unknown: Some("Unknown"),
    };
    names.print(ty)
}

/// The same for a sentence, which never says `Unknown`: a currency that isn't known leaves `Money`, and a parameter
/// or a result of a function leaves `…`.
#[must_use]
pub(crate) fn print_known(ty: &Ty, param_name: impl Fn(TypeParamId) -> Box<str>) -> Box<str> {
    let names = Names {
        param_name: &param_name,
        unknown: None,
    };
    names.print(ty)
}

/// How to write what has no name in the type itself.
struct Names<'a> {
    param_name: &'a dyn Fn(TypeParamId) -> Box<str>,
    /// The word for a type that isn't known, if it has one.
    unknown: Option<&'static str>,
}

impl Names<'_> {
    fn print(&self, ty: &Ty) -> Box<str> {
        let mut out = String::new();
        write_ty(&mut out, ty, self);
        out.into_boxed_str()
    }
}

fn write_ty(out: &mut String, ty: &Ty, names: &Names<'_>) {
    laros_base::maybe_grow(|| match ty {
        Ty::Prim(prim) => out.push_str(prim.as_str()),
        Ty::Void => out.push_str("void"),
        Ty::Never => out.push_str("never"),
        Ty::Unknown => out.push_str(names.unknown.unwrap_or("…")),
        Ty::JsValue => out.push_str("JsValue"),
        Ty::SelfTy => out.push_str("Self"),
        Ty::Param(id) => out.push_str(&(names.param_name)(*id)),
        Ty::Var(var) => {
            let _ = write!(out, "?{}", var.0);
        }
        Ty::Nullable(inner) => {
            let needs_parens = matches!(inner.as_ref(), Ty::Fn(_));
            if needs_parens {
                out.push('(');
            }
            write_ty(out, inner, names);
            if needs_parens {
                out.push(')');
            }
            out.push('?');
        }
        Ty::Adt(adt) => {
            if let Some(input) = input_of_start(ty) {
                return write_ty(out, input, names);
            }
            // Code has no name for that one.
            let is_caught = is_caught(&adt.def);
            match adt.def.as_item() {
                _ if is_caught => out.push_str("RequestError"),
                Some(key)
                    if key.kind != ItemKind::Union && type_declared_in(&key.file).is_some() =>
                {
                    out.push_str(&written(adt.def.name()));
                }
                _ => out.push_str(adt.def.name()),
            }
            let args = match adt.def {
                TypeDefId::Std(id) => written_args(id, &adt.args),
                TypeDefId::Item(_) | TypeDefId::Currency(_) => &adt.args,
            };
            let is_left_out = names.unknown.is_none() && args.iter().any(Ty::contains_unknown);
            if !args.is_empty() && !is_left_out {
                out.push('<');
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_ty(out, arg, names);
                }
                out.push('>');
            }
            if is_caught {
                out.push_str(" | Panic");
            }
        }
        Ty::Fn(fn_ty) => {
            out.push('(');
            for (i, param) in fn_ty.params.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_ty(out, param, names);
            }
            out.push_str(") => ");
            // Laros has no promise, but only that tells it from a function that gives the value itself.
            if fn_ty.waits() {
                out.push_str("Promise<");
                write_ty(out, &fn_ty.ret, names);
                out.push('>');
            } else {
                write_ty(out, &fn_ty.ret, names);
            }
        }
        Ty::Pii(inner) => {
            out.push_str("Pii<");
            write_ty(out, inner, names);
            out.push('>');
        }
        Ty::Owned(inner) => {
            out.push_str("Owned<");
            write_ty(out, inner, names);
            out.push('>');
        }
    });
}
