//! Tables whose rows stand in a project of several files, like a component beside its store.

use crate::programs::{
    Program, Says, after_the_quick_fixes, assert_no_row_is_wrong, types_of_all_expressions,
    wrong_errors,
};

/// The declaration that a row stands in, and the files beside it.
pub(crate) struct InProject<'a> {
    pub path: &'a str,
    pub item: &'a str,
    /// What stands in front of the row: the imports, the declarations, and the header up to its `{`.
    pub before: &'a str,
    /// What stands behind it, up to the closing `}`.
    pub after: &'a str,
    pub beside: &'a [(&'a str, &'a str)],
    /// The names that `docs/design.md` gives no type of their own, like `content.Recipe` in front of its `.all()`.
    /// Their lines are left out.
    pub without_a_type: &'a [&'a str],
}

impl InProject<'_> {
    fn source(&self, row: &str) -> String {
        format!("{}\n{row}\n{}", self.before, self.after)
    }

    fn program<'a>(&'a self, source: &'a str) -> Program<'a> {
        Program {
            path: self.path,
            item: self.item,
            source,
            beside: self.beside,
        }
    }

    /// Checks right programs: a row, and the type of every expression of the declaration.
    pub(crate) fn assert_types(&self, rows: &[(&str, &[&str])]) {
        let mut wrong = Vec::new();
        for (row, types) in rows {
            match types_of_all_expressions(self.program(&self.source(row))) {
                Ok(mut found) => {
                    found.retain(|line| {
                        let text = line.rsplit_once(": ").map_or("", |(text, _)| text);
                        !self.without_a_type.contains(&text)
                    });
                    if found != *types {
                        wrong.push(format!("{row}\n  has the types {found:#?}"));
                    }
                }
                Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
            }
        }
        assert_no_row_is_wrong(rows.len(), &wrong);
    }

    /// Checks mistakes: a row with its one place marked, what the error says, and the correct row that looks most
    /// like it, which has none.
    pub(crate) fn assert_mistakes(&self, rows: Vec<(&str, Says, &str)>) {
        let count = rows.len();
        let mut wrong = Vec::new();
        for (mistake, says, right) in rows {
            if let Some(difference) = wrong_errors(self.program(&self.source(mistake)), &[says]) {
                wrong.push(format!("{mistake}\n{difference}"));
            }
            if let Err(errors) = types_of_all_expressions(self.program(&self.source(right))) {
                wrong.push(format!("{right}\n  is right, and has:\n{errors}"));
            }
        }
        assert_no_row_is_wrong(count, &wrong);
    }

    /// The same, where the quick fix of each mistake writes the right row.
    pub(crate) fn assert_mended(&self, rows: Vec<(&str, Says, &str)>) {
        let mut wrong = Vec::new();
        for (mistake, _, right) in &rows {
            let mended = after_the_quick_fixes(self.program(&self.source(mistake)));
            let right = self.source(right);
            if mended != right {
                wrong.push(format!("{mistake}\n  is mended to:\n{mended}"));
            }
        }
        assert_no_row_is_wrong(rows.len(), &wrong);
        self.assert_mistakes(rows);
    }
}
