//! A call of a function of the standard library or of a package. A name may have several declarations, one for
//! each form it's called in, so this finds the one that a call means.

use std::collections::BTreeMap;
use std::iter;
use std::sync::Arc;

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::T015;
use laros_diagnostics::{BodyNode, Diagnostic, Edit};
use laros_hir::{
    CallArg, Expr, ExprId, FileKind, LibraryFile, LibraryFunction, LibraryOwner, Literal,
    Resolution, StdId, StdKind, TypeRefId, classify_file_kind,
};

use crate::decl::{DeclDb, FnSig, ItemSignature, ItemSignatureKind, ParamSig};
use crate::fits::{FitSite, as_list_ty, for_a_labeled, of_a_package, with_labeled_answer};
use crate::packages::{has_foreign_types, is_list_of_elements};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::fit::step_to;
use super::super::member::written_path;
use super::super::near_names::left_of;
use super::super::result::MemberRef;
use super::args::AskedParam;
use super::function::{Called, Receiver};

/// One declaration of a function.
struct Form {
    function: LibraryFunction,
    signature: Arc<ItemSignature>,
    /// What the receiver and the arguments read so far say about its type parameters.
    given: Vec<Option<Ty>>,
}

impl Form {
    fn sig(&self) -> &FnSig {
        let ItemSignatureKind::Function(sig) = &self.signature.kind else {
            unreachable!("`{:?}` has a function's signature", self.function.key);
        };
        sig
    }

    /// The parameters that a call writes.
    fn params(&self) -> &[ParamSig] {
        &self.sig().params[usize::from(self.function.on_a_value)..]
    }

    /// The type that the argument with the number `at` is for: that of its parameter, or of an item of the last one
    /// where that takes many. An option has a name in front, except in JavaScript, so a form that has one in this
    /// place isn't the one that's meant.
    fn wanted(&self, at: usize, arg: &CallArg) -> Option<&Ty> {
        let params = self.params();
        let last = params.len().checked_sub(1)?;
        let takes_many = self.function.takes_many;
        let at = match &arg.name {
            Some(name) => params.iter().position(|param| param.name == *name)?,
            None if takes_many => at.min(last),
            None => at,
        };
        let param = params.get(at)?;
        if param.has_default && arg.name.is_none() && !has_foreign_types(&self.function.key.file) {
            return None;
        }
        let item = as_list_ty(&param.ty).filter(|_| takes_many && at == last);
        Some(item.unwrap_or(&param.ty))
    }

    /// Whether its `where` leaves it to the types `written` in `< >`: a form may be for one type only.
    fn is_for(&self, written: &[Option<StdId>]) -> bool {
        self.sig().constraints.iter().all(|asked| {
            let written = written.get(asked.param.0 as usize).copied().flatten();
            let interface = asked.interface.as_ref();
            written.is_some_and(|id| interface.is_some_and(|it| it.is_std(id)))
        })
    }

    fn has_a_place_for_each(&self, args: &[CallArg]) -> bool {
        let mut args = args.iter().enumerate();
        args.all(|(at, arg)| self.wanted(at, arg).is_some())
    }

    /// Whether it has a place for each argument, and each parameter without a default gets one.
    fn takes(&self, args: &[CallArg]) -> bool {
        let is_given = |at: usize, param: &ParamSig| match args.get(at) {
            Some(arg) if arg.name.is_none() => true,
            _ => args
                .iter()
                .any(|arg| arg.name.as_ref() == Some(&param.name)),
        };
        let mut params = self.params().iter().enumerate();
        self.has_a_place_for_each(args)
            && params.all(|(at, param)| param.has_default || is_given(at, param))
    }
}

/// Leaves only the forms that `fits` says, or all of them where it says none: the error then comes from
/// the first. Whether there's one.
fn narrow(forms: &mut Vec<Form>, mut fits: impl FnMut(&mut Form) -> bool) -> bool {
    if forms.len() < 2 {
        return true;
    }
    let fitting: Vec<bool> = forms.iter_mut().map(&mut fits).collect();
    if fitting.contains(&true) {
        let mut fitting = fitting.into_iter();
        forms.retain(|_| fitting.next().unwrap_or(false));
        return true;
    }
    false
}

