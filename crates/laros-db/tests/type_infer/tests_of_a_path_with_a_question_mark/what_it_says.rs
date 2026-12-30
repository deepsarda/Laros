//! Where the test holds, what's behind the `?.` is there, and so is everything in front of one.

use super::{ALWAYS, MAYBE};

#[test]
fn what_stands_in_front_of_the_question_mark_is_there_too() {
    MAYBE.assert_types(&[(
        "if (post?.author != null) {\n  string a = post.author.name\n  number b = post.id\n}",
        &[
            "post: Post?",
            "post?.author: Person?",
            "null: Person?",
            "post?.author != null: boolean",
            "post: Post",
            "post.author: Person",
            "post.author.name: string",
            "post: Post",
            "post.id: number",
            "\"\": string",
        ],
    )]);
    MAYBE.assert_right(&[
        "if (post?.author != null) {\n  string a = post?.author.name\n  string b = post?.author?.name\n}",
        // Only `post` may be `null` here.
        "if (post?.title != null) { string a = greet(post.title) }",
        // A parameter never changes, so the test counts in what runs later too.
        "if (post?.author != null) { string a = later(() => post.author.name) }",
    ]);
}

/// "The compiler knows the outcome in these places" (rule 3).
#[test]
fn it_counts_wherever_the_outcome_of_the_test_is_known() {
    MAYBE.assert_right(&[
        "if (post?.author == null) { return \"\" }\nstring a = post.author.name\nnumber b = post.id",
        "boolean a = post?.author != null && post.author.isActive",
        "if (post?.author == null || post.author.isActive) { return \"\" }\nstring a = post.author.name",
        "if (!(post?.author == null)) { string a = post.title }",
        "string a = if (post?.author == null) \"\" else post.author.name",
    ]);
}

#[test]
fn each_step_of_a_longer_path_is_there() {
    MAYBE.assert_right(&[
        "if (post?.next?.next?.author != null) {\n  string a = post.next.next.author.name\n  string b = post.next.next.title\n  string c = post.next.title\n  string d = post.title\n}",
        "if (post?.editor.work?.zip != null) {\n  string a = post.editor.work.zip\n  string b = post.editor.work.city\n  string c = post.title\n}",
    ]);
    ALWAYS.assert_right(&[
        "if (post.next?.author != null) {\n  string a = post.next.author.name\n  string b = post.next.title\n}",
    ]);
}

/// "A `null` is none of them, so where the test is true, there's a value" (rule 1).
#[test]
fn a_test_with_is_says_so_too() {
    MAYBE.assert_right(&[
        "if (post?.by is Person) {\n  string? a = post.by.nick\n  string b = post.title\n}",
        "if (!(post?.by is Person)) { return \"\" }\nstring a = post.title",
        "if (post?.by is Person || post?.by is Mod) { string a = post.title }",
        "if (post?.sort is News) { string a = post.title }",
    ]);
}

/// "So does `nickname == \"ann\"`, or an `==` with any other value that's never `null`" (rule 3).
#[test]
fn an_equal_value_that_is_never_null_says_so_too() {
    MAYBE.assert_types(&[(
        "if (post?.kind == \"news\") {\n  string a = greet(post.kind)\n  string b = post.title\n}",
        &[
            "post: Post?",
            "post?.kind: string?",
            "\"news\": string",
            "post?.kind == \"news\": boolean",
            "post: Post",
            "post.kind: string",
            "greet(post.kind): string",
            "post: Post",
            "post.title: string",
            "\"\": string",
        ],
    )]);
    MAYBE.assert_right(&[
        "if (\"news\" == post?.kind) { string a = greet(post.kind) }",
        "if (post?.kind != \"news\") { return \"\" }\nstring a = greet(post.kind)\nstring b = post.title",
        "if (post?.sort == News) { string a = post.title }",
        "if (post?.id == there.id) { string a = post.title }",
        "if (post?.author?.isActive == true) { string a = post.author.name }",
        // A name of its own.
        "if (word == \"news\") { string a = greet(word) }",
    ]);
}
