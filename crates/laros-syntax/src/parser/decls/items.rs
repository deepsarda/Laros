//! Each declaration a word starts, from that word to its end (Language specification →
//! Declarations). Each returns its node's kind.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S035, S114, S160},
};

use crate::SyntaxKind;
use crate::parser::decls::body::Body;
use crate::parser::decls::bounds::refuse_bounds;
use crate::parser::decls::dispatch;
use crate::parser::decls::fields_in_parens::parse_fields_in_parens;
use crate::parser::decls::function::{at_type_params, parse_clauses};
use crate::parser::decls::header::{Header, Lacks, skip_extra_closes};
use crate::parser::decls::heritage::{self, Heritage};
use crate::parser::decls::names::parse_new_name;
use crate::parser::decls::params::{
    ParamSite, parse_param_list, parse_type_param_list, refuse_more_than_a_pair, remove_it,
};
use crate::parser::decls::script_function::after_type_params;
use crate::parser::decls::strings::{at_string, skip_string_left_open};
use crate::parser::decls::typed_name::{at_typed_name_start, parse_typed_name};
use crate::parser::decls::types::{NameAlone, parse_type_name, refuse_declaration_as_type};
use crate::parser::decls::words_before::refuse_words_before_field;
use crate::parser::decls::{parse_attributes, take_word_touching_string};
use crate::parser::foreign::{Place, Takes};
use crate::parser::{Missing, Parser, expr, note, stmt};

/// `component`, `page` or `layout`.
pub(super) fn parse_ui_decl(p: &mut Parser<'_>, site: ParamSite) -> SyntaxKind {
    let (kind, what) = match site {
        ParamSite::Page => (SyntaxKind::PAGE_DECL, NoteId::APage),
        ParamSite::Layout => (SyntaxKind::LAYOUT_DECL, NoteId::ALayout),
        _ => (SyntaxKind::COMPONENT_DECL, NoteId::AComponent),
    };
    let mut header = Header::start(p);
    let name = match site {
        ParamSite::Page | ParamSite::Layout => parse_name_alone(p, what),
        _ => parse_name_and_type_params(p),
    };
    header.part(parse_param_list(p, site, name));
    skip_extra_closes(p);
    parse_clauses(p, name);
    header.body(p, Body::Ui(what), Lacks::Brace);
    kind
}

/// The name after a declaration's word. The declaration on the line below isn't it.
fn parse_declared_name(p: &mut Parser<'_>) -> Option<TextRange> {
    if dispatch::at_declaration_for_name(p) {
        p.error_expected_here(Missing::Name);
        return None;
    }
    parse_new_name(p)
}

/// The name of a declaration that takes type parameters, and those.
pub(super) fn parse_name_and_type_params(p: &mut Parser<'_>) -> Option<TextRange> {
    let name = parse_declared_name(p);
    if at_type_params(p)
        && let Some(params) = parse_type_param_list(p)
    {
        refuse_bounds(p, &params, name);
    }
    name
}

