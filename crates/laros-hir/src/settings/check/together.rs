//! What the settings of one block say of each other: one that needs another, and those that don't go together
//! (API reference → 17. Configuration, setting by setting; 15.2 Offline start).

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::{G007, G009};

use crate::body::{Expr, ExprId};
use crate::literal::Literal;
use crate::settings::{Default, SettingRow};

use super::Check;
use super::report::At;
use super::value::text_of;

/// What only a server reads. `target: Static` has none.
const FOR_A_SERVER: [&str; 4] = ["storage", "coordination", "serverFiles", "redirects"];

/// One of the settings that a block, a record or a call holds.
#[derive(Clone, Copy)]
pub(super) struct Written<'a> {
    /// What it's called, or the table's name for an argument that's written without one.
    pub(super) name: &'a str,
    pub(super) at: At,
    /// `None` for a block.
    pub(super) value: Option<ExprId>,
}

impl<'a> Check<'a> {
    /// Checks all that's `written` in `block` as a whole. What's missing is reported at `at`.
    pub(super) fn together(&mut self, block: &str, written: &[Written<'a>], at: At) {
        // One that's no setting of the block may be the one that's missing, and has its error.
        let is_known = |it: &Written<'_>| SettingRow::find(block, it.name).is_some();
        if written.iter().all(is_known) {
            self.missing(block, written, at);
        }
        let find = |name: &str| written.iter().find(|it| it.name == name);
        match block {
            "Destination" => {
                if let (Some(credentials), Some(_)) = (find("credentials"), find("packages")) {
                    self.report(G009::KeyAndPackages {}, credentials.at);
                }
            }
            "config" if self.is_static(find("target")) => {
                for it in written {
                    if FOR_A_SERVER.contains(&it.name) {
                        self.report(G009::NoServer { name: it.name }, it.at);
                    }
                }
            }
            "config" => {
                if let (Some(storage), Some(coordination)) = (find("storage"), find("coordination"))
                    && let Some(address) = self.address_of(storage)
                    && self.address_of(coordination) == Some(address)
                {
                    self.report(G009::OneRedis {}, coordination.at);
                }
            }
            _ => {}
        }
    }

    /// Reports what `block` needs and what isn't `written` in it.
    fn missing(&mut self, block: &str, written: &[Written<'a>], at: At) {
        let has = |name: &str| written.iter().any(|it| it.name == name);
        let missing = SettingRow::of_block(block).filter(|row| {
            matches!(row.default, Default::Required | Default::Leading) && !has(row.name)
        });
        let missing: Vec<&SettingRow> = missing.collect();
        if let [first, ..] = missing.as_slice() {
            let missing = NoteId::Names.with(missing.iter().map(|row| row.name));
            let example = first.example;
            self.report(
                G007 {
                    name: block,
                    missing,
                    example,
                },
                at,
            );
        }
        let is_on = |it: &Written<'_>| {
            let value = it.value.map(|value| &self.body.exprs[value]);
            it.name == "enabled" && matches!(value, Some(Expr::Lit(Literal::Bool(true))))
        };
        if block == "offline" && written.iter().any(is_on) && !has("fallback") {
            self.report(G009::NoFallback {}, at);
        }
    }

    /// Whether the `target` is `Static`.
    fn is_static(&self, target: Option<&Written<'a>>) -> bool {
        let value = target.and_then(|target| target.value);
        value.is_some_and(|value| {
            matches!(&self.body.exprs[value], Expr::Path(path)
                if matches!(path.segments.as_slice(), [only] if only.as_str() == "Static"))
        })
    }

    /// What `store` has in its `Redis(…)`: the text, or the name of the variable.
    fn address_of(&self, store: &Written<'a>) -> Option<&'a str> {
        let body = self.body;
        let Expr::Call { args, .. } = &body.exprs[store.value?] else {
            return None;
        };
        let address = args.first()?.value;
        let variable = self.name_in_env(address).map(laros_base::Name::as_str);
        variable.or_else(|| text_of(&body.exprs[address]))
    }
}
