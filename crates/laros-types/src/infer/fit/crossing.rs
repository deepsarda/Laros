//! Values that go into a package or come out of one, and what's wrong with one that can't (API reference → 7.3 →
//! Building a package's object, and receiving into your types). What `http` sends to another service leaves the same
//! way (API reference → 7.1).

use laros_base::Name;
use laros_diagnostics::messages::{T010, T020, T045};
use laros_diagnostics::{Arg, Message};
use laros_hir::{Body, BodyKind, CallArg, Expr, ExprId};

use crate::fits::{
    Border, FitSite, Misfit, Why, across, as_function, as_given, as_held, as_result_ty, fits,
    is_of_javascript, label_in, needed_of, password_in, std_adt_named,
};
use crate::packages::is_of_a_package;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::member::written_path;

impl InferCtx<'_> {
    /// Whether `value` is given to a package or to another service, which get no label.
    pub(in crate::infer) fn goes_out(&self, value: ExprId) -> bool {
        self.joined.contains(&value) || self.sent.contains(&value)
    }

    /// Notes that `args` are passed on by a call that may have the text of a `Password`, also in an object that's
    /// written right there (API reference → 4.2 `Password`).
    pub(in crate::infer) fn pass_on(&mut self, args: &[CallArg]) {
        let mut left: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
        while let Some(value) = left.pop() {
            self.passed_on.insert(value);
            left.extend(written_entries(self.body, value));
            if let Expr::Record { fields, .. } = &self.body.exprs[value] {
                left.extend(fields.iter().map(|(_, value)| value));
            }
        }
    }

    /// Checks that the text which `call` takes out of a `password` is passed straight on.
    pub(in crate::infer) fn check_passed_on(&mut self, call: ExprId, password: Option<ExprId>) {
        if self.passed_on.contains(&call) {
            return;
        }
        let password = password.and_then(|it| written_path(self.body, it));
        let password = password.unwrap_or_else(|| "password".to_owned());
        self.emit_expr(call, T010::PasswordRevealed { password });
    }

    /// The error for a `value` of the type `ty` that is a `Password` or holds one, and goes out.
    pub(in crate::infer) fn password_that_goes_out(
        &self,
        value: ExprId,
        ty: &Ty,
    ) -> Option<Message> {
        if !self.goes_out(value) {
            return None;
        }
        let path = password_in(self.db, ty)?;
        if path.is_empty() {
            return Some(T010::PasswordLeaves {}.into());
        }
        let path: Vec<&str> = path.iter().map(Name::as_str).collect();
        let field = path.join(".");
        let password = match written_path(self.body, value) {
            Some(value) => format!("{value}.{field}"),
            None => field.clone(),
        };
        let ty = Arg::Ty(self.print_ty(ty));
        let error = T010::PasswordInside {
            ty,
            field,
            password,
        };
        Some(error.into())
    }

    /// Where the `value`, of the type `from`, crosses if a `to` is expected of it.
    pub(in crate::infer) fn border_of(&self, value: ExprId, from: &Ty, to: &Ty) -> Border {
        if self.goes_to_the_database(value) {
            return Border::IntoDatabase;
        }
        let call = if let Expr::Try(call) = self.body.exprs[value] {
            call
        } else {
            value
        };
        self.border_between(from, to, self.ends_in_a_result(call))
    }

    /// Where a `from` crosses if a `to` is expected. A plain type may be one that a call into a package gives.
    pub(in crate::infer) fn border_between(&self, from: &Ty, to: &Ty, is_given: bool) -> Border {
        let is_received = (is_given || is_of_javascript(from)) && !is_of_javascript(to);
        if is_received && self.is_in_db() {
            Border::FromDatabase
        } else {
            Border::Anywhere
        }
    }

    /// Whether the `value`, of the type `ty`, can be used where an `expected` is.
    pub(in crate::infer) fn is_taken(
        &self,
        value: ExprId,
        ty: &Ty,
        expected: &Ty,
        site: FitSite,
    ) -> bool {
        let border = self.border_of(value, ty, expected);
        fits(self.db, ty, expected, site).is_ok() || across(self.db, ty, expected, border).is_ok()
    }

    /// Checks the `items` of a `for`, a `many`, that aren't what it `declares`. Each is made one on its way out of a
    /// package, as where a variable holds the whole list.
    pub(in crate::infer) fn check_items(
        &mut self,
        items: ExprId,
        many: &Ty,
        item: &Ty,
        declares: &Ty,
    ) {
        // An object of a package that isn't a list is compared by what it gives.
        let is_an_object = matches!(many, Ty::Adt(adt) if is_of_a_package(&adt.def));
        let (many, held) = if is_an_object {
            (item, declares.clone())
        } else {
            (many, many_of(many, declares))
        };
        let border = self.border_of(items, many, &held);
        let mistake = match across(self.db, many, &held, border) {
            Ok(()) => {
                if self.check_read_from_package(items, &held) && !is_an_object {
                    self.types.crossings.insert(items, held);
                }
                return;
            }
            Err(misfit) => self.mistake_of_crossing(misfit),
        };
        let mistake = mistake.unwrap_or_else(|| {
            let declared = Arg::Ty(self.print_ty(declares));
            let actual = Arg::Ty(self.print_given(item, declares));
            T020::ElementMismatch { declared, actual }.into()
        });
        self.emit_expr(items, mistake);
    }

    /// The error for a value that can't cross. `None` where it isn't about a field, so the two types say it all.
    pub(in crate::infer) fn mistake_of_crossing(&self, misfit: Misfit) -> Option<Message> {
        if misfit == Misfit::TooLarge {
            return Some(T045 {}.into());
        }
        let Misfit::Field {
            field,
            from,
            to,
            why,
        } = misfit
        else {
            return None;
        };
        let is_received = !is_of_javascript(&to);
        let print = |ty: &Ty| Arg::Ty(self.print_ty(ty));
        let (from, to) = (print(&from), print(&to));
        Some(match why {
            Why::Differs { has, expected } => {
                let found = Arg::Ty(self.print_given(&has, &expected));
                let expected = print(&expected);
                T010::FieldDiffers {
                    from,
                    field,
                    found,
                    to,
                    expected,
                }
                .into()
            }
            Why::Missing if is_received => T010::FieldNotReceived { to, field, from }.into(),
            Why::Missing => T010::FieldNotGiven { to, field, from }.into(),
            Why::NotDeclared => T010::FieldNotTaken { to, field, from }.into(),
        })
    }

    /// The error for the function `value` of a package, of the type `given`, where the function type `expected` hides
    /// that it can fail. `None` where that isn't all that's wrong.
    pub(in crate::infer) fn mistake_of_hidden_error(
        &self,
        value: ExprId,
        given: &Ty,
        expected: &Ty,
    ) -> Option<Message> {
        let held = as_held(self.db, given, expected)?;
        let expected = needed_of(&held, expected.behind_null());
        let (Ty::Fn(held), Ty::Fn(called)) = (&held, &expected) else {
            return None;
        };
        let (gives, error) = as_result_ty(&held.ret)?;
        let is_run_for_what_it_does = called.ret == Ty::Void;
        let gives = if is_run_for_what_it_does {
            gives
        } else {
            &called.ret
        };
        let result = std_adt_named("Result", [gives.clone(), error.clone()]);
        let right = Ty::func(called.params.clone(), result);
        across(self.db, given.behind_null(), &right, Border::Anywhere).ok()?;

        let names = ('a'..='z').map(String::from).take(called.params.len());
        let names: Vec<String> = names.collect();
        let params = called.params.iter().zip(&names);
        let params = params.map(|(ty, name)| format!("{} {name}", self.print_ty(ty)));
        let params = params.collect::<Vec<_>>().join(", ");
        let function = written_path(self.body, value);
        // In a handler, an `effect` and the like, a call of a package's function gives its value itself. What a call
        // hands out is one of Laros as soon as it has a name.
        let is_in_a_component = self.scope.kind == BodyKind::Lifetime;
        let gives_its_value = function.is_some()
            && (self.scope.throws_are_bugs || is_in_a_component && is_run_for_what_it_does);
        let function = function.unwrap_or_else(|| "stop".to_owned());
        let mut example = format!("({params}) => {function}({})", names.join(", "));
        if !gives_its_value {
            example.push_str(".orBug(\"…\")");
        }
        let types = [&expected, &right];
        let [expected, right] = types.map(|ty| Arg::Ty(self.print_ty(ty)));
        let mistake = T010::HiddenError {
            expected,
            right,
            example,
        };
        Some(mistake.into())
    }

    /// The name of the type `given`, where an `expected` should be. For a function of a package it's what Laros code
    /// gets, unless a package takes it.
    pub(in crate::infer) fn print_given(&self, given: &Ty, expected: &Ty) -> Box<str> {
        let exported = as_function(self.db, given);
        let given = exported.as_ref().unwrap_or(given);
        let goes_out =
            expected.any_node(&|it| matches!(it, Ty::Fn(function) if function.is_foreign()));
        if goes_out {
            self.print_ty(given)
        } else {
            self.print_ty(&as_given(given))
        }
    }

    /// Gives the error of a value that leaves Laros with a label in it. `false` where it has none.
    pub(in crate::infer) fn emit_label_that_leaves(
        &mut self,
        expr_id: ExprId,
        ty: &Ty,
        site: FitSite,
    ) -> bool {
        let Some((path, label)) = label_in(self.db, ty) else {
            return false;
        };
        // Of a list or braces that are written right here, it's an entry that has the label.
        let mut is_told = false;
        for entry in written_entries(self.body, expr_id) {
            let ty = self
                .types
                .expr_ty
                .get(entry)
                .map(|ty| self.unifier.resolve_deep(ty));
            is_told |= ty.is_some_and(|ty| {
                laros_base::maybe_grow(|| self.emit_label_that_leaves(entry, &ty, site))
            });
        }
        if is_told {
            return true;
        }
        if path.is_empty() {
            let plain = if let Ty::Fn(function) = ty {
                Ty::func(function.params.clone(), function.ret.without_labels())
            } else {
                ty.without_labels()
            };
            self.emit_fit_error(expr_id, ty, &plain, site);
            return true;
        }
        let path: Vec<&str> = path.iter().map(Name::as_str).collect();
        self.emit_expr(
            expr_id,
            T010::LabelInside {
                ty: Arg::Ty(self.print_ty(ty)),
                label: Arg::Ty(self.print_ty(&label)),
                field: path.join("."),
            },
        );
        true
    }
}

/// The values in the list or the braces that `value` writes.
fn written_entries(body: &Body, value: ExprId) -> Vec<ExprId> {
    if let Expr::List(items) = &body.exprs[value] {
        items.clone()
    } else if let Expr::Map(entries) = &body.exprs[value] {
        entries.iter().map(|&(_, value)| value).collect()
    } else {
        Vec::new()
    }
}

/// What `many` is if it holds `item`s.
fn many_of(many: &Ty, item: &Ty) -> Ty {
    let Ty::Adt(collection) = many else {
        return many.clone();
    };
    let mut args = collection.args.to_vec();
    if let Some(first) = args.first_mut() {
        *first = item.clone();
    }
    Ty::adt(collection.def.clone(), args)
}
