//! `union Shape = Circle(number r) | Square`, and a union with no `=`, whose members may stand as an
//! `enum`'s do (Language specification → Types → Unions).

use laros_diagnostics::{Arg, NoteId, messages::S020};

use crate::SyntaxKind;
use crate::parser::decls::at_type_start;
use crate::parser::decls::header::skip_words_before;
use crate::parser::decls::items::parse_name_to_write;
use crate::parser::decls::strings::{at_string, string_left_open_at};
use crate::parser::decls::union_member::{Member, parse_member, parse_union_member};
use crate::parser::foreign::{
    at_foreign_null, fills_a_message, in_upper_camel_case, union_example, written_in,
};
use crate::parser::stmt::{close_of_parens, ends_line, enum_cases};
use crate::parser::{Checkpoint, Nest, Parser, note, quoted, token};

pub(super) fn parse_union_decl(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump(); // `union`
    let name = parse_name_to_write(p);
    if let Some(list) = list_without_eq_at(p) {
        parse_list_without_eq(p, list, name.as_deref());
    } else if expect_eq(p) {
        parse_members(p, name.as_deref());
    }
    SyntaxKind::UNION_DECL
}

/// Reads the members after the `=` of the union called `name`. One that's a value, as in
/// TypeScript's `"open" | "closed" | null`, is an error node, and the first has the error for them
/// all, which gives each a name. A `null` gets none: no member is one, and the union's own type is
/// made nullable where it's used (Language specification → Types → Unions → What can be a member,
/// rule 2).
fn parse_members(p: &mut Parser<'_>, name: Option<&str>) {
    p.eat(SyntaxKind::PIPE);
    let mut cases: Vec<String> = Vec::new();
    let mut first_value = None;
    let (mut has_member, mut has_null, mut has_other_value) = (false, false, false);
    // The function type straight before the first `null`, which it may return.
    let mut function = None;
    loop {
        let from = p.checkpoint();
        let is_null = at_null(p);
        let is_value = is_null || at_value(p);
        let mut kind = None;
        if is_value {
            let err = p.start();
            p.skip_construct();
            err.complete(p, SyntaxKind::ERROR);
        } else {
            let member = parse_union_member(p);
            refuse_nullable(p, member, name);
            kind = member.kind;
        }
        let read = p.span_since(from);
        if is_value {
            first_value = first_value.or(read);
        }
        let case = match read {
            _ if is_null => None,
            Some(value) if is_value => in_upper_camel_case(&p.text()[value]),
            _ => text_to_write(p, from),
        };
        if !has_null && !is_null {
            function = case
                .clone()
                .filter(|_| kind == Some(SyntaxKind::FUNCTION_TYPE));
        }
        has_member |= !is_value;
        has_null |= is_null;
        has_other_value |= is_value && !is_null;
        if !fills_a_message(&cases) {
            cases.extend(case.filter(|case| !cases.contains(case)));
        }
        if !p.eat(SyntaxKind::PIPE) {
            break;
        }
    }
    // With no name, that's the one error.
    if let (Some(name), Some(value)) = (name, first_value) {
        let example = Arg::Text(union_example(name, &cases).into());
        let nullable = Arg::Text(format!("{name}?").into());
        let fix = if !has_null {
            Arg::Note(NoteId::WriteOneLike, [note(NoteId::AUnion), example].into())
        } else if has_other_value || !has_member {
            Arg::Note(NoteId::WriteUnionAndItsNullable, [example, nullable].into())
        } else if let Some(function) = function.and_then(|function| returning_null(&function)) {
            let function = Arg::Text(function.into());
            Arg::Note(NoteId::NullOfAFunctionOrUnion, [function, nullable].into())
        } else {
            Arg::Note(NoteId::WriteUnionsNullable, [nullable].into())
        };
        let found = quoted(p.quote(value));
        p.error_at(
            S020 {
                expected: NoteId::AUnionMember,
                found,
                fix,
            },
            value,
        );
    }
}

