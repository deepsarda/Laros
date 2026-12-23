//! A type as TypeScript writes it where Laros writes another: `string[]`, `string | null`,
//! `string | number`.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::decls::{names_in_laros, scan_foreign_names};
use crate::parser::stmt::misread::tokens_range;

pub(super) use crate::parser::decls::laros_name_of;

/// The index after the type at lookahead token `n`, though its arguments name one of another
/// language, as `Map<string, int>` does. The type parser reads such a name like any other, and name
/// lookup tells what to write for it.
pub(super) fn end_of_type(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    if let Some(end) = p.scan_type_lookahead(n) {
        return Some(end);
    }
    if p.nth(n + 1) != SyntaxKind::LT {
        return None;
    }
    let end = scan_foreign_names(p, n)?;
    Some(end + usize::from(p.nth(end) == SyntaxKind::QUESTION))
}

/// The type at lookahead token `n` with `?`s that make it none: one after another language's name,
/// `int?`, or one too many, `number??`. Gives the index of the first of those, and the one after
/// them.
pub(super) fn scan_marks(p: &mut Parser<'_>, n: usize) -> Option<(usize, usize)> {
    let marks = if is_foreign_name(p, n) {
        n + 1
    } else {
        end_of_type(p, n)?
    };
    let mut end = marks;
    while matches!(
        p.nth(end),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) {
        end += 1;
    }
    (end > marks).then_some((marks, end))
}

/// Whether the type from the cursor to lookahead token `end` names one of another language.
pub(super) fn names_foreign_type(p: &mut Parser<'_>, end: usize) -> bool {
    let written = p.nth_range(0).cover(p.nth_range(end - 1));
    names_in_laros(&p.text()[written]).is_some()
}

/// The index after the type at lookahead token `n`, when it has a `[]` or a `|`.
pub(super) fn scan(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let mut end = scan_member(p, n)?;
    let mut foreign = is_after_list(p, n, end);
    while p.nth(end) == SyntaxKind::PIPE {
        let member = end + 1;
        end = scan_member(p, member)?;
        foreign = true;
    }
    foreign.then_some(end)
}

/// One type between the `|`s, with its `[]`s, or `null`.
fn scan_member(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    if is_nothing(p, n) {
        return Some(n + 1);
    }
    let mut end = if is_foreign_name(p, n) {
        n + 1
    } else {
        end_of_type(p, n)?
    };
    while p.nth(end) == SyntaxKind::L_BRACKET && p.nth(end + 1) == SyntaxKind::R_BRACKET {
        end += 2;
    }
    Some(end)
}

/// Whether the type from lookahead token `n` to `end` ends in a `[]`.
fn is_after_list(p: &mut Parser<'_>, n: usize, end: usize) -> bool {
    end > n + 1 && p.nth(end - 1) == SyntaxKind::R_BRACKET
}

/// Whether lookahead token `n` names a type as another language does: `int`, `bool`.
pub(super) fn is_foreign_name(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && laros_name_of(p.nth_text(n)).is_some()
}

fn is_nothing(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::KW_NULL || p.nth_is_contextual_kw(n, "undefined")
}

/// Reports the `?` too many of the type at lookahead token `start`, whose `?`s go from `marks` to
/// `end`.
pub(super) fn report_marks(p: &mut Parser<'_>, start: usize, marks: usize, end: usize) {
    let whole = tokens_range(p, start, end);
    let base = tokens_range(p, start, marks);
    let base = in_laros(&p.text()[base]);
    let takes_one = !base.ends_with('?') && p.nth(marks) == SyntaxKind::QUESTION;
    let extra = tokens_range(p, marks + usize::from(takes_one), end);
    let base = base.trim_end_matches('?').to_owned();
    p.error_at(Code::S105, extra, [p.quote(whole), Arg::Text(base.into())]);
}

/// Reports the type written in `range`.
pub(super) fn report(p: &mut Parser<'_>, range: TextRange) {
    let written = &p.text()[range];
    let laros = in_laros(written);
    if members(written).count() > 1 {
        let union = members(written)
            .map(in_list)
            .collect::<Vec<_>>()
            .join(" | ");
        let name = if is_nullable(written) {
            "Value?"
        } else {
            "Value"
        };
        p.error_at(
            Code::S153,
            range,
            [
                p.quote(range),
                Arg::Text(format!("union Value = {union}").into()),
                Arg::Text(name.into()),
            ],
        );
    } else {
        p.error_at(Code::S152, range, [p.quote(range), Arg::Text(laros.into())]);
    }
}

/// `written` as Laros writes it: `List<string>` for `string[]`, `string?` for `string | null`, and
/// the name of a union for one of several types.
pub(super) fn in_laros(written: &str) -> String {
    let mut types = members(written);
    let mut ty = match (types.next(), types.next()) {
        (Some(only), None) => in_list(only),
        _ => "Value".to_owned(),
    };
    if is_nullable(written) && !ty.ends_with('?') {
        ty.push('?');
    }
    ty
}

/// The types `written` joins with `|`, without `null`.
fn members(written: &str) -> impl Iterator<Item = &str> {
    parts(written).filter(|part| !matches!(*part, "null" | "undefined"))
}

fn is_nullable(written: &str) -> bool {
    parts(written).any(|part| matches!(part, "null" | "undefined"))
}

/// What stands between the `|`s of `written`. None stands inside a type's own brackets: no Laros
/// type holds one there.
fn parts(written: &str) -> impl Iterator<Item = &str> {
    written.split('|').map(str::trim)
}

/// `decl` with the type at `ty` in it as Laros writes it, when that type names one of another
/// language.
pub(super) fn with_type_in_laros(decl: &str, ty: TextRange) -> Option<String> {
    names_in_laros(&decl[ty])?;
    let (start, end) = (usize::from(ty.start()), usize::from(ty.end()));
    Some(format!(
        "{}{}{}",
        &decl[..start],
        in_laros(&decl[ty]),
        &decl[end..]
    ))
}

/// `string[][]` as `List<List<string>>`, at any depth, and a type another language names as Laros
/// names it.
fn in_list(written: &str) -> String {
    let mut ty = names_in_laros(written).unwrap_or_else(|| written.to_owned());
    while let Some(open) = ty.find('[')
        && let Some(close) = ty[open..].find(']').map(|at| open + at)
    {
        let item_end = ty[..open].trim_end().len();
        let item = start_of_item(&ty[..item_end])..item_end;
        let list = format!("List<{}>", &ty[item.clone()]);
        ty.replace_range(item.start..=close, &list);
    }
    ty
}

/// Where the type that ends `written` starts: its name, before its type arguments if it has some.
fn start_of_item(written: &str) -> usize {
    let mut depth = 0usize;
    for (at, c) in written.char_indices().rev() {
        match c {
            '>' => depth += 1,
            '<' if depth > 0 => depth -= 1,
            _ if depth > 0 || c.is_alphanumeric() || matches!(c, '_' | '.' | '?') => {}
            _ => return at + c.len_utf8(),
        }
    }
    0
}
