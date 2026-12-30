//! `Size.Small`, where `Size` is a package's `"small" | "large"`: "write the case with its union" (Language specification
//! → Types → What can be a member, rule 6). It's looked up as a case of a union of your own is, whichever way the union's
//! name came into the file.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T002, T012, T014, T015, T025};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::mismatch;

const SIZE: &str = "\"small\" | \"large\"";

/// The same two texts under each kind of name: imported by its name, behind `import * as`, inside a default export and
/// in what's inside one, and from a binding file or a saved package.
pub(crate) const SIZES: [&str; 7] = [
    "Size",
    "shop.Size",
    "Tone",
    "kit.Tone",
    "Paint.Tone",
    "Paint.Brush.Tip.Tone",
    "kit.default.Brush.Tip.Tone",
];

/// A row is a whole function `work`.
pub(crate) const SHOP: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Size, Parcel, Box, Tube, lastSize, pack, packAll, sized, label } from \"~/bindings/parcels.ts\"
import * as shop from \"~/bindings/parcels.ts\"
import Paint from \"paint-kit\"
import { Tone } from \"paint-kit\"
import * as kit from \"paint-kit\"",
    after: "",
    beside: &[
        (
            "bindings/parcels.ts",
            include_str!("../binding_files/parcels.ts"),
        ),
        (".laros/npm/paint-kit.json", include_str!("paint-kit.json")),
    ],
    without_a_type: &[],
};

/// A mistake, what's said, and the correct row that looks most like it.
type Row<'a> = (&'a str, fn() -> Says, &'a str);

/// Checks rows for each name in [`SIZES`], which stands where they have `SIZE`.
fn assert_mistakes_of_each(rows: &[Row<'_>]) {
    for size in SIZES {
        let named = |row: &str| -> &'static str { row.replace("SIZE", size).leak() };
        let rows = rows.iter();
        let rows = rows.map(|(mistake, says, right)| (named(mistake), says(), named(right)));
        SHOP.assert_mistakes(rows.collect());
    }
}

fn no_member() -> Says {
    T012::NotMember {
        target: "Middle",
        found: SIZE,
    }
    .into()
}

fn nearly_small() -> Says {
    T012::NotMemberNear {
        target: "Smal",
        found: SIZE,
        near: "Small",
    }
    .into()
}

#[test]
fn a_case_behind_a_packages_union_is_a_pattern() {
    let right = "function string work(SIZE size) { return match (size) { SIZE.Small => \"a\"
           SIZE.Large => \"b\"
           SIZE.Unlisted(tag, _) => tag } }";
    assert_mistakes_of_each(&[
        (
            "function string work(SIZE size) { return match (size) { SIZE.Small => \"a\"
           Large => \"b\"
           «SIZE.Middle» => \"c\"
           Unlisted(tag, _) => tag } }",
            no_member,
            right,
        ),
        (
            "function string work(SIZE size) { return match (size) { SIZE.Small => \"a\"
           «SIZE.Smal» => \"a\"
           SIZE.Large => \"b\"
           SIZE.Unlisted(tag, _) => tag } }",
            nearly_small,
            right,
        ),
        (
            "function string work(SIZE size) { return «match (size) { SIZE.Small => \"a\" }» }",
            || {
                T025::LeftOut {
                    cases: "`Large` and `Unlisted`",
                    example: "Large",
                }
                .into()
            },
            right,
        ),
        // The text is the case.
        (
            "function string work(SIZE size) { return match (size) { SIZE.Small => \"a\"
           «\"small\"» => \"again\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
            || T025::NeverMatches {}.into(),
            "function string work(SIZE size) { return match (size) { SIZE.Small => \"a\"
           \"large\" => \"b\"
           Unlisted(tag, _) => tag } }",
        ),
    ]);
    SHOP.assert_right(&[
        "function string work(Size size) { return match (size) { Size.Small | shop.Size.Large => \"a\"
           Size.Unlisted(tag, _) => tag } }",
        "function string work() { return match (lastSize()) { Ok(Size.Small) => \"a\"
           Ok(Size.Large) => \"b\"
           Ok(Size.Unlisted(tag, _)) => tag
           Err(_) => \"c\" } }",
    ]);
}

