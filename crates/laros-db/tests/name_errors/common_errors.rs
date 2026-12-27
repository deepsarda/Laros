//! The errors that many tests expect, each with the edit that `laros fix` makes for it.

use laros_diagnostics::{
    Arg, Message, NoSource, NoteId,
    messages::{F005, F007, F028, F034, S020, S065, S085, S106, S189},
    words,
};

use crate::{Expected, error, error_in_full};

/// `F007`, for a name declared nowhere, with the nearest name offered for it.
pub(crate) fn unknown(name: &str, near: Option<&str>) -> Expected {
    match near {
        Some(near) => error(F007::Near { name, near }).rewritten_to_do(near),
        None => error(F007::Unknown { name }),
    }
}

/// `F007`, for a name declared nowhere that may be a text without its quotes.
pub(crate) fn unknown_or_text(name: &str) -> Expected {
    error(F007::UnknownOrAText { name }).rewritten_to_do(&format!("\"{name}\""))
}

/// `F007`, for a function that's called and declared nowhere.
pub(crate) fn unknown_function(name: &str) -> Expected {
    error(F007::Function { name })
}

/// `F007`, for a tag's name in a `@reads` or a `@writes`, declared nowhere.
pub(crate) fn unknown_tag(name: &str) -> Expected {
    error(F007::Tag { name })
}

/// `F007`, for a component declared nowhere, whose name is no tag of HTML either.
pub(crate) fn unknown_component(name: &str) -> Expected {
    error(F007::Component { name })
}

/// `F005`, for a second `name` in one scope, where `first` is what has it already.
pub(crate) fn declared(name: &str, first: Arg) -> Expected {
    error(F005::AnythingElse { name, first })
}

/// `F005`, for a second `name` where an import on the line `line` is the first.
pub(crate) fn imported(name: &str, line: &str) -> Expected {
    let first = on_line(NoteId::TheImport, line);
    error(F005::Import { name, first })
}

/// "the record on line 3".
pub(crate) fn on_line(what: NoteId, line: &str) -> Arg {
    NoteId::OnLine.with([Arg::from(what), Arg::from(line)])
}

/// `S106`, for the name of `kind`, like "a record", that has to be called `right`.
pub(crate) fn wrong_letter(kind: &str, right: &str) -> Expected {
    if kind == "a component" {
        error(S106::UppercaseComponent { right })
    } else if right.starts_with(|c: char| c.is_ascii_uppercase()) {
        error(S106::Uppercase { kind, right })
    } else {
        error(S106::Lowercase { kind, right })
    }
}

/// `F028`, for a `name` that `file` doesn't have, where `near` is the one that's meant, which the edit writes.
pub(crate) fn near_in_file(file: &str, name: &str, near: &str) -> Expected {
    error(F028::Near { file, name, near }).rewritten_to_do(near)
}

/// `F028`, for a `name` that `file` doesn't have and that's near none of `names`, which can be used from
/// there.
pub(crate) fn not_in_file(file: &str, name: &str, names: &[&str]) -> Expected {
    let names = NoteId::Names.with(names.iter().copied());
    error(F028::OtherNames { file, name, names })
}

/// The error of the row for `word` at `place` in the table of words, if it has one. The sentences of all
/// rows are written out in the table's own snapshot, so a test names the word alone.
pub(crate) fn of_row(word: &str, place: words::Place) -> Option<Expected> {
    // One of React's may stand behind its name, and is told as it's written.
    let row = words::row(word.strip_prefix("React.").unwrap_or(word), place)?;
    Some(as_row_says(row, word))
}

/// The error of `row` for `word`, as it's written.
fn as_row_says(row: words::RowId, word: &str) -> Expected {
    let says = Message::of_word(row, word);
    let (text, help) = (says.text(&NoSource), says.help(&NoSource));
    error_in_full(says.code(), &text, &help)
}

/// The error of `word` at `place`, which has a row.
#[track_caller]
pub(crate) fn of_word(word: &str, place: words::Place) -> Expected {
    of_row(word, place).unwrap_or_else(|| panic!("no row for `{word}`"))
}

/// `S152`, for a sign of another language behind a type. `ty` is the whole type with the sign marked, like
/// `string«[]»?`, and `right` is that type in Laros, which the quick fix leaves there.
#[track_caller]
pub(crate) fn sign_behind(ty: &str, right: &str) -> Expected {
    let (before, rest) = ty.split_once('«').expect("a mark");
    let (sign, after) = rest.split_once('»').expect("the mark's end");
    let error = of_word(sign, words::Place::BehindType);
    let of_type = before.trim_end();
    match right.strip_prefix(of_type) {
        // In `string «| null»` only what stands behind the `string` changes.
        Some(behind) if sign != "[]" => {
            error.rewritten_around(&before[of_type.len()..], after, behind)
        }
        _ => error.rewritten_around(before, after, right),
    }
}

/// `S152`, for a `|` between two types where one goes. It has no quick fix.
#[track_caller]
pub(crate) fn joined_types() -> Expected {
    of_word("|", words::Place::BehindType)
}

