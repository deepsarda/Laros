//! What such a test doesn't say: where it may have passed with a `null`, and of a path that nobody tested.

use laros_diagnostics::messages::{T010, T019};

use super::{ALWAYS, MAYBE, may_be_null_before, post_may_be_null};

#[test]
fn where_a_null_may_have_passed_the_post_may_be_null() {
    MAYBE.assert_mistakes(vec![
        (
            "if (post?.author == null) { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.author == null) { return \"\" }\nstring a = post.title",
        ),
        (
            "if (post?.author != null) { return \"\" } else { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.author != null) { string a = post.title } else { return \"\" }",
        ),
        (
            "if (post?.author != null || flag) { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.author != null && flag) { string a = post.title }",
        ),
        (
            "if (post?.kind != \"news\") { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.kind == \"news\") { string a = post.title }",
        ),
        // `word` may be `null` as well, and then the two are equal.
        (
            "if (post?.kind == word) { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.kind == there.title) { string a = post.title }",
        ),
        (
            "if (word == post?.kind) { string a = «post.title» }",
            post_may_be_null(),
            "if (there.title == post?.kind) { string a = post.title }",
        ),
        (
            "if (!(post?.by is Person)) { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.by is Person) { string a = post.title }",
        ),
    ]);
}

#[test]
fn another_path_may_still_be_null() {
    MAYBE.assert_mistakes(vec![
        (
            "if (post?.author != null) { string a = greet(«post.author.nick») }",
            T010::MaybeNull { found: "string?" }.into(),
            "if (post?.author != null) { string a = greet(post.author.name) }",
        ),
        (
            "if (post?.author != null) { string a = «post.next.title» }",
            post_may_be_null(),
            "if (post?.next != null) { string a = post.next.title }",
        ),
        (
            "if (there.next?.author != null) { string a = «post.title» }",
            post_may_be_null(),
            "if (there.next?.author != null) { string a = there.next.title }",
        ),
    ]);
}

/// "Only a name or a field path narrows. A call or an index never does" (rule 5).
#[test]
fn a_call_or_an_item_at_the_end_says_nothing_about_the_post() {
    MAYBE.assert_mistakes(vec![
        (
            "if (post?.title.trim() == \"a\") { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.title == \"a\") { string a = post.title }",
        ),
        (
            "if (post?.tags[0] != null) { string a = «post.title» }",
            post_may_be_null(),
            "if (post?.tags != null) { string a = post.title }",
        ),
    ]);
}

/// Without a test that says so, asking a value for `null` that never is one stays a mistake.
#[test]
fn what_no_test_was_about_is_never_null() {
    let no_dot = || T019::NeverNull { found: "Person" }.into();
    let no_fallback = || T019::NeverUsed { found: "string" }.into();
    ALWAYS.assert_mistakes(vec![
        (
            "string a = post.editor«?.»name",
            no_dot(),
            "string a = post.editor.name",
        ),
        (
            "string a = post.title «??» \"a\"",
            no_fallback(),
            "string a = post.kind ?? \"a\"",
        ),
        (
            "boolean a = post.id != «null»",
            T010::NullNotTaken { expected: "number" }.into(),
            "boolean a = post.kind != null",
        ),
    ]);
    // The test was about `post`, and neither line has a `?.` behind that.
    MAYBE.assert_mistakes(vec![
        (
            "if (post != null) { string a = post.editor«?.»name }",
            no_dot(),
            "if (post != null) { string a = post.editor.name }",
        ),
        (
            "if (post != null) { string a = post.title «??» \"a\" }",
            no_fallback(),
            "if (post != null) { string a = post.kind ?? \"a\" }",
        ),
    ]);
}

#[test]
fn a_part_of_the_author_needs_a_test_of_the_author() {
    MAYBE.assert_mistakes(vec![(
        "if (post?.title != null) { string a = «post.author.name» }",
        may_be_null_before("Person", "name"),
        "if (post?.author != null) { string a = post.author.name }",
    )]);
}
