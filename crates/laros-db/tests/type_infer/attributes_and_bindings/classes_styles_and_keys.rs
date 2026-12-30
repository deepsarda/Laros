//! `class:` takes a `boolean`, `style:` a text value, and a `key` any type that can be written as text. The first two
//! go on an element, and not on a component.

use laros_diagnostics::messages::T023;

use crate::programs::{Around, Says, assert_rows_alone};

use super::{WITH_PROPS, boolean_as_text, mismatch, not_a_text};

#[test]
fn a_class_binding_takes_a_boolean() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            ("<p class:wide=@{open}>a</p>", &["open: boolean"]),
            (
                "<p class:empty=@{count == 0}>a</p>",
                &["count: number", "0: number", "count == 0: boolean"],
            ),
            (
                "<p class=\"card\" class:red=@{color == Red} class:wide=@{open}>a</p>",
                &[
                    "color: Color",
                    "Red: Color",
                    "color == Red: boolean",
                    "open: boolean",
                ],
            ),
        ],
        vec![
            // JavaScript's `false` values again.
            (
                "<p class:filled=@{«tags.length»}>a</p>",
                mismatch("boolean", "number"),
            ),
            (
                "<p class:named=@{«subtitle»}>a</p>",
                mismatch("boolean", "string?"),
            ),
            (
                "<p class:wide=@{«title»}>a</p>",
                mismatch("boolean", "string"),
            ),
            // Every other attribute leaves `null` out.
            (
                "<p class:wide=@{«maybe»}>a</p>",
                mismatch("boolean", "boolean?"),
            ),
        ],
    );
}

#[test]
fn a_style_binding_takes_a_text_value() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            ("<p style:color=@{title}>a</p>", &["title: string"]),
            ("<p style:color=@{subtitle}>a</p>", &["subtitle: string?"]),
            ("<p style:--level=@{count}>a</p>", &["count: number"]),
            (
                "<p style:width=@{\"@{count}px\"}>a</p>",
                &["count: number", "\"@{count}px\": string"],
            ),
            (
                "<p style:opacity=@{if (open) 1 else 0.5}>a</p>",
                &[
                    "open: boolean",
                    "1: number",
                    "0.5: number",
                    "if (open) 1 else 0.5: number",
                ],
            ),
        ],
        vec![
            (
                "<p style:color=@{«color»}>a</p>",
                not_a_text("style:color", "Color"),
            ),
            (
                "<p style:font-family=@{«tags»}>a</p>",
                not_a_text("style:font-family", "List<string>"),
            ),
            (
                "<p style:display=@{«open»}>a</p>",
                boolean_as_text("style:display"),
            ),
        ],
    );
}

