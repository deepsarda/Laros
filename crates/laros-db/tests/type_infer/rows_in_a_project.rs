//! Tables whose rows stand in a project of several files, like a component beside its store.

use laros_diagnostics::Message;

use crate::RenderedDiag;
use crate::lost_parts::{errors_in_the_project, shown_in_the_project, unmarked};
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

    /// Checks right rows whose types say nothing more than that they fit.
    pub(crate) fn assert_right(&self, rows: &[&str]) {
        let mut wrong = Vec::new();
        for row in rows {
            if let Err(errors) = types_of_all_expressions(self.program(&self.source(row))) {
                wrong.push(format!("{row}\n  is right, and has:\n{errors}"));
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

/// The row as it is once each quick fix of its mistakes is made.
pub(crate) fn mended(project: &InProject<'_>, mistake: &str) -> String {
    let around = project.source("§");
    let (before, after) = around.split_once('§').expect("the row's place");
    let text = after_the_quick_fixes(project.program(&project.source(mistake)));
    let row = text
        .strip_prefix(before)
        .and_then(|it| it.strip_suffix(after));
    row.expect("a change only in the row").to_owned()
}

/// A whole file with its path, and what's said at each `«…»` in it. A right one has no mark.
pub(crate) type File<'a> = (&'a str, &'a str, Vec<Message>);

/// Checks whole files, each in a project of its own with the files `beside` it: all stages of the compiler together
/// have the errors at its marks, and no other.
#[track_caller]
pub(crate) fn assert_files(beside: &[(&str, &str)], rows: Vec<File<'_>>) {
    assert_errors_by(errors_in_the_project, beside, rows);
}

/// The same for the errors that people see, of which a line has one.
#[track_caller]
pub(crate) fn assert_shown(beside: &[(&str, &str)], rows: Vec<File<'_>>) {
    assert_errors_by(shown_in_the_project, beside, rows);
}

#[track_caller]
fn assert_errors_by(
    errors: fn(&[(&str, &str)]) -> Vec<RenderedDiag>,
    beside: &[(&str, &str)],
    rows: Vec<File<'_>>,
) {
    let count = rows.len();
    let mut wrong = Vec::new();
    for (path, marked, says) in rows {
        let (text, expected) = unmarked(path, marked, &says);
        let mut files = vec![(path, text.as_str())];
        files.extend(beside);
        let found = errors(&files);
        if found != expected {
            let (expected, found) = (listed(&expected), listed(&found));
            wrong.push(format!(
                "{path}:\n{marked}\n  expected:{expected}\n  found:{found}"
            ));
        }
    }
    assert_no_row_is_wrong(count, &wrong);
}

fn listed(errors: &[RenderedDiag]) -> String {
    let line = |e: &RenderedDiag| {
        let place = e.text.as_deref().unwrap_or("no place");
        let help = e.fix.replace('\n', " / ");
        format!(
            "\n    {} in {} at `{place}`: {}\n      {help}",
            e.code, e.file, e.message
        )
    };
    if errors.is_empty() {
        return " none".to_owned();
    }
    errors.iter().map(line).collect()
}
