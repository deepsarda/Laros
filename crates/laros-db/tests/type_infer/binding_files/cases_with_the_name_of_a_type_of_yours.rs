//! A project has a `record Small`, and a package a `"small"`: "A package's case that has the name of a type in scope is a
//! compile error when it's written bare, in a pattern as anywhere else, because a name never means two things in one file.
//! … Write the case with its union, … or, for a member that is a string, the string itself" (Language specification →
//! Types → What can be a member).

use laros_diagnostics::messages::{T010, T012};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IMPORTS: &str = "\
import { Size, Sender, Look, Parcel, lastSize, pack, packAll, sized, label, show, send, orSmall } from \"~/bindings/parcels.ts\"
";

/// A row is a whole function `work`.
const PARCELS: InProject<'static> = InProject {
    path: "lib/parcels.server.lr",
    item: "work",
    before: IMPORTS,
    after: "",
    beside: &[
        ("bindings/parcels.ts", include_str!("parcels.ts")),
        ("lib/types.lr", "record Small { string of }"),
    ],
    without_a_type: &[],
};

/// Checks with `work` for a project that has the `types` too.
fn with_types(types: &str, work: impl Fn(InProject<'_>)) {
    let before = format!("{IMPORTS}{types}");
    work(InProject {
        before: &before,
        ..PARCELS
    });
}

fn small_names_two_things() -> Says {
    T012::NamesTwoThings {
        case: "Small",
        found: "\"small\" | \"large\"",
        text: "\"small\"",
    }
    .into()
}

fn box_names_two_things() -> Says {
    T012::NamesTwoThingsWithoutText {
        case: "Box",
        found: "Box | Tube",
    }
    .into()
}

const RECORDS: &str = "\
record Small { string of }
record User { string name }
record Box { string of }
record Guest {}
union Person = type User | type Guest | Nobody
record Shirt { Size size }";

#[test]
fn a_bare_case_with_the_name_of_a_record_is_refused_in_a_pattern_and_behind_is() {
    let row = |mistake, right| (mistake, small_names_two_things(), right);
    with_types(RECORDS, |project| {
        project.assert_mistakes(vec![
            row(
                "function string work(Size size) { return match (size) { «Small» => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
                "function string work(Size size) { return match (size) { \"small\" => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
            ),
            row(
                "function string work(Size size) { return match (size) { «Small» | Large => \"a\"
           Unlisted(tag, _) => tag } }",
                "function string work(Size size) { return match (size) { Size.Small | Large => \"a\"
           Unlisted(tag, _) => tag } }",
            ),
            row(
                "function string work(Size? size) { return match (size) { null => \"none\"
           «Small» => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
                "function string work(Size? size) { return match (size) { null => \"none\"
           \"small\" => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
            ),
            row(
                "function string work() { return match (lastSize()) { Ok(«Small») => \"a\"
           Ok(Large) => \"b\"
           Ok(Unlisted(tag, _)) => tag
           Err(_) => \"c\" } }",
                "function string work() { return match (lastSize()) { Ok(\"small\") => \"a\"
           Ok(Large) => \"b\"
           Ok(Unlisted(tag, _)) => tag
           Err(_) => \"c\" } }",
            ),
            // With a name for the value, as for a type that's a case.
            row(
                "function string work(Size size) { return match (size) { «Small it» => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
                "function string work(Size size) { return match (size) { \"small\" => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
            ),
            row(
                "function boolean work(Size size) { return «size is Small» }",
                "function boolean work(Size size) { return size is Size.Small }",
            ),
            row(
                "function string work(Size size) { return if («size is Small») \"a\" else \"b\" }",
                "function string work(Size size) { return if (size == \"small\") \"a\" else \"b\" }",
            ),
        ]);
    });
}

