//! Text in a list of statements that no statement takes: a run of tokens no statement starts with,
//! words left over on a line, and text where a body holds code. Each is one error node with one
//! error over it (Compiler → The front end → The parser → Recovery, rules 1 and 3).

use std::collections::BTreeMap;

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, NoteId, enough_to_show,
    messages::{S024, S077, S098},
};

use crate::SyntaxKind;
use crate::lexer::{Mode, is_address, range_usize, tag_name_len};
use crate::parser::Parser;
use crate::parser::ahead::{code_at, is_left_open, token_at};
use crate::parser::lines::first_line_of;
use crate::parser::stmt::choice_in_words::at_choice;
use crate::parser::stmt::misplaced::starts_value;
use crate::parser::stmt::{StmtList, at_stmt_start, contextual_stmt_at};

/// A run of tokens no statement starts with, from the cursor up to the list's recovery
/// set: its end, a `}`, a `;`, a word that starts a declaration or a statement, or a line
/// that can start one (Recovery, rules 1 and 3). It's one error node with one error over
/// the whole run, so `* * *` and `* foo bar` are one mistake each. A run that starts with
/// `,` on the line of a statement that parsed cleanly (`after_statement`) joins it to more,
/// as JavaScript's comma operator does: Laros has none, and its one error says so (`S098`).
///
/// The run never takes a bracket closing around the list (rule 2); a bracket the run opened
/// itself is the run's, and so is its close. What the run's tokens report on their own is
/// part of its one error, and so is an error the statement before said at its first token, where
/// it stopped: that one stands for the run.
pub(super) fn skip_junk_run(p: &mut Parser<'_>, end_tok: SyntaxKind, after_statement: bool) {
    let said = p.said_at_cursor();
    let joins = after_statement && p.at(SyntaxKind::COMMA) && !p.current_break_before();
    let m = p.start();
    let mut own = OwnBrackets::default();
    loop {
        own.read(p.current());
        p.bump_unit();
        if at_run_end(p, end_tok, &own) {
            break;
        }
    }
    if let Some(span) = m.span(p) {
        if said {
            p.cover(span);
        } else if joins {
            p.error_over(S098 {}, span);
        } else {
            let quoted = p.quote(first_line_of(p.text(), span));
            p.error_over(S077 { found: quoted }, span);
        }
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// The closes of the brackets a junk run opened and hasn't closed, innermost last, and how many
/// there are of each kind: a run may open any number, and asks of each of its tokens.
#[derive(Debug, Default)]
struct OwnBrackets {
    closes: Vec<SyntaxKind>,
    counts: BTreeMap<SyntaxKind, usize>,
}

impl OwnBrackets {
    /// Takes a token of the run: a close ends the innermost bracket it closes, and all inside that.
    fn read(&mut self, kind: SyntaxKind) {
        if let Some(close) = close_of(kind) {
            self.closes.push(close);
            *self.counts.entry(close).or_default() += 1;
        } else if self.wait_for(kind) {
            while let Some(close) = self.closes.pop() {
                if let Some(count) = self.counts.get_mut(&close) {
                    *count -= 1;
                }
                if close == kind {
                    break;
                }
            }
        }
    }

    /// Whether a token of `kind` closes one of them.
    fn wait_for(&self, kind: SyntaxKind) -> bool {
        self.counts.get(&kind).is_some_and(|&count| count > 0)
    }
}

/// The close of the bracket `kind` opens, if it opens one.
const fn close_of(kind: SyntaxKind) -> Option<SyntaxKind> {
    match kind {
        SyntaxKind::L_PAREN => Some(SyntaxKind::R_PAREN),
        SyntaxKind::L_BRACKET => Some(SyntaxKind::R_BRACKET),
        SyntaxKind::L_BRACE => Some(SyntaxKind::R_BRACE),
        _ => None,
    }
}

/// Whether a junk run ends at the cursor, with `own` the brackets it opened and hasn't closed. A
/// close of one of those is the run's; a close of a bracket open around the list never is (rule 2),
/// however many of its own the run has open.
fn at_run_end(p: &mut Parser<'_>, end_tok: SyntaxKind, own: &OwnBrackets) -> bool {
    if p.at(SyntaxKind::EOF) || (p.current_break_before() && at_stmt_start(p)) {
        return true;
    }
    if own.wait_for(p.current()) {
        return false;
    }
    p.at_enclosing_close_bracket()
        || (own.closes.is_empty()
            && (p.at(end_tok)
                || p.at(SyntaxKind::R_BRACE)
                || p.at(SyntaxKind::SEMI)
                || at_stmt_word(p)))
}

/// Whether a word that starts a declaration or a statement stands at the cursor: the body's
/// recovery set, besides `}` (Recovery, rule 1). A name or a value starts a statement too, but
/// only a line's first token is read as one: in the middle of a run, `foo` is part of it.
fn at_stmt_word(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::KW_IF
            | SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_MATCH
            | SyntaxKind::KW_RETURN
            | SyntaxKind::KW_BREAK
            | SyntaxKind::KW_CONTINUE
            | SyntaxKind::KW_FUNCTION
            | SyntaxKind::KW_MUT
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::AT
    ) || contextual_stmt_at(p).is_some()
}

/// Whether what's left at the cursor of a line whose statement has ended is only words, like the
/// `s` of `number x = 30 s` or the `per d` of `10 per d`: a name with nothing after it on the
/// line that a statement could go on with.
pub(super) fn at_leftover_words(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && contextual_stmt_at(p).is_none()
        && (ends_line(p, 1)
            || (p.nth(1) == SyntaxKind::NAME
                && !p.is_type_then_value_ident()
                && (ends_line(p, 2) || p.nth(2) == SyntaxKind::NAME)))
}

/// The words left over at the cursor, up to the line's end, as one error node. They're part of
/// the line's one error, so no name is looked up in them (Recovery, rule 3).
pub(super) fn skip_leftover_words(p: &mut Parser<'_>) {
    let m = p.start();
    while !p.at_line_item_end() {
        p.skip_construct();
    }
    m.complete_unless_empty(p, SyntaxKind::ERROR);
}

/// Whether a word stands at the cursor before a value on its line that isn't its own, as in `print
/// user.name`: no statement starts so. An `@{ }` holds a value, so in one a word before a last word
/// is that value, and the other is what's left over.
pub(super) fn at_word_before_value(p: &mut Parser<'_>, list: StmtList) -> bool {
    p.at(SyntaxKind::NAME)
        && !p.nth_break_before(1)
        && !p.nth_is_contiguous_with_prev(1)
        && starts_value(p.nth(1))
        && p.nth(1) != SyntaxKind::BANG
        && !(list == StmtList::Insertion && p.nth(1) == SyntaxKind::NAME && ends_line(p, 2))
}

/// Whether a word with an apostrophe stands at the cursor, as in `it's fine`: the lexer reads a
/// string left open at its line.
pub(super) fn at_apostrophe(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::BAD_STRING
        && p.nth_is_contiguous_with_prev(1)
        && p.nth_text(1).starts_with('\'')
        && is_left_open(p.nth_text(1))
}

/// The line of words at the cursor, up to its end, as one error node. Its quote has the one error.
pub(super) fn skip_words_with_apostrophe(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let text = p.current_range();
    p.bump();
    p.note_broken_string(text);
    m.complete(p, SyntaxKind::ERROR);
}

/// The word at the cursor as an error node with no error of its own, so it isn't looked up: the
/// value after it, which starts another statement on its line, has the line's one error.
pub(super) fn skip_word(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::ERROR);
}

