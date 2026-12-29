//! Deterministic formatting of [`Ty`] into `Box<str>` for `laros_diagnostics::Arg::Ty` and
//! union type-case tag generation (Language specification → Types → Unions → Type cases).

use std::fmt::Write as _;

use super::{Ty, TypeDefId, TypeParamId};
use crate::library::written_args;

/// Formats `ty` using canonical Laros type spelling (e.g. `List<string>`, `Map<string, number>`,
/// `(number) => void`, `Pii<string>?`). A live type is written as short as code writes it:
/// `Async<Stats>`.
#[must_use]
pub fn print_ty(ty: &Ty) -> Box<str> {
    print_ty_with(ty, |id| format!("#{}", id.0 + 1).into_boxed_str())
}

/// Formats `ty` using `param_name` to render generic type parameters (e.g. `T` in diagnostics, or
/// `#1` in canonical union tags (Language specification → Types → Unions → Type cases).
#[must_use]
pub fn print_ty_with(ty: &Ty, param_name: impl Fn(TypeParamId) -> Box<str>) -> Box<str> {
    let mut out = String::new();
    write_ty(&mut out, ty, &param_name);
    out.into_boxed_str()
}

fn write_ty(out: &mut String, ty: &Ty, param_name: &dyn Fn(TypeParamId) -> Box<str>) {
    laros_base::maybe_grow(|| match ty {
        Ty::Prim(prim) => out.push_str(prim.as_str()),
        Ty::Void => out.push_str("void"),
        Ty::Never => out.push_str("never"),
        Ty::Unknown => out.push_str("Unknown"),
        Ty::JsValue => out.push_str("JsValue"),
        Ty::SelfTy => out.push_str("Self"),
        Ty::Param(id) => out.push_str(&param_name(*id)),
        Ty::Var(var) => {
            let _ = write!(out, "?{}", var.0);
        }
        Ty::Package(pkg) => {
            if pkg.package.is_empty() {
                out.push_str(&pkg.name);
            } else {
                let _ = write!(out, "{}.{}", pkg.package, pkg.name);
            }
        }
        Ty::CatchErr(id) => {
            let _ = write!(out, "CatchErr#{}", id.0);
        }
        Ty::Nullable(inner) => {
            let needs_parens = matches!(inner.as_ref(), Ty::Fn(_));
            if needs_parens {
                out.push('(');
            }
            write_ty(out, inner, param_name);
            if needs_parens {
                out.push(')');
            }
            out.push('?');
        }
        Ty::Adt(adt) => {
            out.push_str(adt.def.name());
            let args = match adt.def {
                TypeDefId::Std(id) => written_args(id, &adt.args),
                TypeDefId::Item(_) | TypeDefId::Currency(_) => &adt.args,
            };
            if !args.is_empty() {
                out.push('<');
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_ty(out, arg, param_name);
                }
                out.push('>');
            }
        }
        Ty::Fn(fn_ty) => {
            out.push('(');
            for (i, param) in fn_ty.params.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_ty(out, param, param_name);
            }
            out.push_str(") => ");
            write_ty(out, &fn_ty.ret, param_name);
        }
        Ty::Pii(inner) => {
            out.push_str("Pii<");
            write_ty(out, inner, param_name);
            out.push('>');
        }
        Ty::Owned(inner) => {
            out.push_str("Owned<");
            write_ty(out, inner, param_name);
            out.push('>');
        }
    });
}