/// Reports the `?` of `member`, one of the union called `name`: that goes on the union's own type.
fn refuse_nullable(p: &mut Parser<'_>, member: Member, name: Option<&str>) {
    // With no name, that's the one error.
    let (Some(name), Some(nullable)) = (name, member.nullable) else {
        return;
    };
    let unions = Arg::Text(format!("{name}?").into());
    let fix = Arg::Note(NoteId::WriteUnionNullableInstead, [unions].into());
    let found = quoted(p.quote(nullable));
    p.error_at(
        S020 {
            expected: NoteId::AUnionMember,
            found,
            fix,
        },
        nullable,
    );
}

/// The member `function`, `type () => string`, whose result may be `null` too. `None` where its
/// result takes no `?`.
fn returning_null(function: &str) -> Option<String> {
    let result = function.rsplit("=>").next()?.trim();
    (result != "void" && !result.ends_with('?')).then(|| format!("{function}?"))
}

/// Whether `null` stands at the cursor, where a member goes, or JavaScript's `undefined`.
fn at_null(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::KW_NULL)
        || (at_foreign_null(p, 0)
            && (matches!(
                p.nth(1),
                SyntaxKind::PIPE | SyntaxKind::SEMI | SyntaxKind::EOF
            ) || p.nth_break_before(1)))
}

/// Whether a value stands at the cursor, where a member goes: a string, `true` or `false`. A number
/// there has the error of a name that starts with a digit.
fn at_value(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::MULTILINE_STRING_OPEN | SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE => true,
        _ => at_string(p, 0) && !string_left_open_at(p, 0),
    }
}

/// The `=` before a union's members, and whether they follow. Without it, one error: over the
/// words before it, `extends B`, or at the first member.
fn expect_eq(p: &mut Parser<'_>) -> bool {
    if p.eat(SyntaxKind::EQ) {
        return true;
    }
    if p.at(SyntaxKind::PIPE) && !p.nth_break_before(1) && p.scan_type_lookahead(1).is_some() {
        p.error_expected(token("="));
        return true;
    }
    let ends_member = matches!(
        p.nth(1),
        SyntaxKind::PIPE | SyntaxKind::L_PAREN | SyntaxKind::EOF
    ) || p.nth_break_before(1);
    let at_member = at_type_start(p) && ends_member;
    if p.current_break_before() || p.at(SyntaxKind::EOF) || at_member {
        let more_follow = p.nth(1) == SyntaxKind::PIPE
            || case_end(p, 0).is_some_and(|end| p.nth(end) == SyntaxKind::PIPE);
        p.error_expected(token("="));
        return at_member && (!p.current_break_before() || more_follow);
    }
    let said = p.said_at_cursor();
    skip_words_before(p, SyntaxKind::EQ, "=", said) && p.eat(SyntaxKind::EQ)
}

/// How the members stand of a union that has no `=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum List {
    /// Each on a line of its own below the name, with a `,` after it or without.
    Lines,
    /// In braces.
    Braces,
    /// In braces that hold more than cases, like the values of an `enum`'s.
    OtherBraces,
    /// After a `:`.
    Colon,
}

/// The members at the cursor, where a union's `=` goes, if they stand another way than with only
/// the `=` missing.
fn list_without_eq_at(p: &mut Parser<'_>) -> Option<List> {
    match p.current() {
        SyntaxKind::COLON => {
            let type_at = 1 + usize::from(p.nth_is_contextual_kw(1, "type"));
            let holds_type = !p.nth_break_before(1) && p.scan_type_lookahead(type_at).is_some();
            holds_type.then_some(List::Colon)
        }
        SyntaxKind::L_BRACE if p.nth(1) == SyntaxKind::R_BRACE => None,
        SyntaxKind::L_BRACE => Some(if braces_hold_cases(p) {
            List::Braces
        } else {
            List::OtherBraces
        }),
        // With a `|` after it, only the `=` is missing.
        _ => {
            let is_alone = p.current_break_before()
                && listed_case_end(p, 0).is_some_and(|end| p.nth(end) != SyntaxKind::PIPE);
            is_alone.then_some(List::Lines)
        }
    }
}

/// Whether the braces at the cursor hold cases and what stands between them, and close.
fn braces_hold_cases(p: &mut Parser<'_>) -> bool {
    let mut n = 1;
    loop {
        while is_separator(p.nth(n)) {
            n += 1;
        }
        if p.nth(n) == SyntaxKind::R_BRACE {
            return true;
        }
        match listed_case_end(p, n) {
            Some(end) => n = end,
            None => return false,
        }
    }
}

