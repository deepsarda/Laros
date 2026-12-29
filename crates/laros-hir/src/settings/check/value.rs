//! The check of a written value against what its setting takes.

use laros_base::Name;
use laros_diagnostics::{
    Edit, ItemPart, Message,
    messages::{F007, G003, G005, G006},
};
use laros_syntax::values_of_runtime_text;

use crate::body::{Body, CallArg, Expr, ExprId, MapKey, Stmt, TypeRef, TypeRefId};
use crate::filled_text::{FilledText, holes_of, in_a_hole};
use crate::literal::{DurationUnit, Literal};
use crate::resolve::Resolution;
use crate::scope::FileBinding;
use crate::settings::table::{LEVELS, NOT_PUBLIC};
use crate::settings::written::text_fits;
use crate::settings::{Default, SettingRow, Takes};

use super::report::At;
use super::together::Written;
use super::{Check, For};

impl<'a> Check<'a> {
    /// Checks the value `id`, written for something that `takes` this.
    pub(super) fn value(&mut self, to: For<'a>, takes: Takes, id: ExprId) {
        if self.fits(to, takes, id) == Some(false) {
            self.wrong(to, takes, takes, id);
        } else if to.row.block == "runtimeText" {
            self.values_in_text(to.row.name, id);
        }
    }

    /// Checks the default `value` of the variable `name`: a name in it that nothing declares is a value.
    pub(super) fn env_default(&mut self, name: &Name, value: ExprId) {
        let n = self.variables.iter().position(|it| it.name == *name);
        let ty = n.and_then(|n| self.env_type(n));
        let ty = ty.and_then(|ty| name_of_type(self.signature, ty));
        let ty = ty.unwrap_or_default();
        let is_text = || ty == "string";
        // `.env` files have a level in small letters. No other type here has cases that are known.
        if let (Expr::Path(path), "LogLevel") = (&self.body.exprs[value], ty)
            && self.is_unfound(At::Expr(value))
            && let Some(name) = path.segments.first().map(Name::as_str)
            && let Some(&near) = LEVELS.iter().find(|it| it.eq_ignore_ascii_case(name))
        {
            self.settle(value);
            let edit = Edit::unsafe_replace(self.anchor(At::Expr(value)), near);
            return self.report_with(F007::Near { name, near }, At::Expr(value), Some(edit));
        }
        self.explain(value, |name| F007::EnvDefault { name }.into(), is_text);
    }

    /// Whether `takes` takes the value `id`. `None` when that waits for type checking, or when what's
    /// wrong inside the value is reported.
    fn fits(&mut self, to: For<'a>, takes: Takes, id: ExprId) -> Option<bool> {
        let body = self.body;
        let expr = &body.exprs[id];
        if let Some(name) = self.name_in_env(id) {
            // One variable is never a list.
            if matches!(takes, Takes::List(..)) && to.row.env.is_some() {
                return Some(false);
            }
            self.variable(to, id, name);
            return None;
        }
        if let Takes::Or(one, other) = takes {
            let fits = self.fits(to, *one, id);
            return if fits == Some(false) {
                self.fits(to, *other, id)
            } else {
                fits
            };
        }
        if let Some(text) = text_of(expr) {
            return Some(text_fits(takes, text));
        }
        let fits = match (takes, expr) {
            (Takes::Boolean, Expr::Lit(Literal::Bool(_)))
            | (Takes::Size, Expr::Lit(Literal::Size { .. }))
            | (Takes::Null, Expr::Null)
            | (Takes::Reasons, Expr::EmptyBraces)
            // Their values are checked with the whole text, in `values_in_text`.
            | (Takes::FilledText, Expr::Str { tag: None, .. })
            | (Takes::Count, _) => true,
            (Takes::Plugins, Expr::List(items)) => {
                for &item in items {
                    if let Expr::Path(_) = body.exprs[item] {
                        self.explain(item, |name| F007::FromAPackage { name }.into(), || false);
                    }
                }
                true
            }
            // What a package gives, or an imported file, waits for type checking.
            (Takes::Plugins, _) if !is_written_out(expr) && !self.is_unfound(At::Expr(id)) => {
                return None;
            }
            (Takes::Image, Expr::Path(_)) => return self.icon(to, id),
            (Takes::Whole(from, to), Expr::Lit(Literal::Number(n))) => n.to_f64().is_none_or(|n| {
                let is_under = to.is_none_or(|to| n <= f64::from(to));
                n.fract() == 0.0 && n >= f64::from(from) && is_under
            }),
            (Takes::Percent, Expr::Lit(Literal::Percent(n))) => {
                n.to_f64().is_none_or(|n| (0.0..=100.0).contains(&n))
            }
            (Takes::Lasting(from, _), Expr::Lit(Literal::Duration { value, unit })) => value
                .to_f64()
                .is_none_or(|n| n * milliseconds(*unit) >= f64::from(from)),
            (Takes::Reasons, Expr::Map(entries)) => entries.iter().all(|(key, reason)| {
                let reason = &body.exprs[*reason];
                let is_given = matches!(reason, Expr::Missing)
                    || text_of(reason).is_some_and(|text| !text.trim().is_empty());
                is_given && matches!(key, MapKey::Value(_))
            }),
            (Takes::List(each, _), Expr::List(items)) => {
                for &item in items {
                    if self.fits(to, *each, item) == Some(false) {
                        self.wrong(to, takes, *each, item);
                    }
                }
                true
            }
            (Takes::OneOf(cases), _) => return self.case(to, cases, id),
            (
                Takes::Record(ty),
                Expr::Record {
                    ty: written,
                    fields,
                },
            ) => {
                return self.record(ty, id, (*written, fields));
            }
            (Takes::DestinationName, Expr::Path(path)) => {
                let names = body
                    .setting(&["destinations"])
                    .map(|stmt| &body.stmts[stmt]);
                let Some(Stmt::Setting { nested, .. }) = names else {
                    return Some(false);
                };
                self.settle(id);
                nested.iter().any(|&stmt| {
                    let name = path.segments.first().map(Name::as_str);
                    matches!(&body.stmts[stmt], Stmt::Setting { key, .. } if key.text() == name)
                })
            }
            _ => false,
        };
        Some(fits)
    }

