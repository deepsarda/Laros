//! Tables of small files: each `«…»` is the place of an error, and a row without one is right.

use laros_diagnostics::Message;

use crate::{RenderedDiag, file_diags_rendered, make_db};

/// What stands around each row of a table.
#[derive(Clone, Copy, Default)]
pub(crate) struct Around<'a> {
    pub path: &'a str,
    /// The imports and declarations above the row.
    pub above: &'a str,
    /// The other files of the project, each with its path.
    pub beside: &'a [(&'a str, &'a str)],
}

/// A row with its marks, and what's said at each of them, in their order.
pub(crate) type Row<'a> = (&'a str, Vec<Message>);

/// Asserts that each row has the errors at its marks, and no other. All rows that are wrong are shown at once.
#[track_caller]
pub(crate) fn assert_rows(around: Around<'_>, rows: Vec<Row<'_>>) {
    let mut wrong = Vec::new();
    for (row, says) in &rows {
        let marked = format!("{}{row}\n", around.above);
        let (text, expected) = without_marks(around.path, &marked, says);
        let mut files = around.beside.to_vec();
        files.push((around.path, &text));
        let mut found = file_diags_rendered(&make_db(&files), around.path);
        found.sort_by_key(|error| error.range.as_ref().map(|range| range.start));
        if found != expected {
            wrong.push(format!("{row}\n  has {found:#?}\n  and not {expected:#?}"));
        }
    }
    let count = rows.len();
    assert!(
        wrong.is_empty(),
        "{} of {count} rows are wrong:\n\n{}",
        wrong.len(),
        wrong.join("\n\n")
    );
}

/// The same for rows that have one error each.
#[track_caller]
pub(crate) fn assert_one_error_each(around: Around<'_>, rows: &[(String, Message)]) {
    let rows = rows.iter();
    let rows = rows.map(|(row, says)| (row.as_str(), vec![says.clone()]));
    assert_rows(around, rows.collect());
}

/// `marked` without its marks, and `says` as the errors at them.
pub(crate) fn without_marks(
    path: &str,
    marked: &str,
    says: &[Message],
) -> (String, Vec<RenderedDiag>) {
    let mut parts = marked.split('«');
    let mut text = parts.next().unwrap_or_default().to_owned();
    let mut places = Vec::new();
    for part in parts {
        let (inside, behind) = part.split_once('»').expect("the end of a mark");
        places.push((text.len() as u32, inside));
        text += inside;
        text += behind;
    }
    assert_eq!(places.len(), says.len(), "a mark for each error: {marked}");
    let error = |((start, inside), message): ((u32, &str), &Message)| RenderedDiag {
        range: Some(start..start + inside.len() as u32),
        ..RenderedDiag::expected(message.clone(), path, inside, inside, 0)
    };
    let errors = places.into_iter().zip(says).map(error).collect();
    (text, errors)
}
