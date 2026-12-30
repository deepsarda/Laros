//! What an interface that extends others has (Compiler → 11. Type checking → At a package's and a binding file's
//! boundary): "a class fits its base class and its interfaces by what it has, every field and every function that the
//! other type declares, as TypeScript compares them". Of a parent that's JavaScript's own, nothing is known.

use laros_diagnostics::messages::{T010, T014};

use crate::programs::{Says, does_not_fit};

use super::DRAWING;

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

fn no_member(ty: &'static str, name: &'static str) -> Says {
    T014::NoSuchMember { ty, name }.into()
}

/// `Circle extends Shape<number>, Named`, and `copy(): this` is of `Shape`.
#[test]
fn a_type_has_the_fields_and_functions_of_its_parents() {
    DRAWING.assert_types(&[
        (
            "function List<number> sketch(Circle circle) { return circle.tags.appendedAll([circle.value, circle.radius]) }",
            &[
                "circle: Circle",
                "circle.tags: List<number>",
                "circle: Circle",
                "circle.value: number",
                "circle: Circle",
                "circle.radius: number",
                "[circle.value, circle.radius]: List<number>",
                "circle.tags.appendedAll([circle.value, circle.radius]): List<number>",
            ],
        ),
        (
            "function string sketch(Circle circle) { return circle.name }",
            &["circle: Circle", "circle.name: string"],
        ),
        (
            "function Result<Circle, JsError> sketch(Circle circle) { return circle.copy() }",
            &["circle: Circle", "circle.copy(): Result<Circle, JsError>"],
        ),
        // A getter is a field, with the type that it gives.
        (
            "function string sketch(Circle circle) { return circle.fill.name }",
            &[
                "circle: Circle",
                "circle.fill: Named",
                "circle.fill.name: string",
            ],
        ),
        // `Dot extends Point`, an alias of an object type.
        (
            "function number sketch(Dot dot) { return dot.y }",
            &["dot: Dot", "dot.y: number"],
        ),
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch(Circle circle) { return «circle.value» }",
            mismatch("number", "string"),
            "function string sketch(Circle circle) { return circle.id }",
        ),
        (
            "function Result<void, JsError> sketch(Circle circle) { return circle.put(«\"red\"») }",
            mismatch("string", "number"),
            "function Result<void, JsError> sketch(Circle circle) { return circle.put(3) }",
        ),
        (
            "function string sketch(Circle circle) { return «circle.fill» }",
            mismatch("Named", "string"),
            "function string sketch(Circle circle) { return circle.fill.id }",
        ),
        (
            "function number sketch(Circle circle) { return «circle.width» }",
            no_member("Circle", "width"),
            "function number sketch(Circle circle) { return circle.radius }",
        ),
        (
            "function number sketch(Dot dot) { return «dot.depth» }",
            no_member("Dot", "depth"),
            "function number sketch(Dot dot) { return dot.x }",
        ),
    ]);
}

/// `Turned<A, B> extends Pair<B, A>`.
#[test]
fn a_parent_is_given_the_type_arguments_in_its_own_order() {
    DRAWING.assert_types(&[
        (
            "function number sketch(Turned<string, number> it) { return it.first }",
            &["it: Turned<string, number>", "it.first: number"],
        ),
        (
            "function string sketch(Turned<string, number> it) { return it.second }",
            &["it: Turned<string, number>", "it.second: string"],
        ),
        (
            "function string sketch(Turned<string, number> it) { return it.third }",
            &["it: Turned<string, number>", "it.third: string"],
        ),
    ]);
    DRAWING.assert_mistakes(vec![(
        "function string sketch(Turned<string, number> it) { return «it.first» }",
        mismatch("number", "string"),
        "function string sketch(Turned<number, string> it) { return it.first }",
    )]);
}

/// `Label` says itself that its `value` is `"a"` or `"b"`. What its parent's `put` takes is a `string` all the same.
#[test]
fn a_field_that_a_type_says_anew_is_its_own() {
    DRAWING.assert_types(&[(
        "function string sketch(Label label) { return label.value }",
        &["label: Label", "label.value: \"a\" | \"b\""],
    )]);
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch(Label label) { return label.put(\"any\") }",
    ]);
}

