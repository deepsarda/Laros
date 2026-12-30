//! Printing a message's holes: quoted code and places come from a [`Source`], and print `…`
//! with none (`NoSource`); text from the project never prints a character that is invisible or
//! breaks the message's line, which is named by its code point instead (Language specification
//! → Lexical structure: "An invisible one is named by its code point", like `U+00A0`).

use std::time::Duration;

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{
    Anchor, Arg, Message, MessageLine, NoSource, ShownCode, Source,
    messages::{F006, T008, T010, T011},
};

/// A source that quotes and places every anchor as the text it was built with.
struct Fixed {
    quote: Option<&'static str>,
    place: Option<&'static str>,
}

impl Source for Fixed {
    fn quote(&self, _anchor: &Anchor, line: MessageLine) -> Option<ShownCode> {
        self.quote.map(|code| ShownCode::of(code, line))
    }

    fn place(&self, _anchor: &Anchor) -> Option<String> {
        self.place.map(str::to_owned)
    }
}

fn anchor() -> Anchor {
    Anchor::Syntax {
        file: FilePath::new("lib/a.lr").unwrap(),
        range: TextRange::new(3.into(), 7.into()),
    }
}

/// `F006` about `toggle`, which is declared at the [anchor], with the whole place where it says a line.
fn not_yet() -> Message {
    F006 {
        name: "toggle",
        line: Arg::At(anchor()),
    }
    .into()
}

#[test]
fn with_no_source_a_quote_and_a_place_print_an_ellipsis() {
    assert_eq!(
        Arg::Quote(anchor()).print(&NoSource, MessageLine::First),
        "…"
    );
    assert_eq!(Arg::At(anchor()).print(&NoSource, MessageLine::First), "…");
    assert_eq!(
        not_yet().text(&NoSource),
        "`toggle` doesn't exist yet on this line, because you only make it on line …"
    );
}

/// A table's sentence has an `a`, and doesn't know which word comes behind it.
#[test]
fn an_a_in_front_of_a_hole_is_an_where_its_word_starts_with_the_sound_of_a_vowel() {
    let an = [
        "Action<string, void>",
        "Event",
        "Instant?",
        "Order",
        "Unlisted",
        "Upload",
    ];
    let a = ["() => void", "Money<Eur>", "Unique", "Unit", "Url", "User"];
    for (article, words) in [("an", an), ("a", a)] {
        for found in words {
            let expected = "string";
            assert_eq!(
                Message::from(T010::Mismatch { found, expected }).text(&NoSource),
                format!("Expected `string`, and this is {article} `{found}`")
            );
        }
    }
    // Each hole has its own.
    let compared = |left, right| {
        let op = "==";
        Message::from(T011::Comparison { op, left, right }).text(&NoSource)
    };
    assert_eq!(
        compared("Order", "User"),
        "Can't compare an `Order` and a `User` with `==`"
    );
    assert_eq!(
        compared("User", "Order"),
        "Can't compare a `User` and an `Order` with `==`"
    );
    // At the start of a sentence, and in the help.
    assert_eq!(
        Message::from(T008::Record { name: "Item" }).text(&NoSource),
        "An `Item` always holds another `Item`, so no value of it could ever be finished"
    );
    assert_eq!(
        Message::from(T008::Union { name: "Item" }).help(&NoSource),
        "Add a case that doesn't hold an `Item`, or make a case field nullable or a list."
    );
}

/// In whole seconds where it is some, and never in minutes.
#[test]
fn a_duration_prints_in_seconds_or_in_milliseconds() {
    for (millis, printed) in [
        (0, "0 s"),
        (250, "250 ms"),
        (1_500, "1500 ms"),
        (5_000, "5 s"),
        (60_000, "60 s"),
    ] {
        let duration = Arg::Duration(Duration::from_millis(millis));
        assert_eq!(duration.print(&NoSource, MessageLine::First), printed);
    }
}

/// The place is printed as the source gives it, in the first line and in the help.
#[test]
fn through_a_source_a_place_prints_as_the_source_places_it() {
    let source = Fixed {
        quote: None,
        place: Some("basket.component.lr:5"),
    };
    assert_eq!(
        not_yet().text(&source),
        "`toggle` doesn't exist yet on this line, because you only make it on line basket.component.lr:5"
    );
    assert_eq!(
        not_yet().help(&source),
        "Move line basket.component.lr:5 up, so that it comes before this one."
    );
    // A source with no place for the anchor (a node that's gone) prints the ellipsis too.
    let gone = Fixed {
        quote: None,
        place: None,
    };
    assert_eq!(Arg::At(anchor()).print(&gone, MessageLine::First), "…");
}

/// A tab, a NUL, a zero-width space, a byte-order mark, a right-to-left override, a line separator, an
/// em space, an ideographic space, a soft hyphen, an Arabic letter mark, a Hangul filler and a tag in
/// quoted code each print as their code point; an ordinary space, letters past ASCII and the selector
/// that makes a heart an emoji print as they are.
#[test]
fn invisible_characters_in_quoted_code_are_named_by_code_point() {
    let cases = [
        ("a\tb", "aU+0009b"),
        ("a\0b", "aU+0000b"),
        ("a\u{200B}b", "aU+200Bb"),
        ("\u{FEFF}ab", "U+FEFFab"),
        ("a\u{202E}b", "aU+202Eb"),
        ("a\u{2028}b", "aU+2028b"),
        ("a\u{2003}b", "aU+2003b"),
        ("a\u{3000}b", "aU+3000b"),
        ("a\u{00AD}b", "aU+00ADb"),
        ("a\u{061C}b", "aU+061Cb"),
        ("a\u{3164}b", "aU+3164b"),
        ("a\u{E0041}b", "aU+E0041b"),
        ("a b", "a b"),
        ("café “x”", "café “x”"),
        ("❤\u{FE0F}", "❤\u{FE0F}"),
    ];
    for (quoted, printed) in cases {
        let source = Fixed {
            quote: Some(quoted),
            place: None,
        };
        assert_eq!(
            Arg::Quote(anchor()).print(&source, MessageLine::First),
            printed,
            "{quoted:?}"
        );
    }
}

/// The spec's own example of an invisible character is the non-breaking space, `U+00A0`: in a
/// quote it reads as an ordinary space, so it's named too.
#[test]
fn a_non_breaking_space_in_quoted_code_is_named_by_code_point() {
    let source = Fixed {
        quote: Some("a\u{00A0}b"),
        place: None,
    };
    assert_eq!(
        Arg::Quote(anchor()).print(&source, MessageLine::First),
        "aU+00A0b"
    );
}

/// Code can be as long as its file. An error quotes 100 characters of it, and its help, whose code people copy,
/// has room for 300. A `…` says that there was more, so there's none where all of it stands there.
#[test]
fn code_with_one_character_more_than_a_line_has_room_for_ends_in_an_ellipsis() {
    for (line, most) in [(MessageLine::First, 100), (MessageLine::Fix, 300)] {
        let fits = "é".repeat(most);
        let print = |text: &str| Arg::Text(text.to_owned().into()).print(&NoSource, line);
        assert_eq!(print(&fits), fits);
        assert_eq!(print(&format!("{fits}é")), format!("{fits}…"));
    }
}

/// A place is text from the project too: a folder named with a tab prints it by code point.
#[test]
fn invisible_characters_in_a_place_are_named_by_code_point() {
    let source = Fixed {
        quote: None,
        place: Some("lib/a\tb.lr:3"),
    };
    assert_eq!(
        Arg::At(anchor()).print(&source, MessageLine::First),
        "lib/aU+0009b.lr:3"
    );
}
