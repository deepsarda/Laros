//! It holds for as long as what's in front of the `?.` can't have changed (Language specification → Expressions → How
//! long a narrowing lasts, rules 2 and 3).

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{MAYBE, may_be_null_before, post_may_be_null};

/// A row stands behind the test of a variable that the function can assign.
const OF_A_MUT: InProject<'static> = InProject {
    before: "\
import { Post } from \"~/lib/posts\"
function string later(() => string what) { return what() }
function string show(Post? post) {
  mut Post? p = post
  if (p?.author == null) { return \"\" }",
    ..MAYBE
};

/// A row is what the component `Card` shows.
const CARD: InProject<'static> = InProject {
    path: "components/card.component.lr",
    item: "Card",
    before: "import { Post } from \"~/lib/posts\"\ncomponent Card(Post? post) {",
    after: "}\n",
    ..MAYBE
};

/// A lambda or a handler may run once the value has changed.
fn may_have_changed(name: &'static str) -> Says {
    T016::NarrowingEndedByHandler { name }.into()
}

#[test]
fn an_assignment_ends_what_the_test_said_of_what_it_assigns() {
    OF_A_MUT.assert_mistakes(vec![
        (
            "p = null\nstring a = «p.title»",
            post_may_be_null(),
            "string a = p.title\np = null",
        ),
        // The author is gone, and the post is still there.
        (
            "p.author = null\nstring a = «p.author.name»",
            may_be_null_before("Person", "name"),
            "p.author = null\nstring a = p.title",
        ),
        (
            "string a = later(() => «p.title»)",
            may_have_changed("p"),
            "Post now = p\nstring a = later(() => now.title)",
        ),
    ]);
}

#[test]
fn a_prop_is_there_in_markup_and_not_in_a_handler() {
    CARD.assert_mistakes(vec![(
        "if (post?.author != null) { <button on:click=@{() => log.info(\"a\", title: «post.title»)}>a</button> }",
        may_have_changed("post"),
        "if (post?.author != null) { <b title=@{post.title}>@{post.author.name}</b> }",
    )]);
}
