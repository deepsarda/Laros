//! `union Shape = Circle(number r) | Square`, and a union with no `=`, whose members may stand as an
//! `enum`'s do (Language specification → Types → Unions).

use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::attributes::token_after_attributes;
use crate::parser::decls::header::skip_words_before;
use crate::parser::decls::items::parse_name_to_write;
use crate::parser::decls::names::{parse_new_name, why_no_name};
use crate::parser::decls::params::{ParamSite, parse_param_list};
use crate::parser::decls::strings::{at_string, skip_string_left_open, string_left_open_at};
use crate::parser::decls::{at_type_start, dispatch, parse_attributes, parse_type};
use crate::parser::foreign::{fills_a_message, in_upper_camel_case, union_example, written_in};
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
/// TypeScript's `"open" | "closed"`, is an error node, and the first has the error for them all,
/// which gives each a name.
fn parse_members(p: &mut Parser<'_>, name: Option<&str>) {
    p.eat(SyntaxKind::PIPE);
    let mut cases: Vec<String> = Vec::new();
    let mut first_value = None;
    loop {
        let from = p.checkpoint();
        let is_value = at_value(p);
        if is_value {
            let err = p.start();
            p.skip_construct();
            err.complete(p, SyntaxKind::ERROR);
        } else {
            parse_union_member(p);
        }
        let read = p.span_since(from);
        if is_value {
            first_value = first_value.or(read);
        }
        if !fills_a_message(&cases) {
            let case = if is_value {
                read.and_then(|value| in_upper_camel_case(&p.text()[value]))
            } else {
                text_to_write(p, from)
            };
            cases.extend(case.filter(|case| !cases.contains(case)));
        }
        if !p.eat(SyntaxKind::PIPE) {
            break;
        }
    }
    // With no name, that's the one error.
    if let (Some(name), Some(value)) = (name, first_value) {
        let example = Arg::Text(union_example(name, &cases).into());
        let fix = Arg::Note(NoteId::WriteOneLike, [note(NoteId::AUnion), example].into());
        let found = quoted(p.quote(value));
        p.error_at(Code::S020, value, [note(NoteId::AUnionMember), found, fix]);
    }
}

