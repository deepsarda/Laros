//! Each kind of misfit. Each row is the content of a component: the mistake, its misfits, and the correct markup that
//! looks most like it, which has none.

use crate::finished_page::{assert_fits, assert_rows};

#[test]
fn a_table_part_without_the_one_around_it_gets_one_from_the_browser() {
    assert_rows(&[
        (
            "<table><tr><td>@{x}</td></tr></table>",
            &["Added tbody: <tr>, by <table>"],
            "<table><tbody><tr><td>@{x}</td></tr></tbody></table>",
        ),
        // Both rows go into one `<tbody>`, so it's one mistake.
        (
            r#"<table><tr class="a"><td>1</td></tr><tr class="b"><td>2</td></tr></table>"#,
            &[r#"Added tbody: <tr class="a"> + <tr class="b">, by <table>"#],
            r#"<table><tbody><tr class="a"><td>1</td></tr><tr class="b"><td>2</td></tr></tbody></table>"#,
        ),
        // A `<tbody>` that's written parts them, so the browser adds two.
        (
            r#"<table><tr class="a"><td>1</td></tr><tbody><tr><td>2</td></tr></tbody><tr class="b"><td>3</td></tr></table>"#,
            &[
                r#"Added tbody: <tr class="a">, by <table>"#,
                r#"Added tbody: <tr class="b">, by <table>"#,
            ],
            "<table><tbody><tr><td>1</td></tr></tbody><tbody><tr><td>2</td></tr></tbody></table>",
        ),
        (
            r#"<table><thead><tr><th>Name</th></tr></thead><tr class="a"><td>Ada</td></tr></table>"#,
            &[r#"Added tbody: <tr class="a">, by <table>"#],
            "<table><thead><tr><th>Name</th></tr></thead><tbody><tr><td>Ada</td></tr></tbody></table>",
        ),
        (
            "<table><td>1</td></table>",
            &["Added tbody, tr: <td>, by <table>"],
            "<table><tbody><tr><td>1</td></tr></tbody></table>",
        ),
        (
            "<table><tbody><th>Name</th><td>Ada</td></tbody></table>",
            &["Added tr: <th> + <td>, by <tbody>"],
            "<table><tbody><tr><th>Name</th><td>Ada</td></tr></tbody></table>",
        ),
        (
            r#"<table><col class="a" /><col class="b" /><tbody><tr><td>1</td></tr></tbody></table>"#,
            &[r#"Added colgroup: <col class="a" /> + <col class="b" />, by <table>"#],
            r#"<table><colgroup><col class="a" /><col class="b" /></colgroup><tbody><tr><td>1</td></tr></tbody></table>"#,
        ),
    ]);
}

#[test]
fn a_tag_that_closes_the_one_around_it_is_blamed_on_that_one() {
    assert_rows(&[
        (
            "<p>Ada <div>x</div></p>",
            &["Closed: <div>, by <p>"],
            "<p>Ada <span>x</span></p>",
        ),
        (
            "<p>Ada <ul><li>x</li></ul></p>",
            &["Closed: <ul>, by <p>"],
            "<div>Ada <ul><li>x</li></ul></div>",
        ),
        // No matter what's between them, unless it's a `<button>`, where a new part of the page begins.
        (
            "<p><b><i><div>x</div></i></b></p>",
            &["Closed: <div>, by <p>"],
            "<p><button><div>x</div></button></p>",
        ),
        // An element of your own, which HTML doesn't know, is one like any other.
        (
            "<p><my-card><div>x</div></my-card></p>",
            &["Closed: <div>, by <p>"],
            "<p><my-card><span>x</span></my-card></p>",
        ),
        (
            "<p><table><tbody><tr><td>1</td></tr></tbody></table></p>",
            &["Closed: <table>, by <p>"],
            "<div><table><tbody><tr><td>1</td></tr></tbody></table></div>",
        ),
        (
            r#"<p class="out">a<p class="in">b</p></p>"#,
            &[r#"Closed: <p class="in">, by <p class="out">"#],
            "<p class=\"out\">a</p>\n<p class=\"in\">b</p>",
        ),
        // The browser moves the `<div>`, but it's the link in it that ends the one around both.
        (
            r#"<a class="out"><div>text <a class="in">more</a></div></a>"#,
            &[r#"Closed: <a class="in">, by <a class="out">"#],
            r#"<div>text <a class="out">all</a> <a class="in">more</a></div>"#,
        ),
        (
            r#"<li class="out">a<li class="in">b</li></li>"#,
            &[r#"Closed: <li class="in">, by <li class="out">"#],
            r#"<li class="out">a<ul><li class="in">b</li></ul></li>"#,
        ),
        (
            "<dl><dt>a<dd>b</dd></dt></dl>",
            &["Closed: <dd>, by <dt>"],
            "<dl><dt>a</dt><dd>b</dd></dl>",
        ),
        (
            "<h1>a<h2>b</h2></h1>",
            &["Closed: <h2>, by <h1>"],
            "<h1>a<span><h2>b</h2></span></h1>",
        ),
        (
            r#"<button class="out">a<span><button class="in">b</button></span></button>"#,
            &[r#"Closed: <button class="in">, by <button class="out">"#],
            r#"<span><button class="out">a</button><button class="in">b</button></span>"#,
        ),
        (
            r#"<select><option class="out">a<option class="in">b</option></option></select>"#,
            &[r#"Closed: <option class="in">, by <option class="out">"#],
            r#"<select><option class="out">a</option><option class="in">b</option></select>"#,
        ),
        (
            r#"<tr class="out"><td>1</td><tr class="in"><td>2</td></tr></tr>"#,
            &[r#"Closed: <tr class="in">, by <tr class="out">"#],
            "<tr class=\"out\"><td>1</td></tr>\n<tr class=\"in\"><td>2</td></tr>",
        ),
        // A `<form>` may stand in a table, but nothing that's written in it does.
        (
            "<table><form><tbody><tr><td>1</td></tr></tbody></form></table>",
            &["Closed: <tbody>, by <form>"],
            "<form><table><tbody><tr><td>1</td></tr></tbody></table></form>",
        ),
        (
            "<svg><g><div>x</div></g></svg>",
            &["Closed: <div>, by <svg>"],
            "<svg><g><foreignObject><div>x</div></foreignObject></g></svg>",
        ),
    ]);
}

#[test]
fn what_no_table_holds_is_moved_in_front_of_it() {
    assert_rows(&[
        (
            "<table>Hello <b>you</b></table>",
            &[r#"Moved: "Hello ", by <table>"#, "Moved: <b>, by <table>"],
            "<table><caption>Hello <b>you</b></caption></table>",
        ),
        // A value can be any text. All that stands side by side is one text for the browser.
        (
            "<table>Hello @{x}!</table>",
            &[r#"Moved: "Hello " + @{x} + "!", by <table>"#],
            "<table>@{children}</table>",
        ),
        // Markup between them parts them.
        (
            "<table>Hello@{children}you</table>",
            &[
                r#"Moved: "Hello", by <table>"#,
                r#"Moved: "you", by <table>"#,
            ],
            "<table><caption>Hello@{children}you</caption></table>",
        ),
        (
            r#"<table><input name="a" /></table>"#,
            &[r#"Moved: <input name="a" />, by <table>"#],
            r#"<table><input name="a" type="hidden" /></table>"#,
        ),
        // A `type` that code gives can be any one.
        (
            "<table><input type=@{x} /></table>",
            &["Moved: <input type=@{x} />, by <table>"],
            "<table><caption><input type=@{x} /></caption></table>",
        ),
        (
            "<table><tbody><tr><div>x</div><td>y</td></tr></tbody></table>",
            &["Moved: <div>, by <table>"],
            "<table><tbody><tr><td><div>x</div></td><td>y</td></tr></tbody></table>",
        ),
        (
            "<table><tbody><tr><td>a</td> or <td>b</td></tr></tbody></table>",
            &[r#"Moved: " or ", by <table>"#],
            "<table> <tbody> <tr><td>a</td> <td>b</td></tr> </tbody> </table>",
        ),
        // The table is another component's, so the outermost element that's written here is blamed.
        (
            "<tr><div>x</div><td>y</td></tr>",
            &["Moved: <div>, by <tr>"],
            "<tr><td><div>x</div></td><td>y</td></tr>",
        ),
        (
            "<tbody><tr><p>x</p></tr></tbody>",
            &["Moved: <p>, by <tbody>"],
            "<tbody><tr><td><p>x</p></td></tr></tbody>",
        ),
    ]);
}

#[test]
fn a_tag_that_a_browser_ignores_where_it_stands_is_dropped() {
    assert_rows(&[
        (
            r#"<form class="out"><div><form class="in"><input /></form></div></form>"#,
            &[r#"Dropped: <form class="in">, by <form class="out">"#],
            r#"<div><form class="out"><input /></form><form class="in"><input /></form></div>"#,
        ),
        (
            r#"<select class="out"><option>a</option><select class="in"><option>b</option></select></select>"#,
            &[r#"Dropped: <select class="in">, by <select class="out">"#],
            r#"<select class="out"><option>a</option><optgroup label="more"><option>b</option></optgroup></select>"#,
        ),
        (
            "<div><tr><td>x</td></tr></div>",
            &["Dropped: <tr>, by <div>"],
            "<div><table><tbody><tr><td>x</td></tr></tbody></table></div>",
        ),
        (
            "<div><span><td>x</td></span></div>",
            &["Dropped: <td>, by <span>"],
            "<div><span>x</span></div>",
        ),
        (
            "<ul><tbody><tr><td>x</td></tr></tbody></ul>",
            &["Dropped: <tbody>, by <ul>"],
            "<ul><li><table><tbody><tr><td>x</td></tr></tbody></table></li></ul>",
        ),
        // It's dropped wherever it stands, so nothing else is blamed.
        (
            "<head></head>",
            &["Dropped: <head>, by <head>"],
            "<header></header>",
        ),
    ]);
}

#[test]
fn a_tag_in_an_element_that_holds_only_text_becomes_text() {
    assert_rows(&[
        (
            "<textarea><b>x</b></textarea>",
            &["Text: <b>, by <textarea>"],
            "<textarea>Hello @{x}</textarea>",
        ),
        // The comment that marks its place for the browser would show in it.
        (
            "<textarea>@{children}</textarea>",
            &["Text: @{children}, by <textarea>"],
            "<label>@{children}</label>",
        ),
        // A browser that runs scripts takes it as text.
        (
            r#"<noscript><img src="/a.png" alt="" /></noscript>"#,
            &[r#"Text: <img src="/a.png" alt="" />, by <noscript>"#],
            "<noscript>Please turn scripts on.</noscript>",
        ),
        (
            r#"<iframe src="/a"><p>x</p></iframe>"#,
            &[r#"Text: <p>, by <iframe src="/a">"#],
            r#"<div><iframe src="/a"></iframe><p>x</p></div>"#,
        ),
    ]);
}

#[test]
fn an_element_that_becomes_another_kind_of_element_is_found() {
    assert_rows(&[
        (
            r#"<div><circle r="4" /></div>"#,
            &[r#"Kind: <circle r="4" />, by <div>"#],
            r#"<div><svg><circle r="4" /></svg></div>"#,
        ),
        // A browser makes an `<img>` of it.
        (
            r#"<div><image href="/a.png" /></div>"#,
            &[r#"Kind: <image href="/a.png" />, by <div>"#],
            r#"<div><img src="/a.png" alt="" /></div>"#,
        ),
        (
            "<svg><label>x</label></svg>",
            &["Kind: <label>, by <svg>"],
            "<svg><foreignObject><label>x</label></foreignObject></svg>",
        ),
        // HTML and SVG both have an `<a>`, so this one isn't the cause.
        (
            "<svg><a><label>x</label></a></svg>",
            &["Kind: <label>, by <svg>"],
            "<svg><a><circle /></a></svg>",
        ),
        // It would be the shadow root of the `<div>`, and what the `<div>` holds wouldn't show.
        (
            r#"<div><template shadowrootmode="open"><p>x</p></template></div>"#,
            &[r#"Kind: <template shadowrootmode="open">, by <template shadowrootmode="open">"#],
            "<div><template><p>x</p></template></div>",
        ),
    ]);
}

#[test]
fn what_is_written_in_a_selectedcontent_is_lost() {
    assert_rows(&[
        (
            "<select><button><selectedcontent>Pick one</selectedcontent></button><option>a</option></select>",
            &["Filled: <selectedcontent>, by <selectedcontent>"],
            "<select><button><selectedcontent></selectedcontent></button><option>a</option></select>",
        ),
        (
            "<select><button><selectedcontent>@{children}</selectedcontent></button><option>a</option></select>",
            &["Filled: <selectedcontent>, by <selectedcontent>"],
            "<select><button>@{children}<selectedcontent></selectedcontent></button><option>a</option></select>",
        ),
        // The option of another `<select>` fills nothing here.
        (
            "<select><button><selectedcontent>x</selectedcontent></button><option>a</option></select>",
            &["Filled: <selectedcontent>, by <selectedcontent>"],
            "<div><select><button><selectedcontent>x</selectedcontent></button></select><select><option>a</option></select></div>",
        ),
    ]);
}

#[test]
fn each_of_several_mistakes_is_found_and_nothing_that_follows_from_them() {
    assert_rows(&[
        (
            "<p><div>x</div></p>\n<table>y</table>",
            &["Closed: <div>, by <p>", r#"Moved: "y", by <table>"#],
            "<p>x</p>\n<table><caption>y</caption></table>",
        ),
        // The second is inside of the first, and comes up once the first is mended.
        (
            "<p><div><p>a<ul></ul></p></div></p>",
            &["Closed: <div>, by <p>"],
            "<div><div><div>a<ul></ul></div></div></div>",
        ),
        (
            r#"<p>a<div class="a">b</div>c<div class="b">d</div></p>"#,
            &[
                r#"Closed: <div class="a">, by <p>"#,
                r#"Closed: <div class="b">, by <p>"#,
            ],
            r#"<div><p>a</p><div class="a">b</div><p>c</p><div class="b">d</div></div>"#,
        ),
        (
            "<table>a<tr><td><p><div>b</div></p></td></tr></table>",
            &[r#"Moved: "a", by <table>"#, "Added tbody: <tr>, by <table>"],
            "<table><caption>a</caption><tbody><tr><td><div>b</div></td></tr></tbody></table>",
        ),
    ]);
}

/// Markup that looks wrong, or that HTML's rules don't allow, and that a browser builds as it's written.
#[test]
fn markup_that_a_browser_builds_as_it_is_written_has_no_misfit() {
    assert_fits([
        // The top of a component stands in the elements it needs, whatever its uses have around it.
        "<tr><td>@{x}</td></tr>",
        "<td>@{x}</td>",
        "<th>@{x}</th>",
        "<tbody><tr><td>@{x}</td></tr></tbody>",
        "<thead><tr><th>@{x}</th></tr></thead>",
        "<tfoot><tr><td>@{x}</td></tr></tfoot>",
        "<caption>@{x}</caption>",
        "<colgroup><col /></colgroup>",
        "<col />",
        "<li>@{x}</li>",
        "<option>@{x}</option>",
        "<circle />",
        "<g><circle /><path /></g>",
        "<a><circle /></a>",
        // Each of these needs another place, so each is asked by itself.
        "<tr><td>1</td></tr>\n<div>x</div>\n<circle />",
        "<table><tbody>@{children}</tbody></table>",
        "<table>@{children}@{html}</table>",
        "<table> <thead> <tr> <th>a</th> </tr> </thead> </table>",
        "<a><div><h2>x</h2><p>y</p></div></a>",
        "<a><svg><a><circle /></a></svg><div>x</div></a>",
        "<ul><div>x</div></ul>",
        "<span><div>x</div></span>",
        "<h1><div>x</div></h1>",
        "<label><button>x</button></label>",
        "<svg><foreignObject><p>x</p><svg><circle /></svg></foreignObject></svg>",
        "<svg><title>x</title><circle /></svg>",
        "<li><ul><li><ul><li>x</li></ul></li></ul></li>",
        "<table><tbody><tr><td><table><tbody><tr><td>x</td></tr></tbody></table></td></tr></tbody></table>",
        "<select><option><b>a</b> <span>b</span></option><hr /><option>c</option></select>",
        "<select><textarea></textarea></select>",
        "<datalist><option><b>a</b></option></datalist>",
        "<pre>\n  x\n</pre>",
        "<div><br /><hr /><img src=\"/a.png\" alt=\"\" /></div>",
        "<div></div>",
    ]);
}
