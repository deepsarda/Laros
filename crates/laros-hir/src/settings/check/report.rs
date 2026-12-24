//! What the check of a config reports, and where.

use laros_base::Name;
use laros_diagnostics::{Anchor, Arg, Code, Diagnostic, Edit, ItemPart, NoteId, nearest_name};

use crate::body::{Body, Expr, ExprId, TypeRefId};
use crate::resolve::ResolveAnchor;
use crate::settings::table::CREDENTIALS;
use crate::settings::{Default, SETTINGS, SettingRow, Takes, any_of};
use crate::visit::{BodyVisitor, walk_expr, walk_type_ref};

use super::{Check, For};

/// Where an error stands in the config.
#[derive(Clone, Copy)]
pub(super) enum At {
    /// A setting's name, or the `:` after it.
    Part(ItemPart),
    Expr(ExprId),
    /// The name of a call's argument or of a record's field, by its place among them.
    Name(ExprId, u32),
    Type(TypeRefId),
}

impl<'a> Check<'a> {
    /// The row of `name` in `block`. Where it has none, or one that ships later, that's the error at `at`.
    pub(super) fn row(&mut self, block: &str, name: &str, at: At) -> Option<&'static SettingRow> {
        if let Some(row) = SettingRow::find(block, name) {
            if row.is_later() {
                self.later(row, at);
                return None;
            }
            return Some(row);
        }
        let named = |row: &&SettingRow| !row.is_later() && row.elsewhere.contains(&name);
        let homes: Vec<&SettingRow> = SETTINGS
            .iter()
            .filter(|row| row.name == name && !row.is_later() && !is_a_credential(row.block))
            .collect();
        let own = SettingRow::of_block(block).find(named);
        if let (None, [first, ..]) = (own, homes.as_slice()) {
            let blocks = any_of(homes.iter().map(|row| format!("`{}`", row.block)));
            self.report(Code::G002, at, [name, &blocks, first.example].map(text));
            return None;
        }
        let mut edit = None;
        let fix = if let Some(row) = own.or_else(|| SETTINGS.iter().find(named)) {
            in_laros_it_is(row)
        } else {
            let rows = || SettingRow::of_block(block).filter(|row| !row.is_later());
            let names: Vec<&str> = rows().map(|row| row.name).collect();
            let elsewhere =
                || rows().flat_map(|row| row.elsewhere.iter().map(move |&name| (name, row)));
            if let Some(near) = nearest_name(name, names.iter().copied()) {
                edit = Some((at, near.to_owned()));
                Arg::Note(NoteId::DidYouMeanTheKeyword, [text(near)].into())
            } else if let Some(near) = nearest_name(name, elsewhere().map(|(name, _)| name))
                && let Some((_, row)) = elsewhere().find(|&(name, _)| name == near)
            {
                in_laros_it_is(row)
            } else if let [only] = names.as_slice() {
                Arg::Note(NoteId::ItsOneSetting, [text(only)].into())
            } else {
                let names = names
                    .into_iter()
                    .map(|name| Arg::Name(Name::new(name)))
                    .collect();
                Arg::Note(
                    NoteId::ItsSettings,
                    [Arg::Note(NoteId::Names, names)].into(),
                )
            }
        };
        self.report_with(Code::G001, at, [text(block), text(name), fix], edit);
        None
    }

    /// Reports what `block` needs and what isn't among the `written` names. Where one of those is no
    /// setting of the block, it may be the one that's missing, and has its error.
    pub(super) fn required(&mut self, block: &str, written: &[&str], at: At) {
        if written
            .iter()
            .any(|name| SettingRow::find(block, name).is_none())
        {
            return;
        }
        let missing = SettingRow::of_block(block).filter(|row| {
            matches!(row.default, Default::Required | Default::Leading)
                && !written.contains(&row.name)
        });
        let missing: Vec<&SettingRow> = missing.collect();
        if let [first, ..] = missing.as_slice() {
            let names = missing
                .iter()
                .map(|row| Arg::Name(Name::new(row.name)))
                .collect();
            let args = [
                text(block),
                Arg::Note(NoteId::Names, names),
                text(first.example),
            ];
            self.report(Code::G007, at, args);
        }
    }

    pub(super) fn later(&mut self, row: &SettingRow, at: At) {
        let fix = match (row.block, row.takes) {
            ("target", Takes::OwnRuntime) => {
                Arg::Note(NoteId::WaitsForItsTarget, [text(row.name)].into())
            }
            ("target", _) => Arg::Note(NoteId::UseCustomForNow, [].into()),
            _ => Arg::Note(NoteId::LeaveItOutForNow, [].into()),
        };
        self.report(Code::G004, at, [text(row.name), fix]);
    }

    /// Reports that `to` takes something else than the value `id`, which `edit` writes, if it can.
    pub(super) fn wrong(
        &mut self,
        to: For<'a>,
        takes: Takes,
        id: ExprId,
        edit: Option<(At, String)>,
    ) {
        self.settle_all(id);
        self.report_wrong(to, takes, At::Expr(id), edit);
    }

    pub(super) fn report_wrong(
        &mut self,
        to: For<'a>,
        takes: Takes,
        at: At,
        edit: Option<(At, String)>,
    ) {
        let args = [to.name, &takes.words(to.row.env), to.row.example].map(text);
        self.report_with(Code::G003, at, args, edit);
    }

    /// Takes the place of what name lookup says of each name in the value `id`.
    pub(super) fn settle_all(&mut self, id: ExprId) {
        let mut names = NamesIn(Vec::new());
        names.visit_expr(self.body, id);
        let settled = names.0.into_iter().map(|at| self.anchor(at));
        let settled: Vec<Anchor> = settled.filter(|at| self.unfound.contains(at)).collect();
        self.out.settled.extend(settled);
    }

    /// Takes the place of what name lookup says of the name `id`.
    pub(super) fn settle(&mut self, id: ExprId) {
        let at = self.anchor(At::Expr(id));
        self.out.settled.push(at);
    }

    pub(super) fn report<const N: usize>(&mut self, code: Code, at: At, args: [Arg; N]) {
        self.report_with(code, at, args, None);
    }

    /// Every error of the check goes through here. A value that isn't there has its error from the
    /// parser, and no place for another.
    fn report_with<const N: usize>(
        &mut self,
        code: Code,
        at: At,
        args: [Arg; N],
        edit: Option<(At, String)>,
    ) {
        if let At::Expr(id) = at
            && matches!(self.body.exprs[id], Expr::Missing)
        {
            return;
        }
        let error = Diagnostic::new(code, self.anchor(at), args);
        self.out.errors.push(match edit {
            Some((at, text)) => error.with_edit(Edit::safe_replace(self.anchor(at), text)),
            None => error,
        });
    }

    pub(super) fn anchor(&self, at: At) -> Anchor {
        match at {
            At::Part(part) => Anchor::Item {
                item: self.block.item.clone(),
                part,
            },
            At::Expr(id) => ResolveAnchor::Expr(id).in_body(&self.block),
            At::Name(expr, name) => ResolveAnchor::ExprName { expr, name }.in_body(&self.block),
            At::Type(ty) => ResolveAnchor::TypeRef(ty).in_body(&self.block),
        }
    }
}

/// Every place in a value where name lookup may have an error.
struct NamesIn(Vec<At>);

impl BodyVisitor for NamesIn {
    fn visit_expr(&mut self, body: &Body, id: ExprId) {
        self.0.push(At::Expr(id));
        walk_expr(self, body, id);
    }

    fn visit_type_ref(&mut self, body: &Body, id: TypeRefId) {
        self.0.push(At::Type(id));
        walk_type_ref(self, body, id);
    }
}

/// Whether `block` is a way to send a destination its key. The parts of one, like `value`, are never
/// offered for a name that stands elsewhere.
fn is_a_credential(block: &str) -> bool {
    CREDENTIALS
        .iter()
        .any(|case| case.strip_suffix("(…)") == Some(block))
}

/// The name of the setting `n`.
pub(super) const fn setting(n: u32) -> At {
    At::Part(ItemPart::Setting(n))
}

/// The advice for another tool's name for `row`.
fn in_laros_it_is(row: &SettingRow) -> Arg {
    Arg::Note(
        NoteId::InLarosItIs,
        [row.name, row.example].map(text).into(),
    )
}

pub(super) fn text(text: &str) -> Arg {
    Arg::Text(text.into())
}
