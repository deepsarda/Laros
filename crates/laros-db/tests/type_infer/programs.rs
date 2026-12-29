//! Tables of small programs: the type of every expression of a right one, the exact errors of a wrong one.

use std::cmp::Reverse;
use std::ops::Range;

use laros_db::{DbLocate, ItemId, LarosDb, body, infer, match_report, placed_diagnostics};
use laros_diagnostics::{
    Anchor, BodyNode, BodyPart, BodyRef, Code, CommandKind, Locate, Message, NoSource,
};
use laros_hir::{Expr, ExprId};
use laros_types::{Ty, print_ty_with};

use crate::{RenderedDiag, assert_no_leaked_vars, item_key, make_db, render_diags};

/// The declaration that a row is about, with its file.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Program<'a> {
    pub path: &'a str,
    pub item: &'a str,
    pub source: &'a str,
    /// The other files of the project, each with its path.
    pub beside: &'a [(&'a str, &'a str)],
}

impl Program<'_> {
    fn db(self, source: &str) -> LarosDb {
        let mut files = self.beside.to_vec();
        files.push((self.path, source));
        make_db(&files)
    }
}

/// What an error has to say.
#[derive(Debug)]
pub(crate) enum Says {
    /// This sentence, with its help and with every word that's filled in.
    Sentence(Message),
    /// Anything of this code, on code that nobody writes.
    Something(Code),
}

impl<M: Into<Message>> From<M> for Says {
    fn from(message: M) -> Self {
        Self::Sentence(message.into())
    }
}

/// The checker's errors on a declaration, in the order of their places. Of two that begin at one place, the longer
/// comes first.
fn errors_of(db: &LarosDb, item: ItemId<'_>) -> Vec<RenderedDiag> {
    let mut found = render_diags(db, &infer(db, item).diagnostics);
    found.extend(render_diags(db, &match_report(db, item).diagnostics));
    found.sort_by_key(|e| e.range.clone().map(|r| (r.start, Reverse(r.end))));
    found
}

/// Every expression of the declaration with its type, in the order in which they're worked out: `n + 1: number`
/// comes after `n: number` and `1: number`. Text over several lines stands on one. A name in front of a call's `(`,
/// like `pair` or `xs.append`, isn't here: it says what's called, and only the call has a value.
///
/// # Errors
///
/// The errors that the front end or the checker has on the file.
pub(crate) fn types_of_all_expressions(program: Program<'_>) -> Result<Vec<String>, String> {
    let db = program.db(program.source);
    let front_end = placed_diagnostics(&db, CommandKind::Check);
    if !front_end.is_empty() {
        return Err(format!("the front end refuses it: {front_end:?}"));
    }
    let key = item_key(&db, program.path, program.item);
    let item = ItemId::new(&db, key.clone());
    let result = infer(&db, item);
    assert_no_leaked_vars(&result);
    let errors = errors_of(&db, item);
    if !errors.is_empty() {
        let lines = errors.iter().map(|e| {
            let place = e.text.as_deref().unwrap_or("no place");
            format!("{} at `{place}`: {}", e.code, e.message)
        });
        return Err(lines.collect::<Vec<_>>().join("\n"));
    }

    let locate = DbLocate::new(&db);
    let place_of = |node| {
        let body = BodyRef {
            item: key.clone(),
            part: BodyPart::Block,
        };
        let range = locate.range(&Anchor::Body { body, node });
        range.map(|r| usize::from(r.start())..usize::from(r.end()))
    };
    let body = body(&db, item);
    let called: Vec<ExprId> = body
        .exprs
        .iter()
        .filter_map(|(_, expr)| {
            if let Expr::Call { callee, .. } = expr {
                Some(*callee)
            } else {
                None
            }
        })
        .filter(|callee| matches!(body.exprs[*callee], Expr::Field { .. } | Expr::Path(_)))
        .collect();
    let print = |ty: &Ty| {
        print_ty_with(ty, |param| {
            let of_inner = body.inner.iter().flat_map(|(_, inner)| &inner.type_params);
            let mut names = body.type_params.iter().chain(of_inner);
            let name = names.nth(param.0 as usize);
            name.expect("a type parameter of this body").as_str().into()
        })
    };
    let mut typed: Vec<(Range<usize>, String)> = body
        .exprs
        .iter()
        .filter(|(id, _)| !called.contains(id))
        .map(|(id, expr)| {
            let range = place_of(BodyNode::Expr(id.into_raw()))
                .unwrap_or_else(|| panic!("no place for {expr:?}"));
            let words: Vec<&str> = program.source[range.clone()].split_whitespace().collect();
            let ty = result.block.expr_ty.get(id).map_or("no type".into(), print);
            (range, format!("{}: {ty}", words.join(" ")))
        })
        .collect();
    typed.sort_by_key(|(range, _)| (range.end, Reverse(range.start)));
    Ok(typed.into_iter().map(|(_, line)| line).collect())
}

