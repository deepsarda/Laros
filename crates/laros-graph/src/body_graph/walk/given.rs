//! What a call gives each parameter: which value it is, as far as the code says it, and which functions (Compiler → 13.
//! The fact engine → The carry rule: a summary across a call).

use laros_base::Name;
use laros_hir::{AttrPrefix, AttrValue, CallArg, Element, Expr, ExprId, Literal, Resolution};
use laros_types::{ItemSignatureKind, Ty, TypeDefId};

use super::super::model::{Callee, Given};
use super::handed::Taken;
use super::reads::is_a_field;
use super::{Walk, number};
use crate::facts::{ConstValue, Term, TermRoot};

/// What a call gives, and where each argument goes.
pub(super) struct Passed {
    pub(super) given: Vec<Given>,
    /// For each argument, the place in `given` of the parameter that it's for.
    pub(super) args: Vec<Option<u32>>,
    /// The same for the value before the dot.
    pub(super) receiver: Option<u32>,
}

impl Walk<'_> {
    /// What a call of `called` gives each parameter in the order of its declaration, and then the value before the dot, if
    /// that's the `self` of a method. Where nothing in the project declares it, it's each argument as it's written, whose
    /// functions are `taken` so.
    pub(super) fn passed_to(
        &self,
        called: &Callee,
        receiver: Option<ExprId>,
        args: &[CallArg],
        taken: &[Option<Taken>],
    ) -> Passed {
        let Some(params) = self.params_of(called) else {
            let given = args.iter().zip(taken).map(|(arg, taken)| Given {
                context: taken.and_then(|it| it.context),
                ..self.given_by(arg.value)
            });
            return Passed {
                given: given.collect(),
                args: (0..args.len()).map(|at| Some(number(at))).collect(),
                receiver: None,
            };
        };
        let mut given = vec![Given::default(); params.len()];
        let places = laros_types::places_of(&params, args);
        for (place, arg) in places.iter().zip(args) {
            if let Some(place) = *place {
                given[place] = self.given_by(arg.value);
            }
        }
        let is_method = matches!(called, Callee::Item(item) if item.container.is_some());
        let own = receiver.filter(|_| is_method);
        given.extend(own.map(|value| self.given_by(value)));
        Passed {
            given,
            args: places.into_iter().map(|at| at.map(number)).collect(),
            receiver: own.map(|_| number(params.len())),
        }
    }

    /// What the tag `element` gives each of the `props`, which [`Self::params_of`] says.
    pub(super) fn given_props(&self, props: &[(Name, bool)], element: &Element) -> Box<[Given]> {
        let of_prop = |prop: &Name| {
            let mut attrs = element.attrs.iter();
            // A function that's a prop is given as `on:sent=…`.
            let is_prop = |it: AttrPrefix| matches!(it, AttrPrefix::Plain | AttrPrefix::On);
            let attr = attrs.find(|it| is_prop(it.prefix) && it.name == *prop);
            let written = match attr.map(|attr| &attr.value) {
                Some(&AttrValue::Value(value)) => return self.given_by(value),
                Some(AttrValue::Text(text)) => Literal::String(text.clone()),
                Some(AttrValue::Bare) => Literal::Bool(true),
                Some(AttrValue::TextWithHoles(_) | AttrValue::Missing) | None => {
                    return Given::default();
                }
            };
            Given {
                term: constant(&written),
                ..Given::default()
            }
        };
        props.iter().map(|(prop, _)| of_prop(prop)).collect()
    }

    /// The name of each parameter of `called`, and whether it has a default, if the project declares it.
    pub(super) fn params_of(&self, called: &Callee) -> Option<Vec<(Name, bool)>> {
        let body = self.of.body;
        if let &Callee::Inner(function) = called {
            let function = &body.inner[function];
            let params = function.params.iter().map(|&(param, _)| {
                let has_default = function.param_defaults.iter().any(|&(of, _)| of == param);
                (body.locals[param].name.clone(), has_default)
            });
            return Some(params.collect());
        }
        let Callee::Item(item) = called else {
            return None;
        };
        let signature = self.db.signature(item);
        let params = if let ItemSignatureKind::Function(function) = &signature.kind {
            &function.params
        } else if let ItemSignatureKind::Component(component) = &signature.kind {
            &component.params
        } else {
            return None;
        };
        let params = params.iter().map(|it| (it.name.clone(), it.has_default));
        Some(params.collect())
    }

    fn given_by(&self, value: ExprId) -> Given {
        let of = self.of;
        let functions = of.body.values_of(value).into_iter().filter_map(|value| {
            if let Expr::Lambda(lambda) = of.body.exprs[value] {
                return Some(Callee::Inner(lambda));
            }
            let ty = of.types.expr_ty.get(value)?;
            let is_function = matches!(ty.behind_null(), Ty::Fn(_));
            is_function.then(|| self.callee(value, value)).flatten()
        });
        Given {
            term: self.term_of(value),
            functions: functions.collect(),
            context: None,
        }
    }

    /// Which value `expr` is, as far as the code says it. A name that only stands for another value is that value.
    pub(super) fn term_of(&self, expr: ExprId) -> Term {
        let of = self.of;
        let mut path = Vec::new();
        let mut at = expr;
        while let Expr::Field { base, name, .. } = &of.body.exprs[at]
            && of.types.members.get(&at).is_some_and(is_a_field)
        {
            path.push(name.clone());
            at = *base;
            while let Expr::Try(value) | Expr::ChainEnd(value) = of.body.exprs[at] {
                at = value;
            }
        }
        let root = match (&of.body.exprs[at], of.names.expr_resolutions.get(at)) {
            (Expr::Lit(literal), _) => constant(literal),
            (Expr::SelfValue, _) => Term::new(TermRoot::Param(number(of.body.params.len())), []),
            (case, _) if let Some((union, _)) = of.types.cases.get(&at) => {
                let name = if let Expr::Path(path) = case {
                    path.segments.last()
                } else if let Expr::Field { name, .. } = case {
                    Some(name)
                } else {
                    None
                };
                let case = name.map(|name| ConstValue::Case(union.clone(), name.clone()));
                case.map_or_else(Term::default, |it| Term::new(TermRoot::Const(it), []))
            }
            (_, Some(Resolution::Local(local))) => {
                self.terms.get(*local).cloned().unwrap_or_default()
            }
            (_, Some(Resolution::Item(item))) if item.kind.is_type() => {
                let provided = TypeDefId::Item(item.clone());
                if self.db.provided(&provided).is_some() {
                    Term::new(TermRoot::Provided(provided), [])
                } else {
                    Term::default()
                }
            }
            _ => Term::default(),
        };
        let path = root.path().iter().cloned().chain(path.into_iter().rev());
        Term::new(root.root().clone(), path)
    }
}

fn constant(literal: &Literal) -> Term {
    ConstValue::of(literal).map_or_else(Term::default, |it| Term::new(TermRoot::Const(it), []))
}
