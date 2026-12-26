//! Imports (Language specification → Modules → Imports):
//!
//! ```text
//! ImportDecl  = "import" ( ImportNames "from" string_lit | string_lit ) .
//! ImportNames = identifier | "*" "as" identifier | "{" List1(ImportName) "}" .
//! ImportName  = ( identifier | string_lit ) [ "as" identifier ] .
//! ```

use laros_base::{TextRange, TextSize};
use laros_diagnostics::words::Place;
use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S160},
};

use crate::SyntaxKind;
use crate::parser::decls::dispatch;
use crate::parser::decls::file::skip_rest_of_item;
use crate::parser::decls::names::bump_keyword_as_name;
use crate::parser::decls::parse_name_def;
use crate::parser::decls::strings::{at_string, skip_string_left_open};
use crate::parser::decls::two_imports::{at_two_imports, parse_two_imports};
use crate::parser::decls::words_before::take_words;
use crate::parser::stmt::{self, read_misspelled_word};
use crate::parser::{Missing, Nest, Parser, expr, note, quoted, token};

/// Parses an import, at its `import`. A broken one ends with its line, whose names are still
/// read: what uses them finds them.
pub(super) fn parse_import_decl(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let m = p.start();
    let import = p.current_range();
    p.bump(); // `import`
    refuse_type_after_import(p, import);
    if at_string(p, 0) {
        // A side effect or a stylesheet: `import "pkg/file.css"`
        parse_path(p);
    } else {
        parse_names_and_path(p);
    }
    if p.found_mistake_since(from) {
        skip_rest_of_item(p);
    }
    m.complete(p, SyntaxKind::IMPORT_DECL);
}

/// Takes the `type` at the cursor, after the `import` at `import` on its line: an import of a type is any
/// other. One that's the imported name itself has its `from` or a `,` behind it.
fn refuse_type_after_import(p: &mut Parser<'_>, import: TextRange) {
    let names = match p.nth(1) {
        SyntaxKind::L_BRACE | SyntaxKind::STAR => true,
        SyntaxKind::NAME => !p.nth_is_contextual_kw(1, "from") || p.nth_is_contextual_kw(2, "from"),
        _ => false,
    };
    if names && p.at_contextual_kw("type") && !p.current_break_before() && !p.nth_break_before(1) {
        let words = import.cover(p.current_range());
        p.error_of_word("import type", Place::Import, words);
        take_words(p, 1);
    }
}

/// Takes the `type` at the cursor before a name in an import's braces. One that's an imported name itself
/// has an `as`, a `,` or the `}` behind it.
fn refuse_type_before_name(p: &mut Parser<'_>) {
    let named = p.nth(1) == SyntaxKind::NAME && !p.nth_is_contextual_kw(1, "as");
    if named && p.at_contextual_kw("type") && !p.nth_break_before(1) {
        let word = p.current_range();
        p.error_of_word("type", Place::Import, word);
        take_words(p, 1);
    }
}

/// The names an import lists, its `from` and its path: the first one missing is the one error.
fn parse_names_and_path(p: &mut Parser<'_>) {
    let from = p.checkpoint();
    let left_open = parse_import_names(p);
    if !p.at_contextual_kw("from") && at_string(p, 1) && !p.nth_break_before(1) {
        read_misspelled_word(p, "from");
        if !p.found_mistake_since(from) {
            refuse_word_for_from(p);
        }
    }
    if !take_word_touching_string(p, "from")
        && !p.eat_contextual_kw("from")
        && !p.found_mistake_since(from)
    {
        // With no path either, that's what the import lacks most.
        if at_string(p, 0) && !p.current_break_before() {
            p.error_expected_here(Missing::Word("from"));
        } else {
            p.error_expected_here(Missing::Path);
        }
    }
    if at_string(p, 0) {
        parse_path(p);
        // `{ a from "./a" }`: the `}` that stands after the path is the one missing before it.
        if left_open && p.at(SyntaxKind::R_BRACE) {
            let err = p.start();
            p.bump();
            err.complete(p, SyntaxKind::ERROR);
        }
    } else if !p.found_mistake_since(from) {
        report_no_path(p);
    }
}

/// Reports that an import has no path at the cursor. What stands there may be the path without its quotes,
/// `./a`, whose one mistake that is.
fn report_no_path(p: &mut Parser<'_>) {
    let first = p.current_range();
    let rest = &p.text()[usize::from(first.start())..];
    let in_path = |c: char| c.is_alphanumeric() || matches!(c, '.' | '/' | '@' | '-' | '_');
    let path = &rest[..rest.find(|c| !in_path(c)).unwrap_or(rest.len())];
    if p.current_break_before() || !path.contains(char::is_alphanumeric) {
        p.error_missing_expected(Missing::Path);
        return;
    }
    let in_quotes = expr::write_instead(&format!("\"{path}\""));
    let path = TextRange::at(first.start(), TextSize::of(path));
    let found = quoted(p.quote(path));
    p.error_said_at(
        S020::WithAdvice {
            expected: note(NoteId::AModulePath),
            found,
            fix: in_quotes,
        },
        first,
        path,
    );
}

