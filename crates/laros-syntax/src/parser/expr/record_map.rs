//! List literals, brace/map literals, and record literals.

use laros_diagnostics::{
    NoteId,
    messages::{S090, S095},
};

use crate::SyntaxKind;
use crate::parser::expr::called_class::parse_class_of_object;
use crate::parser::expr::misplaced_assign::{Named, parse_named_value};
use crate::parser::expr::new_map::parse_indexed_entry;
use crate::parser::expr::pratt::parse_rest_of_expr;
use crate::parser::expr::shorthand::{Shorthand, at_name_alone};
use crate::parser::expr::{
    at_assign_op, at_expr_start, brace_scan, is_primary_start, parse_arg_list, parse_expr,
    parse_value_or_target,
};
use crate::parser::foreign::at_colon_eq;
use crate::parser::lines::LineItems;
use crate::parser::stmt::StmtList;
use crate::parser::{
    Checkpoint, CompletedMarker, ListItemEnd, Marker, Nest, Parser, decls, note, stmt, token,
};

pub(super) fn parse_list_expr(p: &mut Parser<'_>) -> CompletedMarker {
    p.nested_node(Nest::Bracket, |p| {
        let m = p.start();
        p.bump(); // `[`
        parse_list_items(p, SyntaxKind::R_BRACKET, |p| parse_expr(p).is_some());
        m.complete(p, SyntaxKind::LIST_EXPR)
    })
}

/// The items of a list, from after its opening bracket through its `close`. `read` reads one, and
/// says whether there was one.
pub(super) fn parse_list_items(
    p: &mut Parser<'_>,
    close: SyntaxKind,
    mut read: impl FnMut(&mut Parser<'_>) -> bool,
) {
    let mut end = ListItemEnd::End;
    while !p.at(close) && !p.at(SyntaxKind::EOF) {
        if p.take_closing_tags_for_item() {
            continue;
        }
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas(NoteId::AListItem);
            continue;
        }
        let item = p.checkpoint();
        if !read(p) {
            if p.at_enclosing_close_bracket() || at_header_body(p) {
                break;
            }
            p.error_bump_expected(note(NoteId::AListItem));
            continue;
        }
        end = p.finish_list_item(item, close);
        if end != ListItemEnd::Next {
            break;
        }
    }
    p.close_list(end);
}

/// Whether the braces at the cursor hold no entry: `{}`, or `{ ... }`, whose entries are left
/// out, so nothing tells a map from named fields there either.
fn at_empty_braces(p: &mut Parser<'_>) -> bool {
    let left_out = p.nth(1) == SyntaxKind::PLACEHOLDER;
    let close = if left_out { 2 } else { 1 };
    p.nth(close) == SyntaxKind::R_BRACE
}

/// Whether the braces at the cursor show at their first tokens that they hold entries: a field by
/// its name, `name:`, or what JavaScript spreads into an object, or an entry left out and a `,`
/// after it. A `name :=` is an assignment, as `name =` is.
fn at_entries(p: &mut Parser<'_>) -> bool {
    p.spread_at(1)
        || match (p.nth(1), p.nth(2)) {
            (SyntaxKind::NAME, SyntaxKind::COLON) => !at_colon_eq(p, 2),
            (SyntaxKind::PLACEHOLDER, SyntaxKind::COMMA) => true,
            _ => false,
        }
}

/// Whether the `{` at lookahead token `n`, on the line below a type, holds a record literal's
/// fields. It does in brackets, where no line break ends anything, but in a header's, under a `(`
/// left open, it may be the body; and before an `else`, where the statement can't end yet (Language
/// specification → Lexical structure → Statements and line breaks). There, what it holds tells: a
/// field's name and a `:`, or nothing, with what ends a value or goes on with it after the `}`.
pub(super) fn fields_go_on_below(p: &mut Parser<'_>, n: usize) -> bool {
    let before_else = p.in_value_before_else();
    if !before_else && !p.in_header_brackets() {
        return p.in_list_or_parens();
    }
    match p.nth(n + 1) {
        SyntaxKind::NAME => p.nth(n + 2) == SyntaxKind::COLON,
        SyntaxKind::R_BRACE => match p.nth(n + 2) {
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::COMMA | SyntaxKind::SEMI => {
                true
            }
            SyntaxKind::KW_ELSE => before_else,
            _ => p.continues_value_at(n + 2),
        },
        _ => false,
    }
}