/// The lookahead index after the case at token `n`, `Circle` or `Circle(number r)`.
fn case_end(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let is_case =
        p.nth(n) == SyntaxKind::NAME && p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase());
    if !is_case {
        return None;
    }
    if p.nth(n + 1) != SyntaxKind::L_PAREN || p.nth_break_before(n + 1) {
        return Some(n + 1);
    }
    close_of_parens(p, n + 1).map(|close| close + 1)
}

/// [`case_end`], when nothing else stands in the case's place in a list.
fn listed_case_end(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    case_end(p, n).filter(|&end| is_separator(p.nth(end)) || ends_line(p, end))
}

const fn is_separator(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::COMMA | SyntaxKind::PIPE | SyntaxKind::SEMI
    )
}

/// Reads the members of the union called `name`, which stand as `list` says, with one error at the
/// first token of them, which writes the union out.
fn parse_list_without_eq(p: &mut Parser<'_>, list: List, name: Option<&str>) {
    let first = p.current_range();
    let called = name.unwrap_or_default();
    let fix = match list {
        List::Lines => {
            let cases = parse_cases(p, |kind| {
                matches!(kind, SyntaxKind::COMMA | SyntaxKind::PIPE)
            });
            written_in(NoteId::WriteType, union_example(called, &cases))
        }
        List::Braces => {
            let mut cases = Vec::new();
            let _ = p.nested(Nest::Block, |p| {
                bump_as_error(p); // `{`
                cases = parse_cases(p, is_separator);
                let close = p.start();
                p.expect_close();
                close.complete_unless_empty(p, SyntaxKind::ERROR);
            });
            written_in(NoteId::WriteType, union_example(called, &cases))
        }
        List::OtherBraces => {
            let cases = enum_cases(p, usize::from(first.end()));
            let err = p.start();
            p.skip_construct();
            err.complete(p, SyntaxKind::ERROR);
            let example = Arg::Text(union_example(called, &cases).into());
            Arg::Note(NoteId::WriteOneLike, [note(NoteId::AUnion), example].into())
        }
        List::Colon => {
            bump_as_error(p); // `:`
            let from = p.checkpoint();
            loop {
                let member = parse_union_member(p);
                refuse_nullable(p, member, name);
                if !p.eat(SyntaxKind::PIPE) {
                    break;
                }
            }
            let cases = text_to_write(p, from).into_iter().collect::<Vec<_>>();
            written_in(NoteId::WriteType, union_example(called, &cases))
        }
    };
    // With no name, that's the one error.
    if name.is_some() {
        let found = quoted(p.quote(first));
        p.error_at(
            S020 {
                expected: token("="),
                found,
                fix,
            },
            first,
        );
    }
}

/// Reads the cases at the cursor, each on a line of its own or after what `separates` them, and
/// returns them as a message writes them.
fn parse_cases(p: &mut Parser<'_>, separates: impl Fn(SyntaxKind) -> bool) -> Vec<String> {
    let mut cases = Vec::new();
    loop {
        let mut goes_on = cases.is_empty() || p.current_break_before();
        while separates(p.current()) {
            bump_as_error(p);
            goes_on = true;
        }
        if !goes_on || listed_case_end(p, 0).is_none() {
            return cases;
        }
        let from = p.checkpoint();
        parse_member(p);
        cases.push(text_to_write(p, from).unwrap_or_else(|| "…".to_owned()));
    }
}

/// The text read since `from`, as a message writes it. What a case holds is left out where it has
/// a mistake of its own, or stands on more than one line. `None` for any other member with one: its
/// text, like `(a: string) => string`, is no example.
fn text_to_write(p: &Parser<'_>, from: Checkpoint) -> Option<String> {
    let text = &p.text()[p.span_since(from)?];
    if !p.found_mistake_since(from) && !text.contains(['\n', '\r']) {
        return Some(text.to_owned());
    }
    let (name, _) = text.split_once('(')?;
    let is_name = name.chars().all(|c| c.is_alphanumeric() || c == '_');
    (is_name && !name.is_empty()).then(|| format!("{name}(…)"))
}

fn bump_as_error(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}