#[test]
fn a_type_goes_where_one_of_its_parents_is_expected() {
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch(Circle circle) { return named(circle) }",
        "function Shape<number> sketch(Circle circle) { return circle }",
        "function Pair<number, string> sketch(Turned<string, number> it) { return it }",
        "function Sum sketch(Circle circle) { return circle }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch(Label label) { return counted(«label») }",
            mismatch("Label", "Shape<number>"),
            "function Result<void, JsError> sketch(Circle circle) { return counted(circle) }",
        ),
        (
            "function Result<void, JsError> sketch(Named it) { return round(«it») }",
            mismatch("Named", "Circle"),
            "function Result<void, JsError> sketch(Circle it) { return round(it) }",
        ),
        // It has each field, and lacks a function.
        (
            "function Result<void, JsError> sketch(Half half) { return whole(«half») }",
            mismatch("Half", "Shape<number>"),
            "function Result<void, JsError> sketch(Circle circle) { return whole(circle) }",
        ),
        // One of yours is compared with the parents' fields too.
        (
            "function Note sketch(Circle circle) { return «circle» }",
            T010::FieldDiffers {
                from: "Circle",
                field: "value",
                found: "number",
                to: "Note",
                expected: "string",
            }
            .into(),
            "function Note sketch(Label label) { return label }",
        ),
    ]);
}

/// `Shop`'s parent is in another binding file, and `Ground`'s in a package.
#[test]
fn a_type_has_what_a_parent_in_another_file_or_a_package_has() {
    DRAWING.assert_types(&[
        (
            "function string sketch(Shop shop) { return shop.city }",
            &["shop: Shop", "shop.city: string"],
        ),
        (
            "function number sketch(Ground ground) { return ground.width }",
            &["ground: Ground", "ground.width: number"],
        ),
    ]);
    DRAWING.assert_right(&[
        // It goes where that parent is expected, with its fields or its functions.
        "function Result<void, JsError> sketch(Shop shop) { return near(shop) }",
        "function Result<void, JsError> sketch(Ground ground) { return plot(ground) }",
        "function Chart sketch(Ground ground) { return ground }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch(Shop shop) { return «shop.floor» }",
            mismatch("number", "string"),
            "function number sketch(Shop shop) { return shop.floor }",
        ),
        (
            "function string sketch(Ground ground) { return «ground.depth» }",
            mismatch("number", "string"),
            "function number sketch(Ground ground) { return ground.depth }",
        ),
        (
            "function string sketch(Shop shop) { return «shop.town» }",
            no_member("Shop", "town"),
            "function string sketch(Shop shop) { return shop.city }",
        ),
        (
            "function number sketch(Shop shop) { return «shop.city» }",
            mismatch("string", "number"),
            "function string sketch(Shop shop) { return shop.city }",
        ),
        (
            "function string sketch(Ground ground) { return «ground.nope» }",
            no_member("Ground", "nope"),
            "function number sketch(Ground ground) { return ground.depth }",
        ),
    ]);
}

/// A name that such a type doesn't write itself may be its parent's.
#[test]
fn a_name_that_may_come_from_a_parent_of_javascripts_own_has_no_error() {
    DRAWING.assert_types(&[(
        "function string sketch(Stage stage) { return stage.innerText }",
        &["stage: Stage", "stage.innerText: Unknown"],
    )]);
    DRAWING.assert_right(&[
        "function string sketch(Words words) { return words[0] ?? \"none\" }",
        "function void sketch(Words words) { for (string word of words) { string same = word } }",
    ]);
    DRAWING.assert_mistakes(vec![(
        "function string sketch(Words words) { return «words.count» }",
        mismatch("number", "string"),
        "function number sketch(Words words) { return words.count }",
    )]);
}

/// TypeScript refuses such a type, and Laros has to come to an end with it.
#[test]
fn a_type_that_extends_itself_has_what_it_writes() {
    DRAWING.assert_types(&[
        (
            "function string sketch(Loop loop) { return loop.knot }",
            &["loop: Loop", "loop.knot: string"],
        ),
        (
            "function string sketch(Egg egg) { return egg.shell }",
            &["egg: Egg", "egg.shell: string"],
        ),
        // It's the field of its parent, which extends it.
        (
            "function number sketch(Egg egg) { return egg.wings }",
            &["egg: Egg", "egg.wings: number"],
        ),
    ]);
}