/// Whether the line of lookahead token `n - 1` ends before token `n`, or its statement does.
pub(crate) fn ends_line(p: &mut Parser<'_>, n: usize) -> bool {
    matches!(
        p.nth(n),
        SyntaxKind::EOF
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
    ) || p.nth_break_before(n)
}

/// Whether a line of text stands at the cursor, where a block that produces markup holds code
/// (Compiler → The front end → The parser → Where the grammar alone can't choose; Language
/// specification → Markup → Text, rule 2): two names where no declaration starts, or a word and
/// what no statement goes on with, like a tag, an `@{ }`, a `,` or an `&amp;`. **A test in the words
/// of another language [chooses](at_choice)**, so it's no text: `a and b ? c : d`.
pub(crate) fn at_text_line(p: &mut Parser<'_>) -> bool {
    starts_like_text(p) && !at_choice(p)
}

/// Whether the first words at the cursor are those of [a line of text](at_text_line).
fn starts_like_text(p: &mut Parser<'_>) -> bool {
    if ends_line(p, 1) {
        return false;
    }
    let next = p.nth(1);
    match p.current() {
        SyntaxKind::NUMBER => {
            next == SyntaxKind::NAME
                && !(p.nth_is_contextual_kw(1, "per") && p.nth(2) == SyntaxKind::DURATION_LIT)
        }
        SyntaxKind::NAME => match next {
            // Two names followed by `=`, `(` or `;` are a declaration's start, and stay one.
            SyntaxKind::NAME => {
                p.nth(2) != SyntaxKind::EQ
                    && (p.nth_break_before(2)
                        || !matches!(p.nth(2), SyntaxKind::L_PAREN | SyntaxKind::SEMI))
            }
            SyntaxKind::LT => at_tag_after_word(p, 1),
            SyntaxKind::AT_BRACE | SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::BANG => true,
            // The `'` of `It's` opens a string, as the lexer reads it. An address is text too.
            SyntaxKind::BAD_STRING => p.nth_is_contiguous_with_prev(1) || is_address(p.nth_text(1)),
            // `Total for @{count}`, `No match for it`: a sentence has these words too. A statement
            // that lost the break before it has its header or its block.
            SyntaxKind::KW_FOR
            | SyntaxKind::KW_IF
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_MATCH
            | SyntaxKind::KW_RETURN => p.nth(2) != SyntaxKind::L_PAREN && !block_on_line(p, 1),
            _ => starts_char_ref(&p.text()[p.nth_offset(1)..]),
        },
        _ => false,
    }
}

