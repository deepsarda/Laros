//! What the one error for a type and a name written as in another language says: what's wrong with
//! them, and what to write instead. What it says to write is never refused in turn.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::foreign::laros_type::{Declared, LarosType};
use crate::parser::foreign::names::laros_name_of;
use crate::parser::foreign::pair::{After, Pair, Place, Word, go_together};
use crate::parser::foreign::type_at::{Form, tokens_range};
use crate::parser::lines::first_line_of;
use crate::parser::stmt::{ValueSite, starting_value_example};
use crate::parser::{Parser, note};

/// Reports the type written in `range` as TypeScript writes it, which Laros writes as `ty`.
/// `declaration` is the whole declaration in Laros, where the type has a name after it.
pub(super) fn report_type(
    p: &mut Parser<'_>,
    range: TextRange,
    ty: &LarosType,
    declaration: Option<String>,
) {
    if let Some(declared) = &ty.declares {
        report_undeclared(p, range, declared, ty.text.clone());
        return;
    }
    let fix = match declaration.filter(|_| ty.holds_anything) {
        Some(declaration) => what_to_write(true, declaration),
        // Only the reader knows the type that's meant.
        None if ty.holds_anything => written_in(NoteId::WriteTypeAsIn, ty.text.clone()),
        None => written_in(NoteId::WriteType, ty.text.clone()),
    };
    let written = quote_line(p, range);
    p.error_at(Code::S152, range, [written, fix]);
}

/// Reports `whole`, which holds a type that has to be declared, and what to write there then.
pub(crate) fn report_undeclared(
    p: &mut Parser<'_>,
    whole: TextRange,
    declared: &Declared,
    write: String,
) {
    let args = [
        quote_line(p, declared.written),
        Arg::Text(declared.example.as_str().into()),
        Arg::Text(write.into()),
    ];
    p.error_at(declared.code, whole, args);
}

/// Reports `whole`, a type written after the name it's for, whose own order is `order`.
pub(crate) fn report_type_after(
    p: &mut Parser<'_>,
    whole: TextRange,
    ty: &LarosType,
    order: String,
) {
    if let Some(declared) = &ty.declares {
        report_undeclared(p, whole, declared, order);
        return;
    }
    let written = quote_line(p, whole);
    let fix = what_to_write(ty.holds_anything, order);
    p.error_at(Code::S104, whole, [written, fix]);
}

/// The first line of the text in `range`.
pub(crate) fn quote_line(p: &Parser<'_>, range: TextRange) -> Arg {
    p.quote(first_line_of(p.text(), range))
}

/// `advice` with `right`, the code it says to write.
pub(crate) fn written_in(advice: NoteId, right: String) -> Arg {
    Arg::Note(advice, [Arg::Text(right.into())].into())
}

/// The advice to write `right`. Where the type written `holds_anything`, that has one that may be
/// meant in its place.
fn what_to_write(holds_anything: bool, right: String) -> Arg {
    let advice = if holds_anything {
        NoteId::NoTypeForAnyValueBefore
    } else {
        NoteId::WriteType
    };
    written_in(advice, right)
}

/// Reports `written`, a word or words that Laros has none of: what stands for them here, and an
/// `example` of that.
pub(crate) fn report_word(
    p: &mut Parser<'_>,
    written: TextRange,
    instead: NoteId,
    example: String,
) {
    let written_arg = p.quote(written);
    report_word_as(p, written, written_arg, instead, example);
}

/// [`report_word`] for what's `written` in `range`, in a message.
pub(crate) fn report_word_as(
    p: &mut Parser<'_>,
    range: TextRange,
    written: Arg,
    instead: NoteId,
    example: String,
) {
    let fix = Arg::Note(
        NoteId::WriteOneLike,
        [note(instead), Arg::Text(example.into())].into(),
    );
    p.error_at(Code::S156, range, [written, fix]);
}

/// Reports the `void` that stands as the type of the value called `name`.
pub(crate) fn report_void(p: &mut Parser<'_>, void: TextRange, name: TextRange) {
    p.error_at(Code::S102, void, [p.quote(name)]);
}

