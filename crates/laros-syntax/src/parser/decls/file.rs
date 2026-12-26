//! A file's top level: its imports, then its declarations and setup statements (Language
//! specification → Modules → Imports; Language specification → Declarations → The order of parts).

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S115, S117},
};

use crate::SyntaxKind;
use crate::parser::decls::constants::parse_misnamed;
use crate::parser::decls::foreign_words::{refuse_default, refuse_export_list, skip_name_alone};
use crate::parser::decls::imports::parse_import_decl;
use crate::parser::decls::lists::Lines;
use crate::parser::decls::no_item::{refuse_part_of_a_body, skip_statement, what_stands_here};
use crate::parser::decls::one_block::OneBlock;
use crate::parser::decls::react::{self, DefaultExport};
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::words_before::refuse_words_before_item;
use crate::parser::decls::{dispatch, interface, parse_attribute, parse_attributes, setup};
use crate::parser::lines::first_line_of;
use crate::parser::stmt::{KeywordPlace, ValueSite, read_misspelled_keyword};
use crate::parser::{Checkpoint, Marker, Parser, expected_found, note, quoted, stmt};

/// Parses a complete Laros file (`SOURCE_FILE`): imports, then declarations and setup
/// statements, one per line or with a `;` between two on one line.
pub(crate) fn parse_source_file(p: &mut Parser<'_>) {
    let m = p.start();

    let mut lines = Lines::of(NoteId::ADeclaration);
    let mut order = ImportOrder::Imports;
    let mut one_block = OneBlock::of_file(p);
    let exported = DefaultExport::default();
    // Whether the item before the cursor ends in a value, which a `-` below it may subtract from.
    let mut after_value = false;
    while !p.at(SyntaxKind::EOF) {
        if lines.between_items(p, NoteId::AnotherDeclaration) {
            continue;
        }
        // A `)` or `]` here closes nothing, and that is its one error (Language specification → How
        // to read this specification → Grammar notation): like a `;`, it ends the line's item, as
        // in a body.
        if p.at_stray_close().is_some() {
            let err = p.start();
            p.report_stray_close();
            p.bump();
            err.complete(p, SyntaxKind::ERROR);
            lines.skipped();
            continue;
        }
        if after_value && stmt::refuse_minus_below(p, Parser::skip_rest_of_line) {
            lines.skipped();
            continue;
        }
        if let Some(block) = &mut one_block
            && block.skip_what_stands_outside(p)
        {
            lines.skipped();
            continue;
        }
        let item = lines.start(p);
        read_misspelled_keyword(p, KeywordPlace::Declaration);
        let another = if p.at(SyntaxKind::KW_IMPORT) {
            order.import(p);
            parse_import_decl(p);
            after_value = false;
            NoteId::AnotherImport
        } else {
            let kind = parse_file_item(p, &exported);
            order.item(kind);
            after_value = matches!(kind, SyntaxKind::VALUE_DECL | SyntaxKind::SETUP_STMT);
            if kind == SyntaxKind::SETUP_STMT {
                NoteId::AnotherStatement
            } else {
                NoteId::AnotherDeclaration
            }
        };
        lines.finish(p, item, another);
    }

    if let Some(block) = one_block {
        block.finish(p);
    }
    p.consume_eof_trivia();
    m.complete(p, SyntaxKind::SOURCE_FILE);
}

/// Where a file is in its order: imports come first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportOrder {
    /// Only imports so far.
    Imports,
    /// Below a declaration or a setup statement.
    Items,
    /// Among imports below one, which are out of place together: the first of them has the error.
    LateImports,
}

impl ImportOrder {
    /// Reports the import at the cursor when it's out of place.
    fn import(&mut self, p: &mut Parser<'_>) {
        if *self == Self::Items {
            p.error_here(S117 {});
            *self = Self::LateImports;
        }
    }

    /// Records an item of `kind`. One that's no declaration says nothing of the order.
    fn item(&mut self, kind: SyntaxKind) {
        if kind != SyntaxKind::ERROR {
            *self = Self::Items;
        }
    }
}

