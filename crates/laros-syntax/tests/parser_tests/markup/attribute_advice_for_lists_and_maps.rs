//! "No HTML attribute takes a list or a map, so on an element, the forms other frameworks have for
//! them get what does the same here" (Language specification → Markup → Attributes): one text for a
//! list of classes, and a binding for each entry of a map. On a component both are values like any
//! other.

use super::attribute_advice::{Advice, assert_advice};

#[test]
fn the_advice_for_a_list_of_classes_is_one_text_with_a_hole_for_each() {
    let lists: [Advice; 11] = [
        (
            "<p §>x</p>",
            "class={[\"card\", size]}",
            "class=\"card @{size}\"",
        ),
        (
            "<p §>x</p>",
            "class=[card, size]",
            "class=\"@{card} @{size}\"",
        ),
        ("<p § id=\"c\">x</p>", "class=[a, b]", "class=\"@{a} @{b}\""),
        ("<p §>x</p>", "class={[a, b]}", "class=\"@{a} @{b}\""),
        ("<p §>x</p>", "class={[a, b.c]}", "class=\"@{a} @{b.c}\""),
        ("<p §>x</p>", "class={[\"a b\", c]}", "class=\"a b @{c}\""),
        ("<p §>x</p>", "class={[\"card\"]}", "class=\"card\""),
        (
            "<p §>x</p>",
            "className={[\"card\", size]}",
            "class=\"card @{size}\"",
        ),
        ("<img § />", "class={[a, b]}", "class=\"@{a} @{b}\""),
        (
            "<my-card §>x</my-card>",
            "class={[a, b]}",
            "class=\"@{a} @{b}\"",
        ),
        ("<p §>x</p>", "class={[]}", "class=\"…\""),
    ];
    assert_advice(&lists, false);
}

/// Code that isn't a class by itself has no place in the text, so the advice shows the form alone.
#[test]
fn the_advice_for_a_list_that_picks_its_classes_is_the_form_of_a_text() {
    let lists: [Advice; 7] = [
        ("<p §>x</p>", "class={[a ? \"b\" : \"c\"]}", "class=\"…\""),
        ("<p §>x</p>", "class={[a, b && \"c\"]}", "class=\"…\""),
        ("<p §>x</p>", "class={[a > b]}", "class=\"…\""),
        ("<p §>x</p>", "class=[a > b]", "class=\"…\""),
        ("<p §>x</p>", "class={[\"a\\\"b\", c]}", "class=\"…\""),
        ("<p §>x</p>", "style={[a, b]}", "style=\"…\""),
        ("<p §>x</p>", "title={[a, b]}", "title=\"…\""),
    ];
    assert_advice(&lists, false);
}

#[test]
fn the_advice_for_a_map_of_classes_or_styles_is_a_binding_for_each_entry() {
    let maps: [Advice; 13] = [
        ("<p §>x</p>", "class={{ done: a }}", "class:done=@{a}"),
        (
            "<p §>x</p>",
            "class={{ done: a, late: b }}",
            "class:done=@{a} class:late=@{b}",
        ),
        (
            "<p § id=\"c\">x</p>",
            "class={{ done: a && b }}",
            "class:done=@{a && b}",
        ),
        (
            "<p §>x</p>",
            "class={{ \"is-done\": a.b }}",
            "class:is-done=@{a.b}",
        ),
        ("<p §>x</p>", "class={{ done }}", "class:done=@{done}"),
        ("<p §>x</p>", "className={{ done: a }}", "class:done=@{a}"),
        (
            "<my-card §>x</my-card>",
            "class={{ done: a }}",
            "class:done=@{a}",
        ),
        (
            "<p §>x</p>",
            "style={{ color: \"red\" }}",
            "style:color=@{\"red\"}",
        ),
        (
            "<p §>x</p>",
            "style={{ color: \"red\", fontSize: size }}",
            "style:color=@{\"red\"} style:font-size=@{size}",
        ),
        (
            "<p §>x</p>",
            "style={{ \"font-size\": size }}",
            "style:font-size=@{size}",
        ),
        // A name in the map that's no plain one, and code Laros doesn't take, have the form alone.
        ("<p §>x</p>", "class={{ [k]: a }}", "class:…=@{…}"),
        ("<p §>x</p>", "class={{}}", "class:…=@{…}"),
        (
            "<p §>x</p>",
            "style={{ color: a ? \"red\" : \"blue\" }}",
            "style:…=@{…}",
        ),
    ];
    assert_advice(&maps, false);
}

/// A component's prop may be a list or a map, so there the value goes in `@{ }` as it is.
#[test]
fn the_advice_for_a_list_or_a_map_on_a_component_keeps_it() {
    let values: [Advice; 5] = [
        (
            "<Card § />",
            "class={[\"card\", size]}",
            "class=@{[\"card\", size]}",
        ),
        ("<Card § />", "items=[a, b]", "items=@{[a, b]}"),
        ("<Card § />", "class={{ done: a }}", "class=@{{ done: a }}"),
        (
            "<Card § />",
            "style={{ color: \"red\" }}",
            "style=@{{ color: \"red\" }}",
        ),
        ("<Card §>x</Card>", "items={[a]}", "items=@{[a]}"),
    ];
    assert_advice(&values, false);
}