    /// Checks the values that the text `id` inserts, the one called `name` in `runtimeText`: those in its `@{ }`,
    /// and the count of a `plural(…)`. A name there means nothing else.
    fn values_in_text(&mut self, name: &'static str, id: ExprId) {
        self.settle_all(id);
        let body = self.body;
        let values = values_of_runtime_text(name).to_vec();
        let text = FilledText { name, values };
        let mut check = |place: ExprId, write| {
            let at = self.anchor(At::Expr(place));
            self.out
                .errors
                .extend(text.wrong_value(body, place, at, write));
        };
        if let Expr::Call { args, .. } = &body.exprs[id] {
            let is_count = |name: &Name| name.as_str() == "count";
            let count = args
                .iter()
                .find(|arg| arg.name.as_ref().is_none_or(is_count));
            if let Some(count) = count {
                check(count.value, str::to_owned);
            }
            for form in args {
                holes_of(body, form.value).for_each(|hole| check(hole, in_a_hole));
            }
        }
        holes_of(body, id).for_each(|hole| check(hole, in_a_hole));
    }

    /// Checks the value `id` where one of the built-in values `cases` goes, and says whether it's one of
    /// them. Its type may stand in front, as in `LogLevel.Warn`.
    fn case(&mut self, to: For<'a>, cases: &'static [&'static str], id: ExprId) -> Option<bool> {
        let body = self.body;
        let (callee, args) = if let Expr::Call { callee, args, .. } = &body.exprs[id] {
            (*callee, args.as_slice())
        } else {
            (id, &[][..])
        };
        let name = if let Expr::Path(path) = &body.exprs[callee]
            && let Some(name) = path.segments.first()
        {
            name
        } else if let Expr::Field { base, name, .. } = &body.exprs[callee]
            && self.is_built_in(*base)
        {
            name
        } else {
            return Some(false);
        };
        for &case in cases {
            let with_settings = case.strip_suffix("(…)");
            if with_settings.unwrap_or(case) != name.as_str() {
                continue;
            }
            if let Some(case) = with_settings {
                self.arguments(case, id, callee, args);
            } else if let Some(arg) = args.first() {
                self.settle_all(arg.value);
                let named = arg.name.as_ref().filter(|name| !name.is_missing());
                let at = named.map_or(At::Expr(arg.value), |_| At::Name(id, 0));
                self.report_value(to, Takes::OneOf(cases), at);
            }
            return Some(true);
        }
        if let Some(later) = SettingRow::find(to.row.name, name.as_str()) {
            self.later(later, later.name, At::Expr(callee));
            return None;
        }
        Some(false)
    }

    /// Whether the name `id` is Laros's own, and none that the file imports.
    fn is_built_in(&self, id: ExprId) -> bool {
        let found = self.resolution.expr_resolutions.get(id);
        matches!(found, Some(Resolution::Std(_)))
    }

    /// Checks the arguments of the built-in value `case`, which `call` calls by the name `callee`.
    fn arguments(&mut self, case: &'static str, call: ExprId, callee: ExprId, args: &'a [CallArg]) {
        let Some(first) = SettingRow::of_block(case).next() else {
            return;
        };
        let mut leading = SettingRow::of_block(case).filter(|row| row.default == Default::Leading);
        let mut written = Vec::new();
        for (n, arg) in (0..).zip(args) {
            let (row, name) = if let Some(name) = &arg.name {
                // As in a record: one with no name has its error from the parser.
                let row = (!name.is_missing())
                    .then(|| self.row(case, name.as_str(), At::Name(call, n)))
                    .flatten();
                (row, name.as_str())
            } else if let Some(row) = leading.next() {
                (Some(row), case)
            } else {
                let (name, example) = (case, first.example);
                self.report(G003::NoName { name, example }, At::Expr(arg.value));
                self.settle_all(arg.value);
                return;
            };
            written.push(Written {
                name: row.map_or(name, |row| row.name),
                at: At::Expr(arg.value),
                value: Some(arg.value),
            });
            match row {
                Some(row) => self.value(For { row, name }, row.takes, arg.value),
                None => self.settle_all(arg.value),
            }
        }
        self.together(case, &written, At::Expr(callee));
    }

    /// Checks the record `id`, where a `ty` goes: the type it's `written` with, and its fields.
    fn record(
        &mut self,
        ty: &'static str,
        id: ExprId,
        written: (TypeRefId, &'a [(Name, ExprId)]),
    ) -> Option<bool> {
        let (type_ref, fields) = written;
        let TypeRef::Named { path, .. } = &self.body.types[type_ref] else {
            return None;
        };
        let name = path.segments.first().map_or("", Name::as_str);
        if name != ty {
            // A type that isn't declared has its error, which may know the right name.
            return (!self.is_unfound(At::Type(type_ref))).then_some(false);
        }
        let mut all = Vec::new();
        for (n, (name, value)) in (0..).zip(fields) {
            let at = At::Name(id, n);
            // A field with no name has its error from the parser.
            let row = (!name.is_missing())
                .then(|| self.row(ty, name.as_str(), at))
                .flatten();
            let (name, value) = (name.as_str(), *value);
            match row {
                Some(row) => self.value(For { row, name }, row.takes, value),
                None => self.settle_all(value),
            }
            let value = Some(value);
            all.push(Written { name, at, value });
        }
        self.together(ty, &all, At::Type(type_ref));
        Some(true)
    }

    /// Whether the name `id` is an imported PNG, which an app's icon is. How large it is, the build sees.
    fn icon(&mut self, to: For<'a>, id: ExprId) -> Option<bool> {
        match self.resolution.expr_resolutions.get(id) {
            Some(Resolution::External(FileBinding::Asset { file, .. })) => {
                let file = file.file_name();
                let ending = file.rsplit_once('.').map(|(_, ending)| ending);
                if !ending.is_some_and(|ending| ending.eq_ignore_ascii_case("png")) {
                    let name = to.name;
                    self.report(G003::NoPng { name, file }, At::Expr(id));
                    return None;
                }
                Some(true)
            }
            Some(Resolution::Item(_)) => Some(false),
            _ => {
                self.explain(id, |name| F007::Image { name }.into(), || false);
                None
            }
        }
    }

    /// The `x` of the value `id` when it's `env.x`.
    pub(super) fn name_in_env(&self, id: ExprId) -> Option<&'a Name> {
        let body = self.body;
        let Expr::Field { base, name, .. } = &body.exprs[id] else {
            return None;
        };
        let is_env = matches!(&body.exprs[*base], Expr::Path(path)
            if matches!(path.segments.as_slice(), [only] if only.as_str() == "env"));
        (is_env && self.is_built_in(*base)).then_some(name)
    }

    /// Checks the value `id`, which is `env.` and `name`: whether the setting may come from a variable,
    /// and whether this one is declared as it needs. A name that isn't declared has its error.
    fn variable(&mut self, to: For<'a>, id: ExprId, name: &Name) {
        let Some(needed) = to.row.env else {
            let message = G005 {
                name: to.name,
                example: to.row.example,
            };
            self.report(message, At::Expr(id));
            return;
        };
        let declared = (0..)
            .zip(&self.variables)
            .find(|(_, entry)| entry.name == *name);
        let Some((n, entry)) = declared else {
            return;
        };
        let (word, ty) = needed.rsplit_once(' ').unwrap_or(("", needed));
        let has_word = match word {
            "public" => entry.is_public,
            "@masked" => entry.attrs.iter().any(|attr| attr.as_str() == "masked"),
            _ => true,
        };
        let env_ty = self.env_type(n as usize);
        let has_type = is_declared_as(self.signature, env_ty, ty);
        if has_word && has_type {
            return;
        }
        let variable = name.clone();
        let message: Message = match NOT_PUBLIC.iter().find(|(it, _)| *it == to.row.name) {
            Some((_, message)) if !has_word => message(variable.as_str()),
            None if !has_word => G006::Masked { variable }.into(),
            _ => G006::Type {
                name: to.name,
                r#type: needed,
                variable,
            }
            .into(),
        };
        // `public` and `@masked` don't go together, so a word that's there already stays the author's.
        let has_another = !has_word && (entry.is_public || !entry.attrs.is_empty());
        let edit = env_ty
            .filter(|_| !has_another)
            .and_then(|ty_id| env_type_edit(self.signature, ty_id, ty, word, has_word, has_type))
            .map(|replacement| {
                Edit::safe_replace(
                    self.anchor(At::Part(ItemPart::EnvType(n))),
                    replacement.as_str(),
                )
            });
        self.report_with(message, At::Expr(id), edit);
    }

    /// The type that the variable `n` is written with. `None` for one lost to an error.
    fn env_type(&self, n: usize) -> Option<TypeRefId> {
        let ty = *self.signature.signature_types.env.get(n)?;
        (!matches!(self.signature.types[ty], TypeRef::Missing)).then_some(ty)
    }
}

/// Whether `expr` is a literal or braces, which no list of plugins is.
const fn is_written_out(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Lit(_) | Expr::Null | Expr::Map(_) | Expr::EmptyBraces | Expr::Record { .. }
    )
}

