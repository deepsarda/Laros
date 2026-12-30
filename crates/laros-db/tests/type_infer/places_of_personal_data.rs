//! A place with a label says what's expected there as the same place without one does, since a plain value takes the label
//! (Language specification → Types → Labels, rules 3 and 8): `Pii<PlainDate>? born` takes `"1990-01-01"`, and
//! `Pii<List<Kind>> all` takes `[Low]`.

use laros_diagnostics::messages::{T010, T040};

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Kind = Low | High(number at)
record Birth { Pii<PlainDate> day; Pii<List<Kind>> kinds }
record Person { Pii<PlainDate>? born; Pii<Link>? site; Pii<Duration>? shift; Pii<List<Kind>>? kinds; Pii<Map<string, number>>? sizes }
function void keep(Pii<List<PlainDate>> days) {}
function void show(Person who, Pii<PlainDate> day) {
  mut Person one = who
",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_text_is_a_date_or_a_link_where_a_labeled_one_is_expected() {
    IN_SHOW.assert_right(&[
        "Pii<PlainDate> a = \"1990-01-01\"",
        "Pii<PlainDate>? a = \"1990-01-01\"",
        "Birth a = Birth { day: \"1990-01-01\", kinds: [] }",
        "Person a = who.with(born: \"1990-01-01\", site: \"/asha\", shift: 3h)",
        "one.born = \"1990-01-01\"",
        "Pii<PlainDate> a = who.born ?? \"1990-01-01\"",
        "if (day == \"1990-01-01\") { keep([]) }",
        "if (who.born == \"1990-01-01\") { keep([]) }",
        "List<Pii<PlainDate>> a = [day, \"1990-01-01\"]",
    ]);
}

#[test]
fn what_stands_in_a_list_or_a_map_is_expected_through_its_label() {
    IN_SHOW.assert_right(&[
        "Pii<List<Kind>> a = [Low]",
        "Pii<List<Kind>>? a = [Low, High(1)]",
        "Pii<List<PlainDate>> a = [\"1990-01-01\"]",
        "Pii<List<PlainDate>>? a = [\"1990-01-01\"]",
        "Pii<Map<string, Kind>> a = { \"a\": Low }",
        "Pii<Map<string, PlainDate>>? a = { \"a\": \"1990-01-01\" }",
        "Pii<Set<Kind>>? a = Set(Low)",
        "Pii<List<Kind>> a = []",
        "keep([\"1990-01-01\"])",
        // An item may have the label itself.
        "keep([day])",
        "Pii<List<PlainDate>> a = [day, \"1990-01-01\"]",
        "Pii<Map<string, PlainDate>> a = { \"a\": day }",
        "Birth a = Birth { day: day, kinds: [Low, High(1)] }",
        "Person a = who.with(kinds: [Low, High(1)], sizes: { \"a\": 1 })",
        "one.kinds = [High(1)]",
    ]);
}

/// Only what's made of labeled values has a label of its own. A function that gives `["a"]` gives nothing personal, whoever
/// takes it.
#[test]
fn a_list_in_a_labeled_place_has_labels_only_where_an_item_has_one() {
    let in_show = InProject {
        before: "\
union Kind = Low | High(number at)
function void show(Pii<PlainDate> day) {
",
        ..IN_SHOW
    };
    in_show.assert_types(&[
        (
            "Pii<List<PlainDate>> a = [day]",
            &["day: Pii<PlainDate>", "[day]: List<Pii<PlainDate>>"],
        ),
        (
            "Pii<List<Kind>> a = [Low]",
            &["Low: Kind", "[Low]: List<Kind>"],
        ),
        (
            "() => Pii<List<string>> a = () => [\"a\"]",
            &[
                "\"a\": string",
                "[\"a\"]: List<string>",
                "() => [\"a\"]: () => List<string>",
            ],
        ),
        (
            "() => Pii<List<PlainDate>> a = () => [day]",
            &[
                "day: Pii<PlainDate>",
                "[day]: List<Pii<PlainDate>>",
                "() => [day]: () => List<Pii<PlainDate>>",
            ],
        ),
    ]);
}

#[test]
fn a_mistake_in_a_labeled_place_is_found_as_in_a_plain_one() {
    IN_SHOW.assert_mistakes(vec![
        (
            "Pii<PlainDate>? a = «\"1990-13-01\"»",
            T040::Month { month: "13" }.into(),
            "Pii<PlainDate>? a = \"1990-12-01\"",
        ),
        (
            "Pii<List<PlainDate>> a = [«\"1990-13-01\"»]",
            T040::Month { month: "13" }.into(),
            "Pii<List<PlainDate>> a = [\"1990-12-01\"]",
        ),
        (
            "Pii<List<Kind>> a = [«3»]",
            does_not_fit("number", "Kind").into(),
            "Pii<List<Kind>> a = [High(3)]",
        ),
        (
            "Pii<List<Kind>> a = [«\"Low\"»]",
            T010::CaseAsText {
                case: "Low",
                r#union: "Kind",
            }
            .into(),
            "Pii<List<Kind>> a = [Low]",
        ),
        (
            "Pii<List<number>> a = [«\"5\"»]",
            T010::TextForNumber {}.into(),
            "Pii<List<number>> a = [5]",
        ),
        // The label stays on, whoever reads the list.
        (
            "Pii<List<Kind>> a = [Low]\n  List<Kind> b = «a»",
            T010::LabelNeedsReveal {
                inner: "List<Kind>",
            }
            .into(),
            "Pii<List<Kind>> a = [Low]\n  Pii<List<Kind>> b = a",
        ),
    ]);
}
