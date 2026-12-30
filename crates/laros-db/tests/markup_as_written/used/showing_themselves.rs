//! Components that show themselves, like a comment with its answers, or each other. `mistakes_in` works each answer out
//! twice, with the bodies asked in two orders, and both have to say the same.

use super::{assert_uses, mistakes_in};

#[test]
fn a_component_that_shows_itself() {
    let components = r#"component Thread(List<string> answers) {
  <div class="comment">Hello</div>
  <ul>@for (string a of answers; key a) { <li><Thread answers=@{answers} /></li> }</ul>
}

component Folder(List<string> names) {
  <b>Files</b>
  <span>@for (string n of names; key n) { <i><Folder names=@{names} /></i> }</span>
}
"#;
    assert_uses(
        components,
        &[
            (
                "<p><Thread answers=@{xs} /></p>",
                &["Shown: Closed: <Thread answers=@{xs} />, which starts with <div>, by <p>"],
                "<p><Folder names=@{xs} /></p>",
            ),
            (
                "<table><tbody><Folder names=@{xs} /></tbody></table>",
                &["Shown: Moved: <Folder names=@{xs} />, which starts with <b>, by <table>"],
                "<table><tbody><tr><td><Folder names=@{xs} /></td></tr></tbody></table>",
            ),
        ],
    );
}

fn assert_mistakes(file: &str, expected: &[&str]) {
    let found = mistakes_in(&[("components/thread.component.lr", file)]);
    assert_eq!(found, expected, "{file}");
}

/// The mistake is in the component, at the tag that shows it again. Whoever uses it has none.
#[test]
fn a_component_that_does_not_fit_in_itself() {
    let thread = |around: &str| {
        format!(
            "component Thread(List<string> answers) {{
  <div class=\"comment\">Hello</div>
  <section><{around}>@for (string a of answers; key a) {{ <Thread answers=@{{answers}} /> }}</{around}></section>
}}

component Post(List<string> answers) {{
  <article><Thread answers=@{{answers}} /></article>
}}
"
        )
    };
    let again = "Thread: Closed: <Thread answers=@{answers} />, which";
    assert_mistakes(
        &thread("p"),
        &[&format!("{again} starts with <div>, by <p>")],
    );
    assert_mistakes(&thread("a"), &[&format!("{again} holds <a>, by <a>")]);
    assert_mistakes(&thread("b"), &[]);
}

/// The usual way to write a tree inside one component.
#[test]
fn a_function_of_the_body_that_shows_itself() {
    let tree = |around: &str| {
        format!(
            "component Files(List<string> names) {{
  function Markup branch(string name) {{
    return <{around}>@{{name}} <span>@for (string n of names; key n) {{ branch(n) }}</span></{around}>
  }}
  <div>@{{branch(\"all\")}}</div>
}}
"
        )
    };
    assert_mistakes(&tree("p"), &["Files: Closed: <p>, by <p>"]);
    assert_mistakes(&tree("div"), &[]);
}

#[test]
fn two_components_that_show_each_other() {
    let menu = |around: &str| {
        format!(
            "component Menu(List<string> names) {{
  <ul>@for (string n of names; key n) {{ <li><Entry name=@{{n}} names=@{{names}} /></li> }}</ul>
}}

component Entry(string name, List<string> names) {{
  <{around}>@{{name}}@if (names.length > 0) {{ <Menu names=@{{names}} /> }}</{around}>
}}
"
        )
    };
    assert_mistakes(
        &menu("p"),
        &["Entry: Closed: <Menu names=@{names} />, which starts with <ul>, by <p>"],
    );
    assert_mistakes(&menu("div"), &[]);

    // Neither holds a link in a link by itself: it's the `<a>` of `Entry` around the one that `Menu` starts with.
    let links = |name: &str| {
        format!(
            "component Menu(List<string> names) {{
  {name}
  <div>@for (string n of names; key n) {{ <Entry name=@{{n}} names=@{{names}} /> }}</div>
}}