/// The text that `expr` writes, with nothing worked out in it.
pub(super) fn text_of(expr: &Expr) -> Option<&str> {
    if let Expr::Lit(Literal::String(text)) = expr {
        Some(text)
    } else {
        None
    }
}

/// The types that a variable can be declared with where another one is needed. Any other type may be a
/// newtype of the right one, so it waits for type checking.
const OTHER_TYPES: [&str; 7] = [
    "string", "number", "boolean", "Percent", "Duration", "Size", "LogLevel",
];

/// Whether the variable whose signature type is `env_ty` may be of the type `ty`.
fn is_declared_as(signature: &Body, env_ty: Option<TypeRefId>, ty: &str) -> bool {
    let name = env_ty.and_then(|env_ty| name_of_type(signature, env_ty));
    name.is_none_or(|name| name == ty || !OTHER_TYPES.contains(&name))
}

/// The name of the type `ty`, which may have a `?` behind it. `None` for one that's more than a name.
fn name_of_type(signature: &Body, mut ty: TypeRefId) -> Option<&str> {
    while let TypeRef::Nullable(inner) = signature.types[ty] {
        ty = inner;
    }
    match &signature.types[ty] {
        TypeRef::Named { path, args } if args.is_empty() => match path.segments.as_slice() {
            [name] => Some(name.as_str()),
            _ => None,
        },
        TypeRef::Named { .. }
        | TypeRef::Nullable(_)
        | TypeRef::Function { .. }
        | TypeRef::Missing => None,
    }
}

