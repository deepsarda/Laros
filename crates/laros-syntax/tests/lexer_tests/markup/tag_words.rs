//! What a tag holds besides its names: a word that starts none of a tag's own tokens, a word in
//! quotes a tag doesn't take, and a comment written as JavaScript writes one. The lexer gives each
//! as one piece, whole, so the parser can give one mistake one error over all of it.

use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind};

use crate::{LexDiag, StreamItem, at, ldiag, lex_all_in_mode, lex_diags, tok, triv};

/// Lexes each input in Tag mode and checks its whole stream, and that nothing in it is an error of
/// the lexer's: what a word means in a tag is the parser's to say.
#[track_caller]
fn assert_tag_items(cases: &[(&str, &[StreamItem<'_>])]) {
    for (input, expected) in cases {
        let (items, errors) = lex_all_in_mode(Mode::Tag, input);
        assert_eq!(items, *expected, "of {input:?}");
        assert_eq!(lex_diags(input, &errors), [], "of {input:?}");
    }
}

/// `text`, a word of a tag that starts none of its tokens.
fn word(text: &str) -> StreamItem<'_> {
    tok(SyntaxKind::ATTR_TEXT, text, false)
}

fn name(text: &str) -> StreamItem<'_> {
    tok(SyntaxKind::ATTR_NAME, text, false)
}

fn space() -> StreamItem<'static> {
    triv(SyntaxKind::WHITESPACE, " ")
}

/// The `//` or `/*` at `range` of `input`, with the comment its safe fix writes.
fn refused_comment(input: &str, text: &str, rewritten: &str) -> LexDiag {
    ldiag(
        Code::S003,
        at(input, text, 0),
        text,
        &format!(
            "`{}` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
            &text[..2]
        ),
        "Put the text between <!-- and -->. `laros fix` does this.",
    )
    .safe(rewritten)
}

/// An invisible character pasted into a tag is an error of its own, and no part of a word: the
/// attribute behind it is read (Language specification → Lexical structure → Source text).
#[test]
fn an_invisible_character_is_one_error_and_the_name_behind_it_is_read() {
    for ch in ['\u{200b}', '\u{61c}', '\u{202e}', '\u{fff9}', '\u{e0041}'] {
        let (input, ch) = (format!("{ch}class"), ch.to_string());
        let (items, errors) = lex_all_in_mode(Mode::Tag, &input);
        let expected = [triv(SyntaxKind::ERROR_CHAR, &ch), name("class")];
        assert_eq!(items, expected, "of {input:?}");
        let code_point = u32::from(ch.chars().next().unwrap());
        let error = ldiag(
            Code::S038,
            0..ch.len(),
            &ch,
            &format!("U+{code_point:04X}, an invisible character, can't stand in code"),
            "Remove it.",
        );
        assert_eq!(lex_diags(&input, &errors), [error], "of {input:?}");
    }
}

#[test]
fn a_word_of_other_characters_is_one_token_up_to_white_space() {
    assert_tag_items(&[
        ("/a.png x", &[word("/a.png"), space(), name("x")]),
        ("5 #b", &[word("5"), space(), word("#b")]),
        (
            "...props\tx",
            &[
                word("...props"),
                triv(SyntaxKind::WHITESPACE, "\t"),
                name("x"),
            ],
        ),
        (
            "50%\nx",
            &[
                word("50%"),
                triv(SyntaxKind::NEWLINE, "\n"),
                tok(SyntaxKind::ATTR_NAME, "x", true),
            ],
        ),
        (
            "50%\r\nx",
            &[
                word("50%"),
                triv(SyntaxKind::NEWLINE, "\r\n"),
                tok(SyntaxKind::ATTR_NAME, "x", true),
            ],
        ),
        ("[1, 2]", &[word("[1,"), space(), word("2]")]),
        // A letter starts a name, and the characters after it that no name holds are a word.
        ("a.png?b", &[name("a"), word(".png?b")]),
        ("😀x y", &[word("😀x"), space(), name("y")]),
    ]);
}

#[test]
fn a_word_of_other_characters_ends_before_a_tags_own_token() {
    assert_tag_items(&[
        ("5%>", &[word("5%"), tok(SyntaxKind::GT, ">", false)]),
        (
            "/a/>",
            &[word("/a"), tok(SyntaxKind::SLASH_GT, "/>", false)],
        ),
        // A `/` alone is part of the word.
        ("/a/b/c", &[word("/a/b/c")]),
        (
            "5<b",
            &[word("5"), tok(SyntaxKind::LT, "<", false), name("b")],
        ),
        (
            "5</b",
            &[word("5"), tok(SyntaxKind::LT_SLASH, "</", false), name("b")],
        ),
        (
            ".a=b",
            &[word(".a"), tok(SyntaxKind::EQ, "=", false), name("b")],
        ),
        (
            "5\"b",
            &[
                word("5"),
                tok(SyntaxKind::STRING_OPEN, "\"", false),
                name("b"),
            ],
        ),
        (
            "${b",
            &[word("$"), tok(SyntaxKind::L_BRACE, "{", false), name("b")],
        ),
        (
            "5@{b",
            &[word("5"), tok(SyntaxKind::AT_BRACE, "@{", false), name("b")],
        ),
        // An `@` with no `{` after it switches to nothing in a tag.
        ("5@b", &[word("5@b")]),
    ]);
}