/// `F008`, for the `name` of another language that a value or a component goes by.
#[track_caller]
pub(crate) fn not_laros(name: &str) -> Expected {
    use words::Place::{CalledName, Element, Name};
    let rows = [Name, CalledName, Element].map(|place| of_row(name, place));
    let row = rows.into_iter().flatten().next();
    row.unwrap_or_else(|| panic!("no row for `{name}`"))
}

/// `S189`, at a `word` that's nearly `keyword`. The quick fix writes that, which is a guess.
pub(crate) fn misspelled(word: &str, keyword: &str) -> Expected {
    let message = S189 {
        found: word,
        near: keyword,
    };
    error(message).rewritten_to_do(keyword)
}

/// `F056`, for a word of Laros's own that's called as if it were a function.
#[track_caller]
pub(crate) fn no_function(word: &str) -> Expected {
    of_word(word, words::Place::CalledWord)
}

/// `F034`, for the type `name` of another language, with the quick fix of its row.
#[track_caller]
pub(crate) fn no_foreign_type(name: &str) -> Expected {
    no_foreign_type_like(name, name)
}

/// The same for a type `written` in another way than the `name` that has the row: a `date` is told what
/// `Date` is.
#[track_caller]
pub(crate) fn no_foreign_type_like(name: &str, written: &str) -> Expected {
    let row = words::row(name, words::Place::Type);
    let row = row.unwrap_or_else(|| panic!("no row for `{name}`"));
    let expected = as_row_says(row, written);
    match row.row().swapped(written) {
        // With more than one thing to do, only some readers mean the one that's written.
        Some(laros) if row.row().help.len() == 1 => expected.rewritten_as(&laros),
        Some(laros) => expected.rewritten_to_do(&laros),
        None => expected,
    }
}

/// `F034`, for a type declared nowhere, with no name near it.
pub(crate) fn no_type(name: &str) -> Expected {
    let (first, rest) = name.split_at(1);
    let right = first.to_ascii_uppercase() + rest;
    if right == name {
        error(F034::Unknown { name })
    } else {
        error(F034::UnknownInLowercase { name, right })
    }
}

/// `F034`, for a type declared nowhere, with the nearest name offered for it.
pub(crate) fn no_type_near(name: &str, near: &str) -> Expected {
    error(F034::Near { name, near }).rewritten_to_do(near)
}

/// `F034`, for one capital letter that stands for a type in a function, which has no `<T>` for it.
pub(crate) fn no_type_parameter(name: &str) -> Expected {
    error(F034::SingleLetter { name })
}

/// `S020`, where a `kind`, a variable or a parameter, has a type and no name.
pub(crate) fn only_a_type(kind: &str) -> Expected {
    error(S020::NameAfterAType { kind })
}

/// `S020`, where a function has no name.
pub(crate) fn no_function_name() -> Expected {
    error(S020::Name {
        kind: "function",
        example: "function void save()",
    })
}

/// `S020`, at `found`, a word or a sign that doesn't fit there.
pub(crate) fn leftover(found: &str) -> Expected {
    error(S020::Leftover {
        found: NoteId::Quoted.with([found]),
    })
}

/// `S020`, where `missing`, a sign, should be right behind `word`. `laros fix` writes it.
pub(crate) fn no_sign(missing: &str, word: &str) -> Expected {
    error(S020::Bracket {
        missing,
        place: NoteId::AfterWord.with([word]),
    })
}

/// `S065`, where a name should be behind `sign`.
pub(crate) fn no_name_after(sign: &str) -> Expected {
    error(S065::Value {
        sign,
        what: NoteId::MissingName,
    })
}

/// `S085`, at the name of `declared`, a variable as far as that name. `value` is the empty one of its type, if it
/// has one: the quick fix writes it, which is a guess.
pub(crate) fn no_value(declared: &str, value: Option<&str>) -> Expected {
    let words = ["mut ", "derived ", "mount "];
    let takes_mut = !words.iter().any(|word| declared.starts_with(word));
    no_value_where(takes_mut, declared, value)
}

/// [`no_value`] for a constant at the top of a file, which can't have a `mut`.
pub(crate) fn no_value_at_the_top(declared: &str, value: Option<&str>) -> Expected {
    no_value_where(false, declared, value)
}

fn no_value_where(takes_mut: bool, declared: &str, value: Option<&str>) -> Expected {
    let (before, name) = declared.rsplit_once(' ').expect("a type and a name");
    let example = format!("{declared} = {}", value.unwrap_or("…"));
    let expected = match (takes_mut, before.ends_with('?')) {
        (true, false) => error(S085::Plain { name, example }),
        (false, false) => error(S085::Mut { name, example }),
        (true, true) => error(S085::Nullable { name, example }),
        (false, true) => error(S085::MutAndNullable { name, example }),
    };
    match value {
        Some(value) => expected
            .rewritten_behind(&format!(" = {value}"))
            .that_some_mean(),
        None => expected,
    }
}
