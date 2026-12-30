//! Calls of the library's functions by their name alone, unified `Ok`/`Err` constructors, and bare union case
//! calls.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T014, T015, T018};
use laros_hir::{CallArg, Expr, ExprId, LibraryFile, LibraryOwner, Path, StdId, TypeRefId};

use crate::decl::DeclDb;
use crate::fits::{FitSite, std_adt_named};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::expr::said_by;
use super::super::text::written_as_text;
use super::TypeParams;
use super::args::with_param_types;

impl InferCtx<'_> {
    pub(in crate::infer::call) fn call_std(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        std_id: StdId,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let name = std_id.name();

        if name == "send" {
            if let Some(together) = &self.scope.together {
                let callee = together.callee().to_owned();
                self.emit_expr(expr_id, T018::SendTogether { callee });
            }
            // What it takes depends on the function that it's in, so no file of the library declares it.
            self.read_args(args);
            return Ty::Prim(Prim::Boolean);
        }

        if name == "Map" {
            self.emit_expr(expr_id, T015::MapCall {});
            self.read_args(args);
            return Ty::Unknown;
        }

        if name == "Some" {
            self.emit_expr(expr_id, T014::UseSomeNull {});
            self.read_args(args);
            return Ty::Unknown;
        }

        if std_id == StdId::ACTION || std_id == StdId::FORM_FOR {
            return self.call_with_task(expr_id, std_id, args, expected);
        }

        if name == "regex" && self.is_pattern_from_elsewhere(args) {
            self.read_args(args);
            return std_adt_named("Regex", []);
        }

        let name = Name::new(name);
        // `Set("rust", "web")`: the file of a type has the function that makes one, under the type's own name.
        let forms = [LibraryOwner::Everywhere, LibraryOwner::Std(std_id)]
            .map(|owner| LibraryFile::forms(owner, &name, false))
            .concat();
        if let Some(ret) = self.call_library(
            expr_id, callee, &name, forms, None, type_args, args, expected,
        ) {
            return ret;
        }
        // The type's name around its text: `PlainDate("2026-10-03")`.
        let ty = std_adt_named(name.as_str(), []);
        if let [arg] = args
            && arg.name.is_none()
            && written_as_text(&ty).is_some()
        {
            let _ = self.check_expr(arg.value, &ty, FitSite::Normal);
            return ty;
        }
        self.read_args(args);
        Ty::Unknown
    }

    /// Whether the pattern or a flag of a `regex(…)` isn't written right there, where it can be checked, and says so
    /// (Language specification → Modules → The pattern passed to regex).
    fn is_pattern_from_elsewhere(&mut self, args: &[CallArg]) -> bool {
        let mut is_from_elsewhere = false;
        for (at, arg) in args.iter().enumerate() {
            if let Expr::Lit(_) | Expr::Missing = self.body.exprs[arg.value] {
                continue;
            }
            let name = arg.name.as_ref().map(Name::as_str);
            match name.or_else(|| (at == 0).then_some("pattern")) {
                Some("pattern") => self.emit_expr(arg.value, T015::PatternNotWritten {}),
                Some(name @ ("ignoreCase" | "multiline" | "dotAll")) => {
                    self.emit_expr(arg.value, T015::FlagNotWritten { name });
                }
                // An option without its name has an error about that.
                Some(_) | None => continue,
            }
            is_from_elsewhere = true;
        }
        is_from_elsewhere
    }

    /// Checks the fields of a case of the union `of`. Where the expected type is that union, it says its
    /// type parameters, and the fields say what it leaves open.
    pub(in crate::infer::call) fn check_case(
        &mut self,
        expr_id: ExprId,
        case: &str,
        of: &Ty,
        fields: Vec<(Name, Ty)>,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) {
        if let Some(expected) = said_by(expected) {
            self.unifier.solve_vars(of, expected);
        }
        let params: Vec<(Name, Ty, bool)> = fields
            .into_iter()
            .map(|(name, ty)| (name, ty, false))
            .collect();
        let mut read = BTreeMap::new();
        if let Ty::Adt(adt) = of
            && let Some(key) = adt.def.key()
        {
            let signature = self.db.signature(key);
            let type_params = TypeParams {
                of: case,
                params: signature.type_params(),
                tys: &adt.args,
                without_code: None,
            };
            let values = with_param_types(&params, args);
            for mistake in self.solve_type_params(&type_params, &values, &mut read) {
                self.emit_expr(expr_id, mistake);
            }
        }
        self.check_args(expr_id, case, &params, args, &read);
    }

    pub(in crate::infer::call) fn call_bare_case(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        path: &Path,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let Some(case_name) = path.segments.last() else {
            return Ty::Unknown;
        };
        let cname = case_name.as_str();
        let resolved_exp = expected.map(|e| self.unifier.resolve_deep(e));

        if let Some(exp) = &resolved_exp
            && let Ty::Adt(adt) = exp.behind_null()
            && let Some((member_idx, case_ty, fields)) =
                self.lookup_union_member(&adt.def, &adt.args, cname)
        {
            self.cases.insert(expr_id, (adt.def.clone(), member_idx));
            if fields.is_empty() && args.is_empty() {
                self.emit_expr(
                    expr_id,
                    T015::FieldlessCaseCall {
                        case: case_name.clone(),
                    },
                );
            } else {
                self.check_case(expr_id, cname, &case_ty, fields, args, None);
            }
            return case_ty;
        }

        let Some(exp) = resolved_exp else {
            self.emit_expr(
                callee,
                T010::UnreadableBareCase {
                    case: case_name.clone(),
                },
            );
            self.read_args(args);
            return Ty::Unknown;
        };
        if exp.contains_unknown() || exp.contains_var() || self.has_lost_part(&exp) {
            self.read_args(args);
            return Ty::Unknown;
        }
        self.emit_expr(
            expr_id,
            T010::Mismatch {
                found: Arg::Ty(cname.into()),
                expected: Arg::Ty(self.print_ty(&exp)),
            },
        );
        self.read_args(args);
        Ty::Unknown
    }
}
