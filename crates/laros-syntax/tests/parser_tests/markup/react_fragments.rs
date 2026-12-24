//! React's fragment by its name: `<React.Fragment>…</React.Fragment>`. For `Fragment` there's "nothing:
//! write its children by themselves" (API reference → 3.10 JavaScript globals and what replaces them), since
//! "a body may have several root elements" (Language specification → Markup → Tags, rule 6). So its tags
//! are the one mistake, whatever they hold.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error of a fragment, at the name in its start tag that starts at `start`.
fn no_fragment(start: usize) -> Diag {
    diag(
        Code::S121,
        start..start + NAME.len(),
        NAME,
        "`React.Fragment` can't name a tag: a tag's name is made of letters, digits, `_` and `-`",
        "Use what's inside it by itself: markup holds any number of children side by side.",
    )
}

const NAME: &str = "React.Fragment";

/// What's wrong with the fragment in `text`, if anything: it's not the one error, or what's in it and
/// around it isn't what an element of the name `any_name` has there.
fn reads_otherwise(entry: Entry, text: &str, any_name: &str) -> Option<String> {
    let written = check(entry, text);
    let meant = check(entry, &text.replace(NAME, any_name));
    assert_eq!(meant.diags, [], "{text:?} with another name");
    let tree = |checked: &crate::Checked, name: &str| -> Vec<String> {
        without_trivia(&checked.root())
            .iter()
            .map(|line| line.trim_start().to_owned())
            .filter(|line| line != "ERROR" && !line.contains(name))
            .collect()
    };
    let is_right = written.diags == [no_fragment(at(text, NAME, 0).start)]
        && tree(&written, NAME) == tree(&meant, any_name);
    (!is_right).then(|| format!("{text:?}\n  {:?}", written.diags))
}

#[test]
fn a_fragment_by_its_name_is_one_error_and_what_it_holds_is_read() {
    use Entry::{Body, Content, File};
    let texts = [
        (Content, "<React.Fragment>a</React.Fragment>\n"),
        (
            Content,
            "<React.Fragment><p>a</p><b>c</b></React.Fragment>\n<i>z</i>\n",
        ),
        (
            Content,
            "<React.Fragment>\n  <p>a</p>\n  @{b}\n</React.Fragment>\n<i>z</i>\n",
        ),
        (
            Content,
            "<React.Fragment key=\"a\"><p>a</p></React.Fragment>\n<i>z</i>\n",
        ),
        (
            Content,
            "<React.Fragment key=@{a.id}><p>a</p></React.Fragment>\n<i>z</i>\n",
        ),
        (Content, "<React.Fragment></React.Fragment>\n<i>z</i>\n"),
        (Content, "<React.Fragment />\n<i>z</i>\n"),
        (
            Content,
            "<div>a <React.Fragment>b</React.Fragment> c</div>\n<i>z</i>\n",
        ),
        (
            Content,
            "<ul>@for (T t of ts; key t.id) { <React.Fragment><li>a</li><li>b</li></React.Fragment> }</ul>\n",
        ),
        (
            Content,
            "<p>@if (a) { <React.Fragment>b</React.Fragment> } else { c }</p>\n",
        ),
        (
            File,
            "component C() {\n  <React.Fragment>\n    <p>a</p>\n    <p>b</p>\n  </React.Fragment>\n}\nnumber n = 1\n",
        ),
        (
            File,
            "function Markup f() {\n  return <React.Fragment>a</React.Fragment>\n}\nnumber n = 1\n",
        ),
        (
            File,
            "Markup m = <React.Fragment>a <b>c</b></React.Fragment>\nnumber n = 1\n",
        ),
        (
            Body,
            "x = f(<React.Fragment>a</React.Fragment>, 1)\nz = 1\n",
        ),
    ];
    let mut wrong = Vec::new();
    for (entry, text) in texts {
        wrong.extend(reads_otherwise(entry, text, "Card"));
    }
    assert_none(&wrong, texts.len());
}

#[test]
fn each_fragment_is_an_error_of_its_own() {
    let input = "<React.Fragment key=\"a\">\n  <React.Fragment>b</React.Fragment>\n  <p>c</p>\n</React.Fragment>\n";
    let checked = assert_parse(
        "react_fragments",
        Entry::Content,
        input,
        &[
            no_fragment(at(input, NAME, 0).start),
            no_fragment(at(input, NAME, 1).start),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 3);
}

/// Another member of `React` before a `.` is a component's name with a dot, as `Card.Header` is.
#[test]
fn a_tag_with_a_dot_that_is_no_fragment_is_told_to_have_one_name() {
    let mut wrong = Vec::new();
    for (name, one_name) in [
        ("Card.Fragment", "CardFragment"),
        ("React.Fragments", "Fragments"),
        ("Card.Header", "CardHeader"),
    ] {
        let input = format!("<{name}>a</{name}>\n<i>z</i>\n");
        let found = check(Entry::Content, &input).diags;
        let meant = diag(
            Code::S121,
            at(&input, name, 0),
            name,
            &format!(
                "`{name}` can't name a tag: a tag's name is made of letters, digits, `_` and `-`"
            ),
            &format!("Write one name, like <{one_name}>."),
        );
        if found != [meant] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, 3);
}
