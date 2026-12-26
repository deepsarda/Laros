//! `if`, `for` and `match` in page text without their `@`: "`if` in page text needs an @. Write
//! @if (…) { … }." (Language specification → Markup → Text, rule 1's errors). The word with its
//! parentheses and its braces is the one mistake, so nothing more is said of the braces. The `{` stands
//! "on its line or below it" (Back to code with @, rule 5), wherever it may with the `@`.

use crate::{Entry, assert_errors, at};

use super::{assert_in_every_place, assert_where_a_keyword_can_stand, bare, behind, told};

#[test]
fn an_if_without_its_at_is_one_error_at_the_word() {
    assert_where_a_keyword_can_stand(&[
        told(
            "«if» (late) { <b>Hurry</b> }",
            "@if (late) { <b>Hurry</b> }",
        ),
        told("«if»(late){ <b>Hurry</b> }", "@if(late){ <b>Hurry</b> }"),
        told(
            "«if» (f(a) && g(b)) { <b>Hurry</b> }",
            "@if (f(a) && g(b)) { <b>Hurry</b> }",
        ),
        // This `<` is code's, and starts no tag.
        told(
            "«if» (late) {\n  <b>Hurry</b>\n}",
            "@if (late) {\n  <b>Hurry</b>\n}",
        ),
    ]);
}

/// C# writes the `{` on the next line, and with an `@` that's right here too.
#[test]
fn such_a_word_with_its_brace_on_a_line_below_is_one_error_at_the_word() {
    assert_where_a_keyword_can_stand(&[
        told(
            "«if» (late)\n{ <b>Hurry</b> }",
            "@if (late)\n{ <b>Hurry</b> }",
        ),
        told(
            "«if» (late)\n{\n  <b>Hurry</b>\n}\nelse\n{\n  <i>Fine</i>\n}",
            "@if (late)\n{\n  <b>Hurry</b>\n}\nelse\n{\n  <i>Fine</i>\n}",
        ),
        told(
            "«if» (late) \r\n\t{\r\n  <b>Hurry</b>\r\n}",
            "@if (late) \r\n\t{\r\n  <b>Hurry</b>\r\n}",
        ),
        // "With spaces, line breaks and comments allowed before the `(` or `{`" (rule 3).
        told(
            "«if» (late)\n\n{ <b>Hurry</b> }",
            "@if (late)\n\n{ <b>Hurry</b> }",
        ),
        told(
            "«if»\n(late) { <b>Hurry</b> }",
            "@if\n(late) { <b>Hurry</b> }",
        ),
        told(
            "«for» (string x of xs; key x)\n  { <li>one</li> }",
            "@for (string x of xs; key x)\n  { <li>one</li> }",
        ),
        told(
            "«match» (state)\n{\n  Open => <b>a</b>\n  _ => <i>b</i>\n}",
            "@match (state)\n{\n  Open => <b>a</b>\n  _ => <i>b</i>\n}",
        ),
    ]);
}

#[test]
fn such_a_word_with_parentheses_over_several_lines_is_one_error_at_the_word() {
    assert_where_a_keyword_can_stand(&[
        told(
            "«if» (late &&\n  cold) { <b>Hurry</b> }",
            "@if (late &&\n  cold) { <b>Hurry</b> }",
        ),
        told(
            "«if» (\n  late\n  && f(cold)\n)\n{\n  <b>Hurry</b>\n}",
            "@if (\n  late\n  && f(cold)\n)\n{\n  <b>Hurry</b>\n}",
        ),
        told(
            "«for» (string x of xs;\n  key x) { <li>one</li> }",
            "@for (string x of xs;\n  key x) { <li>one</li> }",
        ),
        told(
            "«match» (f(\n  state\n)) { Open => <b>a</b>; _ => <i>b</i> }",
            "@match (f(\n  state\n)) { Open => <b>a</b>; _ => <i>b</i> }",
        ),
    ]);
}

