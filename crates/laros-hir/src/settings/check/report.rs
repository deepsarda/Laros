//! What the check of a config reports, and where.

use laros_diagnostics::{
    Anchor, Arg, Code, Diagnostic, Edit, ItemPart, Message, NoteId,
    messages::{G001, G002, G003, G004, G007},
    nearest_name,
};

use crate::body::{Body, Expr, ExprId, TypeRefId};
use crate::resolve::{Resolution, ResolveAnchor};
use crate::settings::table::{
    CREDENTIALS, IN_SEVERAL_BLOCKS, ONLY_CLOSE, PLURAL, TEXT_INSTEAD, UNTIL_THEN,
};
use crate::settings::written::fits_without_quotes;
use crate::settings::{Default, SETTINGS, SettingRow, Takes};
use crate::visit::{BodyVisitor, walk_expr, walk_type_ref};

use super::value::text_of;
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
        // Another tool's name for one that ships later is that one too, wherever else the name could go.
        let is_later = |row: &&SettingRow| {
            row.is_later() && (row.name == name || row.elsewhere.contains(&name))
        };
        if let Some(row) = SettingRow::of_block(block).find(is_later) {
            self.later(row, name, at);
            return None;
        }
        if let Some(row) = SettingRow::find(block, name) {
            return Some(row);
        }
        if let Some((_, message)) = IN_SEVERAL_BLOCKS.iter().find(|(it, _)| *it == name) {
            self.report(message(name), at);
            return None;
        }
        let named = |row: &&SettingRow| !row.is_later() && row.elsewhere.contains(&name);
        let own = SettingRow::of_block(block).find(named);
        let home = SETTINGS
            .iter()
            .find(|row| row.name == name && !row.is_later() && !is_a_call(row.block));
        if let (None, Some(row)) = (own, home) {
            let (home, example) = (row.block, row.example);
            self.report(
                G002::OneHome {
                    name,
                    home,
                    example,
                },
                at,
            );
            return None;
        }
        // `theirs` is `name`, or what it's a misspelling of.
        let other_tools_name = |theirs: &str, row: &SettingRow| -> Message {
            let (ours, example) = (row.name, row.example);
            if ONLY_CLOSE.contains(&theirs) {
                G001::ComesClosest {
                    name,
                    ours,
                    example,
                }
                .into()
            } else {
                G001::OtherToolsName {
                    name,
                    ours,
                    example,
                }
                .into()
            }
        };
        let mut edit = None;
        let message = if let Some(row) = own.or_else(|| SETTINGS.iter().find(named)) {
            other_tools_name(name, row)
        } else {
            let rows = || SettingRow::of_block(block).filter(|row| !row.is_later());
            // One that's written without its name is offered only where there's nothing else.
            let has_a_name = |row: &&SettingRow| row.default != Default::Leading;
            let is_offered =
                |row: &&SettingRow| has_a_name(row) || !rows().any(|it| has_a_name(&it));
            let names: Vec<&str> = rows().filter(is_offered).map(|row| row.name).collect();
            let elsewhere =
                || rows().flat_map(|row| row.elsewhere.iter().map(move |&name| (name, row)));
            if let Some(near) = nearest_name(name, names.iter().copied()) {
                edit = Some(Edit::safe_replace(self.anchor(at), near));
                G001::Near { block, name, near }.into()
            } else if let Some(near) = nearest_name(name, elsewhere().map(|(name, _)| name))
                && let Some((_, row)) = elsewhere().find(|&(name, _)| name == near)
            {
                other_tools_name(near, row)
            } else if let &[only] = names.as_slice() {
                G001::OnlyOne { block, name, only }.into()
            } else {
                let names = NoteId::Names.with(names);
                if block == "config" {
                    G001::NoneLikeIt { name, names }.into()
                } else {
                    G001::NoneLikeItInABlock { block, name, names }.into()
                }
            }
        };
        self.report_with(message, at, edit);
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
            let missing = NoteId::Names.with(missing.iter().map(|row| row.name));
            self.report(
                G007 {
                    name: block,
                    missing,
                    example: first.example,
                },
                at,
            );
        }
    }

    /// Reports that `row` ships later, which is written as `name`.
    pub(super) fn later(&mut self, row: &SettingRow, name: &str, at: At) {
        let own = UNTIL_THEN
            .iter()
            .find(|(block, names, _)| *block == row.block && names.contains(&row.name));
        let message = own.map_or_else(
            || G004::Setting { name }.into(),
            |(.., message)| message(name),
        );
        self.report(message, at);
    }

    /// Reports that the value `id` isn't what `takes` says, unless [another error](Self::is_told) is
    /// enough. `whole` is all that `to` takes, which is a list where `id` is one of its items.
    pub(super) fn wrong(&mut self, to: For<'a>, whole: Takes, takes: Takes, id: ExprId) {
        if self.is_told(id) {
            return;
        }
        self.settle_all(id);
        let (name, at) = (to.name, At::Expr(id));
        let one = if let Takes::Or(one, _) = takes {
            *one
        } else {
            takes
        };
        let text = text_of(&self.body.exprs[id]);
        if let Some(value) = text.filter(|text| fits_without_quotes(takes, text)) {
            let edit = Edit::safe_replace(self.anchor(at), value);
            self.report_with(G003::InQuotes { name, value }, at, Some(edit));
        } else if text.is_some()
            && let Some((.., message)) = TEXT_INSTEAD
                .iter()
                .find(|(takes, env, _)| *takes == one && *env == to.row.env)
        {
            self.report(message(name), at);
        } else {
            self.report_value(to, whole, at);
        }
    }

    /// Reports that `to` needs something else than what stands at `at`: what `takes` says.
    pub(super) fn report_value(&mut self, to: For<'a>, takes: Takes, at: At) {
        let message = G003::Value {
            name: to.name,
            takes: takes.words(to.row.env),
            example: to.row.example,
        };
        self.report(message, at);
    }

    /// Reports the `:` between the name of the setting `n` and its block.
    pub(super) fn colon_before_a_block(&mut self, to: For<'a>, n: u32, at: At) {
        let message = G003::ColonBeforeABlock {
            name: to.name,
            example: to.row.example,
        };
        let colon = self.anchor(At::Part(ItemPart::SettingColon(n)));
        self.report_with(message, at, Some(Edit::safe_replace(colon, "")));
    }

    /// Takes the place of what name lookup says of each name in the value `id`.
    pub(super) fn settle_all(&mut self, id: ExprId) {
        let mut names = self.names_in(id);
        names.retain(|&at| self.is_unfound(at));
        let settled: Vec<Anchor> = names.into_iter().map(|at| self.anchor(at)).collect();
        self.out.settled.extend(settled);
    }

    /// Whether the value `id` has its error already: at what's declared beside the block, at a name that
    /// another error has lost, or at one like `process.env`.
    fn is_told(&self, id: ExprId) -> bool {
        let names = self.names_in(id);
        let is_told = |&at: &At| {
            let found = match at {
                At::Expr(id) => self.resolution.expr_resolutions.get(id),
                At::Type(id) => self.resolution.type_resolutions.get(id),
                At::Part(_) | At::Name(..) => None,
            };
            matches!(found, Some(Resolution::Unknown))
                || matches!(found, Some(Resolution::Item(it)) if it.file == self.block.item.file)
        };
        names.iter().any(is_told) && !names.iter().any(|&at| self.is_unfound(at))
    }

    /// Whether name lookup found nothing at `at`, and says so there.
    pub(super) fn is_unfound(&self, at: At) -> bool {
        self.unfound.contains_key(&self.anchor(at))
    }

    /// Says `message` of each name in the value `id` of which name lookup only knows that nothing has it. The
    /// quick fix that writes quotes stays where a text goes, which `is_text` tells.
    pub(super) fn explain(
        &mut self,
        id: ExprId,
        message: fn(Arg) -> Message,
        is_text: impl Fn() -> bool,
    ) {
        for at in self.names_in(id) {
            if let Some(error) = self.unfound.get(&self.anchor(at)).copied()
                && error.code() == Code::F007
                && error.message.row().is_none()
                && error.message.word("near").is_none()
                && let Some(name) = error.message.word("name")
            {
                let edit = error.edit.clone().filter(|_| is_text());
                self.out.settled.push(self.anchor(at));
                self.report_with(message(name.clone()), at, edit);
            }
        }
    }

    /// Every place in the value `id` where name lookup may have an error.
    fn names_in(&self, id: ExprId) -> Vec<At> {
        let mut names = NamesIn(Vec::new());
        names.visit_expr(self.body, id);
        names.0
    }

    /// Takes the place of what name lookup says of the name `id`.
    pub(super) fn settle(&mut self, id: ExprId) {
        let at = self.anchor(At::Expr(id));
        self.out.settled.push(at);
    }

    pub(super) fn report(&mut self, message: impl Into<Message>, at: At) {
        self.report_with(message, at, None);
    }

    /// Every error of the check goes through here. A value that isn't there has its error from the
    /// parser, and no place for another.
    pub(super) fn report_with(&mut self, message: impl Into<Message>, at: At, edit: Option<Edit>) {
        if let At::Expr(id) = at
            && matches!(self.body.exprs[id], Expr::Missing)
        {
            return;
        }
        let error = Diagnostic::new(message, self.anchor(at));
        self.out.errors.push(match edit {
            Some(edit) => error.with_edit(edit),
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

/// Whether `block` is a way to send a destination its key, or the `plural(…)` of a text. The parts of one, like
/// `value` or `one`, are never offered for a name that stands elsewhere.
fn is_a_call(block: &str) -> bool {
    CREDENTIALS
        .iter()
        .chain(PLURAL)
        .any(|case| case.strip_suffix("(…)") == Some(block))
}

/// The name of the setting `n`.
pub(super) const fn setting(n: u32) -> At {
    At::Part(ItemPart::Setting(n))
}
