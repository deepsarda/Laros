//! What the one error for a type and a name written as in another language says: what's wrong with
//! them, and what to write instead. What it says to write is never refused in turn.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::decls::UNTOLD;
use crate::parser::foreign::colon_eq::report_colon_value;
use crate::parser::foreign::laros_type::{Lacked, LarosType};
use crate::parser::foreign::names::{is_foreign_null, laros_name_of};
use crate::parser::foreign::pair::{After, Pair, Place, Word, go_together};
use crate::parser::foreign::stands::{Stands, advice_there};
use crate::parser::foreign::type_at::{Form, tokens_range};
use crate::parser::foreign::value_type::type_of_value_at;
use crate::parser::lines::first_line_of;
use crate::parser::stmt::{ValueSite, starting_value_example, type_of_loop_item};
use crate::parser::{Parser, note};
use crate::replaced_globals::Replacement;

/// Reports the type written in `range` as TypeScript writes it, which Laros writes as `ty`.
/// `declaration` is the whole declaration in Laros, where the type has a name after it.
pub(super) fn report_type(
    p: &mut Parser<'_>,
    range: TextRange,
    ty: &LarosType,
    declaration: Option<String>,
) {
    if report_undeclared(p, range, ty, ty.text.clone()) {
        return;
    }
    let fix = match declaration.filter(|_| ty.holds_anything) {
        Some(declaration) => what_to_write(Some(ty), declaration),
        // Only the reader knows the type that's meant.
        None if ty.holds_anything => written_in(NoteId::WriteTypeAsIn, ty.text.clone()),
        None => what_to_write(Some(ty), ty.text.clone()),
    };
    let written = quote_line(p, range);
    p.error_at(Code::S152, range, [written, fix]);
}

/// Reports `whole`, which holds the type `ty`, if something has to be declared before a type can
/// stand there, and returns whether it does. `write` is what to write in `whole` then.
pub(crate) fn report_undeclared(
    p: &mut Parser<'_>,
    whole: TextRange,
    ty: &LarosType,
    write: String,
) -> bool {
    if let Some(declared) = &ty.declares {
        let written = quote_type(p, declared.written);
        let example = Arg::Text(declared.example.as_str().into());
        let write = Arg::Text(write.into());
        if declared.code == Code::S153 {
            let fix = Arg::Note(NoteId::DeclareItLike, [example, write].into());
            let args = [written, note(NoteId::PipesJoinTypesInUnions), fix];
            p.error_at(Code::S153, whole, args);
        } else {
            p.error_at(declared.code, whole, [written, example, write]);
        }
        return true;
    }
    if let Some(made) = ty.made_of_another {
        let args = [
            quote_type(p, made),
            note(NoteId::NoTypeOutOfAnother),
            note(NoteId::DeclareRecordWithItsFields),
        ];
        p.error_at(Code::S153, whole, args);
        return true;
    }
    false
}

/// Reports `whole`, a type written after the name it's for, whose own order is `order`.
pub(crate) fn report_type_after(
    p: &mut Parser<'_>,
    whole: TextRange,
    ty: &LarosType,
    order: String,
) {
    if report_undeclared(p, whole, ty, order.clone()) {
        return;
    }
    let written = quote_line(p, whole);
    let fix = what_to_write(Some(ty), order);
    p.error_at(Code::S104, whole, [written, fix]);
}

/// The first line of the text in `range`.
pub(crate) fn quote_line(p: &Parser<'_>, range: TextRange) -> Arg {
    p.quote(first_line_of(p.text(), range))
}

/// The type in `range`, with its lines joined where each starts with a `|` or a `&`, as a long
/// union's do.
fn quote_type(p: &Parser<'_>, range: TextRange) -> Arg {
    let written = &p.text()[range];
    let mut lines = written.lines().map(str::trim);
    let joined = lines
        .clone()
        .skip(1)
        .all(|line| line.starts_with(['|', '&']));
    if !joined || lines.clone().count() == 1 {
        return quote_line(p, range);
    }
    let first = lines.next().unwrap_or_default().to_owned();
    let text = lines.fold(first, |text, line| text + " " + line);
    Arg::Text(enough_to_show(&text).into())
}

/// `advice` with `right`, the code it says to write.
pub(crate) fn written_in(advice: NoteId, right: String) -> Arg {
    Arg::Note(advice, [Arg::Text(right.into())].into())
}