/// Whether a block's `{` stands on the line of lookahead token `n`, soon after it.
fn block_on_line(p: &mut Parser<'_>, n: usize) -> bool {
    let start = p.nth_offset(n);
    let end = p.end_of_line_at(start).min(start + LONGEST_ELEMENT);
    let mut pairs = p.text().as_bytes()[start..end].windows(2);
    pairs.any(|pair| pair[1] == b'{' && !matches!(pair[0], b'@' | b'$'))
}

/// Whether `text` starts with a character as HTML writes it: `&amp;`, `&#39;`.
fn starts_char_ref(text: &str) -> bool {
    /// More than the longest name of a character.
    const LONGEST: usize = 40;
    let Some(name) = text.strip_prefix('&') else {
        return false;
    };
    let is_part = |b: &u8| b.is_ascii_alphanumeric() || *b == b'#';
    let len = name.bytes().take(LONGEST).take_while(is_part).count();
    len > 0 && name[len..].starts_with(';')
}

/// Whether an address without its quotes stands at the cursor. A block that produces markup takes
/// no text there, so it starts a line of text, whatever follows it.
pub(super) fn at_address(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::BAD_STRING) && is_address(p.current_text())
}

/// Whether the `<` at lookahead `n`, after a word and a space, starts a tag, as in `Hello <b>`,
/// and neither compares nor opens type arguments.
pub(super) fn at_tag_after_word(p: &mut Parser<'_>, n: usize) -> bool {
    tag_after_word(p, n).is_some_and(|(name, next)| {
        // `a <b.c > d` compares.
        name.starts_with(|c: char| c.is_ascii_lowercase())
            && !name.contains(['.', ':'])
            && matches!(
                next,
                SyntaxKind::GT | SyntaxKind::SLASH_GT | SyntaxKind::ATTR_NAME
            )
    })
}

/// How many bytes of a line are read ahead for a `{`, or for the tag that closes an element.
const LONGEST_ELEMENT: usize = 512;