component Entry(string name, List<string> names) {{
  <a href=\"/menu\">@{{name}} <span><Menu names=@{{names}} /></span></a>
}}
"
        )
    };
    assert_mistakes(
        &links("<a href=\"/all\">All</a>"),
        &["Entry: Closed: <Menu names=@{names} />, which starts with <a>, by <a>"],
    );
    // `Entry` still comes round to itself, through `Menu`.
    assert_mistakes(
        &links("<b>All</b>"),
        &["Entry: Closed: <Menu names=@{names} />, which holds <a> of Entry, by <a>"],
    );
}

/// What fits in neither comes to each of the two also through the other one. Which of them the error names may be either,
/// but it's the same one whichever component is asked first.
#[test]
fn two_components_that_show_each_other_and_others() {
    let shown = |around: &str| {
        format!(
            "component Title() {{
  <h2>Home</h2>
}}

component Badge() {{
  <div>New</div>
}}

component Menu() {{
  <Entry />
  <Title />
}}

component Entry() {{
  <Menu />
  <Badge />
}}

component First() {{
  <{around}><Menu /></{around}>
}}

component Second() {{
  <{around}><Entry /></{around}>
}}
"
        )
    };
    let found = mistakes_in(&[("components/thread.component.lr", &shown("p"))]);
    let [first, second] = &found[..] else {
        panic!("{found:#?}");
    };
    for (found, tag) in [
        (first, "First: Closed: <Menu />"),
        (second, "Second: Closed: <Entry />"),
    ] {
        let either = ["<h2> of Title", "<div> of Badge"]
            .map(|what| format!("{tag}, which starts with {what}, by <p>"));
        assert!(either.contains(found), "{found}");
    }
    assert_mistakes(&shown("section"), &[]);
}

/// What's found at a tag doesn't depend on the tags above it.
#[test]
fn two_components_that_hand_their_content_on_to_each_other() {
    let components = "component Answer(List<string> more, Markup children) {
  <p>@{children}</p>
  if (more.length > 0) { <Answers more=@{more}>More</Answers> }
}

component Answers(List<string> more, Markup children) {
  <Answer more=@{more}>@{children}</Answer>
}
";
    assert_uses(
        components,
        &[
            (
                "<Answers more=@{xs}><div>Yes</div></Answers>",
                &["Shown: Closed: <div>, by <p> of Answer"],
                "<Answers more=@{xs}><b>Yes</b></Answers>",
            ),
            (
                "<Answer more=@{xs}>No</Answer>\n<Answers more=@{xs}><div>Yes</div></Answers>",
                &["Shown: Closed: <div>, by <p> of Answer"],
                "<Answer more=@{xs}>No</Answer>\n<Answers more=@{xs}><b>Yes</b></Answers>",
            ),
        ],
    );
}

/// With one more list around it each time.
#[test]
fn a_component_that_hands_its_content_on_to_itself() {
    let shown = |content: &str| {
        format!(
            "component Outline(number depth, Markup children) {{
  if (depth > 0) {{
    <Outline depth=@{{depth - 1}}><ul><li>@{{children}}</li></ul></Outline>
  }} else {{
    <section>@{{children}}</section>
  }}
}}

component Shown() {{
  <Outline depth=@{{2}}>{content}</Outline>
}}
"
        )
    };
    assert_mistakes(
        &shown("<li>Plans</li>"),
        &["Shown: Closed: <li>, by <li> of Outline"],
    );
    assert_mistakes(&shown("<b>Plans</b>"), &[]);
}

/// Ten marks that can stand in each other in millions of orders.
#[test]
fn a_component_that_shows_itself_in_many_marks() {
    let marks = [
        "b", "i", "u", "s", "em", "strong", "code", "sub", "sup", "small",
    ];
    let inline = |last: &str| {
        let marked = marks.map(|mark| {
            format!("  if (kind == \"{mark}\") {{ <{mark}><Inline kind=@{{next}} next=\"\" /></{mark}> }}\n")
        });
        format!(
            "component Inline(string kind, string next) {{\n{}  if (kind == \"\") {{ {last} }}\n}}\n",
            marked.concat()
        )
    };
    let shown = "
component Shown(string kind) {
  <p><Inline kind=@{kind} next=\"\" /></p>
}
";
    assert_mistakes(&(inline("<span>end</span>") + shown), &[]);
    assert_mistakes(
        &(inline("<div>end</div>") + shown),
        &["Shown: Closed: <Inline kind=@{kind} next=\"\" />, which starts with <div>, by <p>"],
    );
}
