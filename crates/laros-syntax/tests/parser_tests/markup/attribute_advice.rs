//! "An attribute's value goes in double quotes, or in @{ } when it's code. Write `alt="Logo"`"
//! (Language specification → Markup → Attributes). What the error of a badly written value says to
//! write is right where the value stands, so following it leaves no error. Where the value's own
//! code isn't whole or has a mistake, a `…` stands for it, and any code there is right.

use super::bad_value;
use crate::Entry;
use crate::around::{assert_none, differs};

/// A tag with `§` for one attribute, the attribute as it's written, and as Laros writes it.
pub(super) type Advice = (&'static str, &'static str, &'static str);

/// "Write the handler as on:click=@{...}": a call or an assignment goes in a function, and a
/// function's name stands alone.
const HANDLERS: [Advice; 13] = [
    ("<b §>x</b>", "on:click=save()", "on:click=@{() => save()}"),
    (
        "<b §>x</b>",
        "on:click=a.save()",
        "on:click=@{() => a.save()}",
    ),
    ("<b §>x</b>", "onclick='save()'", "on:click=@{() => save()}"),
    ("<b §>x</b>", "onClick={save()}", "on:click=@{() => save()}"),
    (
        "<b §>x</b>",
        "onClick={() => save(1)}",
        "on:click=@{() => save(1)}",
    ),
    (
        "<b §>x</b>",
        "on:click={count = 1}",
        "on:click=@{() => count = 1}",
    ),
    (
        "<b §>x</b>",
        "on:click={count += 1}",
        "on:click=@{() => count += 1}",
    ),
    ("<b §>x</b>", "on:click=save", "on:click=@{save}"),
    ("<b §>x</b>", "on:click='save'", "on:click=@{save}"),
    ("<b §>x</b>", "on:click={save}", "on:click=@{save}"),
    ("<b § id=\"c\">x</b>", "onclick={save}", "on:click=@{save}"),
    (
        "<C § />",
        "on:pick=pick(1, 2)",
        "on:pick=@{() => pick(1, 2)}",
    ),
    (
        "<C § />",
        "on:pick={(string id) => pick(id)}",
        "on:pick=@{(string id) => pick(id)}",
    ),
];

/// Handlers whose code Laros doesn't take. Where it names a parameter, no form without one would
/// do, so the `…` stands for all of it.
const HANDLERS_NOT_IN_LAROS: [Advice; 10] = [
    ("<b §>x</b>", "onclick='count++'", "on:click=@{() => …}"),
    ("<b §>x</b>", "onclick='a(); b()'", "on:click=@{() => …}"),
    (
        "<b §>x</b>",
        "onClick={function() { save() }}",
        "on:click=@{() => …}",
    ),
    (
        "<b §>x</b>",
        "on:click={async () => save()}",
        "on:click=@{() => …}",
    ),
    (
        "<b §>x</b>",
        "on:click={() => a === b}",
        "on:click=@{() => …}",
    ),
    ("<b §>x</b>", "on:click={save(}", "on:click=@{() => …}"),
    ("<b §>x</b>", "onClick={(e) => save(e)}", "on:click=@{…}"),
    ("<b §>x</b>", "onClick={e => save(e)}", "on:click=@{…}"),
    ("<b §>x</b>", "on:click={event => save()}", "on:click=@{…}"),
    ("<C § />", "on:pick={(id) => pick(id)}", "on:pick=@{…}"),
];

/// Code that's right as it stands.
const CODE: [Advice; 22] = [
    ("<C § />", "items=[1,2]", "items=@{[1,2]}"),
    ("<C § />", "items=[a, b]", "items=@{[a, b]}"),
    ("<C § />", "items={[a, b]}", "items=@{[a, b]}"),
    // On a component `class` is a prop, which may take a list.
    ("<C § />", "class=[a, b]", "class=@{[a, b]}"),
    ("<C § />", "items=f(a,b)", "items=@{f(a,b)}"),
    ("<C § />", "items={f(a, b)}", "items=@{f(a, b)}"),
    ("<C § />", "a={{ b: 1 }}", "a=@{{ b: 1 }}"),
    ("<C § />", "a={b ?? c}", "a=@{b ?? c}"),
    ("<C § />", "a={!b}", "a=@{!b}"),
    ("<C § />", "a={<p>b</p>}", "a=@{<p>b</p>}"),
    ("<C § />", "a=null", "a=@{null}"),
    ("<C § />", "a={null}", "a=@{null}"),
    ("<C § />", "a=-1", "a=@{-1}"),
    ("<C § />", "a=1.5", "a=@{1.5}"),
    ("<input §>", "disabled=true", "disabled=@{true}"),
    (
        "<p §>x</p>",
        "aria-expanded=false",
        "aria-expanded=@{false}",
    ),
    // These four attributes take code alone, so a word in one is a name.
    ("<li §>x</li>", "key=id", "key=@{id}"),
    ("<li §>x</li>", "key=todo.id", "key=@{todo.id}"),
    ("<li §>x</li>", "key={todo.id}", "key=@{todo.id}"),
    ("<input §>", "field=draft.title", "field=@{draft.title}"),
    ("<p §>x</p>", "ref=box", "ref=@{box}"),
    ("<p §>x</p>", "class:done=done", "class:done=@{done}"),
];

/// Code that isn't whole, or has a mistake of its own.
const CODE_NOT_IN_LAROS: [Advice; 9] = [
    ("<C § />", "items=[", "items=@{…}"),
    ("<C § />", "items=[1", "items=@{…}"),
    ("<C § />", "items={(}", "items=@{…}"),
    ("<C § />", "items={}", "items=@{…}"),
    ("<C § />", "items={a === b}", "items=@{…}"),
    ("<C § />", "items={x = 1}", "items=@{…}"),
    ("<C § />", "items={a ? b : c}", "items=@{…}"),
    ("<p §>x</p>", "class:done={a === b}", "class:done=@{…}"),
    ("<a §>x</a>", "href={'/blog/' + slug}", "href=@{…}"),
];

/// Text, also where it stands in braces, and with a hole for each value in it.
const TEXT: [Advice; 10] = [
    ("<p §>x</p>", "class={'a'}", "class=\"a\""),
    ("<p §>x</p>", "class={`a`}", "class=\"a\""),
    ("<p §>x</p>", "class={`a ${b}`}", "class=\"a @{b}\""),
    (
        "<p §>x</p>",
        "class={'a \"b\"'}",
        "class=\"a &quot;b&quot;\"",
    ),
    (
        "<img src=\"a\" §>",
        "alt='a \"b\" c'",
        "alt=\"a &quot;b&quot; c\"",
    ),
    (
        "<a §>x</a>",
        "href=`/blog/${a}/edit`",
        "href=\"/blog/@{a}/edit\"",
    ),
    (
        "<a §>x</a>",
        "href={`/blog/${a === b}/edit`}",
        "href=\"/blog/@{…}/edit\"",
    ),
    (
        "<a §>x</a>",
        "href=`/a/${b}/${c === d}`",
        "href=\"/a/@{b}/@{…}\"",
    ),
    (
        "<p § id=\"c\">x</p>",
        "style=color:rgb(1, 2)",
        "style=\"color:rgb(1, 2)\"",
    ),
    ("<input §>", "tabindex=0", "tabindex=\"0\""),
];

/// Text in quotes that Laros's text doesn't take, where `laros fix` changes the quotes alone.
const QUOTES: [Advice; 3] = [
    ("<img src=\"a\" §>", "alt=''", "alt=\"\""),
    ("<li §>x</li>", "key='id'", "key=\"id\""),
    ("<p §>x</p>", "title=“a”", "title=\"a\""),
];

/// The value of `attribute`, after its `=`.
fn value_of(attribute: &str) -> &str {
    attribute.split_once('=').expect("an attribute's value").1
}

/// Asserts that each attribute is its one error, which says to write the right one, and that the
/// right one, with `x` for each `…`, has no error and the same tree around it.
#[track_caller]
pub(super) fn assert_advice(all: &[Advice], is_safe: bool) {
    let mut wrong = Vec::new();
    for (tag, written, right) in all {
        let text = format!("<div>{tag}</div>\n<i>z</i>\n");
        let value = value_of(written);
        wrong.extend(differs(
            (Entry::Content, &text),
            written,
            &right.replace('…', "x"),
            |start| {
                let at = start + written.len() - value.len();
                let mut error = bad_value(value, value, right);
                error.at = at..at + value.len();
                if is_safe {
                    error.safe(value_of(right))
                } else {
                    error
                }
            },
        ));
    }
    assert_none(&wrong, all.len());
}

#[test]
fn the_advice_for_a_handler_is_a_function_or_its_name() {
    assert_advice(&HANDLERS, false);
}

#[test]
fn the_advice_for_a_handler_laros_does_not_take_is_the_form_of_one() {
    assert_advice(&HANDLERS_NOT_IN_LAROS, false);
}

#[test]
fn the_advice_for_code_is_the_same_code_in_an_insertion() {
    assert_advice(&CODE, false);
}

#[test]
fn the_advice_for_code_laros_does_not_take_leaves_the_code_out() {
    assert_advice(&CODE_NOT_IN_LAROS, false);
}

#[test]
fn the_advice_for_text_is_the_text_in_double_quotes() {
    assert_advice(&TEXT, false);
}

#[test]
fn the_advice_for_text_in_other_quotes_is_a_safe_fix() {
    assert_advice(&QUOTES, true);
}