/// Reports that nothing before the name in `range` is its type, with an `example` of one.
pub(crate) fn report_no_type(p: &mut Parser<'_>, range: TextRange, example: String) {
    let args = [
        p.quote(range),
        note(NoteId::Type),
        Arg::Text(example.into()),
    ];
    p.error_at(Code::S103, range, args);
}

/// Reports what's wrong with `pair`, once: a type that has to be declared, then the first word
/// that's none of a declaration's, then how its modifiers stand, then how its type is written, then
/// that it has none. Each says to write it with `name` and `ty`, its type as Laros writes it.
pub(super) fn report_pair(p: &mut Parser<'_>, pair: Pair, ty: Option<&LarosType>, name: &str) {
    let example = written(p, pair, ty, name);
    if let (Some(LarosType { declares, .. }), Some(end)) = (ty, pair.end())
        && let Some(declared) = declares
    {
        let whole = tokens_range(p, pair.start, end);
        report_undeclared(p, whole, declared, example);
        return;
    }
    let wrong_word = (0..pair.words).find_map(|n| match pair.word(p, n) {
        Some(word @ (Word::Declares | Word::Unknown)) => Some((n, word)),
        _ => None,
    });
    if let Some((n, word)) = wrong_word {
        let range = p.nth_range(pair.start + n);
        if word == Word::Unknown {
            p.error_at(
                Code::S150,
                range,
                [p.quote(range), Arg::Text(example.into())],
            );
        } else if ty.is_some_and(|ty| ty.holds_anything) {
            let fix = what_to_write(true, example);
            p.error_at(Code::S156, range, [p.quote(range), fix]);
        } else {
            let value = short_value(p, pair);
            report_word(p, range, NoteId::AType, format!("{example}{value}"));
        }
        return;
    }
    if !go_together(&pair.modifiers(p)) || pair.late > 0 {
        let last = if pair.late > 0 {
            pair.name
        } else {
            pair.start + pair.words
        };
        let range = tokens_range(p, pair.start, last);
        p.error_at(
            Code::S151,
            range,
            [p.quote(range), Arg::Text(example.into())],
        );
        return;
    }
    let named = p.nth_range(pair.name);
    let after = match pair.after {
        After::Type(ty) => Some(ty),
        _ => None,
    };
    let void = [pair.ty, after]
        .into_iter()
        .flatten()
        .find(|ty| ty.form == Form::Void);
    if let Some(void) = void {
        let void = void.range(p);
        report_void(p, void, named);
        return;
    }
    match (after, ty) {
        (Some(after), Some(ty)) => {
            let whole = tokens_range(p, pair.start, after.end);
            if pair.ty.is_some() {
                report_type_twice(p, pair, whole, ty, &example);
            } else {
                report_type_after(p, whole, ty, example);
            }
        }
        _ if pair.after == After::ColonValue => report_colon_value(p, pair, ty, &example),
        _ => report_no_type(p, named, example),
    }
}

/// Reports `whole`, a `pair` with its type before the name and one after it too: `number a: number`.
/// `example` writes it once.
fn report_type_twice(
    p: &mut Parser<'_>,
    pair: Pair,
    whole: TextRange,
    ty: &LarosType,
    example: &str,
) {
    let value = short_value(p, pair);
    let fix = what_to_write(ty.holds_anything, format!("{example}{value}"));
    let name = p.nth_range(pair.name);
    let args = [p.quote(name), fix];
    // Only the same type can go with nothing else to decide.
    if p.text()[whole] == format!("{example}: {}", ty.text) {
        p.error_with_fix(Code::S174, whole, args, example);
    } else {
        p.error_at(Code::S174, whole, args);
    }
}