/// Whether the `{` at the cursor is a header's body, so no value starts there: its parentheses
/// are missing, or one or more of its `)` are, as in `if (f( { save() }` (Compiler → 10. The front
/// end → The parser → Recovery, rule 1).
pub(super) fn at_header_body(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::L_BRACE)
        && (p.in_bare_header()
            || (p.in_header_brackets()
                && !at_empty_braces(p)
                && !at_entries(p)
                && !brace_scan::hold_entries(p)))
}

/// Parses `{}` (`EMPTY_BRACES_EXPR`), `{ name: v }` (`BRACES_EXPR`), or `{ k: v }`
/// (`MAP_EXPR`).
pub(super) fn parse_brace_expr(p: &mut Parser<'_>) -> CompletedMarker {
    p.nested_node(Nest::Map, |p| {
        let m = p.start();
        if at_empty_braces(p) {
            p.bump(); // `{`
            if p.refused_placeholder_at(0) {
                p.refuse_spread(NoteId::SpreadInBraces, None);
            } else {
                p.eat_placeholder_item();
            }
            p.bump(); // `}`
            return m.complete(p, SyntaxKind::EMPTY_BRACES_EXPR);
        }
        p.bump(); // `{`
        parse_entries(p, m, None)
    })
}

/// The entries of `braces`, from after their `{` through their `}`. `first_key` is the first
/// entry when its key is read already, with where it began.
///
/// Braces whose every key is a name hold fields: `{ id: 1, name: "a" }`, an npm package's object or
/// a form's start. **One key of any other form makes them a map**, wherever it stands, and a name
/// among its keys is a value like any other: `{ "a": 1, key: val }`. A package's object may be
/// written so too, when a field's name is a reserved word: `{ mode: 1, "function": tool }`
/// (Language specification → Expressions → Literals). The type expected tells what the keys are.
///
/// JavaScript's [names alone](Shorthand) are fields too.
fn parse_entries(
    p: &mut Parser<'_>,
    braces: Marker,
    first_key: Option<(Checkpoint, Marker)>,
) -> CompletedMarker {
    let mut fields = Vec::new();
    let mut names = Shorthand::new(false);
    let mut is_map = first_key.is_some();
    let mut end = ListItemEnd::Next;
    if let Some((item, entry)) = first_key {
        parse_entry_value(p, entry, None);
        names.add(p, item);
        end = end_of_entry(p, &names, item);
    }
    while end == ListItemEnd::Next && !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas(NoteId::AMapEntry);
            continue;
        }
        let item = p.checkpoint();
        p.note_item_start();
        if p.eat_placeholder_item() {
            // Stands for entries that are left out.
        } else if at_name_alone(p) {
            let field = names.read_name(p);
            fields.extend(field.map(|(node, name)| Field {
                node,
                name: Some(name),
            }));
        } else {
            if p.spread_at(0) || (p.refused_placeholder_at(0) && p.nth(1) != SyntaxKind::COLON) {
                p.refuse_spread(NoteId::SpreadInBraces, None);
            } else if at_keyword_as_field(p)
                || (!is_map && (at_named_field(p) || (!fields.is_empty() && !at_map_key(p))))
            {
                fields.extend(parse_record_field(p, Named::FieldInBraces));
            } else {
                parse_map_entry(p);
                is_map = true;
            }
            names.add(p, item);
        }
        end = end_of_entry(p, &names, item);
    }
    p.close_list(end);
    names.report(p, is_map);
    let kind = if is_map {
        for Field { node, name } in fields {
            node.restate(p, SyntaxKind::MAP_ENTRY);
            if let Some(name) = name {
                name.restate(p, SyntaxKind::PATH_EXPR);
            }
        }
        SyntaxKind::MAP_EXPR
    } else {
        SyntaxKind::BRACES_EXPR
    };
    braces.complete(p, kind)
}

/// Reads what ends the entry that began at `item`: its `,`, or what stands [in place of one between
/// names alone](Shorthand::take_separator).
fn end_of_entry(p: &mut Parser<'_>, names: &Shorthand, item: Checkpoint) -> ListItemEnd {
    if names.take_separator(p, item) {
        ListItemEnd::Next
    } else {
        p.finish_list_item(item, SyntaxKind::R_BRACE)
    }
}

/// Whether `name:` stands at the cursor, or a name with a `=` where its `:` goes. One that's a
/// [keyword](at_keyword_as_field) is a name too, that can't be one.
fn at_named_field(p: &mut Parser<'_>) -> bool {
    (p.at(SyntaxKind::NAME) && (p.nth(1) == SyntaxKind::COLON || at_assign_op(p, 1)))
        || at_keyword_as_field(p)
}