/// Parses either a top-level declaration (with optional attributes + `export`/`expose`)
/// or a top-level setup statement (`pkg.setting = value` / `pkg.init(...)`), and returns its
/// kind. `exported` is what the file's `export default` names.
fn parse_file_item<'a>(p: &mut Parser<'a>, exported: &DefaultExport<'a>) -> SyntaxKind {
    let from = p.checkpoint();
    let m = p.start();

    parse_attributes(p);
    read_misspelled_keyword(p, KeywordPlace::Declaration);
    if let Some(component) = react::component_at(p, exported) {
        let kind = react::parse_component(p, component);
        m.complete(p, kind);
        return kind;
    }
    refuse_words_before_item(p);
    if let Some(class) = react::class_at(p, Some(exported)) {
        react::parse_class(p, &class);
        m.complete(p, SyntaxKind::ERROR);
        return SyntaxKind::ERROR;
    }
    if stmt::parse_type_exported_by_default(p) {
        m.complete(p, SyntaxKind::ERROR);
        return SyntaxKind::ERROR;
    }
    if let Some(kind) = interface::parse_exported_by_default(p) {
        return complete_declaration(p, m, kind, from);
    }
    let mut default = false;
    if matches!(p.current(), SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE) {
        let word = p.current_range();
        let exports = p.at(SyntaxKind::KW_EXPORT);
        p.bump();
        if exports && refuse_export_list(p, word) {
            skip_rest_of_item(p);
            m.complete(p, SyntaxKind::ERROR);
            return SyntaxKind::ERROR;
        }
        default = exports && refuse_default(p, word);
        if default && skip_name_alone(p) {
            m.complete(p, SyntaxKind::ERROR);
            return SyntaxKind::ERROR;
        }
        refuse_more_of_prefix(p, word);
        read_misspelled_keyword(p, KeywordPlace::Declaration);
    }
    refuse_words_before_item(p);
    let prefix = p.span_since(from);

    if let Some(kind) = dispatch::parse_declaration_after_prefix(p) {
        return complete_declaration(p, m, kind, from);
    }

    // One of another language, like `let x = 3`, `enum Color { … }` or `x: number = 3`.
    if let Some(kind) = stmt::parse_foreign_declaration(p, ValueSite::File) {
        m.complete(p, kind);
        return kind;
    }

    // What only a body holds, like `mut number count = 0`.
    let m = match refuse_part_of_a_body(p, m, p.found_mistake_since(from)) {
        Ok(kind) => return kind,
        Err(m) => m,
    };
    // A top-level constant: `Type name = value`, a `VALUE_DECL` as in a body. A type's name
    // followed by `<` opens type arguments here, as at a statement's start: a setup
    // statement's target has none (Language specification → Markup → Modes → Where a tag can
    // start; Language specification → Modules → Imports).
    if p.is_type_then_value_ident() {
        let kind = stmt::parse_value_decl_inner(p, ValueSite::File);
        m.complete(p, kind);
        return kind;
    }
    let m = match parse_misnamed(p, m, ValueSite::File) {
        Ok(kind) => return kind,
        Err(m) => m,
    };
    if stmt::is_upper_type_args_stmt_start(p) {
        let kind = stmt::parse_upper_type_args_decl_inner(p, ValueSite::File);
        m.complete(p, kind);
        return kind;
    }

    if default {
        // `export default makeConfig()`, a value alone: its `default` has the one error.
        skip_rest_of_item(p);
        m.complete(p, SyntaxKind::ERROR);
        return SyntaxKind::ERROR;
    }
    if let Some(prefix) = prefix {
        if at_end_of_prefix(p) {
            report_prefix_alone(p, prefix, p.found_mistake_since(from));
            m.complete(p, SyntaxKind::ERROR);
            return SyntaxKind::ERROR;
        }
    } else if p.at(SyntaxKind::NAME) {
        return setup::parse_setup_stmt(p, m);
    }
    skip_unknown_item(p, m, p.found_mistake_since(from));
    SyntaxKind::ERROR
}

/// Completes `m` as the declaration `kind` begun at `from`. A broken one takes what's left of its
/// line.
fn complete_declaration(
    p: &mut Parser<'_>,
    m: Marker,
    kind: SyntaxKind,
    from: Checkpoint,
) -> SyntaxKind {
    m.complete(p, kind);
    if p.found_mistake_since(from) && broke_off(p, from) {
        skip_rest_of_item(p);
    }
    kind
}