fn env_type_edit(
    signature: &Body,
    ty_id: TypeRefId,
    ty: &str,
    word: &str,
    has_word: bool,
    has_type: bool,
) -> Option<String> {
    let optional = if matches!(signature.types[ty_id], TypeRef::Nullable(_)) {
        "?"
    } else {
        ""
    };
    let written = if has_type {
        format_type_ref(signature, ty_id)?
    } else {
        format!("{ty}{optional}")
    };
    let word = if has_word { "" } else { word };
    Some(format!("{word} {written}").trim_start().to_owned())
}

fn format_type_ref(signature: &Body, ty_id: TypeRefId) -> Option<String> {
    laros_base::maybe_grow(|| match &signature.types[ty_id] {
        TypeRef::Missing => None,
        TypeRef::Nullable(inner) => Some(format!("{}?", format_type_ref(signature, *inner)?)),
        TypeRef::Named { path, args } => {
            let base = path
                .segments
                .iter()
                .map(Name::as_str)
                .collect::<Vec<_>>()
                .join(".");
            if args.is_empty() {
                Some(base)
            } else {
                let args: Option<Vec<String>> = args
                    .iter()
                    .map(|&arg| format_type_ref(signature, arg))
                    .collect();
                Some(format!("{base}<{}>", args?.join(", ")))
            }
        }
        TypeRef::Function { params, ret } => {
            let params: Option<Vec<String>> = params
                .iter()
                .map(|&p| format_type_ref(signature, p))
                .collect();
            Some(format!(
                "({}) => {}",
                params?.join(", "),
                format_type_ref(signature, *ret)?
            ))
        }
    })
}

const fn milliseconds(unit: DurationUnit) -> f64 {
    match unit {
        DurationUnit::Ms => 1.0,
        DurationUnit::S => 1000.0,
        DurationUnit::M => 60_000.0,
        DurationUnit::H => 3_600_000.0,
        DurationUnit::D => 86_400_000.0,
    }
}