/// Whether a keyword that's no value alone stands at the cursor with a `:` after it, as in
/// `{ for: "a" }`: the name that was meant for a field.
fn at_keyword_as_field(p: &mut Parser<'_>) -> bool {
    let keyword = p.current();
    let is_value = is_primary_start(keyword)
        && !matches!(
            keyword,
            SyntaxKind::KW_IF
                | SyntaxKind::KW_MATCH
                | SyntaxKind::KW_STRING
                | SyntaxKind::KW_NUMBER
                | SyntaxKind::KW_BOOLEAN
                | SyntaxKind::KW_FUNCTION
        );
    keyword.is_reserved_keyword()
        && !is_value
        && p.nth(1) == SyntaxKind::COLON
        && !at_colon_eq(p, 1)
}

/// Whether what stands after a field by its name is a map's key: a value, but no name alone, which
/// is a field whose value is missing, as in JavaScript's `{ a: 1, b }`.
fn at_map_key(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return at_expr_start(p);
    }
    let record = p.scan_type_lookahead(0);
    p.continues_value_at(1) || record.is_some_and(|end| p.nth(end) == SyntaxKind::L_BRACE)
}

/// A field by its name, with its name, where that can be one.
struct Field {
    node: CompletedMarker,
    name: Option<CompletedMarker>,
}

/// `name: value`, one field of a record literal or of named braces, as `named` says: `None` when
/// nothing of it stands there.
fn parse_record_field(p: &mut Parser<'_>, named: Named) -> Option<Field> {
    let m = p.start();
    let name = if at_keyword_as_field(p) {
        let keyword = p.current_range();
        let keyword = p.quote(keyword);
        p.error_bump(S095 { name: keyword });
        None
    } else {
        p.node_of(decls::parse_name_ref)
    };
    parse_named_value(p, name, named);
    let node = m.complete_unless_empty(p, SyntaxKind::RECORD_FIELD)?;
    Some(Field { node, name })
}

/// `key: value`, one entry of a map literal.
pub(super) fn parse_map_entry(p: &mut Parser<'_>) {
    if parse_indexed_entry(p) {
        return;
    }
    let m = p.start();
    let before = p.checkpoint();
    let key = p.ctx().map_key(p.nest.len());
    let key = p.with_ctx(key, parse_value_or_target);
    if key.is_none() {
        // No key: the entry is broken, and its rest is one error node, so `value` is never
        // read as the key.
        m.abandon(p);
        if !p.report_stray_close() {
            // The entry starts here, so nothing is missing behind what stands before it.
            p.error_here(S090 {});
        }
        return;
    }
    if p.found_mistake_since(before) && !p.at(SyntaxKind::COLON) && !at_assign_op(p, 0) {
        // What the key has wrong may have taken the `:` too.
        m.complete(p, SyntaxKind::MAP_ENTRY);
        return;
    }
    parse_entry_value(p, m, key);
}

/// `: value`, after the `key` of the map's `entry`.
fn parse_entry_value(p: &mut Parser<'_>, entry: Marker, key: Option<CompletedMarker>) {
    parse_named_value(p, key, Named::MapEntry);
    entry.complete(p, SyntaxKind::MAP_ENTRY);
}

/// The `{` where either a value or a block may follow: directly after `=>` (a lambda's or an
/// arm's), after an `if` value's condition and after its `else` (Language specification →
/// Expressions). Braces that hold a form's fields by name are those fields; empty braces are a
/// map where a `Map` is expected and an empty block anywhere else, which the types decide; any
/// other braces are a block, unless its first item is a value with a `:` after it, a map's first
/// key (Compiler → 10. The front end → The parser → Where the grammar alone can't choose). Braces
/// that are a value may have more of one after them, as in `() => { "a": 1 }.size`.
///
/// **The first item is read before the braces are known to be a map**, as a block's first
/// statement, since a key may be any value: `Color.Red`, `UserId("u_1")`, `-1`. Only an `if` reads
/// differently as a statement, so one that is a key is told ahead. In a block that produces markup,
/// a word may start a line of text, so there any key is.
///
/// A block's statements are those of a `list`.
pub(super) fn parse_value_or_block(p: &mut Parser<'_>, list: StmtList) -> CompletedMarker {
    let braces = parse_braces(p, list);
    match braces.kind(p) {
        SyntaxKind::MAP_EXPR | SyntaxKind::BRACES_EXPR => parse_rest_of_expr(p, braces),
        _ => braces,
    }
}

