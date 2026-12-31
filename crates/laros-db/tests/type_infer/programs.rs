//! Tables of small programs: the type of every expression of a right one, or what it makes of generic functions and
//! tags, and the exact errors of a wrong one.

use std::cmp::Reverse;
use std::ops::Range;

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_db::{
    DbLocate, ItemId, LarosDb, body, file_diagnostics, infer, match_report, placed_diagnostics,
};
use laros_diagnostics::messages::T010;
use laros_diagnostics::{
    Anchor, BodyNode, BodyPart, BodyRef, Change, Code, CommandKind, Diagnostic, Locate, Message,
    NoSource, Place,
};
use laros_hir::{Body, Expr, ExprId};
use laros_types::{ImplOf, Ty, print_ty_with};

use crate::{RenderedDiag, assert_no_leaked_vars, fp, item_key, make_db, render_diags};

/// The declaration that a row is about, with its file.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Program<'a> {
    pub path: &'a str,
    pub item: &'a str,
    pub source: &'a str,
    /// The other files of the project, each with its path.
    pub beside: &'a [(&'a str, &'a str)],
}

/// Pages for every address, so that a row's link leads somewhere.
const PAGES: [(&str, &str); 2] = [
    ("routes/page.lr", "page Home() { <h1>Hello</h1> }\n"),
    (
        "routes/[...any]/page.lr",
        "page Any(List<string> any) { <h1>@{any.join(\"/\")}</h1> }\n",
    ),
];