/// Reports the `:=` of `pair`, which `example` writes up to its name.
fn report_colon_value(p: &mut Parser<'_>, pair: Pair, ty: Option<&LarosType>, example: &str) {
    let value = short_value(p, pair);
    let fix = if ty.is_some() || tells_its_type(p, pair.name + 3) {
        let holds_anything = ty.is_some_and(|ty| ty.holds_anything);
        let value = if value.is_empty() {
            " = …"
        } else {
            value.as_str()
        };
        what_to_write(holds_anything, format!("{example}{value}"))
    } else {
        let example = Arg::Text(format!("{example}{value}").into());
        Arg::Note(NoteId::WriteOneLike, [note(NoteId::AType), example].into())
    };
    let operator = tokens_range(p, pair.name + 1, pair.name + 3);
    let args = [Arg::Text(":=".into()), fix];
    if ty.is_some_and(|ty| !ty.changed) {
        p.error_with_fix(Code::S149, operator, args, "=");
    } else {
        p.error_at(Code::S149, operator, args);
    }
}

/// The declaration of `name` that `pair` is meant to be, up to its name, or with a value where it
/// has none and one is obvious. `ty` is its type.
pub(super) fn written(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: Option<&LarosType>,
    name: &str,
) -> String {
    let words = words_before(p, pair);
    let ty = match ty {
        Some(ty) => ty.text.clone(),
        None => meant_type(p, pair),
    };
    let value = match pair.after {
        After::End => starting_value_example(&ty, ty.ends_with('?')),
        _ => None,
    };
    match value {
        Some(value) => format!("{words}{ty} {name} = {value}"),
        None => format!("{words}{ty} {name}"),
    }
}

/// The words that say how the value is kept, as they stand before its type.
fn words_before(p: &mut Parser<'_>, pair: Pair) -> &'static str {
    if pair.place != Place::Value(ValueSite::Body) {
        return "";
    }
    let keeps = pair.modifiers(p);
    let changes = keeps.contains(&Word::Mut)
        || (0..pair.words).any(|n| matches!(p.nth_text(pair.start + n), "let" | "var" | "state"));
    if keeps.contains(&Word::Url) {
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
    }
}

/// The `= value` of `pair`, when it's one token that ends the line or the braces around it.
fn short_value(p: &mut Parser<'_>, pair: Pair) -> String {
    let eq = match pair.after {
        After::Value => pair.name + 1,
        After::ColonValue => pair.name + 2,
        After::Type(ty) if p.nth(ty.end) == SyntaxKind::EQ => ty.end,
        _ => return String::new(),
    };
    if !matches!(pair.place, Place::Value(_)) {
        return String::new();
    }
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
    let after = after.trim();
    let ends = matches!(after, "" | ";") || after.starts_with('}');
    if is_value && ends && !written.contains('\n') && written.len() <= LONGEST_VALUE {
        value_in_laros(written)
            .map(|value| format!(" = {value}"))
            .unwrap_or_default()
    } else {
        String::new()
    }
}

/// The one-token value `written` as Laros writes it, so a message never writes what has an error of
/// its own: `null` for `undefined`, and double quotes. `None` for quoted text that they'd change.
pub(crate) fn value_in_laros(written: &str) -> Option<String> {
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

/// The type to write where `pair` has none: what a word before its name is called in Laros, or what
/// its value looks like.
fn meant_type(p: &mut Parser<'_>, pair: Pair) -> String {
    let named = (0..pair.words).find_map(|n| laros_name_of(p.nth_text(pair.start + n)));
    if let Some(ty) = named {
        return ty.to_owned();
    }
    let value = match pair.after {
        After::Value => pair.name + 2,
        After::ColonValue => pair.name + 3,
        _ => return "string".to_owned(),
    };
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

/// Whether the value that starts at lookahead token `n` has the type that [`guess_type`] gives it,
/// and none that only its reader knows.
fn tells_its_type(p: &mut Parser<'_>, n: usize) -> bool {
    let first = match p.nth(n) {
        SyntaxKind::L_BRACKET => n + 1,
        _ => n,
    };
    matches!(
        p.nth(first),
        SyntaxKind::NUMBER
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::BAD_STRING
    ) || (first == n
        && matches!(
            p.nth(n),
            SyntaxKind::MINUS
                | SyntaxKind::KW_TRUE
                | SyntaxKind::KW_FALSE
                | SyntaxKind::BANG
                | SyntaxKind::DURATION_LIT
        ))
}
