//! What the one error of a misread declaration says: what's wrong with it, and the declaration it's
//! meant to be.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use super::{After, Misread, TypeAt, Word, go_together, modifiers, word_at};
use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::stmt::{ValueSite, decl, foreign_decl, foreign_type, void_value};
use crate::parser::{Parser, decls, note};

/// Reports what's wrong with `misread`, once: the first word that's none of a declaration's, then
/// how its modifiers stand, then how its type is written, then that it has none. Each says to write
/// the declaration with `name`.
pub(super) fn report(p: &mut Parser<'_>, misread: Misread, name: &str) {
    let wrong_word =
        (0..misread.words).find(|&n| matches!(word_at(p, n), Some(Word::Declares | Word::Unknown)));
    if let Some(n) = wrong_word {
        let range = p.nth_range(n);
        let mut example = written(p, misread, name);
        if word_at(p, n) == Some(Word::Declares) {
            example.push_str(&short_value(p, misread));
            foreign_decl::report_word(p, n, NoteId::AType, example);
            return;
        }
        p.error_at(
            Code::S150,
            range,
            [p.quote(range), Arg::Text(example.into())],
        );
        return;
    }
    if !go_together(&modifiers(p, misread)) || misread.late > 0 {
        let last = if misread.late > 0 {
            misread.name
        } else {
            misread.words
        };
        let range = tokens_range(p, 0, last);
        let example = written(p, misread, name);
        p.error_at(
            Code::S151,
            range,
            [p.quote(range), Arg::Text(example.into())],
        );
        return;
    }
    match (misread.ty, misread.after) {
        (Some(ty), _) if p.nth(ty.start) == SyntaxKind::KW_VOID => {
            let void = tokens_range(p, ty.start, ty.end);
            let name = p.nth_range(misread.name);
            void_value::report(p, void, name);
        }
        (
            Some(TypeAt {
                start,
                end,
                marks: Some(marks),
                ..
            }),
            _,
        ) => {
            let one_mark = marks + 1 == end && p.nth(marks) == SyntaxKind::QUESTION;
            if one_mark && foreign_type::is_foreign_name(p, start) {
                let word = p.nth_range(start);
                let example = written(p, misread, name);
                p.error_at(Code::S150, word, [p.quote(word), Arg::Text(example.into())]);
            } else {
                foreign_type::report_marks(p, start, marks, end);
            }
        }
        (Some(ty), _) if ty.foreign => {
            let range = tokens_range(p, ty.start, ty.end);
            foreign_type::report(p, range);
        }
        (None, After::Type(ty)) => {
            let whole = tokens_range(p, 0, ty.end);
            let order = written(p, misread, name);
            p.error_at(Code::S104, whole, [p.quote(whole), Arg::Text(order.into())]);
        }
        _ => {
            let example = written(p, misread, name);
            let range = p.nth_range(misread.name);
            report_no_type(p, range, example);
        }
    }
}

/// Reports that nothing before the name in `range` is its type, with an `example` of one.
pub(in crate::parser::stmt) fn report_no_type(
    p: &mut Parser<'_>,
    range: TextRange,
    example: String,
) {
    p.error_at(
        Code::S103,
        range,
        [
            p.quote(range),
            note(NoteId::Type),
            Arg::Text(example.into()),
        ],
    );
}

/// The declaration of `name` that `misread` is meant to be, up to its name, or with a value where it has none and
/// one is obvious.
pub(super) fn written(p: &mut Parser<'_>, misread: Misread, name: &str) -> String {
    let keeps = modifiers(p, misread);
    let changes = keeps.contains(&Word::Mut)
        || (0..misread.words).any(|n| matches!(p.nth_text(n), "let" | "var" | "state"));
    let keeps = if misread.site == ValueSite::File {
        ""
    } else if keeps.contains(&Word::Url) {
        "url mut "
    } else if keeps.contains(&Word::Local) {
        "local mut "
    } else if keeps.contains(&Word::Derived) {
        "derived "
    } else if keeps.contains(&Word::Source) {
        "source "
    } else if changes {
        "mut "
    } else {
        ""
    };
    let ty = meant_type(p, misread);
    let value = match misread.after {
        After::End => decl::starting_value_example(&ty, ty.ends_with('?')),
        _ => None,
    };
    match value {
        Some(value) => format!("{keeps}{ty} {name} = {value}"),
        None => format!("{keeps}{ty} {name}"),
    }
}

