//! Each declaration a word starts, from that word to its end (Language specification →
//! Declarations). Each returns its node's kind.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::attributes::token_after_attributes;
use crate::parser::decls::body::Body;
use crate::parser::decls::dispatch;
use crate::parser::decls::function::{at_type_params, parse_clauses};
use crate::parser::decls::header::{Header, Lacks, skip_extra_closes, skip_words_before};
use crate::parser::decls::names::{parse_new_name, why_no_name};
use crate::parser::decls::params::{
    ParamSite, parse_param_list, parse_type_param_list, refuse_more_than_a_pair, remove_it,
};
use crate::parser::decls::strings::{at_string, parse_plain_string, skip_string_left_open};
use crate::parser::decls::typed_name::{at_typed_name_start, parse_typed_name};
use crate::parser::decls::types::{NameAlone, parse_type_name, refuse_declaration_as_type};
use crate::parser::decls::{
    at_type_start, parse_attributes, parse_type, parse_type_node, take_word_touching_string,
};
use crate::parser::{Parser, expr, note, stmt, token};

/// `component`, `page` or `layout`.
pub(super) fn parse_ui_decl(p: &mut Parser<'_>, site: ParamSite) -> SyntaxKind {
    let kind = match site {
        ParamSite::Page => SyntaxKind::PAGE_DECL,
        ParamSite::Layout => SyntaxKind::LAYOUT_DECL,
        _ => SyntaxKind::COMPONENT_DECL,
    };
    let mut header = Header::start(p);
    let name = match site {
        ParamSite::Page => parse_name_alone(p, NoteId::APage),
        ParamSite::Layout => parse_name_alone(p, NoteId::ALayout),
        _ => parse_name_and_type_params(p),
    };
    header.part(parse_param_list(p, site, name));
    skip_extra_closes(p);
    parse_clauses(p);
    header.body(p, Body::Ui, Lacks::Brace);
    kind
}

/// The name after a declaration's word. The declaration on the line below isn't it.
fn parse_declared_name(p: &mut Parser<'_>) -> Option<TextRange> {
    if dispatch::at_declaration_for_name(p) {
        p.error_expected_here(note(NoteId::AName));
        return None;
    }
    parse_new_name(p)
}

/// The name of a declaration that takes type parameters, and those.
fn parse_name_and_type_params(p: &mut Parser<'_>) -> Option<TextRange> {
    let name = parse_declared_name(p);
    if at_type_params(p) {
        parse_type_param_list(p);
    }
    name
}

/// The name of a declaration that takes no type parameters. Any after it are one error node and
/// one error, which calls it `decl`.
pub(super) fn parse_name_alone(p: &mut Parser<'_>, decl: NoteId) -> Option<TextRange> {
    let name = parse_declared_name(p);
    if at_type_params(p) {
        refuse_type_params(p, decl, None);
    }
    name
}

/// Takes the type parameters at the cursor, which `decl` can't have, as one error node with one
/// error, whose fix is to remove them unless `instead` says what to write.
fn refuse_type_params(p: &mut Parser<'_>, decl: NoteId, instead: Option<NoteId>) {
    let from = p.checkpoint();
    let err = p.start();
    parse_type_param_list(p);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(range) = p.span_since(from)
        && !p.found_mistake_since(from)
    {
        let fix = instead.map_or_else(|| remove_it(p, range), note);
        p.error_at(Code::S114, range, [note(decl), fix]);
    }
}

pub(super) fn parse_store_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    parse_name_alone(p, NoteId::AStore);
    header.body(p, Body::Store, Lacks::Brace);
    SyntaxKind::STORE_DECL
}

pub(super) fn parse_record_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    parse_name_and_type_params(p);
    header.body(p, Body::Fields, Lacks::Brace);
    SyntaxKind::RECORD_DECL
}

