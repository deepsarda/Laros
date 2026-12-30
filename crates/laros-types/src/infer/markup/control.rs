//! `field`: a control of a form, and the variable that it keeps in step (API reference → 14.4 Bindings and
//! attributes).

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T027;
use laros_hir::{Attr, AttrValue, Body, Element, Expr, ExprId, Literal, MatchArmBody};

use crate::decl::{DeclDb, TypeDeclKind};
use crate::fits::{as_field_ty, as_list_ty, is_std_named, std_adt_named};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::attribute::{At, plain_attr};

/// What a control gives to its variable.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Gives {
    /// What's typed, as it is: a `string`, which may be a `Pii<string>`.
    Text,
    /// Always one type: a `boolean` for a checkbox, a `PlainDate?` for a date.
    One(Ty),
    /// The `value` that's chosen.
    Choice,
    /// Each `value` that's chosen, in a `Set`.
    Choices,
    /// Its type is only known while the page runs, or isn't in the table.
    Unknown,
}

/// A control, and how messages write it: `<input type="date">`.
#[derive(Debug)]
struct Control {
    written: String,
    gives: Gives,
}

/// A control with the variable that its `field` names.
pub(super) struct Bound {
    control: Control,
    variable: ExprId,
    /// What the variable holds: the `T` of a `Field<T>`, and `Unknown` where it has an error already.
    holds: Ty,
    /// A form keeps what's in its control until that can be read, so a field of one can be a newtype, and needs no
    /// `null` for a control that's empty.
    is_of_a_form: bool,
}

impl Bound {
    /// What one `value` stands for: what the variable holds, or one item of it.
    pub(super) fn choice(&self) -> Ty {
        match item_of(&self.holds) {
            Some(item) => item.clone(),
            // Several are chosen into a `Set`, so this has its error at the variable.
            None if self.control.gives == Gives::Choices => Ty::Unknown,
            None => self.holds.clone(),
        }
    }
}

impl InferCtx<'_> {
    /// Reads the `field` of `elem`. `None` after an error.
    pub(super) fn type_field(&mut self, field: &At<'_>, elem: &Element) -> Option<Bound> {
        let Some(control) = control_of(self.body, elem) else {
            self.read_attribute(field.attr);
            let tag = elem.tag.clone();
            self.emit_at(field, T027::NotAControl { tag });
            return None;
        };
        let AttrValue::Value(variable) = field.attr.value else {
            self.read_attribute(field.attr);
            if !matches!(field.attr.value, AttrValue::Missing) {
                self.emit_at(field, T027::NoVariable {});
            }
            return None;
        };
        let ty = self.type_bound(variable)?;
        let of_a_form = as_field_ty(ty.behind_null());
        Some(Bound {
            control,
            variable,
            is_of_a_form: of_a_form.is_some(),
            holds: of_a_form.unwrap_or(&ty).clone(),
        })
    }

    /// Checks that a control gives what its variable holds. The `value` beside its `field`, if it has one, was
    /// checked before.
    pub(super) fn check_control(&mut self, bound: &Bound, elem: &Element) {
        let holds = &bound.holds;
        if holds.contains_unknown() {
            return;
        }
        let plain = self.without_wrappers(holds);
        let expected = match &bound.control.gives {
            Gives::Unknown => return,
            Gives::Text if is_std_named(&plain, "Password") => {
                self.emit_expr(bound.variable, T027::PasswordInTheOpen {});
                return;
            }
            Gives::Text => {
                let is_right = *holds == Ty::pii(Ty::STRING) || self.is_given(bound, &Ty::STRING);
                (!is_right).then_some(Ty::STRING)
            }
            Gives::One(given) => (!self.is_given(bound, given)).then(|| given.clone()),
            Gives::Choice => item_of(holds).cloned(),
            Gives::Choices if is_std_named(holds, "Set") => None,
            Gives::Choices => {
                let item = item_of(holds).cloned();
                let item = item.or_else(|| self.type_of_value_beside(elem));
                let item = item.unwrap_or_else(|| holds.behind_null().clone());
                Some(std_adt_named("Set", [item]))
            }
        };
        let Some(mut expected) = expected else {
            return;
        };
        if bound.is_of_a_form {
            expected = expected.behind_null().clone();
        }
        let [expected, found] = [&expected, holds].map(|ty| Arg::Ty(self.print_ty(ty)));
        let control = bound.control.written.as_str();
        self.emit_expr(
            bound.variable,
            T027::OtherType {
                control,
                expected,
                found,
            },
        );
    }

    /// Whether what `bound` holds takes the type `given` by its control.
    fn is_given(&self, bound: &Bound, given: &Ty) -> bool {
        if bound.is_of_a_form {
            self.without_wrappers(&bound.holds) == *given.behind_null()
        } else {
            bound.holds == *given
        }
    }

    /// `ty` without its `?`, its label and the newtypes around it.
    fn without_wrappers(&self, ty: &Ty) -> Ty {
        let mut plain = ty.clone();
        let mut opened = Vec::new();
        loop {
            if let Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) = plain {
                plain = inner.as_ref().clone();
                continue;
            }
            // A newtype that's made of itself has its error where it's declared.
            if let Ty::Adt(adt) = &plain
                && !opened.contains(&adt.def)
                && let Some(decl) = adt.def.key().and_then(|key| self.db.type_decl(key))
                && let TypeDeclKind::Newtype { inner, .. } = &decl.kind
            {
                opened.push(adt.def.clone());
                plain = inner.clone();
                continue;
            }
            return plain;
        }
    }

    /// The type of the `value` that `elem` has.
    fn type_of_value_beside(&self, elem: &Element) -> Option<Ty> {
        match plain_attr(elem, "value")?.value {
            AttrValue::Value(value) => {
                let ty = self.unifier.resolve_deep(self.types.expr_ty.get(value)?);
                (!ty.contains_unknown()).then_some(ty)
            }
            AttrValue::Text(_) | AttrValue::TextWithHoles(_) => Some(Ty::STRING),
            AttrValue::Bare | AttrValue::Missing => None,
        }
    }
}