impl Program<'_> {
    /// The project, with each of [`PAGES`] whose file it doesn't have itself.
    fn db(self, source: &str) -> LarosDb {
        let mut files = self.beside.to_vec();
        files.push((self.path, source));
        for page in PAGES {
            if files.iter().all(|(path, _)| *path != page.0) {
                files.push(page);
            }
        }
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

/// What's said of a value of the type `found` where `expected` goes. One that's nearly right has a sentence of its
/// own, and those are written out in `values_that_nearly_fit`; the tests of other things only name the two types.
pub(crate) fn does_not_fit(found: &str, expected: &str) -> Message {
    let without_null = expected.strip_suffix('?').unwrap_or(expected);
    match (found, without_null) {
        ("string", "number") => T010::TextForNumber {}.into(),
        ("number", "string") => T010::NumberForText {}.into(),
        ("null", _) if without_null == expected => T010::NullNotTaken { expected }.into(),
        _ if found.strip_suffix('?') == Some(expected) => T010::MaybeNull { found }.into(),
        _ => T010::Mismatch { found, expected }.into(),
    }
}

/// What's said of the number `value`, written right there, where a `Duration` goes.
pub(crate) fn number_for_duration(value: &str) -> Message {
    T010::OneStepAway {
        found: "number",
        expected: "Duration",
        before: "",
        value,
        after: "ms",
        why: " for milliseconds. A length that's always the same has its unit behind it, like `30s`",
    }
    .into()
}

/// Every error of a program's files, all of a line and not only the first.
fn errors_of(db: &LarosDb, program: Program<'_>) -> Vec<RenderedDiag> {
    let beside = program.beside.iter().map(|(path, _)| *path);
    let files = beside.chain([program.path]);
    let files = files.filter_map(|path| db.laros_file(&fp(path)));
    let found = files.flat_map(|file| render_diags(db, &file_diagnostics(db, file)));
    in_order(found.collect())
}

/// The checker's errors on a declaration.
fn errors_of_the_checker(db: &LarosDb, item: ItemId<'_>) -> Vec<RenderedDiag> {
    let mut found = render_diags(db, &infer(db, item).diagnostics);
    found.extend(render_diags(db, &match_report(db, item).diagnostics));
    in_order(found)
}

/// `errors` in the order of their places. Of two that begin at one place, the longer comes first.
fn in_order(mut errors: Vec<RenderedDiag>) -> Vec<RenderedDiag> {
    errors.sort_by_key(|e| e.range.clone().map(|r| (r.start, Reverse(r.end))));
    errors
}

/// The project of a program that has no error but `of_imports`, each with its line, and the program's own declaration.
///
/// # Errors
///
/// The other errors that the front end or the checker has on the file.
fn without_errors(
    program: Program<'_>,
    of_imports: &[(u32, Message)],
) -> Result<(LarosDb, ItemKey), String> {
    let db = program.db(program.source);
    let errors = placed_diagnostics(&db, CommandKind::Check);
    let found = errors.iter().map(|e| {
        let line = e.range.map(|range| range.line);
        (line, e.code, e.message.to_string(), e.fix.to_string())
    });
    let expected = of_imports.iter().map(|(line, m)| {
        let (text, help) = (m.text(&NoSource), m.help(&NoSource));
        (Some(*line), m.code(), text.to_string(), help.to_string())
    });
    if !found.eq(expected) {
        let lines = errors_of(&db, program).into_iter().map(|e| {
            let place = e.text.as_deref().unwrap_or("no place");
            format!("{} at `{place}`: {}", e.code, e.message)
        });
        return Err(lines.collect::<Vec<_>>().join("\n"));
    }
    let key = item_key(&db, program.path, program.item);
    assert_no_leaked_vars(&infer(&db, ItemId::new(&db, key.clone())));
    Ok((db, key))
}

/// Where a node of the declaration's block stands in its file.
fn place_of(db: &LarosDb, item: &ItemKey, node: BodyNode) -> Range<usize> {
    let body = BodyRef {
        item: item.clone(),
        part: BodyPart::Block,
    };
    let range = DbLocate::new(db).range(&Anchor::Body { body, node });
    let range = range.unwrap_or_else(|| panic!("no place for {node:?}"));
    usize::from(range.start())..usize::from(range.end())
}

fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `ty` as it's written in `body`, with the names of the type parameters there.
fn print_in(body: &Body, ty: &Ty) -> Box<str> {
    print_ty_with(ty, |param| {
        let of_inner = body.inner.iter().flat_map(|(_, inner)| &inner.type_params);
        let mut names = body.type_params.iter().chain(of_inner);
        let name = names.nth(param.0 as usize);
        name.expect("a type parameter of this body").as_str().into()
    })
}

/// Every expression of the declaration with its type, in the order in which they're worked out: `n + 1: number`
/// comes after `n: number` and `1: number`. Text over several lines stands on one. A name in front of a call's `(`,
/// like `pair` or `xs.append`, isn't here: it says what's called, and only the call has a value.
///
/// # Errors
///
/// The errors that the front end or the checker has on the file.
pub(crate) fn types_of_all_expressions(program: Program<'_>) -> Result<Vec<String>, String> {
    types_beside_errors_of_imports(program, &[])
}

/// [`types_of_all_expressions`] of a program whose imports have `errors`, each with its line.
///
/// # Errors
///
/// The errors that the front end or the checker has on the file, if they're others.
pub(crate) fn types_beside_errors_of_imports(
    program: Program<'_>,
    errors: &[(u32, Message)],
) -> Result<Vec<String>, String> {
    let typed = typed_expressions(program, errors)?;
    Ok(typed.into_iter().map(|(_, line)| line).collect())
}

/// The lines of [`types_of_all_expressions`] for the expressions that stand within `place`.
///
/// # Errors
///
/// The errors that the front end or the checker has on the file.
pub(crate) fn types_of_expressions_within(
    program: Program<'_>,
    place: &Range<usize>,
) -> Result<Vec<String>, String> {
    let mut typed = typed_expressions(program, &[])?;
    typed.retain(|(at, _)| place.start <= at.start && at.end <= place.end);
    Ok(typed.into_iter().map(|(_, line)| line).collect())
}

/// The lines of [`types_of_all_expressions`], each with the place of its expression.
fn typed_expressions(
    program: Program<'_>,
    of_imports: &[(u32, Message)],
) -> Result<Vec<(Range<usize>, String)>, String> {
    let (db, key) = without_errors(program, of_imports)?;
    let item = ItemId::new(&db, key.clone());
    let (body, result) = (body(&db, item), infer(&db, item));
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
    let mut typed: Vec<(Range<usize>, String)> = body
        .exprs
        .iter()
        .filter(|(id, _)| !called.contains(id))
        .map(|(id, _)| {
            let range = place_of(&db, &key, BodyNode::Expr(id.into_raw()));
            let text = on_one_line(&program.source[range.clone()]);
            let ty = result.block.expr_ty.get(id);
            let ty = ty.map_or("no type".into(), |ty| print_in(&body, ty));
            (range, format!("{text}: {ty}"))
        })
        .collect();
    typed.sort_by_key(|(range, _)| (range.end, Reverse(range.start)));
    Ok(typed)
}

/// Each use of a generic function in the declaration, in written order: `largest(versions) <Version>: impl Comparable
/// for Version in lib/version.lr`. Behind the `:` is what each constraint of the function runs, in the order of its
/// `where`.
///
/// # Errors
///
/// The errors that the front end or the checker has on the file.
pub(crate) fn uses_of_generic_functions(program: Program<'_>) -> Result<Vec<String>, String> {
    let (db, key) = without_errors(program, &[])?;
    let item = ItemId::new(&db, key.clone());
    let (body, result) = (body(&db, item), infer(&db, item));
    let mut uses: Vec<(Range<usize>, String)> = result
        .block
        .instantiations
        .iter()
        .map(|(id, used)| {
            let range = place_of(&db, &key, BodyNode::Expr(id.into_raw()));
            let text = on_one_line(&program.source[range.clone()]);
            let types: Vec<_> = used
                .type_args
                .iter()
                .map(|ty| print_in(&body, ty))
                .collect();
            let impls: Vec<String> = used.impls.iter().map(printed_impl).collect();
            let (types, impls) = (types.join(", "), impls.join(", "));
            (range, format!("{text} <{types}>: {impls}"))
        })
        .collect();
    uses.sort_by_key(|(range, _)| (range.start, range.end));
    Ok(uses.into_iter().map(|(_, line)| line).collect())
}

fn printed_impl(chosen: &Option<ImplOf>) -> String {
    match chosen {
        Some(ImplOf::Written(key)) => {
            let ItemName::Impl(block) = &key.name else {
                panic!("no `impl`: {key:?}")
            };
            assert_eq!((key.kind, key.nth), (ItemKind::Impl, 0), "{key:?}");
            let interface = block
                .interface_name
                .as_ref()
                .map_or("nothing", Name::as_str);
            format!("impl {interface} for {} in {}", block.target_type, key.file)
        }
        Some(ImplOf::BuiltIn) => "built in".into(),
        Some(ImplOf::PassedOn(position)) => format!("its own {position}"),
        None => "none".into(),
    }
}

/// Each tag of a generic component in the declaration, in written order, with what its type parameters became:
/// `Rows <User>`.
///
/// # Errors
///
/// The errors that the front end or the checker has on the file.
pub(crate) fn types_of_generic_tags(program: Program<'_>) -> Result<Vec<String>, String> {
    let (db, key) = without_errors(program, &[])?;
    let item = ItemId::new(&db, key.clone());
    let (body, result) = (body(&db, item), infer(&db, item));
    let mut tags: Vec<(usize, String)> = result
        .block
        .tag_type_args
        .iter()
        .map(|(id, types)| {
            let name = place_of(&db, &key, BodyNode::ElementName(id.into_raw()));
            let types: Vec<_> = types.iter().map(|ty| print_in(&body, ty)).collect();
            let text = &program.source[name.clone()];
            (name.start, format!("{text} <{}>", types.join(", ")))
        })
        .collect();
    tags.sort();
    Ok(tags.into_iter().map(|(_, line)| line).collect())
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
    wrong_errors_among(program, says, |db, _| errors_of(db, program))
}

/// The same for a program that the front end refuses, whose error the checker shouldn't repeat.
pub(crate) fn wrong_errors_of_the_checker(program: Program<'_>, says: &[Says]) -> Option<String> {
    wrong_errors_among(program, says, errors_of_the_checker)
}

fn wrong_errors_among(
    program: Program<'_>,
    says: &[Says],
    errors: impl Fn(&LarosDb, ItemId<'_>) -> Vec<RenderedDiag>,
) -> Option<String> {
    let (source, places) = unmarked(program.source);
    assert_eq!(
        places.len(),
        says.len(),
        "a place for each error:\n{source}"
    );
    let db = program.db(&source);
    let item = ItemId::new(&db, item_key(&db, program.path, program.item));
    assert_no_leaked_vars(&infer(&db, item));
    let found = errors(&db, item);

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

/// The text of a program with marks, like that of [`wrong_errors`], once each quick fix of its errors is made.
pub(crate) fn after_the_quick_fixes(program: Program<'_>) -> String {
    let (source, _) = unmarked(program.source);
    let db = program.db(&source);
    let item = ItemId::new(&db, item_key(&db, program.path, program.item));
    with_the_edits_of(&db, source, &infer(&db, item).diagnostics)
}

/// `source`, the text of the file that `errors` are in, once each of their quick fixes is made.
pub(crate) fn with_the_edits_of(db: &LarosDb, mut source: String, errors: &[Diagnostic]) -> String {
    let edits = errors.iter().filter_map(|it| it.edit.as_ref());
    let changes = edits.flat_map(|it| &it.changes).map(|change| {
        let Change::Text { at, place, text } = change else {
            panic!("a slip in a name renames no file: {change:?}");
        };
        let range = DbLocate::new(db).range(at).expect("its place");
        let (start, end) = (usize::from(range.start()), usize::from(range.end()));
        let range = match place {
            Place::Before => start..start,
            Place::After => end..end,
            Place::Replace => start..end,
        };
        (range, text)
    });
    let mut changes: Vec<(Range<usize>, &String)> = changes.collect();
    changes.sort_by_key(|(range, _)| Reverse(range.start));
    for (range, text) in changes {
        source.replace_range(range, text);
    }
    source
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

/// The same, where what stands around the rows has types of its own, which the rows don't list. An error there still
/// counts as one of the row's.
pub(crate) fn assert_rows_alone(
    around: Around,
    right: &[(&str, &[&str])],
    alike: Vec<(&str, Vec<Says>)>,
) {
    let rows = right.len() + alike.len();
    let start = around.before.len();
    let mut wrong = wrong_types(around, right, |row| start..start + row.len());
    wrong.extend(wrong_errors_of_rows(around, alike));
    assert_no_row_is_wrong(rows, &wrong);
}

/// The rows that [`assert_rows`] would fail with, for a table that stands in several places.
pub(crate) fn wrong_rows(
    around: Around,
    right: &[(&str, &[&str])],
    alike: Vec<(&str, Vec<Says>)>,
) -> Vec<String> {
    let mut wrong = wrong_types(around, right, |_| 0..usize::MAX);
    wrong.extend(wrong_errors_of_rows(around, alike));
    wrong
}

/// The right rows whose expressions within `place_of(row)` have other types.
fn wrong_types(
    around: Around,
    right: &[(&str, &[&str])],
    place_of: impl Fn(&str) -> Range<usize>,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for (row, types) in right {
        let place = place_of(row);
        let source = around.source(row);
        match types_of_expressions_within(around.program(&source), &place) {
            Ok(found) if found == *types => {}
            Ok(found) => wrong.push(format!("{row}\n  has the types {found:#?}")),
            Err(errors) => wrong.push(format!("{row}\n  is right, and has:\n{errors}")),
        }
    }
    wrong
}

/// The wrong rows that have other errors.
fn wrong_errors_of_rows(around: Around, alike: Vec<(&str, Vec<Says>)>) -> Vec<String> {
    let mut wrong = Vec::new();
    for (row, says) in alike {
        let source = around.source(row);
        if let Some(difference) = wrong_errors(around.program(&source), &says) {
            wrong.push(format!("{row}\n{difference}"));
        }
    }
    wrong
}

impl Around {
    fn source(self, row: &str) -> String {
        format!("{}{row}{}", self.before, self.after)
    }

    fn program(self, source: &str) -> Program<'_> {
        Program {
            path: self.path,
            item: self.item,
            source,
            beside: &[],
        }
    }
}