/// One field of a record or a collection: its attributes, type and name, and its value if it
/// has one.
pub(super) fn parse_field(p: &mut Parser<'_>) {
    if !(p.at(SyntaxKind::AT) || at_typed_name_start(p)) {
        if !skip_string_left_open(p) {
            p.error_expected_here(note(NoteId::AField));
        }
        return;
    }
    let field = p.start();
    parse_attributes(p);
    // `void changed(number v)`, on one line: the next one can start with a function type's `(`.
    let signature = p.nth(2) == SyntaxKind::L_PAREN && !p.nth_break_before(2);
    let typed = parse_typed_name(p, signature);
    if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
        refuse_more_than_a_pair(p, NoteId::AField, typed.as_ref());
    } else if p.eat(SyntaxKind::EQ) {
        expr::expect_expr_after(p, "=");
        field.complete(p, SyntaxKind::FIELD_DECL);
        stmt::refuse_minus_below(p, Parser::skip_rest_of_field_item);
        return;
    }
    field.complete_unless_empty(p, SyntaxKind::FIELD_DECL);
}

pub(super) fn parse_union_decl(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump(); // `union`
    parse_name_and_type_params(p);
    if expect_union_eq(p) {
        p.eat(SyntaxKind::PIPE);
        parse_union_member(p);
        while p.eat(SyntaxKind::PIPE) {
            parse_union_member(p);
        }
    }
    SyntaxKind::UNION_DECL
}

/// The `=` before a union's members, and whether they follow. Without it, one error: over the
/// words before it, `extends B`, or at the first member.
fn expect_union_eq(p: &mut Parser<'_>) -> bool {
    if p.eat(SyntaxKind::EQ) {
        return true;
    }
    let ends_member = matches!(
        p.nth(1),
        SyntaxKind::PIPE | SyntaxKind::L_PAREN | SyntaxKind::EOF
    ) || p.nth_break_before(1);
    let at_member = at_type_start(p) && ends_member;
    if p.current_break_before() || p.at(SyntaxKind::EOF) || at_member {
        p.error_expected(token("="));
        return at_member && (!p.current_break_before() || p.nth(1) == SyntaxKind::PIPE);
    }
    let said = p.said_at_cursor();
    skip_words_before(p, SyntaxKind::EQ, "=", said);
    p.eat(SyntaxKind::EQ)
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

/// Whether `type User` stands at the cursor, a member that's a type. TypeScript's `type User = …`
/// is a declaration.
fn at_type_member(p: &mut Parser<'_>) -> bool {
    let is_type = p.nth_is_contextual_kw(0, "type") && !p.nth_break_before(1);
    if !is_type || p.nth(1) == SyntaxKind::EQ {
        return false;
    }
    let after = p.scan_type_lookahead(1).unwrap_or(2);
    p.nth(after) != SyntaxKind::EQ
}

/// Whether `token`, the first after some attributes, starts an item, and no member of a union: a
/// word only an item starts with, or a type or a word with what no member has after it on its line.
fn starts_item(p: &Parser<'_>, token: Ahead) -> bool {
    match token.kind {
        SyntaxKind::KW_FUNCTION | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE => return true,
        SyntaxKind::NAME if &p.text()[token.start..token.end] == "type" => return false,
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => {}
        _ => return false,
    }
    let mut next = code_at(p, token.end);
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
    let m = p.start();
    parse_attributes(p);
    if p.eat_contextual_kw("type")
        || matches!(
            p.current(),
            SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
        )
    {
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

pub(super) fn parse_newtype_decl(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump(); // `newtype`
    parse_name_alone(p, NoteId::ANewtype);
    // `extends B`, or another word a newtype doesn't take: a type goes in the parentheses.
    let at_words = p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::NAME;
    if at_words && !p.current_break_before() {
        let said = p.said_at_cursor();
        skip_words_before(p, SyntaxKind::L_PAREN, "(", said);
        if !p.at(SyntaxKind::L_PAREN) {
            return SyntaxKind::NEWTYPE_DECL;
        }
    }
    if !skip_string_left_open(p) {
        let _ = p.paren_header(|p| {
            let _ = parse_type_node(p);
            skip_string_left_open(p);
        });
    }
    SyntaxKind::NEWTYPE_DECL
}

pub(super) fn parse_interface_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    parse_name_alone(p, NoteId::AnInterface);
    header.body(p, Body::Signatures, Lacks::Brace);
    SyntaxKind::INTERFACE_DECL
}

pub(super) fn parse_impl_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let mut header = Header::start(p);
    let mut ctx = p.ctx();
    if at_type_params(p) {
        // `impl<T> Page<T> where T is Eq`: the `<T>` and the clause after the type are the same
        // mistake, reported here.
        refuse_type_params(p, NoteId::AnImpl, Some(NoteId::WriteAGenericFunction));
        ctx = ctx.quiet();
        header.part(false);
    }
    p.with_ctx(ctx, |p| {
        parse_type_name(p, NameAlone::InAnImpl);
        if p.eat(SyntaxKind::KW_FOR) {
            parse_type_name(p, NameAlone::InAnImpl);
        }
    });
    header.body(p, Body::Functions, Lacks::Brace);
    SyntaxKind::IMPL_DECL
}

/// `collection Post from "content/blog/*.md" { … }`. The part missing first is the one error.
pub(super) fn parse_collection_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    let from = p.checkpoint();
    if p.at_contextual_kw("from") && at_string(p, 1) {
        p.error_expected_here(note(NoteId::AName));
    } else {
        parse_name_alone(p, NoteId::ACollection);
    }
    if !(take_word_touching_string(p, "from")
        || p.eat_contextual_kw("from")
        || skip_string_left_open(p)
        || p.found_mistake_since(from))
    {
        p.error_expected(token("from"));
    }
    if at_string(p, 0) {
        expr::parse_string_expr(p);
    } else if !p.found_mistake_since(from) {
        p.error_expected(note(NoteId::AContentPath));
    }
    header.body(p, Body::Fields, Lacks::Brace);
    SyntaxKind::COLLECTION_DECL
}