/// Refuses another word where the `from` before an import's path goes, like the `of` in `import { a }
/// of "b"`, with one error. A word that starts a line starts the next item, as in `test "adds"`.
fn refuse_word_for_from(p: &mut Parser<'_>) {
    let stands_for_it = matches!(
        p.current(),
        SyntaxKind::NAME | SyntaxKind::EQ | SyntaxKind::COLON
    ) || p.current().is_reserved_keyword();
    if stands_for_it && !p.current_break_before() {
        p.error_expected_here(Missing::Word("from"));
        let err = p.start();
        p.bump_unit();
        err.complete(p, SyntaxKind::ERROR);
    }
}

fn parse_path(p: &mut Parser<'_>) {
    expr::parse_string_without_values(p, &S160::Path {}.into());
}

/// What an import names, up to its `from`. Returns whether that ended a list left open.
fn parse_import_names(p: &mut Parser<'_>) -> bool {
    if at_list_with_no_brace(p) {
        parse_list_with_no_brace(p);
        return false;
    }
    if at_from_and_path(p) || at_next_item(p) {
        p.error_missing_expected(Missing::Name);
        return false;
    }
    if at_two_imports(p) {
        return parse_two_imports(p);
    }
    match p.current() {
        SyntaxKind::L_BRACE => return parse_import_list(p),
        SyntaxKind::STAR => parse_whole_module(p),
        SyntaxKind::NAME => {
            let gap = p.place_of_missing();
            parse_default_import(p);
            // `import a, b from "./a"`: names with no braces around them.
            if p.at(SyntaxKind::COMMA) {
                let message = S020::Bracket {
                    missing: "{",
                    place: p.behind(gap),
                };
                let comma = p.current_range();
                p.error_said_at(message, comma, gap);
                let err = p.start();
                p.bump();
                err.complete(p, SyntaxKind::ERROR);
            }
        }
        _ if p.at_keyword_as_name() => parse_default_import(p),
        _ => p.error_expected(Missing::Name),
    }
    false
}

/// Whether the `from` before an import's path stands at the cursor.
fn at_from_and_path(p: &mut Parser<'_>) -> bool {
    p.at_contextual_kw("from") && at_string(p, 1)
}

/// Whether the name at the cursor starts the item below the import, rather than being its own.
fn at_next_item(p: &mut Parser<'_>) -> bool {
    dispatch::at_item_below(p, &[SyntaxKind::COMMA, SyntaxKind::SEMI])
        && !p.nth_is_contextual_kw(1, "from")
        && (!at_string(p, 1) || dispatch::decl_word_at(p, 0).is_some())
}

pub(super) fn parse_default_import(p: &mut Parser<'_>) {
    let spec = p.start();
    parse_name_def(p);
    spec.complete(p, SyntaxKind::IMPORT_SPEC);
}

/// `* as name`, at its `*`.
pub(super) fn parse_whole_module(p: &mut Parser<'_>) {
    let spec = p.start();
    p.bump(); // `*`
    parse_import_alias(p, Imported::Everything);
    spec.complete(p, SyntaxKind::IMPORT_SPEC);
}

/// `{ a, b as c }`: at least one name, each after a `,`. The import's `from` ends one that isn't
/// closed: its `{` is the one error, and its names are the import's all the same. Returns whether
/// it did.
pub(super) fn parse_import_list(p: &mut Parser<'_>) -> bool {
    let left_open = p.nested(Nest::Map, |p| {
        let list = p.start();
        let brace = p.current_range();
        p.bump(); // `{`
        if p.at(SyntaxKind::R_BRACE) {
            p.error_expected_here(Missing::Name);
        }
        parse_import_specs(p);
        let left_open = at_from_and_path(p);
        if left_open {
            let open = p.quote(brace);
            p.report_unclosed(S021::Bracket { open, close: "}" }, brace);
            p.fix_last_error_by_adding("}");
        } else {
            p.expect_close();
        }
        list.complete(p, SyntaxKind::IMPORT_LIST);
        left_open
    });
    left_open.unwrap_or(false)
}

/// The names of a list, up to its `}`.
fn parse_import_specs(p: &mut Parser<'_>) {
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) && !at_from_and_path(p) {
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
            continue;
        }
        let from = p.checkpoint();
        p.note_item_start();
        parse_import_spec(p);
        if p.eat(SyntaxKind::COMMA) {
            continue;
        }
        // With only the `,` missing, the next name is read as one.
        if !at_import_spec(p) {
            break;
        }
        if !p.found_mistake_since(from) {
            p.error_expected_here(Missing::Comma);
        }
    }
}

