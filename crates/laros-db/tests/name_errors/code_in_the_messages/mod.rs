//! What an error says to write is code of Laros. "Code it tells you to write stands there whole"
//! (Compiler → 12. Diagnostics → How a message's text is put together, step 4), and people copy it: a
//! message that shows a form with a mistake in it leads from one error to the next.
//!
//! So each row here is a mistake with one error, and the code comes out of that error's own text, never
//! out of the row. The row puts it in a program, with real code in place of each `…`, and there it has
//! no error. A message with code that its row doesn't have fails, and so does a message of these tables
//! with no row.
//!
//! Name lookup doesn't look into a module, so nothing here shows that `math.floor` is there.

mod classes;
mod settings;
mod values;

use std::collections::BTreeSet;

use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::{Arg, Code, Message, NoSource, NoteId, messages::S020};

use crate::fp;

/// A file's path, and its text with `§` for the code that's tried out.
type Place = (&'static str, &'static str);

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// A top-level declaration, the only one of its file.
const FILE: Place = (LR, "§\n");

const STATEMENT: Place = (
    LR,
    "record Point { number x; number y }\nfunction void go(number a, number b, boolean done, string s, List<number> xs, string? maybe, Point p, Map<string, number> m, Bytes bytes, Url url) {\n  §\n}\n",
);

const VALUE: Place = (
    LR,
    "record Point { number x; number y }\nfunction void go(number a, number b, boolean done, string s, List<number> xs, string? maybe, Point p, Map<string, number> m, Bytes bytes, Url url) {\n  log.info(§)\n}\n",
);

const IN_A_COMPONENT: Place = (
    COMPONENT,
    "component C(number a, number b) {\n  §\n  <p>@{a + b}</p>\n}\n",
);

/// A store beside every program, for the code that reads one.
const THEME: (&str, &str) = (
    "lib/theme.store.lr",
    "store Theme { mut string name = \"a\" }\n",
);

/// The settings beside every program, with a variable to read.
const CONFIG: (&str, &str) = ("app.config.lr", "config {\n  env { string apiKey }\n}\n");

