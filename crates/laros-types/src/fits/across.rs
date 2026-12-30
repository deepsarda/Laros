//! Values that cross between JavaScript and a type of yours (API reference → 7.3 → Building a package's object, and
//! receiving into your types). [`fits`] asks whether a value can be used where another is expected as it is. One that
//! crosses is made anew on its way, so here a list goes item by item, and an object field by field.

use std::collections::BTreeMap;

use laros_base::{ItemKey, Name};
use laros_hir::LibraryFunction;

use super::functions::{as_value, given_by};
use super::{
    FitSite, MOST_TYPES, as_list_ty, as_result_ty, fits, holds_label, password_in, stops_at,
};
use crate::cases::Union;
use crate::decl::{DeclDb, FieldDecl, TypeDeclKind};
use crate::library::{forms_of, is_written_with_braces};
use crate::packages::{is_of_a_package, is_or_extends};
use crate::ty::{FnTy, Ty, TypeDefId};

/// Where a value crosses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Border {
    /// Anywhere but in a database file: what one side declares has to fit what the other does.
    Anywhere,
    /// Into a database's package, which may read a `Pii`.
    IntoDatabase,
    /// Out of a database's package. Each value is read by the JSON form of the type that holds it, whatever the
    /// package declares, so a `string` becomes a `UserId` there.
    FromDatabase,
}

/// Why a value can't cross.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Misfit {
    /// The two types don't go together, or neither is one of JavaScript.
    Types,
    /// They have more parts than anybody can compare, so nothing says whether they go together.
    TooLarge,
    /// The `field` of two objects, the innermost ones.
    Field {
        field: Name,
        from: Ty,
        to: Ty,
        why: Why,
    },
}

/// What's wrong with a field of the two objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Why {
    /// Both have it, and what it `has` doesn't go where the other has an `expected`. Where one of the two objects is a
    /// `tuple`, it's the item at the place of the other's field.
    Differs {
        has: Ty,
        expected: Ty,
        tuple: Option<Ty>,
    },
    /// The value needs it and doesn't have it.
    Missing,
    /// The value has it, and the package doesn't declare it.
    NotDeclared,
}

/// Whether a value of the type `from` crosses to where a `to` is expected: one of the two is a type of a package, or a
/// `JsValue`, or holds one.
pub(crate) fn across(db: &dyn DeclDb, from: &Ty, to: &Ty, border: Border) -> Result<(), Misfit> {
    if border != Border::FromDatabase && !is_of_javascript(from) && !is_of_javascript(to) {
        return Err(Misfit::Types);
    }
    let mut walk = Walk {
        db,
        border,
        known: BTreeMap::new(),
        open: Vec::new(),
        methods: 0,
        around: 0,
    };
    loop {
        let wrong = walk.known.len();
        let answer = walk.value(from, to);
        walk.known.retain(|_, answer| answer.is_err());
        // What was found right may have counted on two types that were found wrong later.
        if answer.is_err() || walk.known.len() == wrong {
            return answer;
        }
    }
}

/// Whether `ty` is a type of a package or a `JsValue`, or holds one.
pub(crate) fn is_of_javascript(ty: &Ty) -> bool {
    ty.any_node(&|part| {
        *part == Ty::JsValue
            || matches!(part, Ty::Adt(adt) if is_of_a_package(&adt.def))
            || matches!(part, Ty::Fn(function) if function.is_foreign())
    })
}

/// How many methods a walk compares, which takes a second at most. After that many, nothing says that the rest doesn't
/// fit.
const MOST_METHODS: usize = 5_000;

struct Walk<'a> {
    db: &'a dyn DeclDb,
    border: Border,
    /// The answer for each two types, which are compared once: types share their parts, so far more ways lead to two of
    /// them than there are types. Two that are being compared are right if the rest is.
    known: BTreeMap<(Ty, Ty), Result<(), Misfit>>,
    /// The declarations of those that are being compared around this one.
    open: Vec<[Option<ItemKey>; 2]>,
    /// How many methods were compared, and how many are being compared around this place.
    methods: usize,
    around: usize,
}