/// [`parse_name_and_type_params`], returning both, for a message that writes the declaration out:
/// `Page<T>`.
pub(super) fn parse_name_to_write(p: &mut Parser<'_>) -> Option<String> {
    let name = parse_name_and_type_params(p)?;
    let types = after_type_params(p, name).0.names();
    Some(format!("{}{types}", &p.text()[name]))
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
    let _ = parse_type_param_list(p);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(range) = p.span_since(from)
        && !p.found_mistake_since(from)
    {
        let fix = instead.map_or_else(|| remove_it(p, range), note);
        p.error_at(S114 { kind: decl, fix }, range);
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
    let name = parse_name_to_write(p);
    if !parse_fields_in_parens(p, name.as_deref()) {
        if let Some(name) = name {
            refuse_extended(p, &name);
        }
        header.body(p, Body::Fields, Lacks::Brace);
    }
    SyntaxKind::RECORD_DECL
}

/// Takes what the record called `name` `extends` at the cursor, if it does: the fields of those types
/// are its own too.
fn refuse_extended(p: &mut Parser<'_>, name: &str) {
    let at = p.nth_offset(0);
    if let Some(extended) = Heritage::before_body(p, at, heritage::OF_RECORD) {
        let fix = extended.bases.record(p, "", name, Vec::new());
        extended.refuse(p, fix);
    }
}

/// One field of a record or a collection: its attributes, type and name, and its value if it
/// has one.
pub(super) fn parse_field(p: &mut Parser<'_>) {
    refuse_words_before_field(p);
    if !(p.at(SyntaxKind::AT) || at_typed_name_start(p)) {
        if !skip_string_left_open(p) {
            p.error_leftover_here();
        }
        return;
    }
    let field = p.start();
    parse_attributes(p);
    // `void changed(number v)`, on one line: the next one can start with a function type's `(`.
    let signature = p.nth(2) == SyntaxKind::L_PAREN && !p.nth_break_before(2);
    let typed = parse_typed_name(p, Place::WithDefault(Takes::AnyType), signature, "field");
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

pub(super) fn parse_impl_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let mut header = Header::start(p);
    if at_type_params(p) {
        // `impl<T> Page<T> where T is Eq`: the `<T>` and the clause after the type are the same
        // mistake, reported here.
        refuse_type_params(p, NoteId::AnImpl, Some(NoteId::WriteAGenericFunction));
        header.part(false);
    }
    parse_type_name(p, NameAlone::InAnImpl);
    if p.eat(SyntaxKind::KW_FOR) {
        parse_type_name(p, NameAlone::InAnImpl);
    }
    header.body(p, Body::Functions, Lacks::Brace);
    SyntaxKind::IMPL_DECL
}

/// `collection Post from "content/blog/*.md" { … }`. The part missing first is the one error.
pub(super) fn parse_collection_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    let from = p.checkpoint();
    if p.at_contextual_kw("from") && at_string(p, 1) {
        p.error_expected_here(Missing::Name);
    } else {
        parse_name_alone(p, NoteId::ACollection);
    }
    if !(take_word_touching_string(p, "from")
        || p.eat_contextual_kw("from")
        || skip_string_left_open(p)
        || p.found_mistake_since(from))
    {
        let has_path = at_string(p, 0) && !p.current_break_before();
        p.error_expected(if has_path {
            Missing::Word("from")
        } else {
            Missing::ContentPath
        });
    }
    if at_string(p, 0) {
        expr::parse_string_expr(p);
    } else if !p.found_mistake_since(from) {
        p.error_expected(Missing::ContentPath);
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
    let word = p.current_text();
    p.bump(); // the word
    if refuse_declaration_as_type(p) {
        return kind;
    }
    let typed = parse_typed_name(p, Place::Alone, false, word);
    if p.at(SyntaxKind::EQ) && !p.current_break_before() {
        let pair = if kind == SyntaxKind::COOKIE_DECL {
            NoteId::ACookie
        } else {
            NoteId::AMetric
        };
        refuse_more_than_a_pair(p, pair, typed.as_ref());
    }
    kind
}

pub(super) fn parse_test_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let header = Header::start(p);
    if at_string(p, 0) {
        expr::parse_string_without_values(p, &S160::TestName {}.into());
    } else if !skip_string_left_open(p) {
        p.error_expected_here(Missing::Name);
    }
    header.body(p, Body::Test, Lacks::Brace);
    SyntaxKind::TEST_DECL
}

/// `messages { … }` ships later, with translations (Language specification → Declarations → Other
/// declarations, and API reference → 20.4 Translations): one error at `messages`, and the whole
/// block is one error node, read but not checked.
pub(super) fn parse_later_messages(p: &mut Parser<'_>) -> SyntaxKind {
    let keyword = p.current_range();
    if !p.is_misspelled(keyword) {
        let quoted = p.quote(keyword);
        p.error_at(S035 { word: quoted }, keyword);
    }
    p.bump(); // `messages`
    if p.at(SyntaxKind::L_BRACE) {
        p.skip_construct();
    }
    SyntaxKind::ERROR
}