/// A piece of code in an error's advice.
enum Piece {
    /// What to write: the piece as the advice has it, and a program that has it.
    Write(&'static str, Place, &'static str),
    /// The other language's own code, which the piece before it stands for: the `count.current` of
    /// "`count` for `count.current`". Or a word that the piece behind it has in it.
    Theirs(&'static str),
}

use Piece::{Theirs, Write};

/// A mistake with one error, and each piece of code in its advice, in order.
struct Row {
    code: Code,
    place: Place,
    mistake: &'static str,
    pieces: &'static [Piece],
}

const fn row(code: Code, place: Place, mistake: &'static str, pieces: &'static [Piece]) -> Row {
    Row {
        code,
        place,
        mistake,
        pieces,
    }
}

/// An error, as far as it matters here.
struct Told {
    code: Code,
    /// Whether it's the row of a name in the table of words.
    is_of_a_word: bool,
    message: String,
    fix: String,
    /// The names of its message and of the notes in it.
    sentences: Vec<String>,
}

fn notes_in(args: &[Arg], sentences: &mut Vec<String>) {
    for arg in args {
        if let Arg::Note(note, inside) = arg {
            sentences.push(format!("{note:?}"));
            notes_in(inside, sentences);
        }
    }
}

/// The errors of a program that is `code` in its `place`.
fn errors_of((path, text): Place, code: &str) -> Vec<Told> {
    let mut db = LarosDb::default();
    db.set_file(fp(THEME.0), THEME.1);
    db.set_file(fp(CONFIG.0), CONFIG.1);
    db.set_file(fp(path), text.replace('§', code).as_str());
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    let locate = laros_db::DbLocate::new(&db);
    let told = |d: &laros_diagnostics::Diagnostic| {
        let mut sentences = vec![d.message.name()];
        notes_in(d.message.args(), &mut sentences);
        Told {
            code: d.code(),
            is_of_a_word: d.message.row().is_some(),
            message: d.message.text(&locate),
            fix: d.message.help(&locate),
            sentences,
        }
    };
    let found = front_end_diagnostics(&db, file);
    found.iter().filter(|d| !d.repeats).map(told).collect()
}

/// Every piece of code in `advice`: what stands in backquotes, and what stands without them after a
/// `like`, to the end.
fn pieces_of(advice: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut rest = advice;
    loop {
        let quoted = rest.find('`');
        let like = rest
            .find("like ")
            .filter(|&at| !rest[at + 5..].starts_with('`'));
        match (quoted, like) {
            (Some(open), like) if like.is_none_or(|like| open < like) => {
                let inside = &rest[open + 1..];
                let close = inside.find('`').expect("a second backquote");
                pieces.push(&inside[..close]);
                rest = &inside[close + 1..];
            }
            (_, Some(like)) => {
                pieces.push(rest[like + 5..].trim_end_matches('.'));
                return pieces;
            }
            (_, None) => return pieces,
        }
    }
}

/// Whether `code` has `piece` in it, with some code of its own in place of each `…` or `...`.
fn has_piece(code: &str, piece: &str) -> bool {
    let piece = piece.replace("...", "…");
    let parts: Vec<&str> = piece.split('…').collect();
    let in_a_name = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let first = parts[0];
    code.match_indices(first).any(|(at, _)| {
        // `is` isn't in `this`.
        let starts = !in_a_name(first.chars().next()) || !in_a_name(code[..at].chars().next_back());
        let mut rest = &code[at + first.len()..];
        let ends = parts.len() > 1
            || !in_a_name(first.chars().next_back())
            || !in_a_name(rest.chars().next());
        let holds_the_others = parts[1..].iter().all(|part| {
            let found = rest.find(part);
            if let Some(at) = found {
                rest = &rest[at + part.len()..];
            }
            found.is_some()
        });
        starts && ends && holds_the_others
    })
}

/// What's wrong with a piece that its row tries out: the program doesn't have it, or has an error.
fn wrong_with(piece: &str, place: Place, code: &str) -> Option<String> {
    if !has_piece(code, piece) {
        return Some(format!("`{code}` doesn't have `{piece}` in it"));
    }
    let left: Vec<String> = errors_of(place, code)
        .iter()
        .map(|e| format!("{:?}: {}", e.code, e.message))
        .collect();
    (!left.is_empty()).then(|| format!("`{piece}`, written as `{code}`, has {left:?}"))
}

/// What's wrong with `row`, and the sentences its error is put together from.
fn try_out(row: &Row) -> (Vec<String>, Vec<String>) {
    let mut found = errors_of(row.place, row.mistake);
    // A name in it may have an error of its own, whose code `word_errors` tries out, and so may the capital
    // letter of the name that it declares. The one of the row is what people read of a declaration whose value
    // starts on the next line.
    found.retain(|e| e.code == row.code || !(e.is_of_a_word || e.code == Code::S106));
    let [told] = &found[..] else {
        let codes: Vec<Code> = found.iter().map(|e| e.code).collect();
        return (vec![format!("isn't one error: {codes:?}")], Vec::new());
    };
    let mut wrong = Vec::new();
    if told.code != row.code {
        wrong.push(format!("is {:?}: {}", told.code, told.message));
    }
    let of_the_row = row.pieces.iter().map(|piece| match piece {
        Write(piece, ..) | Theirs(piece) => *piece,
    });
    let of_the_row: Vec<&str> = of_the_row.collect();
    if pieces_of(&told.fix) != of_the_row {
        wrong.push(format!(
            "says {:?}, and the row has {of_the_row:?}",
            told.fix
        ));
    }
    for piece in row.pieces {
        if let Write(piece, place, code) = piece {
            wrong.extend(wrong_with(piece, *place, code));
        }
    }
    (wrong, told.sentences.clone())
}

/// Asserts that the code in the advice of each of `rows` is right once it's written, and that the errors
/// of the rows are put together from all the `sentences`. It lists every row and every sentence that isn't so.
#[track_caller]
fn assert_code_is_right(rows: &[&[Row]], sentences: &[String]) {
    let mut tried = BTreeSet::new();
    let mut wrong = Vec::new();
    for row in rows.iter().copied().flatten() {
        let (of_the_row, of_its_error) = try_out(row);
        wrong.extend(of_the_row.iter().map(|w| format!("{}: {w}", row.mistake)));
        tried.extend(of_its_error);
    }
    let missing = sentences.iter().filter(|name| !tried.contains(*name));
    wrong.extend(missing.map(|name| format!("no row has a message with {name}")));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The first note of the tables of names (API reference → 3.10 JavaScript globals and what replaces
/// them), and the first one behind them in the catalogue. The parser puts its messages together from
/// them. A name that's found nowhere has a row in the table of words, and `word_errors` tries out the
/// code of each.
const OF_THE_TABLES: (NoteId, NoteId) = (NoteId::UseListOrSet, NoteId::Quoted);

#[test]
fn every_note_for_a_name_of_another_language_writes_code_that_is_right() {
    let (first, end) = OF_THE_TABLES;
    let notes = NoteId::ALL
        .iter()
        .filter(|note| (first..end).contains(note))
        .map(|note| format!("{note:?}"))
        .filter(|note| !OF_THE_SETTINGS.contains(&note.as_str()));
    let notes: Vec<String> = notes.collect();
    assert_code_is_right(&[classes::ROWS, values::ROWS], &notes);
}

/// The sentences of the errors about the files with one block, `app.config.lr` and `tokens.lr`.
const OF_THE_SETTINGS: [&str; 12] = [
    "S190.config",
    "S190.config-with-a-sign",
    "S190.config-and-something-else",
    "S190.second-config",
    "S190.tokens",
    "S190.second-tokens",
    "G001.other-tools-name",
    "G001.none-like-it",
    "G001.only-one",
    "G004.setting",
    "G004.target-on-node",
    "G004.target-of-its-own",
];

#[test]
fn every_message_about_a_setting_writes_code_that_is_right() {
    assert_code_is_right(&[settings::ROWS], &OF_THE_SETTINGS.map(String::from));
}

/// The notes that say it for a call as a declaration's value, where it's more than one declaration.
const OF_A_VALUE: [NoteId; 7] = [
    NoteId::WriteItAndItsUses,
    NoteId::ReadItFromAStore,
    NoteId::WriteAtTheTop,
    NoteId::UseInstead,
    NoteId::WriteItsTypeAndValue,
    NoteId::WriteItsTypeAndUse,
    NoteId::WriteOnlyItsStatement,
];

#[test]
fn every_message_for_a_call_as_a_declarations_value_writes_code_that_is_right() {
    assert_code_is_right(&[values::ROWS], &OF_A_VALUE.map(|note| format!("{note:?}")));
}

/// The places say when code in them is wrong, and so does a row: `everyFrame { … }` was once in a
/// message.
#[test]
fn code_that_is_wrong_is_told() {
    for place in [FILE, STATEMENT, VALUE, IN_A_COMPONENT] {
        let found = errors_of(place, "wrong1(wrong2)");
        assert!(!found.is_empty(), "{place:?}");
    }
    let effect = "effect { everyFrame { log.info(a) } }";
    let says = Message::from(S020 {
        expected: NoteId::Quoted.with(["("]),
        found: NoteId::Quoted.with(["{"]),
        fix: "",
    });
    let left = [format!("S020: {}", says.text(&NoSource))];
    assert_eq!(
        wrong_with("everyFrame { … }", IN_A_COMPONENT, effect),
        Some(format!(
            "`everyFrame {{ … }}`, written as `{effect}`, has {left:?}"
        ))
    );
    // The right form doesn't stand for the wrong one.
    let right = "effect { everyFrame (Duration step) { log.info(step) } }";
    assert_eq!(
        wrong_with("everyFrame { … }", IN_A_COMPONENT, right),
        Some(format!("`{right}` doesn't have `everyFrame {{ … }}` in it"))
    );
    assert_eq!(
        wrong_with("everyFrame (Duration step) { … }", IN_A_COMPONENT, right),
        None
    );
}

#[test]
fn the_pieces_of_an_advice_are_what_stands_in_backquotes_or_after_like() {
    for (advice, pieces) in [
        ("Use the function by itself.", vec![]),
        ("Use `!`, like `!done`.", vec!["!", "!done"]),
        (
            "Write a `store`, like store Theme { … }.",
            vec!["store", "store Theme { … }"],
        ),
        ("Write a type, like mut … a.", vec!["mut … a"]),
    ] {
        assert_eq!(pieces_of(advice), pieces, "{advice}");
    }
}