#[test]
fn a_bare_case_with_the_name_of_a_record_is_refused_as_a_value() {
    let row = |mistake, right| (mistake, small_names_two_things(), right);
    with_types(RECORDS, |project| {
        project.assert_mistakes(vec![
            row(
                "function Result<void, JsError> work() { return pack(«Small») }",
                "function Result<void, JsError> work() { return pack(\"small\") }",
            ),
            row(
                "function Result<void, JsError> work() { return packAll([Large, «Small»]) }",
                "function Result<void, JsError> work() { return packAll([Large, Size.Small]) }",
            ),
            row(
                "function Result<void, JsError> work() { return label({ size: «Small» }) }",
                "function Result<void, JsError> work() { return label({ size: Size.Small }) }",
            ),
            row(
                "function Result<void, JsError> work() { return sized((number at) => «Small») }",
                "function Result<void, JsError> work() { return sized((number at) => \"small\") }",
            ),
            row(
                "function Shirt work() { return Shirt { size: «Small» } }",
                "function Shirt work() { return Shirt { size: \"small\" } }",
            ),
            row(
                "function Size work() { return «Small» }",
                "function Size work() { return Size.Small }",
            ),
            row(
                "function Size work() { Size size = «Small»\n return size }",
                "function Size work() { Size size = \"small\"\n return size }",
            ),
            row(
                "function Size work(Size? size) { return size ?? «Small» }",
                "function Size work(Size? size) { return size ?? \"small\" }",
            ),
            row(
                "function Size work(boolean wide) { return if (wide) Large else «Small» }",
                "function Size work(boolean wide) { return if (wide) Large else Size.Small }",
            ),
            row(
                "function boolean work(Size size) { return size == «Small» }",
                "function boolean work(Size size) { return size == \"small\" }",
            ),
        ]);
    });
}

/// Also a type that's a value by its name alone, like a record without fields, and one from another file.
#[test]
fn each_kind_of_type_of_yours_takes_the_bare_name() {
    for types in [
        "record Small {}",
        "newtype Small(string)",
        "union Small = Thin | Short",
        "import { Small } from \"~/lib/types\"",
    ] {
        with_types(types, |project| {
            project.assert_mistakes(vec![
                (
                    "function string work(Size size) { return match (size) { «Small» => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
                    small_names_two_things(),
                    "function string work(Size size) { return match (size) { Size.Small => \"a\"
           Large => \"b\"
           Unlisted(tag, _) => tag } }",
                ),
                (
                    "function boolean work(Size size) { return «size is Small» }",
                    small_names_two_things(),
                    "function boolean work(Size size) { return size == \"small\" }",
                ),
                (
                    "function Result<void, JsError> work() { return pack(«Small») }",
                    small_names_two_things(),
                    "function Result<void, JsError> work() { return pack(\"small\") }",
                ),
            ]);
        });
    }
}

/// `Box | Tube` are objects, so no text can stand for one, and neither can one for `Unlisted`.
#[test]
fn a_case_that_is_no_text_is_written_with_its_union() {
    with_types(RECORDS, |project| {
        project.assert_mistakes(vec![
            (
                "function number work(Parcel parcel) { return match (parcel) { «Box(it)» => it.width
           Tube(it) => it.radius } }",
                box_names_two_things(),
                "function number work(Parcel parcel) { return match (parcel) { Parcel.Box(it) => it.width
           Tube(it) => it.radius } }",
            ),
            (
                "function string work(Parcel parcel) { return match (parcel) { «Box it» => \"box\"
           Tube(_) => \"tube\" } }",
                box_names_two_things(),
                "function string work(Parcel parcel) { return match (parcel) { Parcel.Box(_) => \"box\"
           Tube(_) => \"tube\" } }",
            ),
            (
                "function boolean work(Parcel parcel) { return «parcel is Box» }",
                box_names_two_things(),
                "function boolean work(Parcel parcel) { return parcel is Parcel.Box }",
            ),
            // Which `Box` is meant isn't known, so its fields have no error.
            (
                "function number work(Parcel parcel) { return if («parcel is Box») parcel.width else parcel.radius }",
                box_names_two_things(),
                "function number work(Parcel parcel) { return if (parcel is Parcel.Box) parcel.width else parcel.radius }",
            ),
            (
                "function number work(Parcel parcel) { return match (parcel) { «Box it» => it.width
           Tube(it) => it.radius } }",
                box_names_two_things(),
                "function number work(Parcel parcel) { return match (parcel) { Parcel.Box(it) => it.width
           Tube(it) => it.radius } }",
            ),
        ]);
    });
    with_types("record Unlisted { string of }", |project| {
        project.assert_mistakes(vec![(
            "function string work(Size size) { return match (size) { Small => \"a\"
           Large => \"b\"
           «Unlisted(tag, _)» => tag } }",
            T012::NamesTwoThingsWithoutText {
                case: "Unlisted",
                found: "\"small\" | \"large\"",
            }
            .into(),
            "function string work(Size size) { return match (size) { Small => \"a\"
           Large => \"b\"
           Size.Unlisted(tag, _) => tag } }",
        )]);
    });
}