/// The advice to write `right`, which has the type `ty`. Where Laros has none for a part of that,
/// it says so: `right` has one that may be meant for a type of any value, and a `…` for one of
/// React's or a JavaScript global, with [what a use of that one is told](crate::replaced_js_global).
pub(crate) fn what_to_write(ty: Option<&LarosType>, right: String) -> Arg {
    let Some(ty) = ty else {
        return written_in(NoteId::WriteType, right);
    };
    let (name, instead) = match &ty.lacks {
        _ if ty.holds_anything => return written_in(NoteId::NoTypeForAnyValueBefore, right),
        Some(Lacked::Global { name, instead }) => (name.as_str(), *instead),
        Some(Lacked::OfReact) => return written_in(NoteId::WriteWithNoneOfReact, right),
        None if ty.has_example => return written_in(NoteId::WriteTypeAsIn, right),
        None => return written_in(NoteId::WriteType, right),
    };
    let (right, name) = (Arg::Text(right.into()), Arg::Text(name.into()));
    match instead {
        Replacement::Use(instead) | Replacement::UseMember(instead) => {
            let args = [right, name, note(instead)];
            Arg::Note(NoteId::WriteAndUse, args.into())
        }
        Replacement::Nothing => Arg::Note(NoteId::WriteWithNothingFor, [right, name].into()),
    }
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
/// that it has none. Each says to write it with `name` and `ty`, its type as Laros writes it, and
/// most say where it goes, when it can't be declared where it `stands`.
pub(super) fn report_pair(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: Option<&LarosType>,
    name: &str,
    stands: Stands,
) {
    let example = written(p, pair, ty, name);
    if let (Some(ty), Some(end)) = (ty, pair.end())
        && ty.needs_declaration()
    {
        let whole = tokens_range(p, pair.start, end);
        report_undeclared(p, whole, ty, example);
        return;
    }
    let elsewhere = advice_there(p, pair, ty, &example, name, stands);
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
        } else if let Some(fix) = elsewhere {
            p.error_at(Code::S156, range, [p.quote(range), fix]);
        } else if ty.is_some_and(|ty| ty.holds_anything || ty.has_example || ty.lacks.is_some()) {
            let fix = what_to_write(ty, example);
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
                report_type_twice(p, pair, whole, ty, &example, elsewhere);
            } else if let Some(fix) = elsewhere {
                let written = quote_line(p, whole);
                p.error_at(Code::S104, whole, [written, fix]);
            } else {
                report_type_after(p, whole, ty, example);
            }
        }
        _ if pair.after == After::ColonValue => {
            report_colon_value(p, pair, ty, &example, elsewhere);
        }
        _ => report_no_type(p, named, example),
    }
}

/// Reports `whole`, a `pair` with its type before the name and one after it too: `number a: number`.
/// `example` writes it once. Where it can't stand, `elsewhere` is what to write instead.
fn report_type_twice(
    p: &mut Parser<'_>,
    pair: Pair,
    whole: TextRange,
    ty: &LarosType,
    example: &str,
    elsewhere: Option<Arg>,
) {
    let goes_elsewhere = elsewhere.is_some();
    let value = short_value(p, pair);
    let fix = elsewhere.unwrap_or_else(|| what_to_write(Some(ty), format!("{example}{value}")));
    let name = p.nth_range(pair.name);
    let args = [p.quote(name), fix];
    // Only the same type can go with nothing else to decide.
    let is_told = !goes_elsewhere && p.text()[whole] == format!("{example}: {}", ty.text);
    let edit = if is_told {
        edit_as_advised(p, pair, whole, example)
    } else {
        None
    };
    match edit {
        Some((replaced, text)) => p.error_with_wider_fix(Code::S174, whole, args, replaced, text),
        None => p.error_at(Code::S174, whole, args),
    }
}

/// The edit that writes `laros` for the text in `replaced`, before the value of `pair`, where the
/// advice writes that [value](short_value) out: what it replaces, and with what. An `undefined` is
/// `null` in the advice and has no error of its own, so the edit writes that as well. `None` where
/// the value has an error with an edit of its own, as `'a'` does: this one alone would leave
/// something else than the advice says.
pub(super) fn edit_as_advised(
    p: &mut Parser<'_>,
    pair: Pair,
    replaced: TextRange,
    laros: &str,
) -> Option<(TextRange, String)> {
    let advised = short_value(p, pair);
    let advised = advised.strip_prefix(" = ");
    let (Some(advised), Some(eq)) = (advised, eq_of(p, pair)) else {
        return Some((replaced, laros.to_owned()));
    };
    let eq_end = p.nth_range(eq).end().into();
    let value = code_at(p, eq_end);
    let written = &p.text()[value.start..value.end];
    if advised == written {
        return Some((replaced, laros.to_owned()));
    }
    let between = &p.text()[usize::from(replaced.end())..value.start];
    is_foreign_null(written).then(|| {
        let whole = range_usize(replaced.start().into(), value.end);
        (whole, format!("{laros}{between}{advised}"))
    })
}

