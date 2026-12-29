//! The check of a written value against what its setting takes.

use laros_base::Name;
use laros_diagnostics::{
    Edit, ItemPart, Message,
    messages::{F007, G003, G005, G006},
};

use crate::body::{CallArg, Expr, ExprId, Stmt, TypeRef, TypeRefId};
use crate::item_tree::EnvEntry;
use crate::literal::{DurationUnit, Literal};
use crate::resolve::Resolution;
use crate::settings::table::{LEVELS, NOT_PUBLIC};
use crate::settings::written::text_fits;
use crate::settings::{Default, SettingRow, Takes};

use super::report::At;
use super::{Check, For};

impl<'a> Check<'a> {
    /// Checks the value `id`, written for something that `takes` this.
    pub(super) fn value(&mut self, to: For<'a>, takes: Takes, id: ExprId) {
        if self.fits(to, takes, id) == Some(false) {
            self.wrong(to, takes, takes, id);
        }
    }

    /// Checks the default `value` of the variable `name`: a name in it that nothing declares is a value.
    pub(super) fn env_default(&mut self, name: &Name, value: ExprId) {
        let ty = self.variables.iter().find(|it| it.name == *name);
        let ty = ty.and_then(|entry| entry.ty.as_ref());
        let ty = ty.map_or("", |ty| ty.as_str().trim_end_matches([' ', '?']));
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
            | (Takes::Reasons, Expr::EmptyBraces) => true,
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
            (Takes::Image, Expr::Path(_)) => {
                self.explain(id, |name| F007::Image { name }.into(), || false);
                return None;
            }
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
            (Takes::Reasons, Expr::Map(entries)) => entries.iter().all(|&(_, reason)| {
                let reason = &body.exprs[reason];
                matches!(reason, Expr::Missing)
                    || text_of(reason).is_some_and(|text| !text.trim().is_empty())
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
            written.push(row.map_or(name, |row| row.name));
            match row {
                Some(row) => self.value(For { row, name }, row.takes, arg.value),
                None => self.settle_all(arg.value),
            }
        }
        self.required(case, &written, At::Expr(callee));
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
        for (n, (name, value)) in (0..).zip(fields) {
            // A field with no name has its error from the parser.
            let row = (!name.is_missing())
                .then(|| self.row(ty, name.as_str(), At::Name(id, n)))
                .flatten();
            let name = name.as_str();
            match row {
                Some(row) => self.value(For { row, name }, row.takes, *value),
                None => self.settle_all(*value),
            }
        }
        let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
        self.required(ty, &names, At::Type(type_ref));
        Some(true)
    }

    /// The `x` of the value `id` when it's `env.x`.
    fn name_in_env(&self, id: ExprId) -> Option<&'a Name> {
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
        let has_type = is_declared_as(entry, ty);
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
        let written = entry.ty.as_ref().filter(|_| !has_another);
        let edit = written.map(|written| {
            let optional = if written.as_str().ends_with('?') {
                "?"
            } else {
                ""
            };
            let ty = if has_type {
                written.as_str().to_owned()
            } else {
                format!("{ty}{optional}")
            };
            let word = if has_word { "" } else { word };
            let ty = format!("{word} {ty}");
            Edit::safe_replace(self.anchor(At::Part(ItemPart::EnvType(n))), ty.trim_start())
        });
        self.report_with(message, At::Expr(id), edit);
    }
}

/// Whether `expr` is a literal or braces, which no list of plugins is.
const fn is_written_out(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Lit(_)
            | Expr::Null
            | Expr::Map(_)
            | Expr::Braces(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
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

/// Whether the variable `entry` may be of the type `ty`.
fn is_declared_as(entry: &EnvEntry, ty: &str) -> bool {
    entry.ty.as_ref().is_none_or(|written| {
        let written = written.as_str().trim_end_matches([' ', '?']);
        written == ty || !OTHER_TYPES.contains(&written)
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