/// What a `Set` or a `List` holds.
fn item_of(ty: &Ty) -> Option<&Ty> {
    let ty = ty.behind_null();
    if let Ty::Adt(adt) = ty
        && adt.def.is_std_named("Set")
    {
        return adt.args.first();
    }
    as_list_ty(ty)
}

/// What `elem` gives, if it's a control.
fn control_of(body: &Body, elem: &Element) -> Option<Control> {
    let tag = elem.tag.as_str();
    let (written, gives) = match tag {
        "textarea" => ("<textarea>".to_owned(), Gives::Text),
        "select" => match has_many(elem) {
            Some(true) => ("<select multiple>".to_owned(), Gives::Choices),
            Some(false) => ("<select>".to_owned(), Gives::Choice),
            None => ("<select>".to_owned(), Gives::Unknown),
        },
        "input" => return Some(input(body, elem)),
        _ => return None,
    };
    Some(Control { written, gives })
}

/// Whether `elem` takes several at once, with a `None` where only the running page knows.
fn has_many(elem: &Element) -> Option<bool> {
    match plain_attr(elem, "multiple") {
        None => Some(false),
        Some(attr) => matches!(attr.value, AttrValue::Bare).then_some(true),
    }
}

fn input(body: &Body, elem: &Element) -> Control {
    let password = || Gives::One(std_adt_named("Password", []));
    let written_type = plain_attr(elem, "type").map(|attr| &attr.value);
    let mut types = match written_type {
        None | Some(AttrValue::Bare) => vec![Some("text".to_owned())],
        Some(AttrValue::Text(text)) => vec![Some(text.to_ascii_lowercase())],
        Some(AttrValue::Value(value)) => texts_of(body, *value),
        Some(AttrValue::TextWithHoles(_) | AttrValue::Missing) => vec![None],
    };
    // One that can hide what's typed is for passwords, also while it shows it.
    if types.iter().flatten().any(|it| it == "password") {
        return Control {
            written: "<input type=\"password\">".to_owned(),
            gives: password(),
        };
    }
    let is_one_time_code = |attr: &Attr| matches!(&attr.value, AttrValue::Text(words) if words.split_whitespace().any(|word| word == "one-time-code"));
    if plain_attr(elem, "autocomplete").is_some_and(is_one_time_code) {
        return Control {
            written: "<input autocomplete=\"one-time-code\">".to_owned(),
            gives: password(),
        };
    }
    types.dedup();
    let [Some(only)] = &types[..] else {
        return Control {
            written: "<input>".to_owned(),
            gives: Gives::Unknown,
        };
    };
    let mut gives = given_by_input(only);
    let mut more = "";
    if only == "checkbox" && plain_attr(elem, "value").is_some() {
        gives = Gives::Choices;
    } else if only == "file" {
        match has_many(elem) {
            Some(true) => {
                gives = Gives::One(std_adt_named("List", [std_adt_named("Upload", [])]));
                more = " multiple";
            }
            Some(false) => {}
            None => gives = Gives::Unknown,
        }
    }
    let written = if written_type.is_some() {
        format!("<input type=\"{only}\"{more}>")
    } else {
        "<input>".to_owned()
    };
    Control { written, gives }
}

/// What an `<input>` of the type `only` gives.
fn given_by_input(only: &str) -> Gives {
    let or_null = |name| Gives::One(Ty::nullable(std_adt_named(name, [])));
    let number = Ty::Prim(Prim::Number);
    match only {
        "text" | "search" | "email" | "url" | "tel" => Gives::Text,
        "checkbox" => Gives::One(Ty::Prim(Prim::Boolean)),
        "radio" => Gives::Choice,
        // `null` while what's typed is no number.
        "number" => Gives::One(Ty::nullable(number)),
        "range" => Gives::One(number),
        "date" => or_null("PlainDate"),
        "time" => or_null("PlainTime"),
        "datetime-local" => or_null("PlainDateTime"),
        "color" => Gives::One(Ty::STRING),
        "file" => or_null("Upload"),
        _ => Gives::Unknown,
    }
}

/// The texts that `value` can be, as it's written, with a `None` for any that only the running page knows.
fn texts_of(body: &Body, value: ExprId) -> Vec<Option<String>> {
    let mut texts = Vec::new();
    let mut left = vec![value];
    while let Some(value) = left.pop() {
        let written = &body.exprs[value];
        if let Expr::Lit(Literal::String(text)) = written {
            texts.push(Some(text.to_ascii_lowercase()));
        } else if let Expr::If {
            then_expr,
            else_expr,
            ..
        } = written
        {
            left.extend([*else_expr, *then_expr]);
        } else if let Expr::Match { arms, .. } = written {
            for arm in arms {
                match arm.body {
                    MatchArmBody::Expr(value) => left.push(value),
                    MatchArmBody::Block(_) => texts.push(None),
                }
            }
        } else {
            texts.push(None);
        }
    }
    texts
}