/// Whether a value stands at the cursor, where a member goes: a string, `true`, `false` or `null`.
/// A number there has the error of a name that starts with a digit.
fn at_value(p: &mut Parser<'_>) -> bool {
    match p.current() {
        SyntaxKind::MULTILINE_STRING_OPEN
        | SyntaxKind::KW_TRUE
        | SyntaxKind::KW_FALSE
        | SyntaxKind::KW_NULL => true,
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
            let holds_type = !p.nth_break_before(1) && p.scan_type_lookahead(1).is_some();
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
            parse_union_member(p);
            while p.eat(SyntaxKind::PIPE) {
                parse_union_member(p);
            }
            let cases = text_to_write(p, from).into_iter().collect::<Vec<_>>();
            written_in(NoteId::WriteType, union_example(called, &cases))
        }
    };
    // With no name, that's the one error.
    if name.is_some() {
        let found = quoted(p.quote(first));
        p.error_at(Code::S020, first, [token("="), found, fix]);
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
/// a mistake of its own, or stands on more than one line.
fn text_to_write(p: &Parser<'_>, from: Checkpoint) -> Option<String> {
    let text = &p.text()[p.span_since(from)?];
    if !p.found_mistake_since(from) && !text.contains(['\n', '\r']) {
        return Some(text.to_owned());
    }
    let (name, _) = text.split_once('(')?;
    Some(format!("{name}(…)"))
}

fn bump_as_error(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// What goes on with a union after a member's first name.
const GOES_ON_WITH_MEMBER: [SyntaxKind; 5] = [
    SyntaxKind::PIPE,
    SyntaxKind::L_PAREN,
    SyntaxKind::LT,
    SyntaxKind::DOT,
    SyntaxKind::SEMI,
];

/// Whether the item below the union stands at the cursor, where a member goes: `record R { … }`,
/// `number n = 1`, or `page.title = "x"`, whose field is no type's name. Its attributes are its own.
fn at_item_below_union(p: &mut Parser<'_>) -> bool {
    if !p.current_break_before() || at_type_member(p) {
        return false;
    }
    if p.at(SyntaxKind::AT) {
        return token_after_attributes(p).is_some_and(|token| starts_item(p, token));
    }
    let sets_a_field =
        |p: &mut Parser<'_>| p.nth(1) == SyntaxKind::DOT && p.scan_type_lookahead(0).is_none();
    dispatch::at_item_below(p, &GOES_ON_WITH_MEMBER)
        || p.is_type_then_value_ident()
        || (p.at(SyntaxKind::NAME) && sets_a_field(p))
}

/// Whether the `type` before a member that's a type stands at the cursor, and no module of that name:
/// `type User`, and not `type.User`.
fn at_type_word(p: &mut Parser<'_>) -> bool {
    p.at_contextual_kw("type") && p.nth(1) != SyntaxKind::DOT
}

/// Whether `type User` stands at the cursor, a member that's a type. TypeScript's `type User = …`
/// is a declaration.
fn at_type_member(p: &mut Parser<'_>) -> bool {
    let is_type = at_type_word(p) && !p.nth_break_before(1);
    if !is_type || p.nth(1) == SyntaxKind::EQ {
        return false;
    }
    let after = p.scan_type_lookahead(1).unwrap_or(2);
    p.nth(after) != SyntaxKind::EQ
}

/// Whether `token`, the first after some attributes, starts an item, and no member of a union: a
/// word only an item starts with, or a type or a word with what no member has after it on its line.
fn starts_item(p: &Parser<'_>, token: Ahead) -> bool {
    let mut next = code_at(p, token.end);
    match token.kind {
        SyntaxKind::KW_FUNCTION | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE => return true,
        SyntaxKind::NAME
            if &p.text()[token.start..token.end] == "type" && next.kind != SyntaxKind::DOT =>
        {
            return false;
        }
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => {}
        _ => return false,
    }
    if next.kind == SyntaxKind::DOT {
        let name = code_at(p, next.end); // `stripe.Event`
        next = code_at(p, name.end);
    }
    if next.kind == SyntaxKind::LT {
        next = after_type_args(p, next);
    }
    if next.kind == SyntaxKind::QUESTION {
        next = code_at(p, next.end);
    }
    !next.break_before && next.kind != SyntaxKind::EOF && !GOES_ON_WITH_MEMBER.contains(&next.kind)
}

/// The token after the type arguments that `open`, a `<`, starts, or the one no type has in it.
fn after_type_args(p: &Parser<'_>, open: Ahead) -> Ahead {
    let mut depth = 0usize;
    let mut token = open;
    loop {
        match token.kind {
            SyntaxKind::LT => depth += 1,
            SyntaxKind::GT => depth -= 1,
            SyntaxKind::NAME
            | SyntaxKind::DOT
            | SyntaxKind::COMMA
            | SyntaxKind::QUESTION
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_VOID
            | SyntaxKind::KW_NEVER => {}
            _ => return token,
        }
        token = code_at(p, token.end);
        if depth == 0 {
            return token;
        }
    }
}

/// One member of a union, or, in an example, the placeholder for one left out.
fn parse_union_member(p: &mut Parser<'_>) {
    if p.eat_placeholder_item() {
        return;
    }
    if at_item_below_union(p) {
        p.error_expected_here(note(NoteId::AUnionMember));
        return;
    }
    parse_member(p);
}

/// The member at the cursor.
fn parse_member(p: &mut Parser<'_>) {
    let m = p.start();
    parse_attributes(p);
    let at_keyword = matches!(
        p.current(),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    );
    if at_type_word(p) {
        p.bump();
        let member = p.ctx().union_member(p.nest.len());
        p.with_ctx(member, parse_type);
    } else if at_keyword {
        parse_type(p);
    } else if p.at(SyntaxKind::NAME)
        && (p.nth(1) == SyntaxKind::DOT || (p.nth(1) == SyntaxKind::LT && !p.nth_break_before(1)))
    {
        parse_type(p); // `pkg.Type`, `List<T>`
    } else if p.at(SyntaxKind::NAME) || why_no_name(p, 0).is_some() {
        // A case, `Circle(number r)`.
        let case = parse_new_name(p);
        if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
            parse_param_list(p, ParamSite::Case, case);
        }
    } else if !skip_string_left_open(p) {
        p.error_expected_here(note(NoteId::AUnionMember));
    }
    // A member that took no token is none: its error stands at the token.
    m.complete_unless_empty(p, SyntaxKind::UNION_MEMBER);
}