/// "An `else` that continues an `@if` takes no `@`" (Back to code with @, rule 2), so with the one
/// `@` written the whole chain is right, and there's one error for all of it.
#[test]
fn the_else_behind_such_an_if_belongs_to_the_same_mistake() {
    assert_where_a_keyword_can_stand(&[
        told(
            "«if» (late) { <b>Hurry</b> } else { <i>Fine</i> }",
            "@if (late) { <b>Hurry</b> } else { <i>Fine</i> }",
        ),
        told(
            "«if» (a) { <b>a</b> } else if (b) { <i>b</i> } else { <s>c</s> }",
            "@if (a) { <b>a</b> } else if (b) { <i>b</i> } else { <s>c</s> }",
        ),
        told(
            "«if» (a) {\n  <b>a</b>\n}\nelse {\n  <i>b</i>\n}",
            "@if (a) {\n  <b>a</b>\n}\nelse {\n  <i>b</i>\n}",
        ),
    ]);
}

#[test]
fn a_for_and_a_match_without_their_at_are_one_error_at_the_word() {
    assert_where_a_keyword_can_stand(&[
        told(
            "«for» (string x of xs; key x) { <li>one</li> }",
            "@for (string x of xs; key x) { <li>one</li> }",
        ),
        told(
            "«match» (state) { Open => <b>a</b>; _ => <i>b</i> }",
            "@match (state) { Open => <b>a</b>; _ => <i>b</i> }",
        ),
    ]);
}

/// Such a word in the middle of a sentence is a word of it, and only the braces behind it are a mistake.
#[test]
fn such_a_word_in_a_sentence_is_text() {
    let input = "<p>Ask us if (and only if) {name} is wrong</p>";
    let name = bare(input, at(input, "{name}", 0)).not_safe("@{name}");
    assert_errors(Entry::Content, input, &[name]);
    assert_errors(Entry::Content, "<p>We ship for (almost) free</p>", &[]);
}

/// Only the word with both its parentheses and its braces is the keyword. Any other brace is a bare
/// one, whatever word stands before it.
#[test]
fn braces_behind_anything_else_than_such_a_word_and_its_parentheses_are_bare_braces() {
    assert_in_every_place(&[
        told("if late «{» <b>Hurry</b> }", "@if (late) { <b>Hurry</b> }"),
        told("notif (a) «{» b, c }", "notif (a) \\{ b, c \\}"),
        told("notif (a)\n«{» b, c }", "notif (a)\n\\{ b, c \\}"),
        // Only spaces and line breaks may stand between the `)` and the `{`.
        told("if (a) or «{» b, c }", "if (a) or \\{ b, c \\}"),
        told("if (a)\nor «{» b, c }", "if (a)\nor \\{ b, c \\}"),
        told("for (a)\n\nor\n«{» b, c }", "for (a)\n\nor\n\\{ b, c \\}"),
        told("match (a),\n«{» b, c }", "match (a),\n\\{ b, c \\}"),
        told("(a,\n b) «{» b, c }", "(a,\n b) \\{ b, c \\}"),
        told("while (a) «{» b, c }", "while (a) \\{ b, c \\}"),
        told("then else «{» b, c }", "then else \\{ b, c \\}"),
    ]);
}

/// "Everything else goes sign by sign, so `\@if (x)` needs a `\{` and a `\}` for its block" (Markup → Back to
/// code with @, rule 8). The word has its `@`, so nobody is told to write one.
#[test]
fn the_braces_behind_a_keyword_that_is_written_to_be_seen_are_one_error_that_names_it() {
    assert_in_every_place(&[
        behind("if", "\\@if (a) «{» b c }", "\\@if (a) \\{ b c \\}"),
        behind("if", "\\@if (a) «{»name}", "\\@if (a) \\{name\\}"),
        behind("if", "\\@if (a) «{»}", "\\@if (a) \\{\\}"),
        behind(
            "for",
            "\\@for (a of b) «{» c d }",
            "\\@for (a of b) \\{ c d \\}",
        ),
        behind(
            "match",
            "\\@match (a) «{» B => c }",
            "\\@match (a) \\{ B => c \\}",
        ),
        behind(
            "catch",
            "\\@catch (err, ctx) «{» a b }",
            "\\@catch (err, ctx) \\{ a b \\}",
        ),
        behind("else", "\\@else «{» a b }", "\\@else \\{ a b \\}"),
        behind(
            "if",
            "\\@if (a) «{» <b>c</b> }",
            "\\@if (a) \\{ <b>c</b> \\}",
        ),
    ]);
}