#[test]
fn a_word_in_quotes_a_tag_does_not_take_runs_to_its_closing_quote() {
    assert_tag_items(&[
        ("'a b' c", &[word("'a b'"), space(), name("c")]),
        ("''c", &[word("''"), name("c")]),
        // Everything between the quotes is the word's, a `>` and a `=` too.
        (
            "'a > b = \"c\"'>",
            &[word("'a > b = \"c\"'"), tok(SyntaxKind::GT, ">", false)],
        ),
        ("`a ${b}` c", &[word("`a ${b}`"), space(), name("c")]),
        ("“a b” c", &[word("“a b”"), space(), name("c")]),
        ("‘a b’ c", &[word("‘a b’"), space(), name("c")]),
        // A quote typed as `"` closes the typographic one an editor put before it.
        ("“a b\" c", &[word("“a b\""), space(), name("c")]),
        // Another kind of quote doesn't close it.
        ("'a \"b` c'", &[word("'a \"b` c'")]),
    ]);
}

#[test]
fn a_quote_with_no_closing_one_on_its_line_is_part_of_an_ordinary_word() {
    assert_tag_items(&[
        ("'a b", &[word("'a"), space(), name("b")]),
        ("`a>", &[word("`a"), tok(SyntaxKind::GT, ">", false)]),
        (
            "'a\nb'",
            &[
                word("'a"),
                triv(SyntaxKind::NEWLINE, "\n"),
                tok(SyntaxKind::ATTR_NAME, "b", true),
                word("'"),
            ],
        ),
        (
            "“a\r\nb”",
            &[
                word("“a"),
                triv(SyntaxKind::NEWLINE, "\r\n"),
                tok(SyntaxKind::ATTR_NAME, "b", true),
                word("”"),
            ],
        ),
    ]);
}

#[test]
fn a_double_slash_in_a_tag_is_one_error_and_ends_at_its_line() {
    let input = "a // b c\nd";
    let (items, errors) = lex_all_in_mode(Mode::Tag, input);
    assert_eq!(
        items,
        [
            name("a"),
            space(),
            triv(SyntaxKind::COMMENT, "// b c"),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::ATTR_NAME, "d", true),
        ]
    );
    assert_eq!(
        lex_diags(input, &errors),
        [refused_comment(input, "// b c", "<!-- b c -->")]
    );
}

#[test]
fn a_double_slash_in_a_tag_leaves_the_tags_end_on_its_line() {
    let input = "a // b>";
    let (items, errors) = lex_all_in_mode(Mode::Tag, input);
    assert_eq!(
        items,
        [
            name("a"),
            space(),
            triv(SyntaxKind::COMMENT, "// b"),
            tok(SyntaxKind::GT, ">", false),
        ]
    );
    assert_eq!(
        lex_diags(input, &errors),
        [refused_comment(input, "// b", "<!-- b -->")]
    );
}

#[test]
fn a_closed_slash_star_in_a_tag_is_one_error_over_all_of_it() {
    // The line break in it counts for the token after it, as one outside a comment does.
    let input = "a /* b\nc */ d";
    let (items, errors) = lex_all_in_mode(Mode::Tag, input);
    assert_eq!(
        items,
        [
            name("a"),
            space(),
            triv(SyntaxKind::COMMENT, "/* b\nc */"),
            space(),
            tok(SyntaxKind::ATTR_NAME, "d", true),
        ]
    );
    assert_eq!(
        lex_diags(input, &errors),
        [refused_comment(input, "/* b\nc */", "<!-- b\nc -->")]
    );
}

#[test]
fn a_slash_star_left_open_in_a_tag_ends_at_its_line() {
    let input = "a /* b\nc";
    let (items, errors) = lex_all_in_mode(Mode::Tag, input);
    assert_eq!(
        items,
        [
            name("a"),
            space(),
            triv(SyntaxKind::COMMENT, "/* b"),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::ATTR_NAME, "c", true),
        ]
    );
    // Where it was meant to end is a guess, so nothing is rewritten.
    assert_eq!(
        lex_diags(input, &errors),
        [ldiag(
            Code::S041,
            at(input, "/* b", 0),
            "/* b",
            "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
            "Put the text between <!-- and -->, and close it with --> where the comment ends.",
        )]
    );
}

#[test]
fn a_comment_in_a_tag_is_trivia_and_no_error() {
    let input = "a <!-- 'b> // c --> d";
    let (items, errors) = lex_all_in_mode(Mode::Tag, input);
    assert_eq!(
        items,
        [
            name("a"),
            space(),
            triv(SyntaxKind::COMMENT, "<!-- 'b> // c -->"),
            space(),
            name("d"),
        ]
    );
    assert_eq!(lex_diags(input, &errors), []);
}