/// Whether `ty` has the shape of `pattern`, whose type parameters it says. What isn't known yet has
/// every shape.
fn has_shape(pattern: &Ty, ty: &Ty, given: &mut [Option<Ty>]) -> bool {
    laros_base::maybe_grow(|| match (pattern, ty) {
        (_, Ty::Unknown | Ty::Var(_)) => true,
        (Ty::Param(id), _) => match given.get_mut(id.0 as usize) {
            Some(Some(known)) => known == ty || known.contains_unknown() || known.contains_var(),
            Some(unknown) => {
                *unknown = Some(ty.clone());
                true
            }
            None => false,
        },
        (Ty::Nullable(pattern), Ty::Nullable(ty))
        | (Ty::Pii(pattern), Ty::Pii(ty))
        | (Ty::Owned(pattern), Ty::Owned(ty)) => has_shape(pattern, ty, given),
        // A value without a label may stand for one with it.
        (Ty::Pii(pattern), _) => has_shape(pattern, ty, given),
        (Ty::Adt(pattern), Ty::Adt(ty)) => {
            pattern.def == ty.def && have_shapes(&pattern.args, &ty.args, given)
        }
        (Ty::Fn(pattern), Ty::Fn(ty)) => {
            have_shapes(&pattern.params, &ty.params, given)
                && has_shape(&pattern.ret, &ty.ret, given)
        }
        _ => pattern == ty,
    })
}

fn have_shapes(patterns: &[Ty], tys: &[Ty], given: &mut [Option<Ty>]) -> bool {
    let mut both = patterns.iter().zip(tys);
    patterns.len() == tys.len() && both.all(|(pattern, ty)| has_shape(pattern, ty, given))
}

