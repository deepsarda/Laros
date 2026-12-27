//! List literals, brace/map literals, and record literals.

use laros_diagnostics::messages::S020;

use crate::SyntaxKind;
use crate::parser::expr::brace_scan::start_with_key;
use crate::parser::expr::misplaced_assign::{Named, parse_named_value};
use crate::parser::expr::pratt::parse_rest_of_expr;
use crate::parser::expr::shorthand::{
    at_name_alone, report_name_in_braces, report_names_in_a_record,
};
use crate::parser::expr::{
    at_assign_op, at_expr_start, is_primary_start, parse_expr, parse_value_or_target,
};
use crate::parser::foreign::at_colon_eq;
use crate::parser::lines::LineItems;
use crate::parser::stmt::StmtList;
use crate::parser::{
    Checkpoint, CompletedMarker, ListItemEnd, Marker, Missing, Nest, Parser, decls, stmt,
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
        if p.take_closing_tags() {
            continue;
        }
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
            continue;
        }
        let item = p.checkpoint();
        if !read(p) {
            if p.at_enclosing_close_bracket() || at_header_body(p) {
                break;
            }
            p.bump_leftover();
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

/// Whether the `{` at lookahead token `n`, on the line below the type at the cursor, holds a record
/// literal's fields. In brackets no line break ends anything, so it does. Elsewhere a type's name alone is
/// no complete value where a field's name and a `:` follow, or a `}` (Language specification → Lexical
/// structure → Statements and line breaks). Under a header's `(` left open, a `{ }` may be the body: what
/// ends a value or goes on with it tells.
fn fields_go_on_below(p: &mut Parser<'_>, n: usize) -> bool {
    let in_header = p.in_header_brackets();
    if p.in_list_or_parens() && !in_header {
        return true;
    }
    match (p.nth(n + 1), p.nth(n + 2)) {
        (SyntaxKind::NAME, SyntaxKind::COLON) => true,
        // C#'s `Id = 1` has its error as a field. A body may start so.
        (SyntaxKind::NAME, SyntaxKind::EQ) | (SyntaxKind::R_BRACE, _) if !in_header => true,
        (
            SyntaxKind::R_BRACE,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::COMMA | SyntaxKind::SEMI,
        ) => true,
        (SyntaxKind::R_BRACE, SyntaxKind::KW_ELSE) => p.in_value_before_else(),
        (SyntaxKind::R_BRACE, _) => p.continues_value_at(n + 2),
        _ => false,
    }
}

/// Whether the `{` at the cursor is the body of a header whose parentheses are missing, so no value
/// starts there.
pub(super) fn at_header_body(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::L_BRACE) && p.in_bare_header()
}

