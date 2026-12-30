//! After a test for `null`, a `??`, a `?.` and a second test for `null` do "no harm" (Language specification →
//! Expressions → Null handling), though the value is never `null` there.

use super::MAYBE;

#[test]
fn a_fallback_or_a_second_question_mark_does_no_harm_after_a_test() {
    MAYBE.assert_right(&[
        "if (post != null) { string a = post?.title ?? \"none\" }",
        "if (post != null) { string a = post?.editor?.name ?? \"none\" }",
        "if (post != null) { string a = post?.editor.home?.city ?? \"none\" }",
        "if (post != null) { string a = post?.title.trim() ?? \"none\" }",
        "if (post?.author != null) { string a = post?.author?.name ?? \"none\" }",
    ]);
}

#[test]
fn a_second_test_for_null_does_no_harm_after_the_first() {
    MAYBE.assert_right(&[
        "if (post != null) {\n  if (post != null) { string a = post.title }\n}",
        "if (post?.author != null) {\n  if (post?.author != null) { string a = post.author.name }\n}",
        "if (post?.author == null) { return \"\" }\nif (post == null) { return \"\" }\nstring a = post.title",
    ]);
}