/// Whether the broken declaration begun at `from` stopped short of its end, so what follows on its
/// line is more of it: no `}` ends it, and no other item starts there.
fn broke_off(p: &mut Parser<'_>, from: Checkpoint) -> bool {
    let closed = p
        .span_since(from)
        .is_some_and(|range| p.text()[range].ends_with('}'));
    !closed && !p.at(SyntaxKind::NAME) && !dispatch::ends_or_starts_item(p, 0)
}

/// Attributes or another `export` or `expose` after the one at `word`, on its line: one error.
/// The attributes still are the declaration's.
fn refuse_more_of_prefix(p: &mut Parser<'_>, word: TextRange) {
    let from = p.checkpoint();
    let attributes = p.at(SyntaxKind::AT);
    while !p.current_break_before() {
        match p.current() {
            SyntaxKind::AT => parse_attribute(p),
            SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE => {
                let err = p.start();
                p.bump();
                err.complete(p, SyntaxKind::ERROR);
            }
            _ => break,
        }
    }
    let Some(range) = p.span_since(from) else {
        return;
    };
    if p.found_mistake_since(from) {
        return;
    }
    let more = p.quote(range);
    let found = quoted(more.clone());
    let mut message = expected_found(note(NoteId::ADeclaration), found, true);
    if attributes {
        message.fix = NoteId::WriteItBefore.with([more, p.quote(word)]);
    }
    p.error_at(message, range);
}

/// Whether nothing an attribute, `export` or `expose` can stand before follows it: the end of the
/// file, an import, a setup statement, or another item's own start.
fn at_end_of_prefix(p: &mut Parser<'_>) -> bool {
    dispatch::at_top_level_recovery(p)
        || matches!(p.current(), SyntaxKind::EOF | SyntaxKind::SEMI)
        || p.at_stray_close().is_some()
        || (p.at(SyntaxKind::NAME)
            && matches!(
                p.nth(1),
                SyntaxKind::DOT | SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::EQ
            )
            && !p.nth_break_before(1))
}

/// Reports attributes, `export` or `expose` that no declaration follows, unless one of them has an
/// error already.
fn report_prefix_alone(p: &mut Parser<'_>, prefix: TextRange, said: bool) {
    if !said {
        let first_line = first_line_of(p.text(), prefix);
        p.error_at(
            S115 {
                found: p.quote(first_line),
            },
            first_line,
        );
    }
}

/// What no item of a file starts with, as one error node up to a word that starts a declaration,
/// or the next line that can start an item (Recovery, rules 1 and 3). A line indented further is
/// still the item's own, like the body of an `if` whose `{` is missing. The error is about the
/// statement that stands first. A string left open, as after a declaration that ended, has its own
/// error.
fn skip_unknown_item(p: &mut Parser<'_>, m: Marker, said: bool) {
    if !p.at(SyntaxKind::EOF) && !skip_string_left_open(p) {
        let message = what_stands_here(p);
        let start = p.checkpoint();
        let indent = line_indent(p);
        skip_statement(p);
        if !said && let Some(range) = p.span_since(start) {
            p.error_at(message, range);
        }
        while !p.at(SyntaxKind::EOF)
            && !dispatch::at_top_level_recovery(p)
            && !(at_line_of_another_item(p) && line_indent(p) <= indent)
        {
            p.bump_unit();
        }
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// The width of the indentation of the cursor's line.
fn line_indent(p: &mut Parser<'_>) -> usize {
    let here = p.current_range();
    p.line_indent_width(here.start().into())
}

/// Whether the cursor starts a line with a name or a type and a name, or, in an example, with
/// a placeholder: a constant, a setup statement or an item left out can start there, so a
/// broken item before it ends at that line.
fn at_line_of_another_item(p: &mut Parser<'_>) -> bool {
    p.current_break_before()
        && (p.at(SyntaxKind::NAME) || p.is_type_then_value_ident() || p.placeholder_at(0))
}

/// Skips what's left of a broken item's line, which can't start another item, as one error node:
/// the item's error is the one for it (Recovery, rule 3).
pub(super) fn skip_rest_of_item(p: &mut Parser<'_>) {
    let err = p.start();
    while !p.at_line_item_end() && !dispatch::at_top_level_recovery(p) {
        p.skip_construct();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}
