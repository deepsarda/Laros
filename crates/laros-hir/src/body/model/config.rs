//! Finding a `config`'s settings by name.

use super::{Block, Body, Stmt, StmtId};

impl Body {
    /// The [`Stmt::Setting`] of a config's body that `path` names, outermost name first, like
    /// `["images", "widths"]` for `images { widths: [320] }`, so one setting's value is read
    /// without the source (Compiler → 10. The front end → Bodies, "A `config`'s values are code
    /// too"). For a name written twice, which is an error (`F048`), it's the first.
    #[must_use]
    pub fn setting(&self, path: &[&str]) -> Option<StmtId> {
        let (&last, around) = path.split_last()?;
        let Block { stmts, .. } = &self.blocks[self.root];
        let mut among = stmts;
        for &name in around {
            let block = self.setting_among(among, name)?;
            let Stmt::Setting { nested, .. } = &self.stmts[block] else {
                return None;
            };
            among = nested;
        }
        self.setting_among(among, last)
    }

    /// The first setting called `name` among `stmts`.
    fn setting_among(&self, stmts: &[StmtId], name: &str) -> Option<StmtId> {
        stmts.iter().copied().find(|&stmt| {
            matches!(&self.stmts[stmt], Stmt::Setting { key, .. } if key.text() == Some(name))
        })
    }
}