/// The braces that [`parse_value_or_block`] starts with.
fn parse_braces(p: &mut Parser<'_>, list: StmtList) -> CompletedMarker {
    if p.nth(1) == SyntaxKind::R_BRACE || at_entries(p) || brace_scan::start_with_if_as_key(p) {
        return parse_brace_expr(p);
    }
    if list == StmtList::UiBody
        && !brace_scan::start_with_key(p)
        && let Some(block) = p.node_of(stmt::parse_ui_body)
    {
        return block;
    }
    p.nested_node(Nest::Block, |p| {
        let braces = p.start();
        let open = p.current_range();
        p.bump(); // `{`
        p.last_token_can_end_stmt = false;

        let mut lines = LineItems::default();
        let returns = stmt::ReturnsAbove::in_list(p, StmtList::Code);
        if stmt::at_stmt_start(p) {
            let before = p.checkpoint();
            let item = lines.start(p);
            let key = p.ctx().map_key(p.nest.len());
            let first = p.with_ctx(key, |p| p.node_of(|p| returns.read_stmt(p)));
            if p.at(SyntaxKind::COLON)
                && let Some(key) = first.filter(|node| node.kind(p) == SyntaxKind::EXPR_STMT)
            {
                p.block_is_map();
                let entry = key.reopen(p);
                return parse_entries(p, braces, Some((before, entry)));
            }
            lines.finish(p, item, NoteId::AnotherStatement);
        }
        stmt::parse_stmts_after(p, SyntaxKind::R_BRACE, StmtList::Code, lines, returns);
        stmt::close_block(p, open);
        braces.complete(p, SyntaxKind::BLOCK)
    })
}

/// `Type { name: value, … }`: fields are `Fields(FieldInit)`, each ended by `,`, `;` or a
/// line break (Language specification → How to read this specification → Grammar notation; Language
/// specification → Expressions → Grammar). `named` says whether a `new` stands before it.
///
/// Behind a name with a lowercase first letter, as no record has one, the braces may be the function that
/// Kotlin and Swift write behind a call: `list.forEach { n = 1 }`.
pub(super) fn parse_record_expr(p: &mut Parser<'_>, mut named: Named) -> CompletedMarker {
    let m = p.start();
    let before = p.checkpoint();
    if named == Named::FieldOfNew {
        parse_class_of_object(p);
    } else {
        decls::parse_type(p);
    }
    if named == Named::Field
        && let Some(ty) = p.span_since(before)
        && is_named_as_a_function(&p.text()[ty])
    {
        named = Named::FieldInBraces;
    }
    // The `( )` of C#'s `new Todo() { … }`, which the error of its `new` leaves out.
    if p.at(SyntaxKind::L_PAREN) {
        let before = p.checkpoint();
        let call = p.start();
        parse_arg_list(p);
        call.complete(p, SyntaxKind::ERROR);
        p.leave_out_of_advice(before);
    }
    parse_record_fields(p, m, named)
}

/// Whether `ty`, what stands before a record's braces, is named as a function is: `list.forEach`.
fn is_named_as_a_function(ty: &str) -> bool {
    let name = ty.split_once('<').map_or(ty, |(name, _)| name);
    let last = name.rsplit('.').next().unwrap_or(name);
    last.trim_start().starts_with(char::is_lowercase)
}

/// The braces of `record`, a record literal whose type was read, with its fields.
pub(super) fn parse_record_fields(
    p: &mut Parser<'_>,
    record: Marker,
    named: Named,
) -> CompletedMarker {
    if !p.at(SyntaxKind::L_BRACE) {
        p.error_expected(token("{"));
        return record.complete(p, SyntaxKind::RECORD_EXPR);
    }
    let mut names = Shorthand::new(true);
    let _ = p.nested(Nest::Fields, |p| {
        p.bump(); // `{`
        p.field_list(NoteId::AField, |p, field| {
            if at_name_alone(p) {
                names.read_name(p);
                return;
            }
            if p.spread_at(0) {
                p.refuse_spread(NoteId::SpreadInBraces, None);
            } else {
                parse_record_field(p, named);
            }
            names.add(p, field);
        });
    });
    names.report(p, false);
    record.complete(p, SyntaxKind::RECORD_EXPR)
}

/// Whether a record literal starts at the cursor: `TypeName { … }`, `Box<number> { … }` or
/// `pkg.User { … }`. That's any valid type with a `{` after it on its line, or on the next one where
/// that [goes on with it](fields_go_on_below).
pub(super) fn at_record_expr(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && p.scan_type_lookahead(0).is_some_and(|after_ty| {
            p.nth(after_ty) == SyntaxKind::L_BRACE
                && (!p.nth_break_before(after_ty) || fields_go_on_below(p, after_ty))
        })
        && !p.in_bare_header()
}
