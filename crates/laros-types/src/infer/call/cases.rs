//! Calls of the library's functions by their name alone, and what a case of a union is given.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::T015;
use laros_hir::{CallArg, Expr, ExprId, LibraryFile, LibraryOwner, Literal, StdId, TypeRefId};

use crate::cases::Union;
use crate::decl::DeclDb;
use crate::fits::{FitSite, std_adt_named};
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::expr::said_by;
use super::super::text::{mistake_in_regex, written_as_text};
use super::TypeParams;
use super::args::{AskedParam, with_param_types};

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
        if self.library_record(std_id).is_some() {
            return self.call_library_record(expr_id, std_id, args, expected);
        }
        if let Some(case) = self.case_named_like(std_id, expected) {
            return self.call_named_case(expr_id, case, args, None);
        }

        let name = std_id.name();

        if name == "send" {
            return self.call_send(expr_id, args);
        }

        if name == "report" {
            return self.call_report(expr_id, args);
        }

        if name == "Map" {
            self.emit_expr(expr_id, T015::MapCall {});
            self.read_args(args);
            return Ty::Unknown;
        }

        if std_id == StdId::ACTION || std_id == StdId::FORM_FOR {
            return self.call_with_task(expr_id, callee, std_id, type_args, args, expected);
        }

        if name == "regex" && self.is_pattern_from_elsewhere(args) {
            self.read_args(args);
            return std_adt_named("Regex", []);
        }

        if name == "redirect" {
            self.check_redirect(callee);
        }

        let name = Name::new(name);
        // `Set("rust", "web")`: the file of a type has the function that makes one, under the type's own name.
        let forms = [LibraryOwner::Everywhere, LibraryOwner::Std(std_id)]
            .map(|owner| LibraryFile::forms(owner, &name, false))
            .concat();
        if let Some(ret) = self.call_library(
            expr_id, callee, &name, forms, None, type_args, args, expected,
        ) {
            if let Some(first) = args.first() {
                self.check_names_of_form_fields(first.value, &ret);
            }
            if std_id == StdId::MONEY {
                self.check_amount(args, &ret);
            }
            return ret;
        }
        // The type's name around its text: `PlainDate("2026-10-03")`.
        let ty = Ty::std_adt(std_id, []);
        if let [arg] = args
            && arg.name.is_none()
            && written_as_text(&ty).is_some()
        {
            let _ = self.check_expr(arg.value, &ty, FitSite::Normal);
            return ty;
        }
        // `Currency(Usd)`, as with a union of a project.
        if Union::of(self.db, &ty).is_some() {
            return self.call_union(expr_id, TypeDefId::Std(std_id), type_args, args, expected);
        }
        // Nothing else can be called: a module, a component, any other type.
        let ty = self.type_expr(callee, None);
        self.call_fn_value(expr_id, name.as_str(), &ty, args)
    }

    /// Whether the pattern or a flag of a `regex(…)` isn't written right there, where it can be checked, and says so.
    /// Of a pattern that is, it says what's wrong with it (Language specification → Modules → The pattern passed to
    /// regex).
    fn is_pattern_from_elsewhere(&mut self, args: &[CallArg]) -> bool {
        let mut is_from_elsewhere = false;
        for (at, arg) in args.iter().enumerate() {
            let name = arg.name.as_ref().map(Name::as_str);
            let goes_to = name.or_else(|| (at == 0).then_some("pattern"));
            match (&self.body.exprs[arg.value], goes_to) {
                (Expr::Lit(Literal::String(pattern)), Some("pattern")) => {
                    if let Some(mistake) = mistake_in_regex(pattern) {
                        self.emit_expr(arg.value, mistake);
                    }
                    continue;
                }
                (Expr::Lit(_), _) => continue,
                (_, Some("pattern")) => self.emit_expr(arg.value, T015::PatternNotWritten {}),
                (_, Some(name @ ("ignoreCase" | "multiline" | "dotAll"))) => {
                    self.emit_expr(arg.value, T015::FlagNotWritten { name });
                }
                // An option without its name has an error about that.
                (_, Some(_) | None) => continue,
            }
            is_from_elsewhere = true;
        }
        is_from_elsewhere
    }

    /// Checks the fields of a case of the union `of`. Where the expected type is that union, it says its
    /// type parameters, and the fields say what it leaves open.
    pub(in crate::infer) fn check_case(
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
        let params = fields.into_iter();
        let params = params.map(|(name, ty)| AskedParam::new(name, ty, false));
        let params: Vec<_> = params.collect();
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
}
