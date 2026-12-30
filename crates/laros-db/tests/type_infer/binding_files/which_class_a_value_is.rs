//! `is` and `match` with the classes of a binding file: "test with `instanceof`, on a `JsError`'s `thrown` too, so a
//! package's error classes can be told apart" (API reference → 7.3 → Making a class instance, and handles). "A `match` that
//! tests classes ends with an arm for the parent, or with `_`. One on `thrown` always needs the `_`."

use laros_diagnostics::messages::{T012, T025};

use super::REFUSALS;
use super::classes_of_a_binding_file::no_member;

#[test]
fn a_thrown_error_is_asked_which_class_it_is() {
    REFUSALS.assert_types(&[
        (
            "function string show(JsError e) { return if (e.thrown is SlugTaken) e.thrown.slug else e.message }",
            &[
                "e: JsError",
                "e.thrown: JsValue",
                "e.thrown is SlugTaken: boolean",
                "e: JsError",
                "e.thrown: SlugTaken",
                "e.thrown.slug: string",
                "e: JsError",
                "e.message: string",
                "if (e.thrown is SlugTaken) e.thrown.slug else e.message: string",
            ],
        ),
        (
            "function string show(JsError e) { return match (e.thrown) { OldSlug old => \"@{old.year}\"; SlugTaken taken => taken.slug; ShopError failed => failed.code; _ => \"\" } }",
            &[
                "e: JsError",
                "e.thrown: JsValue",
                "old: OldSlug",
                "old.year: number",
                "\"@{old.year}\": string",
                "taken: SlugTaken",
                "taken.slug: string",
                "failed: ShopError",
                "failed.code: string",
                "\"\": string",
                "match (e.thrown) { OldSlug old => \"@{old.year}\"; SlugTaken taken => taken.slug; ShopError failed => failed.code; _ => \"\" }: string",
            ],
        ),
    ]);
    REFUSALS.assert_mistakes(vec![
        (
            "function string show(JsError e) { return «match (e.thrown) { SlugTaken taken => taken.slug }» }",
            T025::LeftOut {
                cases: "any other `JsValue`",
                example: "_",
            }
            .into(),
            "function string show(JsError e) { return match (e.thrown) { SlugTaken taken => taken.slug; _ => \"\" } }",
        ),
        (
            "function string show(JsError e) { return if (e.thrown is SlugTaken) «e.thrown.code» else \"\" }",
            no_member("SlugTaken", "code"),
            "function string show(JsError e) { return if (e.thrown is ShopError) e.thrown.code else \"\" }",
        ),
        // An arm behind that of the class that it extends: in the same file, in another one, and two steps up there.
        (
            "function string show(JsError e) { return match (e.thrown) { SlugTaken taken => taken.slug; «OldSlug old» => \"@{old.year}\"; _ => \"\" } }",
            T025::NeverMatches {}.into(),
            "function string show(JsError e) { return match (e.thrown) { OldSlug old => \"@{old.year}\"; SlugTaken taken => taken.slug; _ => \"\" } }",
        ),
        (
            "function string show(JsError e) { return match (e.thrown) { ShopError failed => failed.code; «OutOfStock out» => \"@{out.left}\"; _ => \"\" } }",
            T025::NeverMatches {}.into(),
            "function string show(JsError e) { return match (e.thrown) { OutOfStock out => \"@{out.left}\"; ShopError failed => failed.code; _ => \"\" } }",
        ),
        (
            "function string show(JsError e) { return match (e.thrown) { ShopError failed => failed.code; «Lost lost» => lost.place; _ => \"\" } }",
            T025::NeverMatches {}.into(),
            "function string show(JsError e) { return match (e.thrown) { Lost lost => lost.place; ShopError failed => failed.code; _ => \"\" } }",
        ),
    ]);
}

#[test]
fn a_match_names_the_classes_that_extend_one() {
    REFUSALS.assert_right(&[
        "function string show(SlugTaken taken) { return match (taken) { OldSlug old => \"@{old.year}\"; SlugTaken other => other.slug } }",
        "function string show(SlugTaken taken) { return if (taken is OldSlug) \"@{taken.year}\" else taken.slug }",
        // The class is in another file than those that extend it.
        "function string show(ShopError failed) { return match (failed) { OutOfStock out => \"@{out.left}\"; Returned back => back.code; ShopError other => other.explain().orBug(\"It has a code\") } }",
    ]);
    REFUSALS.assert_mistakes(vec![
        (
            "function string show(ShopError failed) { return «match (failed) { OutOfStock out => out.code; Returned back => back.code }» }",
            T025::LeftOut {
                cases: "any other `ShopError`",
                example: "_",
            }
            .into(),
            "function string show(ShopError failed) { return match (failed) { OutOfStock out => out.code; Returned back => back.code; _ => \"\" } }",
        ),
        (
            "function string show(ShopError failed) { return match (failed) { ShopError other => other.code; «OutOfStock out» => \"@{out.left}\" } }",
            T025::NeverMatches {}.into(),
            "function string show(ShopError failed) { return match (failed) { OutOfStock out => \"@{out.left}\"; ShopError other => other.code } }",
        ),
        (
            "function string show(ShopError failed) { return match (failed) { «SlugTaken taken» => taken.slug; _ => \"\" } }",
            T012::NotMember {
                target: "SlugTaken",
                found: "ShopError",
            }
            .into(),
            "function string show(ShopError failed) { return match (failed) { OutOfStock out => out.code; _ => \"\" } }",
        ),
    ]);
}

/// `find` gives a `PayError | SlugTaken`.
#[test]
fn a_union_of_two_classes_has_them_as_its_cases() {
    REFUSALS.assert_types(&[(
        "function Result<string, JsError> show() { return Ok(match (find(\"a\")?) { PayError failed => failed.kind; SlugTaken taken => taken.slug }) }",
        &[
            "\"a\": string",
            "find(\"a\"): Result<PayError | SlugTaken, JsError>",
            "find(\"a\")?: PayError | SlugTaken",
            "failed: PayError",
            "failed.kind: string",
            "taken: SlugTaken",
            "taken.slug: string",
            "match (find(\"a\")?) { PayError failed => failed.kind; SlugTaken taken => taken.slug }: string",
            "Ok(match (find(\"a\")?) { PayError failed => failed.kind; SlugTaken taken => taken.slug }): Result<string, JsError>",
        ],
    )]);
}