#[test]
fn a_case_behind_a_packages_union_stands_behind_is() {
    assert_mistakes_of_each(&[
        (
            "function boolean work(SIZE size) { return «size is SIZE.Middle» }",
            no_member,
            "function boolean work(SIZE size) { return size is SIZE.Large }",
        ),
        (
            "function boolean work(SIZE? size) { return «size is SIZE.Smal» }",
            nearly_small,
            "function boolean work(SIZE? size) { return size is SIZE.Small }",
        ),
    ]);
}

#[test]
fn a_case_behind_a_packages_union_is_a_value() {
    assert_mistakes_of_each(&[
        (
            "function SIZE work() { return «SIZE.Middle» }",
            || {
                T014::NoSuchCase {
                    r#type: SIZE,
                    name: "Middle",
                    cases: "`Small`, `Large` and `Unlisted`",
                }
                .into()
            },
            "function SIZE work() { return SIZE.Large }",
        ),
        (
            "function SIZE work() { SIZE size = «SIZE.Smal»\n return size }",
            || {
                T014::Near {
                    ty: SIZE,
                    name: "Smal",
                    near: "Small",
                }
                .into()
            },
            "function SIZE work() { SIZE size = SIZE.Small\n return size }",
        ),
        (
            "function SIZE work() { return «SIZE.Small(\"x\")» }",
            || {
                T015::WrongArgCount {
                    callee: "Small",
                    expected: "0 arguments",
                    found: Arg::Count(1),
                }
                .into()
            },
            "function SIZE work() { return SIZE.Small }",
        ),
        // It's a text, so it goes where a `string` does.
        (
            "function number work() { return «SIZE.Small» }",
            || mismatch(SIZE, "number"),
            "function string work() { return SIZE.Small }",
        ),
    ]);
    SHOP.assert_right(&[
        "function Result<void, JsError> work() { return pack(Size.Small) }",
        "function Result<void, JsError> work() { return Paint(Paint.Tone.Small) }",
        "function Result<void, JsError> work(Paint.Brush.Tip tip) { return Paint(if (tip.width > 3) tip.tone else Paint.Brush.Tip.Tone.Small) }",
        "function Result<void, JsError> work() { return packAll([Size.Small, Large, shop.Size.Small]) }",
        "function Result<void, JsError> work() { return label({ size: Size.Small }) }",
        "function Result<void, JsError> work() { return sized((number at) => Size.Small) }",
        "function boolean work(Size size) { return size == Size.Small }",
        "function boolean work(Size? size) { return size != Size.Small }",
    ]);
}

/// `Box | Tube`, whose cases hold an object.
#[test]
fn a_case_that_holds_an_object_is_read_behind_its_union() {
    SHOP.assert_types(&[(
        "function number work(Parcel parcel) { return if (parcel is Parcel.Box) parcel.width else parcel.radius }",
        &[
            "parcel: Box | Tube",
            "parcel is Parcel.Box: boolean",
            "parcel: Box",
            "parcel.width: number",
            "parcel: Tube",
            "parcel.radius: number",
            "if (parcel is Parcel.Box) parcel.width else parcel.radius: number",
        ],
    )]);
    for parcel in ["Parcel", "shop.Parcel"] {
        let named = |row: &str| -> &str { row.replace("PARCEL", parcel).leak() };
        let case: &str = named("PARCEL.Box");
        let right = named(
            "function number work(PARCEL parcel) { return match (parcel) { PARCEL.Box(it) => it.width
           PARCEL.Tube(it) => it.radius } }",
        );
        SHOP.assert_mistakes(vec![
            (
                named(
                    "function number work(PARCEL parcel) { return «match (parcel) { PARCEL.Box(it) => it.width }» }",
                ),
                T025::LeftOut {
                    cases: "`Tube`",
                    example: "Tube(value)",
                }
                .into(),
                named(
                    "function number work(PARCEL parcel) { return match (parcel) { PARCEL.Box(it) => it.width
           Tube it => it.radius } }",
                ),
            ),
            (
                named(
                    "function number work(PARCEL parcel) { return match (parcel) { PARCEL.Box(it) => «it.radius»
           PARCEL.Tube(it) => it.radius } }",
                ),
                T014::NoSuchMember {
                    ty: "Box",
                    name: "radius",
                }
                .into(),
                right,
            ),
            (
                named(
                    "function number work(PARCEL parcel) { return match (parcel) { «PARCEL.Box» => 1
           PARCEL.Tube(it) => it.radius } }",
                ),
                T015::UnnamedMember {
                    case: "Box",
                    found: "none",
                    example: "Box(value)",
                }
                .into(),
                named(
                    "function number work(PARCEL parcel) { return match (parcel) { PARCEL.Box(_) => 1
           PARCEL.Tube(it) => it.radius } }",
                ),
            ),
            // A name goes behind a type, and this is a case.
            (
                named(
                    "function number work(PARCEL parcel) { return match (parcel) { «PARCEL.Box it» => it.width
           PARCEL.Tube(it) => it.radius } }",
                ),
                T002::CaseInAPattern {
                    case,
                    pattern: named("PARCEL.Box(it)"),
                }
                .into(),
                right,
            ),
        ]);
    }
}