/// Parses `{}` (`EMPTY_BRACES_EXPR`), `{ name: v }` (`BRACES_EXPR`), or `{ k: v }`
/// (`MAP_EXPR`).
pub(super) fn parse_brace_expr(p: &mut Parser<'_>) -> CompletedMarker {
    p.nested_node(Nest::Map, |p| {
        let m = p.start();
        if at_empty_braces(p) {
            p.bump(); // `{`
            if p.refused_placeholder_at(0) {
                p.refuse_placeholder();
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
/// JavaScript's [names alone](at_name_alone) are fields too.
fn parse_entries(
    p: &mut Parser<'_>,
    braces: Marker,
    first_key: Option<(Checkpoint, Marker)>,
) -> CompletedMarker {
    let mut fields = Vec::new();
    let mut is_map = first_key.is_some();
    let mut end = ListItemEnd::Next;
    if let Some((item, entry)) = first_key {
        parse_entry_value(p, entry);
        end = p.finish_list_item(item, SyntaxKind::R_BRACE);
    }
    while end == ListItemEnd::Next && !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
            continue;
        }
        let item = p.checkpoint();
        if p.eat_placeholder_item() {
            // Stands for entries that are left out.
        } else if at_name_alone(p) {
            let at = p.current_range();
            report_name_in_braces(p, at);
            let field = p.start();
            let name = p.node_of(decls::parse_name_ref);
            let node = field.complete(p, SyntaxKind::RECORD_FIELD);
            fields.push(Field { node, name });
        } else if p.spread_at(0) || (p.refused_placeholder_at(0) && p.nth(1) != SyntaxKind::COLON) {
            p.refuse_placeholder();
        } else if at_keyword_as_field(p)
            || (!is_map && (at_named_field(p) || (!fields.is_empty() && !at_map_key(p))))
        {
            fields.extend(parse_record_field(p, Named::FieldInBraces));
        } else {
            parse_map_entry(p);
            is_map = true;
        }
        end = p.finish_list_item(item, SyntaxKind::R_BRACE);
    }
    p.close_list(end);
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
        && !keyword.is_builtin_type()
        && !matches!(
            keyword,
            SyntaxKind::KW_IF
                | SyntaxKind::KW_MATCH
                | SyntaxKind::KW_SWITCH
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

/// `name: value`, one field of a record literal or of named braces: `None` when nothing of it stands
/// there.
fn parse_record_field(p: &mut Parser<'_>, named: Named) -> Option<Field> {
    let m = p.start();
    let name = if at_keyword_as_field(p) {
        if matches!(named, Named::FieldInBraces) {
            // A map's key is any text, and so is the name of a package's field.
            let keyword = p.current_range();
            let right = format!("\"{}\"", &p.text()[keyword]);
            let wrong = p.quote(keyword);
            p.error_with_fix(
                S020::Instead {
                    right: right.as_str(),
                    wrong,
                },
                keyword,
                right.as_str(),
            );
            p.bump_as_error();
        } else {
            decls::bump_keyword_as_name(p);
        }
        None
    } else {
        p.node_of(decls::parse_name_ref)
    };
    parse_named_value(p, named);
    let node = m.complete_unless_empty(p, SyntaxKind::RECORD_FIELD)?;
    Some(Field { node, name })
}

/// `key: value`, one entry of a map literal.
pub(super) fn parse_map_entry(p: &mut Parser<'_>) {
    let m = p.start();
    let before = p.checkpoint();
    let key = p.ctx().map_key(p.nest.len());
    let key = p.with_ctx(key, parse_value_or_target);
    if key.is_none() {
        // No key: the entry is broken, and its rest is one error node, so `value` is never
        // read as the key.
        m.abandon(p);
        // The entry starts here, so nothing is missing behind what stands before it.
        if p.at(SyntaxKind::COLON) {
            p.error_here(S020::NameInFrontOfAColon {});
        } else {
            p.error_leftover_here();
        }
        return;
    }
    if p.found_mistake_since(before) && !p.at(SyntaxKind::COLON) && !at_assign_op(p, 0) {
        // What the key has wrong may have taken the `:` too.
        m.complete(p, SyntaxKind::MAP_ENTRY);
        return;
    }
    parse_entry_value(p, m);
}

/// `: value`, after the key of the map's `entry`.
fn parse_entry_value(p: &mut Parser<'_>, entry: Marker) {
    parse_named_value(p, Named::MapEntry);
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
/// differently as a statement, so one that is a key has parentheses. In a block that produces markup, a
/// word may start a line of text, so there a key is told ahead.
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
    if p.nth(1) == SyntaxKind::R_BRACE || at_entries(p) {
        return parse_brace_expr(p);
    }
    let open = p.current_token_start();
    if list == StmtList::UiBody
        && !start_with_key(p, open)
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
            lines.finish(p, item);
        }
        stmt::parse_stmts_after(p, SyntaxKind::R_BRACE, StmtList::Code, lines, returns);
        stmt::close_block(p, open);
        braces.complete(p, SyntaxKind::BLOCK)
    })
}

/// `Type { name: value, … }`: fields are `Fields(FieldInit)`, each ended by `,`, `;` or a
/// line break (Language specification → How to read this specification → Grammar notation; Language
/// specification → Expressions → Grammar).
pub(super) fn parse_record_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    decls::parse_type(p);
    parse_record_fields(p, m)
}

/// The braces of `record`, a record literal whose type was read, with its fields.
pub(super) fn parse_record_fields(p: &mut Parser<'_>, record: Marker) -> CompletedMarker {
    if !p.at(SyntaxKind::L_BRACE) {
        p.error_expected(Missing::Sign("{"));
        return record.complete(p, SyntaxKind::RECORD_EXPR);
    }
    let mut names = Vec::new();
    let _ = p.nested(Nest::Fields, |p| {
        p.bump(); // `{`
        decls::parse_fields(p, SyntaxKind::R_BRACE, |p| {
            // Below a complete field, a line that starts with `-` could subtract from its value.
            if stmt::refuse_minus_below(p, Parser::skip_rest_of_field_item) {
                return;
            }
            if at_name_alone(p) {
                names.push(p.current_range());
                let field = p.start();
                decls::parse_name_ref(p);
                field.complete(p, SyntaxKind::RECORD_FIELD);
            } else if p.spread_at(0) {
                p.refuse_placeholder();
            } else {
                parse_record_field(p, Named::Field);
            }
        });
        p.expect_close();
    });
    report_names_in_a_record(p, &names);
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