/// "A component has no classes or styles of its own, and every attribute on its tag sets a prop."
#[test]
fn a_class_and_a_style_binding_go_on_an_element_and_not_on_a_component() {
    let around = Around {
        path: "ui/todo.component.lr",
        item: "Todo",
        before: "\
component Card(string title, string? class) { <article class=@{class}>@{title}</article> }
component Panel(boolean open = false) { <p>@{if (open) \"Open\" else \"Shut\"}</p> }
component Todo(boolean done, string color) {
",
        after: "\n}\n",
    };
    let no_element = |component, binding| -> Vec<Says> {
        vec![T023::OnlyOnAnElement { component, binding }.into()]
    };
    assert_rows_alone(
        around,
        &[
            (
                "<p class:done=@{done} style:color=@{color}>a</p>",
                &["done: boolean", "color: string"],
            ),
            // An element that a script defines is an element too.
            (
                "<my-dialog class:open=@{done} style:color=\"red\">a</my-dialog>",
                &["done: boolean"],
            ),
            // What the message shows.
            ("<Card title=\"a\" class=\"wide\" />", &[]),
            (
                "<Card title=\"a\" class=@{if (done) \"done\" else null} />",
                &[
                    "done: boolean",
                    "\"done\": string",
                    "null: string?",
                    "if (done) \"done\" else null: string?",
                ],
            ),
            (
                "<div style:--card-color=@{color}><Card title=\"a\" /></div>",
                &["color: string"],
            ),
        ],
        vec![
            (
                "<Card title=\"a\" «class:done»=@{done} />",
                no_element("Card", "class:done"),
            ),
            (
                "<Card title=\"a\" «class:done» />",
                no_element("Card", "class:done"),
            ),
            (
                "<Card title=\"a\" «style:color»=@{color} />",
                no_element("Card", "style:color"),
            ),
            (
                "<Card title=\"a\" «style:color»=\"red\" />",
                no_element("Card", "style:color"),
            ),
            (
                "<Card title=\"a\" «style:--card-color»=@{color} />",
                no_element("Card", "style:--card-color"),
            ),
            // It isn't the prop called `open` either.
            (
                "<Panel «class:open»=@{done} />",
                no_element("Panel", "class:open"),
            ),
            (
                "<Markdown text=\"*Hi*\" «class:wide»=@{done} />",
                no_element("Markdown", "class:wide"),
            ),
        ],
    );
}

#[test]
fn the_key_of_a_component_can_be_written_as_text() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            (
                "<Row key=@{user.id} user=@{user} />",
                &["user: User", "user.id: UserId", "user: User"],
            ),
            (
                "<Row key=@{color} user=@{user} />",
                &["color: Color", "user: User"],
            ),
            (
                "<Row key=@{day} user=@{user} />",
                &["day: PlainDate", "user: User"],
            ),
            (
                "<Row key=@{subtitle} user=@{user} />",
                &["subtitle: string?", "user: User"],
            ),
            (
                "<Row key=@{\"@{title}-@{count}\"} user=@{user} />",
                &[
                    "title: string",
                    "count: number",
                    "\"@{title}-@{count}\": string",
                    "user: User",
                ],
            ),
        ],
        vec![
            (
                "<Row key=@{«user»} user=@{user} />",
                not_a_text("key", "User"),
            ),
            (
                "<Row key=@{«tags»} user=@{user} />",
                not_a_text("key", "List<string>"),
            ),
            (
                "<Row key=@{«price»} user=@{user} />",
                not_a_text("key", "Money<Inr>"),
            ),
        ],
    );
}

#[test]
fn the_key_of_a_row_can_be_written_as_text() {
    assert_rows_alone(
        WITH_PROPS,
        &[
            (
                "<div>@for (User u of users; key u.id) { <p>@{u.name}</p> }</div>",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.id: UserId",
                    "u: User",
                    "u.name: string",
                ],
            ),
            (
                "<div>@for (string tag of tags; key tag) { <p>@{tag}</p> }</div>",
                &["tags: List<string>", "tag: string", "tag: string"],
            ),
            (
                "<div>@for (Color c of [Red, Green]; key c) { <p>a</p> }</div>",
                &[
                    "Red: Color",
                    "Green: Color",
                    "[Red, Green]: List<Color>",
                    "c: Color",
                ],
            ),
        ],
        vec![
            (
                "<div>@for (User u of users; key «u») { <p>@{u.name}</p> }</div>",
                not_a_text("key", "User"),
            ),
            (
                "<div>@for (User u of users; key «u.tags») { <p>@{u.name}</p> }</div>",
                not_a_text("key", "List<string>"),
            ),
        ],
    );
}

/// Nothing says that every type it can stand for can be written as text.
#[test]
fn a_type_parameter_is_no_key() {
    let table = Around {
        path: "ui/table.component.lr",
        item: "Table",
        before: "component Table<T>(List<T> items, string idOf(T item)) {\n",
        after: "\n}\n",
    };
    assert_rows_alone(
        table,
        &[(
            "<div>@for (T item of items; key idOf(item)) { <p>a</p> }</div>",
            &["items: List<T>", "item: T", "idOf(item): string"],
        )],
        vec![(
            "<div>@for (T item of items; key «item») { <p>a</p> }</div>",
            not_a_text("key", "T"),
        )],
    );
}
