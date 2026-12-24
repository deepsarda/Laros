//! `config`: its settings, and the variables of its `env` block (Language specification →
//! Declarations → Other declarations).

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::name_case::{fix_in_env, name_of_value};
use crate::parser::decls::body::Body;
use crate::parser::decls::header::{Header, Lacks};
use crate::parser::decls::lists::{Lines, parse_fields};
use crate::parser::decls::strings::{at_string, skip_string_left_open};
use crate::parser::decls::typed_name::parse_typed_name;
use crate::parser::decls::{parse_attributes, parse_name_def, parse_name_ref};
use crate::parser::foreign::{
    Place, Takes, at_colon_eq, report_colon_eq, report_no_type, report_no_type_with,
};
use crate::parser::{Checkpoint, Nest, Parser, either, expr, note, stmt};

pub(super) fn parse_config_decl(p: &mut Parser<'_>) -> SyntaxKind {
    Header::start(p).body(p, Body::Config, Lacks::Brace);
    SyntaxKind::CONFIG_DECL
}

/// Settings, up to `close`, which it leaves.
pub(crate) fn parse_config_entries(p: &mut Parser<'_>, close: SyntaxKind) {
    parse_fields(p, close, NoteId::AConfigEntry, parse_config_entry);
}

/// One setting, `name: value` or `name { … }`, or the `env` block. A setting's name may be a keyword,
/// like `notFound`. A variable with no `env { … }` around it is read as one, in a block with no `env`:
/// the check of the settings says where it belongs.
fn parse_config_entry(p: &mut Parser<'_>) {
    let is_env = p.at_contextual_kw("env");
    if is_env && p.nth(1) != SyntaxKind::COLON {
        let env = p.start();
        Header::start(p).body(p, Body::Env, Lacks::Brace);
        env.complete(p, SyntaxKind::ENV_BLOCK);
        return;
    }
    if at_stray_variable(p) {
        let from = p.checkpoint();
        let block = p.start();
        parse_env_var(p, from);
        block.complete_unless_empty(p, SyntaxKind::ENV_BLOCK);
        return;
    }

    let entry = p.start();
    let key = p.start();
    if at_string(p, 0) {
        expr::parse_string_expr(p);
    } else if p.at(SyntaxKind::NAME) {
        parse_name_ref(p);
    } else if p.current().is_reserved_keyword()
        && matches!(
            p.nth(1),
            SyntaxKind::COLON | SyntaxKind::EQ | SyntaxKind::L_BRACE
        )
    {
        let name = p.start();
        p.bump_remap(Some(SyntaxKind::NAME));
        name.complete(p, SyntaxKind::NAME_REF);
    } else {
        p.error_expected(note(NoteId::AConfigSetting));
        key.abandon(p);
        entry.abandon(p);
        return;
    }
    key.complete(p, SyntaxKind::CONFIG_KEY);

    let and_eq = at_colon_eq(p, 0);
    if and_eq {
        report_colon_eq(p, ":");
    }
    // An `=` before a value stands for the `:`. Before a `{`, which most often starts a block, it's more
    // than there should be.
    let equals = p.at(SyntaxKind::EQ) && !p.current_break_before();
    let is_colon = equals && p.nth(1) != SyntaxKind::L_BRACE;
    if equals {
        report_equals(p, is_colon);
    }
    if is_colon || p.eat(SyntaxKind::COLON) {
        if and_eq {
            let eq = p.start();
            p.bump();
            eq.complete(p, SyntaxKind::ERROR);
        }
        if is_env && p.at(SyntaxKind::L_BRACE) {
            // The `:` doesn't belong there, which the check of the settings says too.
            let block = p.start();
            let _ = p.nested(Nest::Block, |p| {
                p.bump(); // `{`
                parse_env_vars(p);
                p.expect_close();
            });
            block.complete(p, SyntaxKind::ENV_BLOCK);
        } else if at_setting_below(p)
            && let Some(colon) = p.last_token_range()
        {
            let end = TextRange::empty(colon.end());
            p.error_missing_value(end, ":");
        } else {
            expr::expect_expr_after(p, ":");
        }
        entry.complete(p, SyntaxKind::CONFIG_ENTRY);
        stmt::refuse_minus_below(p, Parser::skip_rest_of_field_item);
        return;
    }
    if p.at(SyntaxKind::L_BRACE) {
        Body::Config.in_braces(p);
    } else if !skip_string_left_open(p) {
        p.error_expected_here(either(":", "{"));
    }
    entry.complete(p, SyntaxKind::CONFIG_ENTRY);
}

/// Reports the `=` at the cursor, which stands after a setting's name, and reads it: as the `:` it stands for
/// where it `is_colon`.
fn report_equals(p: &mut Parser<'_>, is_colon: bool) {
    let equals = p.current_range();
    let text = note(NoteId::SettingTakesAColon);
    if is_colon {
        let args = [text, note(NoteId::WriteTheColon)];
        p.error_with_changes(Code::S173, equals, args, [(equals, ":".to_owned())]);
        p.bump_remap(Some(SyntaxKind::COLON));
    } else {
        p.error_at(Code::S173, equals, [text, note(NoteId::WriteBraceOrColon)]);
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
    }
}

