//! Where a comment ends. `<!-- -->` comments nest, so one ends with the `-->` that's its own, and one
//! without runs to the end of the file (Language specification → Lexical structure → Comments). A `/*`
//! ends with the next `*/`, as in JavaScript, and holds no other.
//!
//! A comment that ends behind the line of the hole it stands in is the parser's to cut, in
//! `parser_tests/recovery/comments_open_in_a_hole.rs`.

use laros_base::TextSize;
use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind, lex};

use crate::{LexDiag, StreamItem, at, ldiag, lex_all_in_mode, lex_diags, test_file, tok, triv};

fn comment(text: &str) -> StreamItem<'_> {
    triv(SyntaxKind::COMMENT, text)
}

fn space() -> StreamItem<'static> {
    triv(SyntaxKind::WHITESPACE, " ")
}

fn name(text: &str) -> StreamItem<'_> {
    tok(SyntaxKind::NAME, text, false)
}

/// Lexes the text of `items`, all of them in a row, and checks that it's read as they are, with
/// exactly the errors `expected` gives for it.
#[track_caller]
fn assert_code(items: &[StreamItem<'_>], expected: impl Fn(&str) -> Vec<LexDiag>) {
    let input: String = items.iter().map(|item| item.text).collect();
    let (found, errors) = lex_all_in_mode(Mode::Code, &input);
    assert_eq!(found, items, "of {input:?}");
    assert_eq!(lex_diags(&input, &errors), expected(&input), "of {input:?}");
}

/// The error at the `nth` `<!--` of `input`, which nothing closes.
fn never_closed(input: &str, nth: usize) -> LexDiag {
    ldiag(
        Code::S004,
        at(input, "<!--", nth),
        "<!--",
        "this <!-- is never closed, so the comment runs to the end of the file",
        "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.",
    )
}

/// The error at the `nth` `-->` of `input`, which closes nothing.
fn closes_nothing(input: &str, nth: usize) -> LexDiag {
    ldiag(
        Code::S005,
        at(input, "-->", nth),
        "-->",
        "--> ends a comment, and no comment is open here",
        "Remove it, or add the <!-- it was meant to close.",
    )
}

/// The error over the comment `written` of `input`, with the comment that its safe fix writes.
fn block(input: &str, written: &str, in_laros: &str) -> LexDiag {
    ldiag(
        Code::S003,
        at(input, written, 0),
        written,
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->. `laros fix` does this.",
    )
    .safe(in_laros)
}

/// The error over the comment `written` of `input`, which nothing closes.
fn open_block(input: &str, written: &str) -> LexDiag {
    ldiag(
        Code::S041,
        at(input, written, 0),
        written,
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->, and close it with --> where the comment ends.",
    )
}

/// The error over the comment `written` of `input`, which holds a `<!--` or a `-->`.
fn holds_a_mark(input: &str, written: &str) -> LexDiag {
    ldiag(
        Code::S042,
        at(input, written, 0),
        written,
        &format!(
            "`{}` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
            &written[..2]
        ),
        "Put the text between <!-- and -->, without the <!-- or --> it holds: inside a comment, those open or end one.",
    )
}

#[test]
fn a_comment_ends_where_it_and_each_one_inside_it_is_closed() {
    for text in [
        "<!-- a <!-- b --> c <!-- d <!-- e --> --> f -->",
        "<!--<!---->-->",
        "<!---->",
        // The `>` closes nothing without two dashes of its own, and a third one is the comment's.
        "<!--->a-->",
        "<!-- a --->",
        // Neither opens another.
        "<!-- a <!- b <! -- c -->",
        // JavaScript's marks are text here, and close and open nothing.
        "<!-- /* a -->",
    ] {
        assert_code(&[comment(text), name("z")], |_| Vec::new());
    }
}

#[test]
fn each_comment_on_a_line_has_its_own_end() {
    assert_code(
        &[
            comment("<!-- a -->"),
            space(),
            comment("<!-- b <!-- c --> -->"),
            comment("<!-- d -->"),
            name("e"),
            space(),
            comment("/* f */"),
            comment("/* g */"),
            space(),
            comment("<!-- h -->"),
            name("i"),
        ],
        |input| {
            vec![
                block(input, "/* f */", "<!-- f -->"),
                block(input, "/* g */", "<!-- g -->"),
            ]
        },
    );
}

/// A `-->` too many is an error where it stands. The comments before and behind it end as they do
/// without it, open ones too.
#[test]
fn a_stray_comment_close_ends_no_other_comment() {
    let stray = || comment("-->");
    assert_code(
        &[stray(), space(), comment("<!-- a -->"), name("b")],
        |input| vec![closes_nothing(input, 0)],
    );
    assert_code(
        &[
            comment("<!-- a -->"),
            stray(),
            stray(),
            space(),
            comment("<!-- b <!-- c --> -->"),
            name("d"),
        ],
        |input| vec![closes_nothing(input, 1), closes_nothing(input, 2)],
    );
    assert_code(
        &[stray(), space(), comment("<!-- a <!-- b --> c")],
        |input| vec![closes_nothing(input, 0), never_closed(input, 0)],
    );
}

/// What a comment of JavaScript's holds is no comment of its own.
#[test]
fn a_comment_mark_inside_a_javascript_comment_opens_and_closes_nothing_behind_it() {
    for written in ["/* <!-- */", "/* --> */"] {
        assert_code(
            &[comment(written), space(), comment("<!-- a -->"), name("b")],
            |input| vec![holds_a_mark(input, written)],
        );
    }
    let line = "// <!--";
    assert_code(
        &[
            comment(line),
            triv(SyntaxKind::NEWLINE, "\n"),
            comment("<!-- a -->"),
            tok(SyntaxKind::NAME, "b", true),
        ],
        |input| vec![holds_a_mark(input, line)],
    );
}

/// The star of `/*` is no part of its `*/`, so `/*/` closes nothing.
#[test]
fn a_block_comment_ends_with_the_next_close_that_has_a_star_of_its_own() {
    for (written, in_laros) in [
        ("/*/ a */", "<!-- / a -->"),
        ("/* a /* b */", "<!-- a /* b -->"),
        ("/* a **/", "<!-- a * -->"),
    ] {
        assert_code(&[comment(written), name("z")], |input| {
            vec![block(input, written, in_laros)]
        });
    }
    for written in ["/*/", "/*/ a", "/* a * /"] {
        assert_code(&[comment(written)], |input| {
            vec![open_block(input, written)]
        });
    }
}

/// Checks what stands before the next token from byte `start` of `input` on, that token, and the errors.
#[track_caller]
fn assert_read_from(
    start: usize,
    input: &str,
    before: &[StreamItem<'_>],
    token: &str,
    expected: &[LexDiag],
) {
    let lexed = lex(
        &test_file(),
        Mode::Code,
        input,
        TextSize::try_from(start).unwrap(),
    );
    let mut end = start;
    let mut found = Vec::new();
    for piece in &lexed.trivia {
        let from = end;
        end += usize::from(piece.len);
        found.push(triv(piece.kind, &input[from..end]));
    }
    assert_eq!(found, before, "of {input:?} from {start}");
    let next = &input[end..end + usize::from(lexed.token.len)];
    assert_eq!(
        (lexed.token.kind, next),
        (SyntaxKind::NAME, token),
        "of {input:?} from {start}"
    );
    assert_eq!(
        lex_diags(input, &lexed.errors),
        expected,
        "of {input:?} from {start}"
    );
}

/// A look ahead may start anywhere, inside a comment too. What's there ends as if nothing stood before.
#[test]
fn a_comment_read_from_the_middle_of_another_one_ends_with_its_own_close() {
    let two = "<!-- a <!-- b --> c --> d";
    assert_read_from(7, two, &[comment("<!-- b -->"), space()], "c", &[]);
    let three = "<!-- a <!-- b <!-- c --> --> d --> e";
    assert_read_from(
        7,
        three,
        &[comment("<!-- b <!-- c --> -->"), space()],
        "d",
        &[],
    );
    // The close of the one around it is a stray one from here.
    let innermost = [comment("<!-- c -->"), space(), comment("-->"), space()];
    assert_read_from(14, three, &innermost, "d", &[closes_nothing(three, 1)]);
    let open = "<!-- a <!-- b --> c";
    assert_read_from(7, open, &[comment("<!-- b -->"), space()], "c", &[]);

    let blocks = "/* a /* b */ c */ d";
    let inner = [comment("/* b */"), space()];
    let error = block(blocks, "/* b */", "<!-- b -->");
    assert_read_from(5, blocks, &inner, "c", &[error]);
    let block_in_nested = "<!-- /* a --> b */ c";
    let inner = "/* a --> b */";
    let error = holds_a_mark(block_in_nested, inner);
    assert_read_from(
        5,
        block_in_nested,
        &[comment(inner), space()],
        "c",
        &[error],
    );
    let nested_in_block = "/* a <!-- b */ c --> d";
    let inner = [comment("<!-- b */ c -->"), space()];
    assert_read_from(5, nested_in_block, &inner, "d", &[]);
}

#[test]
fn a_comment_ends_at_the_same_place_in_every_mode_that_has_comments() {
    let input = "<!-- a <!-- b -->\n c -->";
    for mode in [
        Mode::Code,
        Mode::Tag,
        Mode::Content,
        Mode::Css,
        Mode::DesignToken,
    ] {
        let (items, errors) = lex_all_in_mode(mode, input);
        assert_eq!(items, [comment(input)], "in {mode:?}");
        assert_eq!(errors, [], "in {mode:?}");
        let open = &input[..input.len() - 1];
        let (items, errors) = lex_all_in_mode(mode, open);
        assert_eq!(items, [comment(open)], "in {mode:?}");
        assert_eq!(
            lex_diags(open, &errors),
            [never_closed(open, 0)],
            "in {mode:?}"
        );
    }
}