impl Walk<'_> {
    fn value(&mut self, from: &Ty, to: &Ty) -> Result<(), Misfit> {
        if from.is_too_large() || to.is_too_large() {
            return Err(Misfit::TooLarge);
        }
        if fits(self.db, from, to, FitSite::Normal).is_ok() {
            return Ok(());
        }
        laros_base::maybe_grow(|| match (from, to) {
            (Ty::JsValue, Ty::Void) | (Ty::Void, _) => Err(Misfit::Types),
            // What's read from a database never belongs to the caller.
            (_, Ty::Owned(_)) if self.border == Border::FromDatabase => Err(Misfit::Types),
            (Ty::JsValue, _) => Ok(()),
            (_, Ty::JsValue) if self.needs_reason(from) => Err(Misfit::Types),
            (_, Ty::JsValue) => Ok(()),
            (Ty::Nullable(from), Ty::Nullable(to)) => self.value(from, to),
            (_, Ty::Nullable(to)) => self.value(from, to),
            (Ty::Pii(from), _) if self.border == Border::IntoDatabase => self.value(from, to),
            (Ty::Owned(from), _) => self.value(from, to),
            (_, Ty::Pii(to)) => self.value(from, to),
            _ => self.once(from, to),
        })
    }

    fn once(&mut self, from: &Ty, to: &Ty) -> Result<(), Misfit> {
        let both = (from.clone(), to.clone());
        if let Some(answer) = self.known.get(&both) {
            return answer.clone();
        }
        let declared = [from, to].map(|ty| {
            if let Ty::Adt(adt) = ty {
                adt.def.as_item().cloned()
            } else {
                None
            }
        });
        let is_declared = declared != [None, None];
        if is_declared && stops_at(&declared, &self.open) {
            return Ok(());
        }
        if self.known.len() >= MOST_TYPES {
            return Err(Misfit::TooLarge);
        }
        self.known.insert(both.clone(), Ok(()));
        if is_declared {
            self.open.push(declared);
        }
        let answer = self.parts(from, to);
        if is_declared {
            self.open.pop();
        }
        if answer.is_err() {
            self.known.insert(both, answer.clone());
        }
        answer
    }

    /// Whether a value goes into a package only with a reason. As a `JsValue`, nothing says what's done with it.
    fn needs_reason(&self, from: &Ty) -> bool {
        from.any_node(&|part| password_in(self.db, part).is_some())
            || self.border != Border::IntoDatabase && holds_label(self.db, from)
    }

    fn parts(&mut self, from: &Ty, to: &Ty) -> Result<(), Misfit> {
        if let Some((value, error)) = as_result_ty(to) {
            let (given, thrown) = as_result_ty(from).unwrap_or((from, &Ty::Never));
            if let Some([data, errors]) = self.answer(given) {
                if *value != Ty::Void {
                    data.iter().try_for_each(|data| self.value(data, value))?;
                }
                errors.iter().try_for_each(|it| self.value(it, error))?;
                let is_read = self.value(thrown, error);
                return is_read.or_else(|_| self.fields(thrown, error));
            }
        }
        if let (Ty::Fn(given), Ty::Fn(called)) = (from, to)
            && (given.is_foreign() || called.is_foreign())
        {
            return self.function(given, called, false);
        }
        if let (Ty::Adt(adt), Ty::Fn(called)) = (from, to)
            && is_of_a_package(&adt.def)
        {
            let decl = adt.def.key().and_then(|key| self.db.type_decl(key));
            let kind = decl.as_ref().map(|decl| &decl.kind);
            if let Some(TypeDeclKind::Foreign { is_class: true, .. }) = kind {
                return Err(Misfit::Types);
            }
            // A function that a package exports can be called in each way that it's declared with.
            let forms = forms_of(self.db, &adt.def, &Name::new(adt.def.name()), false);
            let fits = forms.iter().any(|form| {
                let Ty::Fn(form) = as_value(self.db, form, called.params.len()) else {
                    return true;
                };
                self.function(&form, called, false).is_ok()
            });
            return if fits { Ok(()) } else { Err(Misfit::Types) };
        }
        if let Ty::Adt(adt) = from
            && is_of_a_package(&adt.def)
            && let Some(union) = Union::of(self.db, from)
        {
            return self.each_case(&union, to);
        }
        if let Some(yours) = Union::of(self.db, from).filter(Union::is_of_names)
            && let Some(theirs) = Union::of(self.db, to).filter(|it| is_of_a_package(it.def()))
            && yours.texts_are_in(&theirs)
        {
            return Ok(());
        }
        if let Some(members) = self.members(to) {
            let results = members.iter().map(|member| self.value(from, member));
            let results: Vec<_> = results.collect();
            if results.contains(&Ok(())) {
                return Ok(());
            }
            // One object among them is the one that's meant.
            let mut about_a_field = results.iter().filter(|it| **it != Err(Misfit::Types));
            if let (Some(result), None) = (about_a_field.next(), about_a_field.next()) {
                return result.clone();
            }
        }
        if let (Ty::Adt(one), Ty::Adt(other)) = (from, to)
            && one.def == other.def
            && let TypeDefId::Std(id) = one.def
            && matches!(id.name(), "List" | "Set" | "Map" | "Result")
        {
            let mut args = one.args.iter().zip(&other.args);
            return args.try_for_each(|(from, to)| self.value(from, to));
        }
        if is_of_javascript(from) || is_of_javascript(to) {
            let result = self.fields(from, to);
            if result != Err(Misfit::Types) {
                return result;
            }
        }
        if self.border == Border::FromDatabase {
            self.json_form(from, to)
        } else {
            Err(Misfit::Types)
        }
    }

    /// Compares a function with what's `called` in its place. It may leave off the last parameters, and what it gives
    /// isn't read where nothing is expected, as in JavaScript. A parameter of a method fits in either direction, as in
    /// TypeScript: an `Array<Dog>` is an `Array<Animal>`, though its `push` takes only a `Dog`.
    fn function(&mut self, given: &FnTy, called: &FnTy, is_method: bool) -> Result<(), Misfit> {
        let mut params = given.params.iter().zip(&called.params);
        let nobody_waits = given.waits() && !called.waits() && !called.ret.is_unknown();
        let gives = if called.is_foreign() {
            given.ret.clone()
        } else {
            given_by(given)
        };
        let fits = given.params.len() <= called.params.len()
            && params
                .all(|(takes, gets)| self.goes(gets, takes) || is_method && self.goes(takes, gets))
            && (called.ret == Ty::Void && as_result_ty(&gives).is_none()
                || !nobody_waits && self.goes(&gives, &called.ret));
        if fits { Ok(()) } else { Err(Misfit::Types) }
    }

    /// Whether a `from` goes where a function takes or gives a `to`. If they're too large, nothing says that it doesn't.
    fn goes(&mut self, from: &Ty, to: &Ty) -> bool {
        matches!(self.value(from, to), Ok(()) | Err(Misfit::TooLarge))
    }

    /// Whether each value of a package's `union` crosses to a `to`. A text is a `string` there, unless `to` is a union
    /// that has it. One of yours whose cases are only names has to have each of them.
    fn each_case(&mut self, union: &Union, to: &Ty) -> Result<(), Misfit> {
        let is_of_texts = |it: &Union| it.is_of_names() || is_of_a_package(it.def());
        let known = Union::of(self.db, to).filter(is_of_texts);
        match known {
            Some(known) if union.texts_are_in(&known) => {}
            Some(known) if known.is_of_names() => return Err(Misfit::Types),
            _ if union.texts().next().is_some() => self.value(&Ty::STRING, to)?,
            _ => {}
        }
        let mut members = union.cases().filter_map(|case| case.member);
        members.try_for_each(|member| self.value(&member, to))
    }

    /// Compares two objects by their fields and their methods. One has all that the types have which it extends, so
    /// there's nothing to compare. Of one with type arguments, nothing says here which ones it has.
    fn fields(&mut self, from: &Ty, to: &Ty) -> Result<(), Misfit> {
        if let (Ty::Adt(one), Ty::Adt(other)) = (from, to)
            && other.args.is_empty()
            && is_or_extends(self.db, &one.def, &other.def)
        {
            return Ok(());
        }
        let (Some(mut given), Some(mut wanted)) = (self.object(from), self.object(to)) else {
            return Err(Misfit::Types);
        };
        // Nobody can change a field of two types that are both a package's.
        let is_yours = wanted.functions.is_none() || given.functions.is_none();
        // The first item of a tuple is the first field of a record of yours.
        let mut tuple = None;
        if is_yours {
            let (ty, items, record) = if is_tuple(&given.fields) {
                (from, &mut given.fields, &wanted.fields)
            } else {
                (to, &mut wanted.fields, &given.fields)
            };
            if is_tuple(items) {
                tuple = Some(ty);
                for (item, field) in items.iter_mut().zip(record) {
                    item.name = field.name.clone();
                }
            }
        }
        // A class has what its base class has. No record of yours can be one.
        let has = |wanted: &LibraryFunction| {
            let mut functions = given.functions.iter().flatten();
            functions.any(|it| it.on_a_value == wanted.on_a_value && it.key.name == wanted.key.name)
                || wanted.on_a_value && given.has_field(wanted.key.name.ident())
        };
        let may_have_more = given.functions.is_some() && given.has_unread_names;
        if !may_have_more && !wanted.functions.iter().flatten().all(has) {
            return Err(Misfit::Types);
        }

        let db = self.db;
        let is_built = wanted.functions.is_some() && given.functions.is_none();
        let misfit = |field: &FieldDecl, why: Why| {
            if !is_yours {
                return Misfit::Types;
            }
            Misfit::Field {
                field: field.name.clone(),
                from: from.clone(),
                to: to.clone(),
                why,
            }
        };
        for field in &wanted.fields {
            let reads_null = wanted.functions.is_none() && matches!(field.ty, Ty::Nullable(_));
            let Some(same) = given.fields.iter().find(|it| it.name == field.name) else {
                let mut methods = given.methods(Some(&field.name)).peekable();
                if !is_yours && methods.peek().is_some() {
                    let mut methods = methods.map(|it| as_value(db, it, usize::MAX));
                    if methods.any(|it| self.goes(&it.in_object(from), &field.ty)) {
                        continue;
                    }
                    return Err(Misfit::Types);
                }
                if field.has_default
                    || reads_null
                    || given.has_unread_names
                    || has_other_name(field)
                {
                    continue;
                }
                return Err(misfit(field, Why::Missing));
            };
            let has = if field.has_default {
                same.ty.behind_null()
            } else {
                &same.ty
            };
            self.value(has, &field.ty).map_err(|inner| {
                if inner != Misfit::Types {
                    return inner;
                }
                let (has, expected) = (has.clone(), field.ty.clone());
                let tuple = tuple.cloned();
                misfit(
                    field,
                    Why::Differs {
                        has,
                        expected,
                        tuple,
                    },
                )
            })?;
        }

        let is_declared = |field: &&FieldDecl| wanted.fields.iter().any(|it| it.name == field.name);
        let mut others = given.fields.iter().filter(|field| !is_declared(field));
        if let Some(field) = others.find(|field| is_built && !has_other_name(field)) {
            return Err(misfit(field, Why::NotDeclared));
        }
        // They come last, since they lead to the most other types.
        let mut methods = wanted.functions.iter().flatten().filter(|it| it.on_a_value);
        if self.has_type_args_of(from, to)
            || methods.all(|method| self.method(from, &given, method, to))
        {
            Ok(())
        } else {
            Err(Misfit::Types)
        }
    }

    /// Whether two types that a method leads to are of one declaration, and the type arguments of `from` go where `to`
    /// has its own. That's enough there: a builder has methods that give it again with other type arguments, without an
    /// end.
    fn has_type_args_of(&mut self, from: &Ty, to: &Ty) -> bool {
        let (Ty::Adt(from), Ty::Adt(to)) = (from, to) else {
            return false;
        };
        let mut args = from.args.iter().zip(&to.args);
        self.around > 0 && from.def == to.def && args.all(|(from, to)| self.goes(from, to))
    }

    /// Whether the `method` of `to` can be called on a `from`, an object with what's `given`: one of the forms that it has
    /// there fits, or the function that a field of that name holds.
    fn method(&mut self, from: &Ty, given: &Object, method: &LibraryFunction, to: &Ty) -> bool {
        self.methods += 1;
        // They leave enough of the types that a walk asks about for the fields behind them.
        if self.methods > MOST_METHODS || self.known.len() > MOST_TYPES / 2 {
            return true;
        }
        let (db, name) = (self.db, method.key.name.ident());
        let method = as_value(db, method, usize::MAX).in_object(to);
        let Ty::Fn(called) = &method else {
            return true;
        };
        let forms = given.methods(name);
        let forms = forms.map(|it| as_value(db, it, called.params.len()).in_object(from));
        let fields = given.fields.iter().filter(|it| Some(&it.name) == name);
        let mut forms = forms.chain(fields.map(|it| it.ty.clone())).peekable();
        self.around += 1;
        let fits = forms.peek().is_none()
            || forms.any(|form| {
                if let Ty::Fn(form) = &form {
                    self.function(form, called, true).is_ok()
                } else {
                    self.goes(&form, &method)
                }
            });
        self.around -= 1;
        fits
    }

    /// What's in `data` and in `error` where `ty` is how some packages answer: with both of them, or with a `success` and
    /// one of the two.
    fn answer(&self, ty: &Ty) -> Option<[Vec<Ty>; 2]> {
        if !matches!(ty, Ty::Adt(adt) if is_of_a_package(&adt.def)) {
            return None;
        }
        if let Some(members) = self.members(ty) {
            let answers = members.iter().map(|member| self.answer(member));
            let (data, errors): (Vec<_>, Vec<_>) = answers
                .map(|it| it.map(|[data, error]| (data, error)))
                .collect::<Option<_>>()?;
            return Some([data.concat(), errors.concat()]);
        }
        let object = self.object(ty).filter(|it| it.functions.is_some())?;
        let [data, errors, success] = ["data", "error", "success"].map(|name| {
            let fields = object
                .fields
                .iter()
                .filter(|field| field.name.as_str() == name);
            let types = fields.map(|field| field.ty.behind_null().clone());
            types.collect::<Vec<_>>()
        });
        let is_one = data.len() + errors.len() + success.len() > 1;
        is_one.then_some([data, errors])
    }

    /// Whether a `held` is read from a `written` by its JSON form (Types → How a database call's value is read). What
    /// only the value itself can say is checked when it arrives.
    fn json_form(&mut self, written: &Ty, held: &Ty) -> Result<(), Misfit> {
        let Ty::Adt(adt) = held else {
            return Err(Misfit::Types);
        };
        let has = |field: &str, ty: &Ty| {
            let object = self.object(written);
            object.is_some_and(|it| {
                it.fields
                    .iter()
                    .any(|it| it.name.as_str() == field && it.ty == *ty)
            })
        };
        let is_text = *written == Ty::STRING;

        let decl = adt.def.key().and_then(|key| self.db.type_decl(key));
        let is_read = match decl.as_ref().map(|decl| &decl.kind) {
            Some(TypeDeclKind::Newtype { inner, .. }) => return self.value(written, inner),
            Some(TypeDeclKind::Union { .. }) if adt.def.as_item().is_some() => {
                let is_of_names = Union::of(self.db, held).is_some_and(|it| it.is_of_names());
                is_text && is_of_names || has("$", &Ty::STRING)
            }
            _ => match (adt.def.name(), as_list_ty(written)) {
                ("Set", Some(item)) => return self.value(item, &adt.args[0]),
                ("Percent" | "Size", _) => *written == Ty::NUMBER,
                ("Money", _) => has("minor", &Ty::NUMBER) && has("currency", &Ty::STRING),
                ("Json" | "Map" | "Rate", _) => true,
                (
                    "Bytes" | "Currency" | "Duration" | "Instant" | "Link" | "PlainDate"
                    | "PlainDateTime" | "PlainTime" | "SafeHtml" | "TimeZone" | "Url"
                    | "ZonedDateTime",
                    _,
                ) => is_text && adt.def.as_item().is_none(),
                _ => false,
            },
        };
        if is_read { Ok(()) } else { Err(Misfit::Types) }
    }

    /// The types that a value of the union `ty` can have.
    fn members(&self, ty: &Ty) -> Option<Vec<Ty>> {
        let Ty::Adt(adt) = ty else {
            return None;
        };
        let decl = self.db.type_decl(adt.def.key()?)?;
        let TypeDeclKind::Union { members, .. } = &decl.kind else {
            return None;
        };
        let types = members.iter().filter_map(|member| member.kind.ty());
        Some(types.map(|ty| ty.subst_params(&adt.args)).collect())
    }

    fn object(&self, ty: &Ty) -> Option<Object> {
        let Ty::Adt(adt) = ty else {
            return None;
        };
        if !is_written_with_braces(&adt.def) {
            return None;
        }
        let decl = self.db.type_decl(adt.def.key()?)?;
        let functions = if let TypeDeclKind::Foreign { functions, .. } = &decl.kind {
            Some(functions.clone())
        } else {
            None
        };
        let (TypeDeclKind::Record { fields, .. } | TypeDeclKind::Foreign { fields, .. }) =
            &decl.kind
        else {
            return None;
        };
        let has_unread_names = decl.has_lost_part || fields.iter().any(has_other_name);
        let fields = fields.iter().map(|field| FieldDecl {
            ty: field.ty_in(ty),
            ..field.clone()
        });
        let fields = fields.collect();
        Some(Object {
            fields,
            functions,
            has_unread_names,
        })
    }
}