/// [`at_tag_after_word`] for a component's tag. Its `>` may close type arguments too, so what tells
/// is an attribute, a `/>`, or the tag that closes it soon on its line.
pub(super) fn at_component_after_word(p: &mut Parser<'_>, n: usize) -> bool {
    let Some((name, next)) = tag_after_word(p, n) else {
        return false;
    };
    let start = usize::from(p.nth_range(n).start());
    let end = p.end_of_line_at(start).min(start + LONGEST_ELEMENT);
    let line = &p.text().as_bytes()[start..end];
    let close = format!("</{name}>");
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && (matches!(next, SyntaxKind::SLASH_GT | SyntaxKind::ATTR_NAME)
            || (next == SyntaxKind::GT
                && line
                    .windows(close.len())
                    .any(|text| text == close.as_bytes())))
}

/// The name of the tag that the `<` at lookahead `n` may start, after a word and a space, and what
/// follows the name.
fn tag_after_word<'a>(p: &mut Parser<'a>, n: usize) -> Option<(&'a str, SyntaxKind)> {
    if !p.is_tag_start(n) || p.nth_is_contiguous_with_prev(n) {
        return None;
    }
    let start = usize::from(p.nth_range(n).end());
    let end = start + tag_name_len(p.text(), start);
    Some((&p.text()[start..end], token_at(p, Mode::Tag, end).kind))
}

/// Whether a string stands at lookahead `n`, and a block's `{` after it on its line.
pub(super) fn string_before_block(p: &mut Parser<'_>, n: usize) -> bool {
    let start = p.nth_range(n).start().into();
    let string = code_at(p, start);
    let next = code_at(p, string.end);
    next.kind == SyntaxKind::L_BRACE && !next.break_before
}

/// Whether text stands at the cursor straight after an element, on its line, in a block that
/// produces markup: `<b>Asha</b> hello`.
pub(super) fn at_text_after_element(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::BANG
    ) || at_leftover_words(p)
        || at_address(p)
        || starts_like_text(p)
}

/// The text at the cursor, up to its line's end, as one error node with one error over it, so
/// what the code lexer makes of the line (a `'` read as a quote, `//` read as a comment) is part
/// of that one mistake.
pub(crate) fn parse_text_line(p: &mut Parser<'_>) {
    parse_text(p, None);
}

/// [`parse_text_line`] for text straight after the element at `element`, on its line.
pub(super) fn parse_text_after_element(p: &mut Parser<'_>, element: Option<TextRange>) {
    parse_text(p, element);
}