/// `Size | "huge"` has the texts of `Size` and is a union of its own, as `Parcel | Bag` is. The error names the case as
/// it's written.
#[test]
fn a_case_of_a_union_that_is_part_of_a_wider_one_is_written_behind_the_wider_one() {
    let wider = InProject {
        before: "\
import { Size, AnySize, Parcel, AnyParcel } from \"~/bindings/wider.ts\"
import * as shop from \"~/bindings/wider.ts\"",
        beside: &[(
            "bindings/wider.ts",
            "\
export type Size = \"small\" | \"large\";
export type AnySize = Size | \"huge\";
export interface Box { width: number }
export interface Tube { radius: number }
export interface Bag { depth: number }
export type Parcel = Box | Tube;
export type AnyParcel = Parcel | Bag;
",
        )],
        ..SHOP
    };
    let no_size = |target| {
        let found = "\"small\" | \"large\" | \"huge\"";
        Says::from(T012::NotMember { target, found })
    };
    wider.assert_mistakes(vec![
        (
            "function boolean work(AnySize size) { return «size is Size.Small» }",
            no_size("Size.Small"),
            "function boolean work(AnySize size) { return size is AnySize.Small }",
        ),
        (
            "function boolean work(AnySize size) { return «size is shop.Size.Small» }",
            no_size("shop.Size.Small"),
            "function boolean work(AnySize size) { return size is shop.AnySize.Small }",
        ),
        (
            "function string work(AnySize size) { return match (size) { «Size.Small» => \"a\"
           Small | Large | Huge => \"b\"
           Unlisted(tag, _) => tag } }",
            no_size("Size.Small"),
            "function string work(AnySize size) { return match (size) { AnySize.Small => \"a\"
           Large | Huge => \"b\"
           Unlisted(tag, _) => tag } }",
        ),
        (
            "function boolean work(AnyParcel parcel) { return «parcel is Parcel.Box» }",
            T012::NotMember {
                target: "Parcel.Box",
                found: "Box | Tube | Bag",
            }
            .into(),
            "function boolean work(AnyParcel parcel) { return parcel is AnyParcel.Box }",
        ),
    ]);
}

/// The case of another union is none of this one.
#[test]
fn a_case_of_another_package_union_does_not_match() {
    let found = SIZE;
    SHOP.assert_mistakes(vec![
        (
            "function string work(Size size) { return match (size) { «Parcel.Box» => \"box\"
           Small => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
            T012::NotMember {
                target: "Box",
                found,
            }
            .into(),
            "function string work(Size size) { return match (size) { Small => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
        ),
        (
            "function boolean work(Size size) { return «size is Parcel.Box» }",
            T012::NotMember {
                target: "Box",
                found,
            }
            .into(),
            "function boolean work(Parcel parcel) { return parcel is Parcel.Box }",
        ),
        (
            "function string work(Size size) { return match (size) { «Size.Small it» => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
            T002::CaseInAPattern {
                case: "Size.Small",
                pattern: "Size.Small",
            }
            .into(),
            "function string work(Size size) { return match (size) { Size.Small => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
        ),
    ]);
}
