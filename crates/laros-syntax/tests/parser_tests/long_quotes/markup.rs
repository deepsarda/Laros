//! Codes that quote markup, or code inside it.

use laros_diagnostics::Code;

use super::super::Entry::{Body, File};
use super::{Row, assert_rows, row};

pub(super) const ROWS: &[Row] = &[
    row(
        Code::S021,
        Body,
        "«⟦<⟧NAME»\n",
        "this `QUOTE` is never closed",
        "Close it with `>` or `/>`.",
    ),
    row(
        Code::S024,
        File,
        "page P() {\n  «These are the words of NAME»\n}\n",
        "`QUOTE` is text in the wrong place: a body's top level is code",
        "Put it inside a tag, like <p>These are the words of NAME</p>, or write it as a string: \"These are the words of NAME\".",
    ),
    row(
        Code::S025,
        Body,
        "<p>«⟦@if⟧ NAME» { a }</p>\n",
        "`QUOTE` looks like an @if without the parentheses around its condition",
        "Write `@if (NAME) {`. To show the text \"@if\", write `\\@if`.",
    ),
    row(
        Code::S025,
        Body,
        "<p>«⟦@if⟧ a == CALLS» { a }</p>\n",
        "`QUOTE` looks like an @if without the parentheses around its condition",
        "Write `@if (a == CALLS) {`. To show the text \"@if\", write `\\@if`.",
    ),
    row(
        Code::S025,
        Body,
        "<Boundary>«⟦@catch⟧ NAME» { x }</Boundary>\n",
        "`QUOTE` looks like a @catch without the parentheses around its parameters",
        "Write `@catch (NAME, ctx) {`. To show the text \"@catch\", write `\\@catch`.",
    ),
    row(
        Code::S025,
        Body,
        "<p>@if (a) { b } «⟦else⟧ CALLS»</p>\n",
        "`QUOTE` looks like an else without its braces",
        "Write `else { … }`. To show the text \"else\", write `@{\"else\"}`.",
    ),
    row(
        Code::S025,
        Body,
        "<p>@if (a) { b } «⟦else⟧ (NAME)» { c }</p>\n",
        "`QUOTE` looks like an else if without its `if`",
        "Write `else if (NAME) { … }`. To show the text \"else\", write `@{\"else\"}`.",
    ),
    row(
        Code::S031,
        Body,
        "<h1>@{ «x = CALLS»; x }</h1>\n",
        "a @{ } block holds constants and then its value, so `QUOTE` can't stand here. Code inside markup can't change variables",
        "Compute what you need above the markup, or change it in a handler, like on:click=@{() => count += 1}.",
    ),
    row(
        Code::S061,
        Body,
        "<p>⟦</«NAME»>⟧</p>\n",
        "</QUOTE> closes nothing: no <QUOTE> is open here",
        "Remove it, or add the <NAME> it was meant to close.",
    ),
    row(
        Code::S078,
        Body,
        "<a «{...CALLS}»>hi</a>\n",
        "`QUOTE` can't stand among a tag's attributes",
        "Remove it, or write an attribute: name=\"text\" or name=@{value}.",
    ),
    row(
        Code::S082,
        Body,
        "⟦<«NAME»⟧>\n",
        "<QUOTE> is never closed",
        "Close it with `</NAME>`.",
    ),
    row(
        Code::S084,
        Body,
        "<p>⟦<«NAME»⟧></p>\n",
        "<QUOTE> is never closed: </p> closes the <p> around it first",
        "Close it with `</NAME>` before the </p>.",
    ),
    row(
        Code::S092,
        Body,
        "<p>@{ «CALLS»\n y }</p>\n",
        "a @{ } block holds constants and then its value, so `QUOTE` can't stand here",
        "Leave only constants in the block, then the value it inserts.",
    ),
    row(
        Code::S060,
        File,
        "component C() {\n  <p>x</p>\n  style { p { background: «url(/NAME(1).png)»; } }\n}\n",
        "QUOTE holds a `(`, which an address outside quotes can't",
        "Put the address in quotes: url(\"/NAME(1).png\").",
    ),
    row(
        Code::S097,
        File,
        "page P() {\n  head { «1 + CALLS» }\n}\n",
        "`QUOTE` can't stand in head, which holds fields and meta(…) and link(…) lines",
        "Write a field, like title: …, or a meta(…) or link(…) line.",
    ),
    row(
        Code::S121,
        Body,
        "<«svg:NAME» />\n",
        "`QUOTE` can't name a tag: a tag's name is made of letters, digits, `_` and `-`",
        "Write one name, like <NAME>.",
    ),
    row(
        Code::S122,
        Body,
        "<«NAME»>a⟦</>⟧\n",
        "</> doesn't match the <QUOTE> it closes",
        "Write </NAME>.",
    ),
    // Any word may follow an `@` in text, so what's after this one is read for a short way.
    row(
        Code::S159,
        Body,
        "<p>«@unless» (CALLS) { <b>a</b> }</p>\n",
        "Laros has no `QUOTE`",
        "Write `@if (!CALLS) { … }` instead.",
    )
    .while_its_short(),
    row(
        Code::S183,
        File,
        "component C() {\n  <p>x</p>\n  style { p { background: «https://example.com/NAME»; } }\n}\n",
        "`QUOTE` is a text, and its quotes are missing",
        "Write url(\"https://example.com/NAME\").",
    ),
    row(
        Code::S185,
        File,
        "component C() {\n  <p>x</p>\n  style { p { background: «url(var(‹--NAME›))»; } }\n}\n",
        "QUOTE doesn't read `OTHER`: a url(…) takes its address as it's written",
        "Put the whole `url(\"…\")` in the property, `OTHER: url(\"…\")`, and write `var(OTHER)` here.",
    ),
];

#[test]
fn an_error_in_very_long_markup_quotes_100_characters_of_it() {
    assert_rows(ROWS);
}