#[test]
fn a_type_of_yours_is_itself_where_no_such_union_goes() {
    with_types(RECORDS, |project| {
        project.assert_right(&[
            "function Result<void, JsError> work() { User user = User { name: \"Asha\" }\n return send(\"user\", user) }",
            "function Result<void, JsError> work(User user) { return send(Sender.User, user) }",
            "function List<User> work(List<User> all) { return all.filter((User user) => user.name != \"\") }",
            "function string work(Person person) { return match (person) { User user => user.name
           Guest it => \"guest\"
           Nobody => \"nobody\" } }",
            "function string work(Person person, Size size) { return if (person is User && size is Large) person.name else \"\" }",
            // `T | "small"` holds the type itself here.
            "function Result<string, JsError> work(User user) { return match (orSmall(user)?) { User own => Ok(own.name)
           \"small\" => Ok(\"\")
           Unlisted(tag, _) => Ok(tag) } }",
            "function Result<boolean, JsError> work(User user) { return Ok(orSmall(user)? is User) }",
        ]);
        project.assert_mistakes(vec![(
            "function Small work() { return «Small» }",
            T010::RecordForAValue { name: "Small" }.into(),
            "function Small work() { return Small { of: \"tea\" } }",
        )]);
    });
    // By its name alone, a record without fields is its value.
    with_types(
        "record Small {}\nunion Fit = type Small | Wide",
        |project| {
            project.assert_right(&[
                "function Small work() { Small own = Small\n return own }",
                "function boolean work(Fit fit) { return fit is Small || fit == Small }",
                "function Fit work(Fit fit) { return match (fit) { Small own => Wide\n Wide => Small } }",
                "function Result<Size, Small> work() { return Err(Small) }",
            ]);
        },
    );
}

/// Each time `Small` is only the case.
#[test]
fn a_bare_case_is_right_where_no_type_of_yours_has_its_name() {
    let both = "function boolean work(Size size) { Size other = Small\n return size is Small || size == Small }";
    for types in [
        "import { Small as OwnSmall } from \"~/lib/types\"\nrecord Own { OwnSmall small }",
        "record Smaller { string of }",
        // A case of yours isn't a type, and what's expected says whose case it is.
        "union Fit = Small | Wide",
    ] {
        with_types(types, |project| project.assert_right(&[both]));
    }
    with_types("union Fit = Small | Wide", |project| {
        project.assert_right(&[
            "function boolean work(Size size, Fit fit) { Fit own = Small\n return size is Small && fit is Small }",
        ]);
    });
}

/// The library's `Link` and `Duration` are everywhere, so a package could have few cases if they took the name.
#[test]
fn a_type_of_the_library_leaves_the_bare_name_to_the_case() {
    PARCELS.assert_right(&[
        "function Result<void, JsError> work(Look look) { return match (look) { Link => show(Link)
           List => show(List)
           Url => show(Url)
           Duration => show(Duration)
           Unlisted(_, _) => Ok() } }",
        "function boolean work(Look look) { return look is Link || look is List || look == Duration }",
        "function Result<void, JsError> work() { return label({ size: Small, look: Link }) }",
        // The type is one as before.
        "function Link work(Look look, Link to) { return if (look is Link) Link(\"/parcels\") else to }",
    ]);
}

/// `Box` is one thing, whether the case or the type is meant.
#[test]
fn a_type_of_the_package_that_is_the_case_itself_goes_bare() {
    with_types(
        "import { Box, Tube } from \"~/bindings/parcels.ts\"",
        |project| {
            project.assert_right(&[
                "function number work(Parcel parcel) { return match (parcel) { Box it => it.width
           Tube it => it.radius } }",
                "function number work(Parcel parcel) { return if (parcel is Box) parcel.width else 0 }",
            ]);
        },
    );
}
