//! The check of a written value against what its setting takes.

use laros_base::Name;
use laros_diagnostics::{
    Edit, ItemPart, Message,
    messages::{G003, G005, G006},
};

use crate::body::{Body, CallArg, Expr, ExprId, Stmt, TypeRef, TypeRefId};
use crate::literal::{DurationUnit, Literal};
use crate::resolve::Resolution;
use crate::settings::table::NOT_PUBLIC;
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
            | (Takes::Plugins, Expr::List(_))
            | (Takes::Reasons, Expr::EmptyBraces) => true,
            // What a package gives, or an imported file, waits for type checking.
            (Takes::Plugins, _) if !is_written_out(expr) && !self.is_unfound(At::Expr(id)) => {
                return None;
            }
            (Takes::Image, Expr::Path(_)) => return None,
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
                let named = arg.name.is_some().then_some(At::Name(id, 0));
                let at = named.unwrap_or(At::Expr(arg.value));
                self.report_value(to, Takes::OneOf(cases), at);
            }
            return Some(true);
        }
        if let Some(later) = SettingRow::find(to.row.name, name.as_str()) {
            self.later(later, At::Expr(callee));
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
                let at = At::Name(call, n);
                (self.row(case, name.as_str(), at), name.as_str())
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
        let env_ty = self
            .signature
            .signature_types
            .env
            .get(n as usize)
            .copied()
            .filter(|&ty_id| !matches!(self.signature.types[ty_id], TypeRef::Missing));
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

/// Whether the variable whose signature type is `env_ty` may be of the type `ty`.
fn is_declared_as(signature: &Body, env_ty: Option<TypeRefId>, ty: &str) -> bool {
    let Some(mut ty_id) = env_ty else {
        return true;
    };
    while let TypeRef::Nullable(inner) = signature.types[ty_id] {
        ty_id = inner;
    }
    match &signature.types[ty_id] {
        TypeRef::Named { path, args } if args.is_empty() && path.segments.len() == 1 => {
            let name = path.segments[0].as_str();
            name == ty || !OTHER_TYPES.contains(&name)
        }
        TypeRef::Missing
        | TypeRef::Nullable(_)
        | TypeRef::Named { .. }
        | TypeRef::Function { .. } => true,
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
