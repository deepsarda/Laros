//! Reading a file's bytes as source text (Language specification → Lexical structure → Source
//! text, "A file that isn't valid UTF-8"; Compiler → The front end → Errors the lexer finds):
//! each broken byte sequence reads as one U+FFFD by the WHATWG decoder's rule (the longest start
//! of a character that can't be finished is one U+FFFD), the rest reads as usual, and the first
//! bad byte is reported with its line, counted from 1 by the `\n`s before it.

use laros_base::{BadUtf8, SourceText, decode_source};

fn read(bytes: &[u8]) -> SourceText {
    decode_source(bytes)
}

fn bad(byte: u8, line: u32) -> Option<BadUtf8> {
    Some(BadUtf8 { byte, line })
}

#[test]
fn valid_utf8_reads_as_it_is_with_nothing_reported() {
    assert_eq!(
        read(b"page Home() {}\n"),
        SourceText {
            text: String::from("page Home() {}\n"),
            bad_utf8: None,
        }
    );
    // Characters of two, three and four bytes are whole, and a byte-order mark is text like
    // any other here: the lexer, not the decoder, decides what it is.
    assert_eq!(
        read("\u{feff}größe € 😀\n".as_bytes()),
        SourceText {
            text: String::from("\u{feff}größe € 😀\n"),
            bad_utf8: None,
        }
    );
    assert_eq!(
        read(b""),
        SourceText {
            text: String::new(),
            bad_utf8: None,
        }
    );
}

/// The spec's own example: "byte 0xE9 at line 4 isn't part of any character".
#[test]
fn a_latin1_byte_on_the_fourth_line_is_one_replacement_named_with_its_line() {
    assert_eq!(
        read(b"line1\nline2\nline3\npre\xE9post"),
        SourceText {
            text: String::from("line1\nline2\nline3\npre\u{FFFD}post"),
            bad_utf8: bad(0xE9, 4),
        }
    );
}

/// The first three bytes of a four-byte character, cut short, are one sequence that can't be
/// finished: one U+FFFD, not three.
#[test]
fn a_truncated_four_byte_character_is_one_replacement() {
    assert_eq!(
        read(b"a\xF0\x9F\x98b"),
        SourceText {
            text: String::from("a\u{FFFD}b"),
            bad_utf8: bad(0xF0, 1),
        }
    );
    // Cut short at the end of the file, and cut short right before a whole character.
    assert_eq!(
        read(b"a\xE2\x82"),
        SourceText {
            text: String::from("a\u{FFFD}"),
            bad_utf8: bad(0xE2, 1),
        }
    );
    assert_eq!(
        read(b"\xF0\x9F\x98\xF0\x9F\x98\x80"),
        SourceText {
            text: String::from("\u{FFFD}😀"),
            bad_utf8: bad(0xF0, 1),
        }
    );
}

/// A byte that can't start or continue a character there is a sequence of its own: two stray
/// continuation bytes are two U+FFFD, and so is an overlong `C0 AF` (`C0` starts nothing). The
/// start of a surrogate (`ED A0 80`) or of a code point past 10FFFF (`F4 90 80 80`) is broken at
/// its second byte, so each of its bytes is one U+FFFD.
#[test]
fn each_byte_no_character_can_hold_is_one_replacement() {
    let cases: [(&[u8], &str, u8); 4] = [
        (b"\x80\x80", "\u{FFFD}\u{FFFD}", 0x80),
        (b"\xC0\xAF", "\u{FFFD}\u{FFFD}", 0xC0),
        (b"\xED\xA0\x80", "\u{FFFD}\u{FFFD}\u{FFFD}", 0xED),
        (
            b"\xF4\x90\x80\x80",
            "\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}",
            0xF4,
        ),
    ];
    for (bytes, text, first) in cases {
        assert_eq!(
            read(bytes),
            SourceText {
                text: String::from(text),
                bad_utf8: bad(first, 1),
            },
            "{bytes:02X?}"
        );
    }
}

/// Only the first bad byte is named, on its own line; lines are counted by `\n`, so a `\r\n`
/// ends one line and a lone `\r` none.
#[test]
fn the_first_bad_byte_is_named_and_lines_are_counted_by_line_feeds() {
    assert_eq!(
        read(b"ok\r\n\xFFx\n\xFE"),
        SourceText {
            text: String::from("ok\r\n\u{FFFD}x\n\u{FFFD}"),
            bad_utf8: bad(0xFF, 2),
        }
    );
    assert_eq!(
        read(b"a\rb\r\xFF"),
        SourceText {
            text: String::from("a\rb\r\u{FFFD}"),
            bad_utf8: bad(0xFF, 1),
        }
    );
}