/// Whether the line below a setting's `:` is the next setting, `port: 1` or `db { … }`, so the value
/// is missing. A record literal can stand there too: its type starts with an uppercase letter.
fn at_setting_below(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) || !p.current_break_before() || p.nth_break_before(1) {
        return false;
    }
    match p.nth(1) {
        SyntaxKind::COLON => true,
        SyntaxKind::L_BRACE => p
            .current_text()
            .starts_with(|c: char| c.is_ascii_lowercase()),
        _ => false,
    }
}

/// Whether a variable, `string databaseUrl`, stands at the cursor where a setting goes. A setting's name
/// starts with a lowercase letter, as a type's does only when it's a keyword.
fn at_stray_variable(p: &mut Parser<'_>) -> bool {
    if p.at(SyntaxKind::AT) {
        return true;
    }
    let is_word_on_the_line = |p: &mut Parser<'_>, n| {
        (p.nth(n) == SyntaxKind::NAME || p.nth(n).is_reserved_keyword()) && !p.nth_break_before(n)
    };
    if p.at_contextual_kw("public") {
        return is_word_on_the_line(p, 1);
    }
    let is_setting = p.at(SyntaxKind::NAME)
        && !p
            .current_text()
            .starts_with(|c: char| c.is_ascii_uppercase());
    !is_setting
        && p.scan_type_lookahead(0)
            .is_some_and(|name| is_word_on_the_line(p, name))
}

/// The variables of an `env` block, one per line, up to its `}`, which it leaves.
pub(super) fn parse_env_vars(p: &mut Parser<'_>) {
    let mut lines = Lines::of(NoteId::AnEnvDeclaration);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if lines.between_items(p, NoteId::AnotherDeclaration) {
            continue;
        }
        let from = p.checkpoint();
        let item = lines.start(p);
        parse_env_var(p, from);
        lines.finish(p, item, NoteId::AnotherDeclaration);
        if p.at_enclosing_close_bracket() {
            break;
        }
    }
}

/// One variable: `@masked string stripeKey`, `number port = 3000`. Its line began at `from`.
fn parse_env_var(p: &mut Parser<'_>, from: Checkpoint) {
    let var = p.start();
    parse_attributes(p);
    if p.at_contextual_kw("public") && p.nth(1) != SyntaxKind::EQ {
        p.bump_remap(Some(SyntaxKind::PUBLIC_KW));
    }
    let is_untyped = at_name_with_no_type(p);
    if is_untyped {
        report_variable_with_no_type(p);
        parse_name_def(p);
    } else {
        parse_typed_name(p, Place::WithDefault(Takes::TextForm), false);
    }
    // The `abc` of `API_KEY=abc` is a text with no quotes, so it's no name to look up.
    let has_value = !(is_untyped && p.nth(1) == SyntaxKind::NAME) && p.eat(SyntaxKind::EQ);
    if has_value {
        expr::expect_expr_after(p, "=");
    }
    var.complete_unless_empty(p, SyntaxKind::ENV_DECL);
    if has_value {
        stmt::refuse_minus_below(p, Parser::skip_rest_of_line);
    }
    skip_rest_of_broken_line(p, from);
}

/// Reports that the variable at the cursor has no type. One named as the server has it, `API_KEY`, is
/// told its name in `env` with that, since the two mistakes are one there.
fn report_variable_with_no_type(p: &mut Parser<'_>) {
    let name = p.current_range();
    let written = p.current_text();
    let declaration = format!("string {}", name_of_value(written));
    match fix_in_env(written, declaration.clone()) {
        Some(fix) => report_no_type_with(p, name, fix),
        None => report_no_type(p, name, declaration),
    }
}

/// Whether a variable with no type stands at the cursor, as a `.env` file or a schema has it:
/// `API_KEY=abc`, `API_KEY` alone, `apiKey: z.string()`. Only a name with no lowercase letter is one
/// where a type could stand as well.
fn at_name_with_no_type(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    let is_shouted = !p.current_text().contains(|c: char| c.is_ascii_lowercase());
    if p.nth_break_before(1) {
        return is_shouted;
    }
    match p.nth(1) {
        SyntaxKind::EQ => true,
        SyntaxKind::COLON if at_string(p, 2) || p.nth(2) == SyntaxKind::NUMBER => is_shouted,
        SyntaxKind::COLON => p.nth(2) == SyntaxKind::NAME && p.nth(3) == SyntaxKind::DOT,
        SyntaxKind::R_BRACE => is_shouted,
        _ => false,
    }
}

/// Skips what's left of the line whose item, begun at `from`, found a mistake, as one error node:
/// the item's error is the one for the line. An item that took no token is that text itself.
pub(super) fn skip_rest_of_broken_line(p: &mut Parser<'_>, from: Checkpoint) {
    if !p.found_mistake_since(from) {
        return;
    }
    let err = p.start();
    if !p.consumed_since(from) && !p.at_enclosing_close_bracket() {
        p.skip_construct();
    }
    p.skip_rest_of_line();
    err.complete_unless_empty(p, SyntaxKind::ERROR);
}