pub(super) fn parse_tag_decl(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump(); // `tag`
    let name = parse_name_alone(p, NoteId::ATag);
    if p.at(SyntaxKind::L_PAREN) && !p.current_break_before() {
        parse_param_list(p, ParamSite::Tag, name);
        skip_extra_closes(p);
    }
    SyntaxKind::TAG_DECL
}

pub(super) fn parse_session_decl(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump(); // `session`
    parse_type_name(p, NameAlone::TypeName);
    SyntaxKind::SESSION_DECL
}

/// `cookie` or `metric`: a type and a name.
pub(super) fn parse_named_value_decl(p: &mut Parser<'_>, kind: SyntaxKind) -> SyntaxKind {
    p.bump(); // the word
    if !refuse_declaration_as_type(p) {
        parse_typed_name(p, false);
    }
    kind
}

pub(super) fn parse_test_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    if at_string(p, 0) {
        parse_plain_string(p, NoteId::ATestsName, NoteId::TheName);
    } else if !skip_string_left_open(p) {
        p.error_expected_here(note(NoteId::ATestName));
    }
    header.body(p, Body::Test, Lacks::Brace);
    SyntaxKind::TEST_DECL
}

/// `messages { … }` ships later, with translations (Language specification → Declarations → Other
/// declarations, and API reference → 20.4 Translations): one error at `messages`, and the whole
/// block is one error node, read but not checked.
pub(super) fn parse_later_messages(p: &mut Parser<'_>) -> SyntaxKind {
    let keyword = p.current_range();
    let quoted: Arg = p.quote(keyword);
    p.error_at(Code::S035, keyword, [quoted]);
    p.bump(); // `messages`
    if p.at(SyntaxKind::L_BRACE) {
        p.skip_construct();
    }
    SyntaxKind::ERROR
}
