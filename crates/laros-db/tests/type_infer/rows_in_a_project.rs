//! Tables whose rows stand in a project of several files, like a component beside its store.

use std::cmp::Reverse;
use std::ops::Range;

use laros_db::{DbLocate, ItemId, LarosDb, body_source_map, infer};
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Locate, Message};
use laros_hir::{BlockId, ExprId, PatId};
use laros_types::BodyTypes;

use crate::lost_parts::{errors_in_the_project, shown_in_the_project, unmarked};
use crate::programs::{
    Program, Says, after_the_quick_fixes, assert_no_row_is_wrong, types_of_all_expressions,
    types_of_expressions_within, unmarked as places_of_marks, wrong_errors,
};
use crate::{RenderedDiag, item_key, make_db};

/// What the result keeps something for: an expression, a pattern or a block.
pub(crate) trait Node: Copy {
    /// Where it stands.
    fn place(self, db: &LarosDb, body: BodyRef) -> Range<u32>;
}

fn place_of(db: &LarosDb, body: BodyRef, node: BodyNode) -> Range<u32> {
    let range = DbLocate::new(db).range(&Anchor::Body { body, node });
    let range = range.expect("a place");
    u32::from(range.start())..u32::from(range.end())
}

impl Node for ExprId {
    fn place(self, db: &LarosDb, body: BodyRef) -> Range<u32> {
        place_of(db, body, BodyNode::Expr(self.into_raw()))
    }
}

impl Node for PatId {
    fn place(self, db: &LarosDb, body: BodyRef) -> Range<u32> {
        place_of(db, body, BodyNode::Pat(self.into_raw()))
    }
}

/// No error stands at a block, so the map of its body says where it is.
impl Node for BlockId {
    fn place(self, db: &LarosDb, body: BodyRef) -> Range<u32> {
        assert_eq!(body.part, BodyPart::Block, "a header has no block");
        let map = body_source_map(db, ItemId::new(db, body.item));
        let range = map.block_map[&self].text_range();
        u32::from(range.start())..u32::from(range.end())
    }
}

/// Reads what the result keeps for the expressions of one body, or for its patterns, each in words.
type Kept<N> = fn(&LarosDb, &BodyTypes) -> Vec<(N, String)>;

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

/// Two ways to the same code, which stands at the `§` of each: an arm of a `match`, for example, and the branch of the
/// test with `is` that says the same.
pub(crate) type BothWays<'a> = [&'a str; 2];

/// `way` with `code` at its `§`, and the place of that.
fn with_code(way: &str, code: &str) -> (String, Range<usize>) {
    let (before, after) = way.split_once('§').expect("a `§` where the code goes");
    let place = before.len()..before.len() + code.len();
    (format!("{before}{code}{after}"), place)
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

    /// Checks that right code says the same on both ways to it: each of its expressions has the type of the row there.
    pub(crate) fn assert_types_both_ways(&self, rows: &[(BothWays<'_>, &str, &[&str])]) {
        let mut wrong = Vec::new();
        for (ways, code, types) in rows {
            for way in ways {
                let (source, place) = with_code(&self.source(way), code);
                match types_of_expressions_within(self.program(&source), &place) {
                    Ok(found) if found == *types => {}
                    Ok(found) => {
                        wrong.push(format!("{way}\n  § {code}\n  has the types {found:#?}"));
                    }
                    Err(errors) => {
                        wrong.push(format!("{way}\n  § {code}\n  is right, and has:\n{errors}"));
                    }
                }
            }
        }
        assert_no_row_is_wrong(2 * rows.len(), &wrong);
    }

    /// Checks that a mistake is the same one on both ways to it. The mark may also stand in front of the `§`, in the
    /// pattern and in the test.
    pub(crate) fn assert_mistakes_both_ways(&self, rows: Vec<(BothWays<'_>, &str, Says)>) {
        let count = 2 * rows.len();
        let mut wrong = Vec::new();
        for (ways, code, says) in rows {
            let says = [says];
            for way in ways {
                let (source, _) = with_code(&self.source(way), code);
                if let Some(difference) = wrong_errors(self.program(&source), &says) {
                    wrong.push(format!("{way}\n  § {code}\n{difference}"));
                }
            }
        }
        assert_no_row_is_wrong(count, &wrong);
    }

    /// Checks what's `kept` of right rows for the code that's made from them. A `«…»` stands around an expression or a
    /// pattern of the `part` for each thing that's kept for it, and nothing is kept for any other.
    pub(crate) fn assert_kept<N: Node>(
        &self,
        part: BodyPart,
        kept: Kept<N>,
        rows: &[(&str, &[&str])],
    ) {
        let mut wrong = Vec::new();
        for (row, says) in rows {
            let (source, places) = places_of_marks(&self.source(row));
            assert_eq!(places.len(), says.len(), "a place for each thing in {row}");
            if let Err(errors) = types_of_all_expressions(self.program(&source)) {
                wrong.push(format!("{row}\n  is right, and has:\n{errors}"));
                continue;
            }
            let says = says.iter().map(|&says| says.to_owned());
            let expected: Vec<_> = places.into_iter().zip(says).collect();
            let found = self.kept_by_place(&source, part, kept);
            if found != expected {
                // With the rest of its line, since a name can stand there twice.
                let found = found.iter().map(|(place, says)| {
                    let from_here = source[place.start as usize..].lines().next();
                    format!("\n    `{}`: {says}", from_here.unwrap_or_default())
                });
                wrong.push(format!("{row}\n  has:{}", found.collect::<String>()));
            }
        }
        assert_no_row_is_wrong(rows.len(), &wrong);
    }

    fn kept_by_place<N: Node>(
        &self,
        source: &str,
        part: BodyPart,
        kept: Kept<N>,
    ) -> Vec<(Range<u32>, String)> {
        let mut files = self.beside.to_vec();
        files.push((self.path, source));
        let db = make_db(&files);
        let item = item_key(&db, self.path, self.item);
        let result = infer(&db, ItemId::new(&db, item.clone()));
        let body = BodyRef { item, part };
        let kept = kept(&db, result.of(part)).into_iter();
        let mut kept: Vec<_> = kept
            .map(|(id, says)| (id.place(&db, body.clone()), says))
            .collect();
        // As the marks come, one inside another behind it.
        kept.sort_by_key(|(place, _)| (place.start, Reverse(place.end)));
        kept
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