/// Whether a list with no `{` stands at the cursor: names, then `} from "./a"`.
fn at_list_with_no_brace(p: &mut Parser<'_>) -> bool {
    let mut n = 0;
    while matches!(p.nth(n), SyntaxKind::NAME | SyntaxKind::COMMA) {
        n += 1;
    }
    n > 0
        && p.nth(n) == SyntaxKind::R_BRACE
        && p.nth_is_contextual_kw(n + 1, "from")
        && at_string(p, n + 2)
}

/// `a, b } from "./a"`: its one error is the `{`, and its names are the import's.
fn parse_list_with_no_brace(p: &mut Parser<'_>) {
    p.error_missing_expected(Missing::Sign("{"));
    let list = p.start();
    parse_import_specs(p);
    p.eat(SyntaxKind::R_BRACE);
    list.complete(p, SyntaxKind::IMPORT_LIST);
}

/// Whether an imported name can start at the cursor.
fn at_import_spec(p: &mut Parser<'_>) -> bool {
    (p.at(SyntaxKind::NAME) && !at_from_and_path(p)) || at_string(p, 0)
}

/// One name of an import list: a name or a string, then `as` and a name. A keyword where the
/// imported name goes is the name its writer meant, as in a declaration: one error at it. Inside
/// the list's braces that holds on a line of its own too, since every entry starts one.
fn parse_import_spec(p: &mut Parser<'_>) {
    let m = p.start();
    refuse_type_before_name(p);
    let is_string = at_string(p, 0);
    if is_string {
        expr::parse_string_without_values(p, &S160::ExportedName {}.into());
    } else if p.at(SyntaxKind::NAME) {
        parse_name_def(p);
    } else if p.current().is_reserved_keyword() {
        bump_keyword_as_name(p);
    } else {
        // What names nothing, like JavaScript's `...a`, is one error up to the end of the entry.
        p.error_expected_here(Missing::Name);
        p.skip_construct();
        p.skip_rest_of_field_item();
        m.complete_unless_empty(p, SyntaxKind::ERROR);
        return;
    }

    // A string names what Laros can't spell, so the import gives it a name.
    if is_string || p.at_contextual_kw("as") {
        parse_import_alias(p, Imported::OneThing);
    }
    m.complete(p, SyntaxKind::IMPORT_SPEC);
}

/// What an import gives a name to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Imported {
    /// The `*`, all that a file exports.
    Everything,
    OneThing,
}

/// `as name`: the name an import binds, an `IMPORT_ALIAS` of its own so the imported name and the
/// bound one never depend on their order among the specifier's names. A name with no `as` before
/// it is still that name.
fn parse_import_alias(p: &mut Parser<'_>, of: Imported) {
    let alias = p.start();
    let has_as = p.eat_contextual_kw("as");
    let has_no_name = at_from_and_path(p) || dispatch::at_declaration_for_name(p);
    let ends_there = has_no_name || at_string(p, 0) || stmt::ends_line(p, 0);
    if of == Imported::Everything && ends_there {
        p.error_missing_here(S020::NameForEverything {});
    } else if !has_as {
        p.error_expected_here(Missing::Word("as"));
    } else if has_no_name {
        p.error_expected_here(Missing::Name);
    }
    if has_as && has_no_name {
        alias.complete(p, SyntaxKind::IMPORT_ALIAS);
        return;
    }
    if !has_as && (has_no_name || !p.at(SyntaxKind::NAME)) {
        alias.abandon(p);
        return;
    }
    if at_string(p, 0) {
        // `a as "b"`: a string names what's exported, never what the import binds.
        if skip_string_left_open(p) {
            alias.complete(p, SyntaxKind::IMPORT_ALIAS);
            return;
        }
        let from = p.checkpoint();
        let err = p.start();
        expr::parse_string_expr(p);
        err.complete(p, SyntaxKind::ERROR);
        if let Some(string) = p.span_since(from) {
            p.error_leftover(string);
        }
    } else {
        parse_name_def(p);
    }
    alias.complete(p, SyntaxKind::IMPORT_ALIAS);
}

/// Takes `word` when it touches the string after it, as in `from"./a"`, with an error: the lexer
/// reads the two as a tagged string (Language specification → Lexical structure → Tagged
/// strings). Returns whether it stood there.
pub(super) fn take_word_touching_string(p: &mut Parser<'_>, word: &str) -> bool {
    if !p.at(SyntaxKind::TAGGED_STRING_NAME) || p.current_text() != word {
        return false;
    }
    let range = p.current_range();
    let at = p.checkpoint();
    p.bump_remap(Some(SyntaxKind::NAME));
    if at_string(p, 0) {
        expr::parse_string_expr(p);
    }
    let whole = p.span_since(at).unwrap_or(range);
    let message = S020::WithAdvice {
        expected: token(word),
        found: quoted(p.quote(whole)),
        fix: NoteId::SpaceBeforeString.with([p.quote(range)]),
    };
    p.error_at(message, whole);
    true
}
