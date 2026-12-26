//! The check of a written value against what its setting takes.

use laros_base::Name;
use laros_diagnostics::{
    Edit, ItemPart, Message,
    messages::{G003, G005, G006},
};

use crate::body::{CallArg, Expr, ExprId, Stmt, TypeRef, TypeRefId, UnaryOp};
use crate::item_tree::EnvEntry;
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
                !matches!(reason, Expr::Lit(_))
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
            (Takes::OneOf(_), Expr::Path(_) | Expr::Call { .. }) => {
                return self.case(to, takes, id);
            }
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
            (Takes::Image, Expr::Path(_)) => return None,
            _ => return if self.waits(id) { None } else { Some(false) },
        };
        Some(fits)
    }

    /// Whether what the value `id` is waits for type checking: it's no literal, and no name that nothing
    /// declares.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other expression is worked out, like a call or an `if`"
    )]
    fn waits(&self, id: ExprId) -> bool {
        match &self.body.exprs[id] {
            Expr::Lit(_)
            | Expr::List(_)
            | Expr::Map(_)
            | Expr::Braces(_)
            | Expr::EmptyBraces
            | Expr::Record { .. }
            | Expr::Null => false,
            Expr::Path(path) => path.segments.len() > 1 || self.is_brought_in(id),
            Expr::Field { .. } => !self.starts_unfound(id),
            Expr::Unary { op, operand } => *op != UnaryOp::Neg || self.waits(*operand),
            _ => true,
        }
    }

    /// Whether name lookup found nothing by what `id` starts with: the `process.env` of
    /// `process.env.PORT`, or the `site` of `site.port`.
    fn starts_unfound(&self, mut id: ExprId) -> bool {
        while let Expr::Field { base, .. } = self.body.exprs[id] {
            if self.is_unfound(id) {
                return true;
            }
            id = base;
        }
        self.is_unfound(id)
    }

    /// Whether the name `id` is one that the file imports or declares, not a built-in value's. What it
    /// names may be lost to an error of its own.
    fn is_brought_in(&self, id: ExprId) -> bool {
        match self.resolution.expr_resolutions.get(id) {
            Some(Resolution::Local(_) | Resolution::Item(_) | Resolution::External(_)) => true,
            Some(Resolution::Unknown) => !self.is_unfound(id),
            _ => false,
        }
    }

    /// Whether name lookup found nothing by the name `id`, and says so there.
    fn is_unfound(&self, id: ExprId) -> bool {
        self.unfound.contains(&self.anchor(At::Expr(id)))
    }

    /// Checks the name or the call `id` where one of a few built-in values goes, and says whether it's one
    /// of those that `takes` lists.
    fn case(&mut self, to: For<'a>, takes: Takes, id: ExprId) -> Option<bool> {
        let body = self.body;
        let (callee, args) = if let Expr::Call { callee, args, .. } = &body.exprs[id] {
            (*callee, args.as_slice())
        } else {
            (id, &[][..])
        };
        let Expr::Path(path) = &body.exprs[callee] else {
            return None;
        };
        let [name] = path.segments.as_slice() else {
            return None;
        };
        let Takes::OneOf(cases) = takes else {
            return None;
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
                self.report_value(to, takes, named.unwrap_or(At::Expr(arg.value)));
            }
            return Some(true);
        }
        if let Some(later) = SettingRow::find(to.row.name, name.as_str()) {
            self.later(later, At::Expr(callee));
            return None;
        }
        if self.is_brought_in(callee) {
            None
        } else {
            Some(false)
        }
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
            // Another of the config's records is wrong here, and name lookup reports any other type.
            return SettingRow::of_block(name).next().map(|_| false);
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
        (is_env && !self.is_brought_in(*base)).then_some(name)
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