impl InferCtx<'_> {
    /// Calls the function `name`, which has these forms. `None` when it has none.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::infer) fn call_library(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        name: &Name,
        forms: Vec<LibraryFunction>,
        on: Option<Receiver>,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let mut forms = self.forms_for(forms, args);
        let is_of_package = has_foreign_types(&forms.first()?.function.key.file);
        if is_of_package {
            self.join_args(args);
            self.pass_on(args);
        }
        if name.as_str() == "reduce"
            && on.is_some()
            && !is_of_package
            && let [first, rest @ ..] = args
            && self.is_lambda(first.value)
            && !rest.iter().any(|arg| self.is_lambda(arg.value))
        {
            // As in JavaScript.
            self.emit_expr(first.value, T015::ReduceOrder {});
            self.read_args(args);
            return Some(Ty::Unknown);
        }
        let mut read = BTreeMap::new();
        if on.is_some()
            && !is_of_package
            && let Some((other, functions)) =
                self.meant_for_a_function(callee, name, &forms, args, &mut read)
        {
            return self.call_library(
                expr_id, callee, &other, functions, on, type_args, args, expected,
            );
        }
        if on.is_none()
            && !is_of_package
            && self.is_asked_of_the_list(&forms, name, args, &mut read)
        {
            let callee = name.clone();
            self.emit_expr(expr_id, T015::AskTheList { callee });
            return Some(Ty::Unknown);
        }
        let on_a_labeled = on.as_ref().is_some_and(|on| on.is_labeled);
        let self_ty = on.as_ref().map(|on| on.ty.clone());
        let written: Vec<Option<StdId>> = type_args
            .iter()
            .map(|&ty| match self.res.type_resolutions.get(ty) {
                Some(&Resolution::Std(id)) => Some(id),
                _ => None,
            })
            .collect();
        narrow(&mut forms, |form| form.is_for(&written));
        read.extend(self.find_form(&mut forms, self_ty.as_ref(), on_a_labeled, args));
        let form = forms.first()?;
        if form.function.marks.is_for_tests && !self.is_in_a_test() {
            let function = written_path(self.body, callee);
            let function = function.unwrap_or_else(|| name.as_str().to_owned());
            self.emit_expr(callee, T015::OnlyInTests { function });
        }
        if form.function.marks.mocks
            && let Some(mocked) = args.first()
        {
            self.takes_a_function(mocked.value);
        }
        if form.function.marks.leaves {
            self.sent.extend(args.iter().map(|arg| arg.value));
            self.pass_on(args);
        }
        if form.function.marks.is_passed_on {
            self.check_passed_on(expr_id, on.as_ref().map(|on| on.expr));
        }
        let updates = form.function.marks.updates.as_ref() == Some(name);
        let key = &form.function.key;
        self.types.members.insert(
            callee,
            MemberRef::StdMember {
                key: key.clone(),
                updates,
            },
        );
        let called = Called {
            on,
            library: (!is_of_package).then_some(&form.function),
            on_a_labeled,
            self_ty: self_ty.as_ref(),
            takes_many: form.function.takes_many,
            read,
            ..Called::new(form.sig(), name.as_str())
        };
        let ret = self.call_function(expr_id, &called, type_args, args, expected);
        if !is_of_package {
            self.check_read(expr_id, callee, &form.function, form.sig());
        }
        Some(if updates { Ty::Void } else { ret })
    }

    /// The function of the library that `callee`, called `name`, should be, since it takes the function passed first:
    /// `sortedWith` for `scores.sorted((number a, number b) => b - a)`. One that ends in `By` takes a function of one
    /// item, and one that ends in `With` takes one of two. Its type is in `read` then.
    fn meant_for_a_function(
        &mut self,
        callee: ExprId,
        name: &Name,
        called: &[Form],
        args: &[CallArg],
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> Option<(Name, Vec<LibraryFunction>)> {
        let passed = args.first().filter(|arg| arg.name.is_none())?.value;
        let owner = LibraryFile::at(&called.first()?.function.key.file)?.owner();
        let stem = name.as_str().strip_suffix("By").unwrap_or(name.as_str());
        let with = |ending| {
            let other = Name::new(&format!("{stem}{ending}"));
            let functions = LibraryFile::forms(owner, &other, true);
            (!functions.is_empty()).then_some((other, functions))
        };
        let by = with("By")?;
        let takes = if let Expr::Lambda(lambda) = self.body.exprs[passed] {
            self.body.inner[lambda].params.len()
        } else if matches!(self.body.exprs[passed], Expr::Path(_) | Expr::Field { .. }) {
            let ty = self.type_expr(passed, None);
            read.insert(passed, ty.clone());
            let Ty::Fn(function) = self.unifier.resolve_deep(&ty) else {
                return None;
            };
            function.params.len()
        } else {
            return None;
        };
        let (count, meant) = match takes {
            1 => ("one item", by),
            2 => ("two items", with("With")?),
            _ => return None,
        };
        if meant.0 == *name {
            return None;
        }
        let at = self.anchor_at(BodyNode::ExprName {
            expr: callee.into_raw(),
            name: 0,
        });
        let edit = Edit::unsafe_replace(at.clone(), meant.0.as_str());
        let (callee, other) = (name.clone(), meant.0.clone());
        let error = Diagnostic::new(
            T015::FunctionForAnother {
                callee,
                other,
                count,
            },
            at,
        );
        self.diagnostics.push(error.with_edit(edit));
        Some(meant)
    }

    /// Whether the call of a module's function gives it only a list, which has a function called `name` itself:
    /// `math.max(prices)`. The type of what it gives is in `read` then.
    fn is_asked_of_the_list(
        &mut self,
        called: &[Form],
        name: &Name,
        args: &[CallArg],
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> bool {
        let [list] = args else { return false };
        let owner = StdId::of("List", StdKind::Type).map(LibraryOwner::Std);
        let has_it = owner.is_some_and(|it| !LibraryFile::forms(it, name, true).is_empty());
        let is_enough = called.iter().any(|form| form.takes(args));
        if !has_it || is_enough || !self.is_read_alone(list.value) {
            return false;
        }
        let ty = self.type_expr(list.value, None);
        read.insert(list.value, ty.clone());
        as_list_ty(&self.unifier.resolve_deep(&ty)).is_some()
    }

    /// Whether the code here is a test, or helps one.
    fn is_in_a_test(&self) -> bool {
        self.item.kind == ItemKind::Test
            || classify_file_kind(&self.item.file).kind == FileKind::Test
    }

    /// Checks a field of `head { … }`, which has the fields `written`, like an option of a call. The library's file
    /// `head.lr` declares them.
    pub(in crate::infer) fn check_head_field(
        &mut self,
        field: Name,
        value: ExprId,
        written: &[Name],
    ) {
        let of_a_layout = (self.item.kind == ItemKind::Layout).then_some("layout");
        let names = iter::once("page").chain(of_a_layout).map(Name::new);
        let forms = names.flat_map(|name| LibraryFile::forms(LibraryOwner::Head, &name, false));
        let mut forms: Vec<Form> = forms.map(|it| self.form(it)).collect();
        let fields = forms.iter().flat_map(Form::params).map(|it| &it.name);
        if !fields.clone().any(|it| *it == field) {
            let left = left_of(fields, written.iter()).into_iter();
            let left: Vec<(Name, bool)> = left.map(|name| (name, true)).collect();
            let node = BodyNode::HeadField(value.into_raw());
            self.emit_no_parameter(node, "head", &field, &left);
            let _ = self.type_expr(value, Some(&Ty::Unknown));
            return;
        }
        let arg = [CallArg {
            name: Some(field),
            value,
        }];
        let read = self.find_form(&mut forms, None, false, &arg);
        let Some(form) = forms.first() else { return };
        let open = vec![Ty::Unknown; form.sig().type_params.len()];
        let params = form.params().iter();
        let params: Vec<_> = params
            .map(|it| AskedParam::new(it.name.clone(), it.ty.subst_params(&open), true))
            .collect();
        self.check_args(value, "head", &params, &arg, &read);
        if let Some(data) = form.function.marks.data {
            let ty = self.types.expr_ty.get(value).cloned();
            self.check_written_down(data, &[(value, ty.unwrap_or(Ty::Unknown))]);
        }
    }

    /// The type of a function with these forms where it isn't called: that of the first form that `on`
    /// fits. `None` when it has no form.
    pub(in crate::infer) fn type_of_library_function(
        &mut self,
        expr_id: ExprId,
        forms: Vec<LibraryFunction>,
        on: Option<&Ty>,
    ) -> Option<(MemberRef, Ty)> {
        let mut forms = self.forms_for(forms, &[]);
        self.find_form(&mut forms, on, false, &[]);
        let form = forms.into_iter().next()?;
        let targs: Vec<Ty> = form
            .given
            .iter()
            .map(|given| {
                given
                    .clone()
                    .unwrap_or_else(|| Ty::Var(self.unifier.fresh()))
            })
            .collect();
        let params: Vec<Ty> = form
            .params()
            .iter()
            .filter(|param| !param.has_default)
            .map(|param| param.ty.subst_params(&targs))
            .collect();
        let ret = form.sig().return_ty.subst_params(&targs);
        let key = form.function.key.clone();
        self.keep_generic_use(expr_id, form.sig(), 0, targs);
        let member = MemberRef::StdMember {
            key,
            updates: false,
        };
        let of = of_a_package(form.sig().runs);
        Some((member, Ty::function(params.into(), ret, of)))
    }

    fn form(&self, function: LibraryFunction) -> Form {
        let signature = self.db.signature(&function.key);
        Form {
            given: vec![None; signature.type_param_count()],
            function,
            signature,
        }
    }

    /// The forms of these functions that a call with these `args` can mean.
    fn forms_for(&self, functions: Vec<LibraryFunction>, args: &[CallArg]) -> Vec<Form> {
        let forms = functions.into_iter().map(|it| self.form(it));
        forms.filter_map(|it| self.with_element(it, args)).collect()
    }

    /// The form of `dom.document.createElement("p")` with the type of a `<p>` in it: its type parameter is the element
    /// that a list of the browser has for the text. `None` where no text is written, or the list doesn't have it.
    fn with_element(&self, mut form: Form, args: &[CallArg]) -> Option<Form> {
        let param = form.sig().type_params.first();
        let list = param.and_then(|it| it.left_open.as_ref());
        let Some(list) = list.filter(|list| is_list_of_elements(list)) else {
            return Some(form);
        };
        let at = form.params().iter().position(|it| it.ty == Ty::STRING)?;
        let Expr::Lit(Literal::String(tag)) = &self.body.exprs[args.get(at)?.value] else {
            return None;
        };
        let element = self.entry_of(list, &Name::new(tag))?;
        if let ItemSignatureKind::Function(sig) = &mut Arc::make_mut(&mut form.signature).kind {
            sig.return_ty = sig.return_ty.subst_params(&[element]);
        }
        Some(form)
    }

    /// What the value `on` in front of a `.` is for a function with these forms, and whether it's labeled. A list with
    /// labeled items is one that's labeled as a whole where no form takes such items, as for `pays.sum()`.
    pub(in crate::infer) fn receiver_for(
        &self,
        forms: &[LibraryFunction],
        on: &Ty,
        is_labeled: bool,
    ) -> (Ty, bool) {
        let takes = |form: &LibraryFunction| {
            let mut form = self.form(form.clone());
            let first = form.sig().params[0].ty.clone();
            has_shape(&first, on, &mut form.given)
        };
        let plain = on.without_labels();
        if plain == *on || forms.iter().any(takes) {
            (on.clone(), is_labeled)
        } else {
            (plain, true)
        }
    }

    /// The name of the first function of the library's `module` whose first argument may be a `ty`.
    pub(in crate::infer) fn library_function_for(&self, module: StdId, ty: &Ty) -> Option<Name> {
        let file = LibraryFile::of(LibraryOwner::Std(module))?;
        let mut forms = file.functions().iter().map(|it| self.form(it.clone()));
        let form = forms.find_map(|mut form| {
            let first = form.params().first()?.ty.clone();
            has_shape(&first, ty, &mut form.given).then_some(form)
        });
        form?.function.key.name.ident().cloned()
    }

    /// Brings the form that a call means to the front. What sorts the others out, in this order: the
    /// receiver, the number and the names of the arguments, how many parameters a lambda has, what braces
    /// can be, the types of the arguments, and whether one is missing. That comes last, so that
    /// `18pct.of(subtotal)` is about the `rounding` that an amount needs, and not about the number in the other
    /// form. Gives the types of the arguments that it had to read for that.
    fn find_form(
        &mut self,
        forms: &mut Vec<Form>,
        on: Option<&Ty>,
        on_a_labeled: bool,
        args: &[CallArg],
    ) -> BTreeMap<ExprId, Ty> {
        let mut read = BTreeMap::new();
        if let Some(on) = on {
            narrow(forms, |form| {
                let Form {
                    signature, given, ..
                } = form;
                let ItemSignatureKind::Function(sig) = &signature.kind else {
                    return false;
                };
                has_shape(&sig.params[0].ty, on, given)
            });
        }
        narrow(forms, |form| form.has_a_place_for_each(args));
        for (at, arg) in args.iter().enumerate() {
            if let Expr::Lambda(lambda) = self.body.exprs[arg.value] {
                let count = self.body.inner[lambda].params.len();
                narrow(forms, |form| {
                    let ty = form.wanted(at, arg);
                    matches!(ty, Some(Ty::Fn(function)) if function.params.len() == count)
                });
            }
            if matches!(self.body.exprs[arg.value], Expr::Map(_) | Expr::EmptyBraces) {
                narrow(forms, |form| {
                    let ty = form.wanted(at, arg);
                    ty.is_some_and(|ty| matches!(ty, Ty::Param(_)) || self.takes_braces(ty))
                });
            }
        }
        for (at, arg) in args.iter().enumerate() {
            let mut tys = forms.iter().map(|form| form.wanted(at, arg));
            let first = tys.next();
            if tys.all(|ty| Some(ty) == first) || !self.is_read_alone(arg.value) {
                continue;
            }
            // A text is what the parameter says: a `string`, or the `Link` of `link(href: "/icon.svg")`.
            if let Some(text) = self.text_literal(arg.value) {
                let text = Literal::String(text.into());
                narrow(forms, |form| {
                    let wanted = form.wanted(at, arg).cloned();
                    wanted.is_some_and(|wanted| {
                        let ty = self.type_lit(&text, Some(&wanted));
                        has_shape(&wanted, &ty, &mut form.given)
                            || self.is_taken(arg.value, &ty, &wanted, FitSite::Normal)
                    })
                });
                continue;
            }
            let ty = self.type_expr(arg.value, None);
            let ty = self.unifier.resolve_deep(&ty);
            // Where a value fits no form because it may be `null`, the form that takes it otherwise says so.
            let is_found = [&ty, ty.behind_null()].iter().any(|ty| {
                narrow(forms, |form| {
                    let Some(wanted) = form.wanted(at, arg) else {
                        return false;
                    };
                    let wanted = Ty::pii(if on_a_labeled {
                        for_a_labeled(wanted, wanted)
                    } else {
                        with_labeled_answer(wanted, wanted)
                    });
                    has_shape(&wanted, ty, &mut form.given)
                        || self.is_taken(arg.value, ty, &wanted, FitSite::Normal)
                })
            });
            if !is_found {
                // The one that the shortest step leads to.
                forms.sort_by_key(|form| {
                    let step = form.wanted(at, arg).and_then(|wanted| step_to(&ty, wanted));
                    step.map_or(usize::MAX, |step| step.after.len())
                });
            }
            read.insert(arg.value, ty);
        }
        narrow(forms, |form| form.takes(args));
        read
    }

    /// The text that `expr` is, if it's written right there. Of a choice between some, it's the first one:
    /// `if (isMain) "/a" else "/b"`.
    fn text_literal(&self, expr: ExprId) -> Option<&str> {
        let texts = self.body.values_of(expr).into_iter().map(|value| {
            let written = &self.body.exprs[value];
            if let Expr::Lit(Literal::String(text)) = written {
                Some(text.as_str())
            } else {
                matches!(written, Expr::Str { .. }).then_some("")
            }
        });
        texts.collect::<Option<Vec<_>>>()?.first().copied()
    }
}