/// Takes the marks out of a program that shows the place of each error, like `«p.name» = 1`. The places come in the
/// order in which they begin, and one mark may stand inside another.
pub(crate) fn unmarked(marked: &str) -> (String, Vec<Range<u32>>) {
    let mut source = String::new();
    let mut places: Vec<Range<u32>> = Vec::new();
    let mut open = Vec::new();
    for c in marked.chars() {
        let here = u32::try_from(source.len()).expect("a short program");
        match c {
            '«' => {
                open.push(places.len());
                places.push(here..here);
            }
            '»' => places[open.pop().expect("a `«` in front")].end = here,
            _ => source.push(c),
        }
    }
    assert!(open.is_empty(), "a `«` without a `»` in {marked}");
    (source, places)
}

/// What's different between the errors of a program and `says`, one for each `«…»` in its source, in their order.
pub(crate) fn wrong_errors(program: Program<'_>, says: &[Says]) -> Option<String> {
    let (source, places) = unmarked(program.source);
    assert_eq!(
        places.len(),
        says.len(),
        "a place for each error:\n{source}"
    );
    let db = program.db(&source);
    let item = ItemId::new(&db, item_key(&db, program.path, program.item));
    assert_no_leaked_vars(&infer(&db, item));
    let found = errors_of(&db, item);

    let fits = found.len() == says.len()
        && found
            .iter()
            .zip(says)
            .zip(&places)
            .all(|((e, says), place)| {
                e.file == program.path
                    && e.range.as_ref() == Some(place)
                    && match says {
                        Says::Sentence(m) => {
                            e.code == m.code()
                                && e.message == m.text(&NoSource)
                                && e.fix == m.help(&NoSource)
                        }
                        Says::Something(code) => e.code == *code,
                    }
            });
    if fits {
        return None;
    }
    let mut lines = vec!["  expected:".to_owned()];
    for (says, place) in says.iter().zip(&places) {
        let place = &source[place.start as usize..place.end as usize];
        lines.push(match says {
            Says::Sentence(m) => {
                let (text, help) = (m.text(&NoSource), m.help(&NoSource));
                format!("    {} at `{place}`: {text}\n      {help}", m.code())
            }
            Says::Something(code) => format!("    {code} at `{place}`"),
        });
    }
    lines.push("  found:".to_owned());
    for e in &found {
        let place = e.text.as_deref().unwrap_or("no place");
        lines.push(format!(
            "    {} at `{place}`: {}\n      {}",
            e.code, e.message, e.fix
        ));
    }
    Some(lines.join("\n"))
}

/// Fails with all rows of a table that are wrong, so that one run shows each of them.
pub(crate) fn assert_no_row_is_wrong(rows: usize, wrong: &[String]) {
    assert!(
        wrong.is_empty(),
        "{} of {rows} rows are wrong:\n\n{}",
        wrong.len(),
        wrong.join("\n\n")
    );
}

/// What stands around each row of a table: the declaration that has them in its body, and those above it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Around {
    pub path: &'static str,
    pub item: &'static str,
    pub before: &'static str,
    pub after: &'static str,
}

/// Checks right code with the types of all its expressions, and wrong code that looks like it with all its errors.
pub(crate) fn assert_rows(
    around: Around,
    right: &[(&str, &[&str])],
    alike: Vec<(&str, Vec<Says>)>,
) {
    let rows = right.len() + alike.len();
    assert_no_row_is_wrong(rows, &wrong_rows(around, right, alike));
}

/// The rows that [`assert_rows`] would fail with, for a table that stands in several places.
pub(crate) fn wrong_rows(
    around: Around,
    right: &[(&str, &[&str])],
    alike: Vec<(&str, Vec<Says>)>,
) -> Vec<String> {
    let source = |row: &str| format!("{}{row}{}", around.before, around.after);
    let mut wrong = Vec::new();
    for (row, types) in right {
        match types_of_all_expressions(around.program(&source(row))) {
            Ok(found) if found == *types => {}
            Ok(found) => wrong.push(format!("{row}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
        }
    }
    for (row, says) in alike {
        if let Some(difference) = wrong_errors(around.program(&source(row)), &says) {
            wrong.push(format!("{row}\n{difference}"));
        }
    }
    wrong
}

impl Around {
    fn program(self, source: &str) -> Program<'_> {
        Program {
            path: self.path,
            item: self.item,
            source,
            beside: &[],
        }
    }
}
