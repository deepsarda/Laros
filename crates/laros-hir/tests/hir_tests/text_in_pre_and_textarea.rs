//! "The text inside `<pre>` and `<textarea>`" is "kept exactly as written", and "one line break
//! straight after `<pre>` or `<textarea>` doesn't count" (Language specification → Markup →
//! Whitespace in text, rule 4). It's inside however deep it stands: in an element, in the braces of
//! an `@if`, in a value inserted with `@{ }`. White space between the statements in such braces is
//! code all the same, "never text" (rule 3), and past the element's end the usual rules hold.

use laros_hir::{BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;
use crate::same_lines::assert_same_lines;

pub(super) const KEEPING: [&str; 2] = ["pre", "textarea"];

/// The whole body of the first declaration of `src`, a component's file with no error.
#[track_caller]
pub(super) fn dump(src: &str) -> String {
    let file = fp("c.component.lr");
    let parsed = parse_file(&file, src);
    assert_eq!(parsed.errors(), &[], "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    lower_body_alone(&owner).0.dump()
}

/// A component with the body `body`, in whose markup `lines` is a list of strings and `x` a
/// boolean.
fn component(body: &str) -> String {
    format!("component C(List<string> lines, boolean x) {{\n  {body}\n}}\n")
}

/// Asserts the whole lowered body of a component whose body is `marked`, with every text of its
/// markup in « ». All of a text shows, or what stands behind a `→`: `«\n  a→  a»` shows `  a`.
///
/// The rest of the body is that of the same markup with a word in place of each text that shows,
/// and with nothing for one that doesn't. The body is the same with every line of the file ending
/// in `\r\n`: "a line break written in the file is `\n`" in what's kept, "whatever line endings the
/// file uses" (rule 4).
#[track_caller]
pub(super) fn assert_texts(marked: &str) {
    let (mut written, mut with_words) = (String::new(), String::new());
    let mut shown = Vec::new();
    for (n, part) in marked.split(['«', '»']).enumerate() {
        if n % 2 == 0 {
            written.push_str(part);
            with_words.push_str(part);
            continue;
        }
        let (text, shows) = part.split_once('→').unwrap_or((part, part));
        written.push_str(text);
        if !shows.is_empty() {
            with_words.push_str(&format!("T{}", shown.len()));
            shown.push(shows);
        }
    }

    let mut expected = dump(&component(&with_words));
    assert_eq!(expected.matches("Text(").count(), shown.len(), "{marked}");
    for (n, text) in shown.iter().enumerate() {
        let word = format!("Text(\"T{n}\")");
        assert_eq!(expected.matches(&word).count(), 1, "{marked}");
        expected = expected.replace(&word, &format!("Text({text:?})"));
    }
    let written = component(&written);
    for src in [written.clone(), with_crlf(&written)] {
        assert_same_lines!(dump(&src), expected, "{src:?}");
    }
}

/// `src` with each of its line breaks written `\r\n`.
pub(super) fn with_crlf(src: &str) -> String {
    src.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// Asserts the texts of `inside`, in a `<pre>` and in a `<textarea>`.
#[track_caller]
pub(super) fn assert_texts_inside(inside: &str) {
    for tag in KEEPING {
        assert_texts(&format!("<{tag}>{inside}</{tag}>"));
    }
}

/// Written out once, with every part of the body.
#[test]
fn a_pre_with_an_if_in_it_keeps_its_texts_and_no_white_space_between_statements() {
    let src = concat!(
        "component C(boolean x) {\n",
        "  <pre>\n",
        " a@if (x) {\n",
        "    <b>  b\n",
        "</b>\n",
        "\n",
        "    <i> </i>\n",
        "  }  c</pre>\n",
        "  <p>  d  </p>\n",
        "}\n",
    );
    let body = r#"root: b1
params:
  l0 (x)
locals:
  l0: Local { name: Name("x"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0), Idx(1)], role: Markup }
  b1: Block { stmts: [Idx(3), Idx(4)], role: Markup }
stmts:
  s0: Markup(Idx(0))
  s1: Markup(Idx(1))
  s2: If { cond: Idx(0), then_block: Idx(0), else_branch: None }
  s3: Markup(Idx(2))
  s4: Markup(Idx(3))
exprs:
  e0: Path(Path { segments: [Name("x")] })
elements:
  el0: Element { tag: Name("b"), is_component: false, has_closing_tag: true, attrs: [], children: [Text("  b\n")] }
  el1: Element { tag: Name("i"), is_component: false, has_closing_tag: true, attrs: [], children: [Text(" ")] }
  el2: Element { tag: Name("pre"), is_component: false, has_closing_tag: true, attrs: [], children: [Text(" a"), Stmt(Idx(2)), Text("  c")] }
  el3: Element { tag: Name("p"), is_component: false, has_closing_tag: true, attrs: [], children: [Text(" d ")] }
"#;
    assert_same_lines!(dump(src), body);
}

#[test]
fn text_is_kept_as_written_in_every_block_inside_the_element() {
    for inside in [
        "« a  b\n»<b>«  c \n\t d »</b>«\n\n e  »",
        "@if (x) { <b>«  a   b »</b> }",
        "@if (x) { <b>«a»</b> } else { <i>«\n  a  b\n»</i> }",
        "@if (x) { <b>« »</b> } else if (x) { <i>«  »</i> } else { <u>«\n»</u> }",
        "@for (string l of lines; key l) { <span>«  »@{l}«\n»</span> }",
        "@match (x) { true => <b>« a\n»</b>; false => { <i>«  b  »</i>\n\n  <u>«\n»</u> } }",
        "@match (x) { true => if (x) { <b>« a\n»</b> }; false => for (string l of lines; key l) { <b>«  b»</b> } }",
        "<Boundary>« a  »@catch (e, retry) { <b>«  b\n  c  »</b> }</Boundary>",
        "«  a  »@if (x) { <b>« b\n»</b> }«\n  c»",
    ] {
        assert_texts_inside(inside);
    }
}

#[test]
fn text_is_kept_as_written_in_elements_and_blocks_inside_one_another() {
    for inside in [
        "@if (x) { <b>« a  »<i>«  b\n»</i>«\n»</b> }",
        "<b>«  a  »@if (x) { <i>« b\n»@for (string l of lines; key l) { <u>«  c  »</u> }«\n d»</i> }</b>",
        "@for (string l of lines; key l) { if (x) { <b>« a  »</b> } else { match (x) { _ => <i>«  b\n»</i> } } }",
        "<Card>«  a  »@if (x) { <b>« b\n»</b> }</Card>",
    ] {
        assert_texts_inside(inside);
    }
}

/// An element written in the value of an `@{ }`, in a lambda there too.
#[test]
fn text_is_kept_as_written_in_the_elements_of_an_inserted_value() {
    for inside in [
        "@{<b>« a  b »</b>}",
        "@{if (x) { <b>«a   b\n»</b> } else { nothing }}",
        "@{match (x) { true => <b>«  a»</b>; false => { <i>«b\n\n»</i> } }}",
        "@{lines.map((string l) => <b>«  »@{l}«\n»</b>)}",
        "@{lines.map((string l) => { Markup m = <b>«  a  »</b>; return m })}",
        "<b>@{<i>«  »@if (x) { <u>« a\n»</u> }</i>}«  b  »</b>",
        "@if (x) { <b>@{<i>« a  »</i>}</b> }",
    ] {
        assert_texts_inside(inside);
    }
}

/// What an attribute is given is a value and no text of the element it stands on, so an element
/// in it goes by the usual rules, and a `<pre>` there keeps its own text.
#[test]
fn text_of_an_element_in_an_attributes_value_is_not_inside_the_element_around_the_tag() {
    for inside in [
        "<Card note=@{<b>«  a  b → a b »</b>}>«  c  »</Card>",
        "<Card note=@{if (x) { <b>«\n a  b\n→a b»</b> } else { nothing }}>«\n c  »</Card>",
        "@if (x) { <Card note=@{<b>«\n a  →a »</b>} />\n <b>«  c  »</b> }",
        "<Card note=@{<pre>« a  b »</pre>} last=@{<b>«  c  → c »</b>}>«  d\n»</Card>",
        "@{<Card note=@{<b>«  a\n→ a»</b>}>«  c\n»</Card>}",
    ] {
        assert_texts_inside(inside);
    }
}

/// "As in HTML, one line break straight after `<pre>` or `<textarea>` doesn't count": after either
/// of the two, and after no other element inside them.
#[test]
fn one_line_break_straight_after_the_elements_start_does_not_count() {
    for tag in KEEPING {
        for inside in [
            "«\n  a→  a»",
            "«\r\n  a→  a»",
            "«\n\n a→\n a»",
            "«\n→»",
            "«\n→»<b>«\n a»</b>",
            // Comments are taken out first.
            "<!-- c -->«\n a→ a»",
            // Something else comes before the line break.
            "« \n a»",
            "<b>«a»</b>«\n b»",
            "@if (x) { <b>«\n a»</b> }«\n b»",
            "@{x}«\n a»",
            "@{<b>«\n a»</b>}",
        ] {
            let element = format!("<{tag}>{inside}</{tag}>");
            assert_texts(&element);
            assert_texts(&format!("<div>@if (x) {{ {element} }}</div>"));
            assert_texts(&format!("Markup m = {element}\n  <p>@{{m}}</p>"));
        }
    }
    // The one inside the other has a start of its own.
    assert_texts("<pre>@if (x) { <textarea>«\n a→ a»</textarea> }«\n b»</pre>");
}

#[test]
fn past_the_elements_end_the_usual_rules_hold_again() {
    for tag in KEEPING {
        let kept = format!("<{tag}>« a  »@if (x) {{ <b>«  b\n»</b> }}</{tag}>");
        for around in [
            // In its element's own content, on both of its sides.
            "<div>«\n  a  b\n→a b »§«\n  c  d\n→ c d»</div>",
            // The next one in the same braces, and the text behind them.
            "<div>@if (x) { §\n <b>«  c  d\n→ c d»</b> }«  e  → e »</div>",
            "<div>@if (x) { § } else { <b>«\n c  d →c d »</b> }</div>",
            "<div>@for (string l of lines; key l) { § }<b>«  c\n  d  → c d »</b></div>",
            "<div>@match (x) { true => §; false => <b>«  c  d→ c d»</b> }</div>",
            // In an inserted value, and behind it.
            "<div>@{if (x) { § } else { <b>«\n c  d\n→c d»</b> }}«  e  f→ e f»</div>",
            // The next statement of the body.
            "§\n  <p>«\n  c  d\n→c d»</p>",
            "Markup m = §\n  Markup n = <b>«  c  d  → c d »</b>",
            "Markup m = §\n  function Markup g() { return <b>«  c\n d  → c d »</b> }",
        ] {
            assert_texts(&around.replace('§', &kept));
        }
    }
}

/// White space is the usual kind's in every other element, a component named like one of the two
/// included.
#[test]
fn text_in_a_block_inside_any_other_element_follows_the_usual_rules() {
    for tag in ["div", "code", "Pre", "Textarea"] {
        for inside in [
            "@if (x) { <b>«  a   b\n→ a b»</b> }",
            "@for (string l of lines; key l) { <b>«\n→»@{l}«  → »</b> }",
            "@{if (x) { <b>«a \n b →a b »</b> } else { nothing }}",
        ] {
            assert_texts(&format!("<{tag}>{inside}</{tag}>"));
        }
    }
}
