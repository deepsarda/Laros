//! `Stripe.Checkout.Session`: "a type inside a package's namespace is written with its dots" (Language specification →
//! Modules → npm packages, rule 8). A last name that isn't in there is an error wherever the type is written, and the
//! names beside it are looked at for the one that's meant. What an import itself brings in is in
//! `names_a_package_does_not_have`, among the errors of names.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T014;

use crate::rows_in_a_project::assert_files;

use super::STRIPE;

const PAINT_KIT: (&str, &str) = (".laros/npm/paint-kit.json", include_str!("paint-kit.json"));

/// Checks files that import the two packages, each as a row that has the mistake and one with the right name in its place.
#[track_caller]
fn assert_slips(rows: Vec<(&str, Message, &str)>) {
    let file = |row: &str| {
        format!("import Stripe from \"stripe\"\nimport Paint from \"paint-kit\"\n{row}\n")
    };
    let files: Vec<(String, Vec<Message>)> = rows
        .into_iter()
        .flat_map(|(mistake, says, right)| {
            let mended = mistake.split_once('«').and_then(|(before, rest)| {
                let (_, after) = rest.split_once('»')?;
                Some(format!("{before}{right}{after}"))
            });
            let mended = mended.expect("a mark");
            [(file(mistake), vec![says]), (file(&mended), vec![])]
        })
        .collect();
    let files = files.iter();
    assert_files(
        &[STRIPE, PAINT_KIT],
        files
            .map(|(text, says)| ("lib/a.server.lr", text.as_str(), says.clone()))
            .collect(),
    );
}

fn near(ty: &str, name: &str, near: &str) -> Message {
    T014::Near { ty, name, near }.into()
}

#[test]
fn a_misspelled_last_name_is_an_error_in_each_place_of_a_type() {
    let sesion = || near("Stripe.Checkout", "Sesion", "Session");
    let session = "Stripe.Checkout.Session";
    assert_slips(vec![
        (
            "function void keep(«Stripe.Checkout.Sesion» session) {}",
            sesion(),
            session,
        ),
        (
            "function «Stripe.Checkout.Sesion»? last() { return null }",
            sesion(),
            session,
        ),
        (
            "record Order { string id; «Stripe.Checkout.Sesion»? session }",
            sesion(),
            session,
        ),
        (
            "function number count(List<«Stripe.Checkout.Sesion»> all) { return all.length }",
            sesion(),
            session,
        ),
        (
            "function number count() {\n  List<«Stripe.Checkout.Sesion»> all = []\n  return all.length\n}",
            sesion(),
            session,
        ),
        (
            "union Payment = type «Stripe.Checkout.Sesion» | Cash",
            sesion(),
            session,
        ),
    ]);
}

#[test]
fn the_error_names_the_part_that_the_last_name_is_missing_from() {
    assert_slips(vec![
        (
            "function void show(«Stripe.Custmer» one) {}",
            near("Stripe", "Custmer", "Customer"),
            "Stripe.Customer",
        ),
        (
            "function void draw(«Paint.Brush.Tpi» tip) {}",
            near("Paint.Brush", "Tpi", "Tip"),
            "Paint.Brush.Tip",
        ),
        // `Tip` is a type, and another one is in it.
        (
            "function void draw(«Paint.Brush.Tip.Tnoe» tone) {}",
            near("Paint.Brush.Tip", "Tnoe", "Tone"),
            "Paint.Brush.Tip.Tone",
        ),
        // Nothing in there has a name like it.
        (
            "function void draw(«Paint.Brush.Handle» handle) {}",
            T014::NoSuchMember {
                ty: "Paint.Brush",
                name: "Handle",
            }
            .into(),
            "Paint.Brush.Tip",
        ),
    ]);
}

/// What the type would have can't be known, so nothing more is said of the values that have it.
#[test]
fn a_misspelled_type_has_one_error_however_often_its_value_is_used() {
    assert_slips(vec![(
        "\
function number width(«Paint.Brush.Tpi» tip) {
  number twice = tip.width * 2
  return tip.width + twice
}",
        near("Paint.Brush", "Tpi", "Tip"),
        "Paint.Brush.Tip",
    )]);
}

/// The first part that isn't there is the one that the error names, and nothing is said of what's behind it.
#[test]
fn a_misspelled_name_in_the_middle_is_an_error_too() {
    assert_slips(vec![
        (
            "function void keep(«Stripe.Chekout.Session» session) {}",
            near("Stripe", "Chekout", "Checkout"),
            "Stripe.Checkout.Session",
        ),
        (
            "function void draw(«Paint.Brsh.Tip.Tone» tone) {}",
            near("Paint", "Brsh", "Brush"),
            "Paint.Brush.Tip.Tone",
        ),
        (
            "function void draw(«Paint.Brush.Tpi.Tone» tone) {}",
            near("Paint.Brush", "Tpi", "Tip"),
            "Paint.Brush.Tip.Tone",
        ),
        // Two slips have one error, at the first.
        (
            "function void keep(«Stripe.Chekout.Sesion» session) {}",
            near("Stripe", "Chekout", "Checkout"),
            "Stripe.Checkout.Session",
        ),
        // `Customer` is there, and has no type in it.
        (
            "function void show(«Stripe.Customer.Address» at) {}",
            T014::NoSuchMember {
                ty: "Stripe.Customer",
                name: "Address",
            }
            .into(),
            "Stripe.Customer",
        ),
    ]);
}

/// "One whose type can't be saved is there as `unread`, and what uses it isn't checked" (API reference → 7.3 npm packages
/// and JavaScript). So nobody knows what's in `Shape`, but `Frame` was read, and it has no type in it.
#[test]
fn a_name_behind_a_type_that_could_not_be_saved_has_no_error() {
    const ODD_KIT: (&str, &str) = (
        ".laros/npm/odd-kit.json",
        r#"{
  "exports": {
    ".": {
      "Shape": { "type": "unread" },
      "Frame": { "type": { "named": { "name": "Frame" } } }
    }
  },
  "types": { "Frame": { "fields": [{ "name": "width", "type": "number" }] } }
}"#,
    );
    let import = "import { Shape, Frame } from \"odd-kit\"";
    let unread = format!("{import}\nfunction void draw(Shape.Corner corner, Frame frame) {{}}\n");
    let read = format!("{import}\nfunction void draw(«Frame.Corner» corner, Shape shape) {{}}\n");
    let in_a_frame = T014::NoSuchMember {
        ty: "Frame",
        name: "Corner",
    };
    assert_files(
        &[ODD_KIT],
        vec![
            ("lib/a.lr", &unread, vec![]),
            ("lib/a.lr", &read, vec![in_a_frame.into()]),
        ],
    );
}
