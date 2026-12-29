//! Each mistake has one error, at the place that can be changed: the tag that brings the two pieces together. No other
//! body that shows them has it again.

use super::mistakes_in;

/// The mistakes of a file of components, which come in the order of the file.
fn assert_mistakes(file: &str, expected: &[&str]) {
    let found = mistakes_in(&[("components/shown.component.lr", file)]);
    assert_eq!(found, expected, "{file}");
}

const BADGE: &str = "component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}
";

#[test]
fn a_mistake_between_two_components_is_not_one_of_those_around_them() {
    let around = "
component Line() {
  <li><p><Badge label=\"New\" /></p></li>
}

component Lines() {
  <ul><Line /></ul>
}

component Shown() {
  <section><Lines /><Line /></section>
}
";
    assert_mistakes(
        &format!("{BADGE}{around}"),
        &["Line: Closed: <Badge label=\"New\" />, which starts with <div>, by <p>"],
    );

    // The `<table>` around `Row` couldn't hold the `<div>` either.
    let row = |content: &str| {
        format!(
            "{BADGE}
component Row() {{
  Markup name = <div>New</div>
  <tr>{content}</tr>
}}

component Shown() {{
  <table><tbody><Row /></tbody></table>
}}
"
        )
    };
    assert_mistakes(
        &row("<Badge label=\"New\" />"),
        &["Row: Moved: <Badge label=\"New\" />, which starts with <div>, by <tr>"],
    );
    assert_mistakes(&row("@{name}"), &["Row: Moved: <div>, by <tr>"]);
    assert_mistakes(&row("<td><Badge label=\"New\" />@{name}</td>"), &[]);

    // An `<h2>` ends the `<p>`, and then the `<h1>` around that too.
    let line = |content: &str| {
        format!(
            "component Title() {{
  <h2>Home</h2>
}}

component Line() {{
  Markup title = <h2>Home</h2>
  <p>{content}</p>
}}

component Shown() {{
  <h1><Line /></h1>
}}
"
        )
    };
    assert_mistakes(
        &line("<Title />"),
        &["Line: Closed: <Title />, which starts with <h2>, by <p>"],
    );
    assert_mistakes(&line("@{title}"), &["Line: Closed: <h2>, by <p>"]);
}

/// It's found however many components are between, and only at the outermost.
#[test]
fn a_mistake_through_a_hundred_components() {
    let mut file = String::from("component Part0() {\n  <div>end</div>\n}\n");
    for part in 1..=100 {
        file += &format!(
            "\ncomponent Part{part}() {{\n  <span><Part{} /></span>\n}}\n",
            part - 1
        );
    }
    let shown =
        |tag: &str| format!("{file}\ncomponent Shown() {{\n  <{tag}><Part100 /></{tag}>\n}}\n");
    assert_mistakes(
        &shown("p"),
        &["Shown: Closed: <Part100 />, which holds <div> of Part0, by <p>"],
    );
    assert_mistakes(&shown("section"), &[]);
}

/// Its own error says what to mend, and until then nobody knows what it will hold.
#[test]
fn a_component_with_a_mistake_of_its_own_has_none_where_it_is_used() {
    let shown = "
component Shown() {
  <p><Card /></p>
}
";
    let card = |text: &str| format!("component Card() {{\n  <p>{text}</p>\n}}\n{shown}");
    assert_mistakes(&card("<div>New</div>"), &["Card: Closed: <div>, by <p>"]);
    assert_mistakes(
        &card("<b>New</b>"),
        &["Shown: Closed: <Card />, which starts with <p>, by <p>"],
    );
}

#[test]
fn two_mistakes_at_two_tags_are_two_errors_and_at_one_tag_one() {
    let price = "
component PriceTag() {
  <div>5 <a href=\"/help\">?</a></div>
}
";
    let two = "
component Shown() {
  <p><Badge label=\"New\" /></p>
  <a href=\"/plans\"><PriceTag /></a>
}
";
    assert_mistakes(
        &format!("{BADGE}{price}{two}"),
        &[
            "Shown: Closed: <Badge label=\"New\" />, which starts with <div>, by <p>",
            "Shown: Closed: <PriceTag />, which holds <a>, by <a>",
        ],
    );
    // A `<div>` in a `<p>`, and a link in a link. Either may come first, and the other comes up once that's mended.
    let one = |around: &str| {
        format!(
            "{BADGE}{price}\ncomponent Shown() {{\n  <a href=\"/plans\"><{around}><PriceTag /></{around}></a>\n}}\n"
        )
    };
    let both = [
        "Shown: Closed: <PriceTag />, which starts with <div>, by <p>",
        "Shown: Closed: <PriceTag />, which holds <a>, by <a>",
    ];
    let found = mistakes_in(&[("components/shown.component.lr", &one("p"))]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(both.contains(&found[0].as_str()), "{found:#?}");
    assert_mistakes(
        &one("section"),
        &["Shown: Closed: <PriceTag />, which holds <a>, by <a>"],
    );
}

/// What a component shows in two places has one error where it's written.
#[test]
fn content_that_is_shown_twice_has_one_error() {
    let both = |children: &str| {
        format!(
            "component Both(Markup children) {{
  <p>@{{children}}</p>
  <h2>@{{children}}</h2>
}}

component Shown() {{
  <Both>{children}</Both>
}}
"
        )
    };
    // It fits in neither, and the first says so.
    assert_mistakes(
        &both("<h3>Plans</h3>"),
        &["Shown: Closed: <h3>, by <p> of Both"],
    );
    assert_mistakes(&both("<b>Plans</b>"), &[]);
}