fn parse_text(p: &mut Parser<'_>, element: Option<TextRange>) {
    let m = p.start();
    // The closes found so far may stand on the line: each search that fails is the last one.
    let (mut braces_close, mut tags_close) = (true, true);
    while !p.at(SyntaxKind::EOF)
        && (!p.current_break_before() || m.span(p).is_none())
        && !p.at(SyntaxKind::R_BRACE)
        && (!p.at(SyntaxKind::SEMI) || at_end_of_entity(p))
        && !p.at_enclosing_close_bracket()
    {
        if braces_close && p.at(SyntaxKind::L_BRACE) {
            // JSX's `{name}` is part of the text.
            braces_close = rest_of_line(p).contains('}');
            if braces_close {
                p.skip_construct();
                continue;
            }
        } else if tags_close && p.at_tag_start() {
            tags_close = rest_of_line(p).contains("</");
            if tags_close {
                p.last_token_can_end_stmt = false;
                p.skip_construct();
                continue;
            }
        }
        if p.at(SyntaxKind::BAD_STRING) && is_left_open(p.current_text()) {
            // The `'` of `it's fine }` takes the rest of the line, and the `}` is a block's.
            let text = p.current_range();
            p.bump();
            p.note_broken_string(text);
            break;
        }
        p.bump_unit();
    }
    if let Some(words) = m.span(p) {
        let start = usize::from(words.start());
        let mut end = usize::from(words.end());
        if p.at(SyntaxKind::EOF) || p.current_break_before() {
            end += refused_trivia_to_line_end(&p.text()[end..]);
        }
        p.cover(range_usize(start, end));
        let mut line = p.text()[start..end].trim_end();
        while line.matches('}').count() > line.matches('{').count()
            && let Some(inside) = line.strip_suffix('}')
        {
            line = inside.trim_end();
        }
        let range = range_usize(start, start + line.len());
        let first_line = first_line_of(p.text(), range);
        let phrase = p.text()[first_line].trim().to_owned();
        let advice = match element {
            Some(element) => show_line(p, element.cover(first_line)),
            None => show_text(p, &phrase),
        };
        p.error_at(
            S024 {
                text: phrase,
                fix: advice,
            },
            range,
        );
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// Whether the `;` at the cursor ends an entity: `&amp;` or `&#39;`.
fn at_end_of_entity(p: &mut Parser<'_>) -> bool {
    let end = p.current_token_start();
    let before = &p.text()[..end];
    let entity = before.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '#');
    entity.len() < before.len() && entity.ends_with('&')
}

/// The advice to show `text`, which stands where code goes: in a tag, or as a string where one shows the
/// same. A text that's a mistake in a tag, like one with a bare `{name}`, is none as a string either, and
/// would show what its writer didn't mean.
fn show_text(p: &Parser<'_>, text: &str) -> Arg {
    /// What a tag's content reads as something else than its characters, and a string doesn't, or the
    /// other way around: a tag, an entity, a quote and an escape.
    const DIFFERS: [&str; 4] = ["<", "&", "\"", "\\"];
    let is_same = !DIFFERS.iter().any(|sign| text.contains(sign));
    let forms = [format!("<p>{text}</p>"), format!("\"{text}\"")];
    if is_same && forms.iter().all(|form| is_right_or_cut(p, text, form)) {
        let args = [in_a_tag(p, text, "p"), Arg::Text(text.into())];
        Arg::Note(NoteId::PutInATagOrAString, args.into())
    } else {
        put_in_a_tag(p, text)
    }
}

/// The advice to show what stands at `line`, an element with text behind it: all of it in one tag, since
/// two statements can't share a line.
fn show_line(p: &Parser<'_>, line: TextRange) -> Arg {
    put_in_a_tag(p, p.text()[line].trim())
}

fn put_in_a_tag(p: &Parser<'_>, text: &str) -> Arg {
    let tag = tag_around(text);
    let args = [in_a_tag(p, text, tag), Arg::Text(tag.into())];
    Arg::Note(NoteId::PutInATag, args.into())
}

/// The name of a tag that may hold `text`: a `<div>` where it has an element in it that a `<p>` can't
/// hold, or a component, which may start with one.
fn tag_around(text: &str) -> &'static str {
    /// The elements that stand in a line of text most.
    const IN_A_LINE: [&str; 21] = [
        "a", "abbr", "b", "br", "button", "code", "em", "i", "img", "input", "kbd", "label",
        "mark", "s", "small", "span", "strong", "sub", "sup", "time", "u",
    ];
    let mut tags = text.split('<').skip(1);
    let is_line = tags.all(|tag| {
        let name = &tag[..tag_name_len(tag, 0)];
        name.is_empty() || IN_A_LINE.contains(&name)
    });
    if is_line { "p" } else { "div" }
}

/// `text` as the content of the `tag` that a fix line shows, or `…` where it can't be one.
fn in_a_tag(p: &Parser<'_>, text: &str, tag: &str) -> Arg {
    let line = format!("<{tag}>{text}</{tag}>");
    let is_right = !text.contains('\n') && is_right_or_cut(p, text, &line);
    Arg::Text(if is_right { text } else { "…" }.into())
}

/// Whether `line`, which shows `text`, is right in a body. A text that a message cuts short is never
/// read back: nobody takes a `…` for the text.
fn is_right_or_cut(p: &Parser<'_>, text: &str, line: &str) -> bool {
    enough_to_show(text).len() < text.len() || p.reads_in_body(line)
}

/// The cursor's line from the cursor on.
fn rest_of_line<'a>(p: &mut Parser<'a>) -> &'a str {
    let end = p.end_of_line();
    let start = p.current_token_start();
    &p.text()[start..end.max(start)]
}

/// How much of `rest`, the trivia that ends a line of words, is text the code lexer
/// refused (a `//` it read as a comment): all of it to the line's end, but its trailing
/// whitespace, unless it's whitespace or a comment written `<!-- -->`, which stay outside.
fn refused_trivia_to_line_end(rest: &str) -> usize {
    let line = rest.lines().next().unwrap_or_default();
    let words = line.trim_start();
    if words.is_empty() || words.starts_with("<!--") {
        0
    } else {
        line.trim_end().len()
    }
}