/// The `= value` of `misread`, when it's one token that ends the line.
fn short_value(p: &mut Parser<'_>, misread: Misread) -> String {
    let eq = match misread.after {
        After::Value => misread.name + 1,
        After::ColonValue => misread.name + 2,
        After::Type(ty) if p.nth(ty.end) == SyntaxKind::EQ => ty.end,
        _ => return String::new(),
    };
    let eq_end = usize::from(p.nth_range(eq).end());
    let value = code_at(p, eq_end);
    let after = p.text()[value.end..].lines().next().unwrap_or_default();
    let written = &p.text()[value.start..value.end];
    // Neither a token that opens more, like the `{` of `{ }`, nor a close is a value.
    let is_value = value.kind.can_end_statement()
        && !matches!(
            value.kind,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE
        );
    let ends_line = matches!(after.trim(), "" | ";" | "}") && !written.contains('\n');
    if is_value && ends_line && written.len() <= LONGEST_VALUE {
        value_in_laros(written)
            .map(|value| format!(" = {value}"))
            .unwrap_or_default()
    } else {
        String::new()
    }
}

/// The one-token value `written` as Laros writes it, so a message never writes what has an error of
/// its own: `null` for `undefined`, and double quotes. `None` for quoted text that they'd change.
fn value_in_laros(written: &str) -> Option<String> {
    if written == "undefined" {
        return Some("null".to_owned());
    }
    let Some(inside) = written.strip_prefix(['\'', '`']) else {
        return Some(written.to_owned());
    };
    let inside = inside.strip_suffix(['\'', '`'])?;
    (!inside.contains(['"', '$', '\\'])).then(|| format!("\"{inside}\""))
}

/// The longest value a message writes out, in bytes.
const LONGEST_VALUE: usize = 24;

/// The type `misread` is meant to have: the one written, as Laros writes it, or what its value
/// looks like.
pub(super) fn meant_type(p: &mut Parser<'_>, misread: Misread) -> String {
    let after = match misread.after {
        After::Type(ty) => Some(ty),
        _ => None,
    };
    let written = misread.ty.or(after);
    if let Some(ty) = written.filter(|ty| p.nth(ty.start) != SyntaxKind::KW_VOID) {
        let range = tokens_range(p, ty.start, ty.marks.unwrap_or(ty.end));
        let meant = foreign_type::in_laros(&p.text()[range]);
        // `name?: Type`
        let optional = p.nth(misread.name + 1) == SyntaxKind::QUESTION;
        return if optional || ty.marks.is_some() {
            decls::allowing_null(&meant)
        } else {
            meant
        };
    }
    if let Some(ty) = (0..misread.words).find_map(|n| foreign_type::laros_name_of(p.nth_text(n))) {
        return ty.to_owned();
    }
    let value = misread.name + 2 + usize::from(matches!(misread.after, After::ColonValue));
    guess_type(p, value).to_owned()
}

/// The type of the value that starts at lookahead token `n`, where its first token tells.
fn guess_type(p: &mut Parser<'_>, n: usize) -> &'static str {
    match p.nth(n) {
        SyntaxKind::NUMBER | SyntaxKind::MINUS => "number",
        SyntaxKind::KW_TRUE | SyntaxKind::KW_FALSE | SyntaxKind::BANG => "boolean",
        SyntaxKind::KW_NULL => "string?",
        SyntaxKind::NAME if p.nth_text(n) == "undefined" => "string?",
        SyntaxKind::DURATION_LIT => "Duration",
        SyntaxKind::L_BRACKET => match p.nth(n + 1) {
            SyntaxKind::NUMBER => "List<number>",
            _ => "List<string>",
        },
        _ => "string",
    }
}

/// The text from lookahead token `start` up to token `end`.
pub(in crate::parser::stmt) fn tokens_range(
    p: &mut Parser<'_>,
    start: usize,
    end: usize,
) -> TextRange {
    let from = p.nth_range(start);
    let to = p.nth_range(end - 1);
    range_usize(usize::from(from.start()), usize::from(to.end()))
}