/// A record, or an object of a package, which has `functions`.
struct Object {
    fields: Vec<FieldDecl>,
    functions: Option<Vec<LibraryFunction>>,
    /// Whether it may have a field whose name nobody knows here.
    has_unread_names: bool,
}

impl Object {
    fn has_field(&self, name: Option<&Name>) -> bool {
        self.functions.is_some() && self.fields.iter().any(|it| Some(&it.name) == name)
    }

    /// The forms of its method `name`.
    fn methods(&self, name: Option<&Name>) -> impl Iterator<Item = &LibraryFunction> {
        let functions = self.functions.iter().flatten();
        functions.filter(move |it| it.on_a_value && it.key.name.ident() == name)
    }
}

/// Whether an object with these `fields` is a tuple of JavaScript: they're called `0`, `1` and so on.
pub(crate) fn is_tuple(fields: &[FieldDecl]) -> bool {
    let mut names = fields.iter().map(|field| field.name.as_str()).enumerate();
    !fields.is_empty() && names.all(|(at, name)| name == at.to_string())
}

/// Whether JavaScript knows `field` by another name, which its declaration doesn't keep (Types → A field's name
/// outside the code).
fn has_other_name(field: &FieldDecl) -> bool {
    field.name.is_missing() || field.attrs.iter().any(|attr| attr.as_str() == "named")
}
