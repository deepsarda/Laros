//! What stands in the place of React's fragment, and what only looks like one: several children side by
//! side with nothing around them, since "a body may have several root elements" (Language specification →
//! Markup → Tags, rule 6), a component of your own with a name like it, and its name in a text.

use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

#[test]
fn children_side_by_side_need_nothing_around_them() {
    let mut wrong = Vec::new();
    let texts = [
        (Entry::Content, "<p>a</p><b>c</b>\n", 2),
        (Entry::Content, "a <b>c</b> d\n", 1),
        (Entry::Content, "<div><p>a</p><p>b</p> c</div>\n", 3),
        (
            Entry::Content,
            "<ul>\n  @for (T t of ts; key t.id) {\n    <li>a</li>\n    <li>b</li>\n  }\n</ul>\n",
            3,
        ),
        (
            Entry::Content,
            "@if (a) {\n  <i>b</i>\n  <i>c</i>\n} else {\n  <i>d</i>; <i>e</i>\n}\n",
            4,
        ),
        (
            Entry::File,
            "component C() {\n  <p>a</p>\n  <p>b</p>\n}\nnumber n = 1\n",
            2,
        ),
        (
            Entry::File,
            "page P() {\n  <h1>a</h1>\n  <C />\n  <p>c</p>\n}\nnumber n = 1\n",
            3,
        ),
    ];
    for (entry, text, elements) in texts {
        let checked = check(entry, text);
        let found = checked.count(SyntaxKind::ELEMENT);
        if !checked.diags.is_empty() || found != elements {
            wrong.push(format!("{text:?} has {found}\n  {:?}", checked.diags));
        }
    }
    assert_none(&wrong, texts.len());
}

#[test]
fn a_name_like_a_fragments_is_a_components_own_or_text() {
    let mut wrong = Vec::new();
    let texts = [
        "<Fragments>a</Fragments>\n",
        "<ReactFragment>a</ReactFragment>\n",
        "<React_Fragment />\n",
        "<my-fragment>a</my-fragment>\n",
        "<p>React.Fragment</p>\n",
        "<p>Write &lt;React.Fragment> by its name</p>\n",
        "<p title=\"<React.Fragment>\">a</p>\n",
        "<p>@{\"<React.Fragment>\"}</p>\n",
    ];
    for text in texts {
        let checked = check(Entry::Content, text);
        if !checked.diags.is_empty() || checked.count(SyntaxKind::ELEMENT) != 1 {
            wrong.push(format!("{text:?}\n  {:?}", checked.diags));
        }
    }
    assert_none(&wrong, texts.len());
}

#[test]
fn the_tree_of_children_side_by_side_and_of_a_fragments_name_in_text() {
    assert_parse(
        "correct_children_side_by_side",
        Entry::Content,
        "<p title=\"<React.Fragment>\">a</p><Fragments>React.Fragment</Fragments>\n",
        &[],
    );
}