/// The declaration of `name` that `pair` is meant to be, up to its name, or with a
/// [value to start with](value_to_start_with). `ty` is its type.
pub(super) fn written(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: Option<&LarosType>,
    name: &str,
) -> String {
    let words = words_before(p, pair);
    let (ty, is_nullable) = match ty {
        Some(ty) => (ty.text.clone(), ty.is_nullable),
        None => (meant_type(p, pair), false),
    };
    match value_to_start_with(p, pair, &ty, is_nullable) {
        Some(value) => format!("{words}{ty} {name} = {value}"),
        None => format!("{words}{ty} {name}"),
    }
}

/// The value that the advice for `pair` gives it, where it has none: the empty one of `ty`, if the
/// type has one. After a `let`, `const` or `var` it's a `…` otherwise, since all that the advice
/// writes there has to compile (Language specification → Declarations → Scope).
fn value_to_start_with(
    p: &mut Parser<'_>,
    pair: Pair,
    ty: &str,
    is_nullable: bool,
) -> Option<&'static str> {
    if !matches!(pair.place, Place::Value(_)) || pair.value(p).is_some() {
        return None;
    }
    let is_declared = (0..pair.words).any(|n| pair.word(p, n) == Some(Word::Declares));
    let empty = starting_value_example(ty, is_nullable);
    match pair.after {
        After::End => empty.or(is_declared.then_some(UNTOLD)),
        After::Type(_) if is_declared => empty.or(Some(UNTOLD)),
        // Something else follows the name, and it may hold a value.
        After::Other if is_declared => Some(UNTOLD),
        _ => None,
    }
}

/// The words that say how the value is kept, as they stand before its type.
pub(crate) fn words_before(p: &mut Parser<'_>, pair: Pair) -> &'static str {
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

/// The `= value` of `pair`, when it's one token that ends the statement.
pub(super) fn short_value(p: &mut Parser<'_>, pair: Pair) -> String {
    let Some(eq) = eq_of(p, pair) else {
        return String::new();
    };
    let eq_end = p.nth_range(eq).end().into();
    short_value_after(p, eq_end)
}

/// The lookahead token that's the `=` of `pair`, if it's a value's declaration and has one.
fn eq_of(p: &mut Parser<'_>, pair: Pair) -> Option<usize> {
    if !matches!(pair.place, Place::Value(_)) {
        return None;
    }
    match pair.after {
        After::Value => Some(pair.name + 1),
        After::ColonValue => Some(pair.name + 2),
        After::Type(ty) if p.nth(ty.end) == SyntaxKind::EQ => Some(ty.end),
        _ => None,
    }
}

/// The ` = value` whose `=` ends at byte `eq_end`, when it's one token that ends the statement: a
/// `;`, the line's end or a `}` follows it.
pub(super) fn short_value_after(p: &Parser<'_>, eq_end: usize) -> String {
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
    let ends = after.is_empty() || after.starts_with([';', '}']);
    if is_value && ends && !written.contains('\n') && written.len() <= LONGEST_VALUE {
        value_in_laros(written)
            .map(|value| format!(" = {value}"))
            .unwrap_or_default()
    } else {
        String::new()
    }
}

/// The one-token value `written` as Laros writes it, so a message never writes what has an error of
/// its own: `null` for `undefined` or `nil`, and double quotes. `None` for quoted text that they'd change.
pub(crate) fn value_in_laros(written: &str) -> Option<String> {
    if is_foreign_null(written) {
        return Some("null".to_owned());
    }
    if written.starts_with('.') {
        return Some(format!("0{written}"));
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
/// its value shows, or for a loop's item, what its list tells. With no value it's an example.
fn meant_type(p: &mut Parser<'_>, pair: Pair) -> String {
    let named = (0..pair.words).find_map(|n| laros_name_of(p.nth_text(pair.start + n)));
    if let Some(ty) = named {
        return ty.to_owned();
    }
    let value = match pair.after {
        After::Value => pair.name + 2,
        After::ColonValue => pair.name + 3,
        _ if pair.place == Place::Item => {
            let item = p.nth_range(pair.start).start().into();
            return type_of_loop_item(p, item);
        }
        After::Other => match (p.nth(pair.name + 1), pair.place) {
            // What's no type stands there.
            (SyntaxKind::COLON, _) => return UNTOLD.to_owned(),
            // A value may, with no `=` before it.
            (after, Place::Value(_)) if after != SyntaxKind::COMMA => pair.name + 1,
            _ => return "string".to_owned(),
        },
        After::Type(_) | After::BrokenType | After::End => return "string".to_owned(),
    };
    type_of_value_at(p, value).text
}
