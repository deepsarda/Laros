//! A value in braces of its own where it goes into a text, as in `@{{ price }}`: the `{{ }}` of Vue, Angular
//! and Handlebars behind the sign of Laros. No text can show a map or a record, so the value is what's meant,
//! and the advice is to write it without them: `@{price}`. That's so in page text, in a quoted attribute and
//! in a string, for a name and for any other value, like `format(price)`.
//!
//! Braces with a `:` behind their first key or with a `,` hold fields or entries, and stay a map. So do those
//! that aren't right at the start of the hole, and those of an attribute's value outside quotes.
//!
//! Behind JavaScript's `${` the sign keeps its own error, and the two edits give `@{price}` one after the
//! other.

use std::ops::Range;

use laros_diagnostics::{
    Code, NoteId,
    messages::{S020, S191},
};

use super::{Sentence, in_attributes, in_strings};
use crate::around::{around, assert_none};
use crate::markup::braces_in_text;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, assert_parse, at, check, diag, format_diags};

/// The error of the braces of its own around `value`, which `braces` are and which start at byte `start`. Its
/// edit takes them off.
fn own_braces(start: usize, braces: &str, value: &str) -> Diag {
    diag(
        S191::TwoPairs { value },
        start..start + braces.len(),
        braces,
    )
    .not_safe(value)
}

/// `input` once `laros fix` has written the edit of `error`.
fn edited(input: &str, error: &Diag) -> String {
    let over = error.over.clone().unwrap_or(error.at.clone());
    let written = error.written().expect("a quick fix");
    let mut text = input.to_owned();
    text.replace_range(over, written);
    text
}

/// `error`, `by` bytes further on.
fn moved(error: Diag, by: usize) -> Diag {
    let further_on = |at: Range<usize>| at.start + by..at.end + by;
    Diag {
        at: further_on(error.at.clone()),
        over: error.over.clone().map(further_on),
        ..error
    }
}

/// Names in braces of their own, and the value that each pair holds.
const NAMES: [(&str, &str); 7] = [
    ("{ price }", "price"),
    ("{price}", "price"),
    ("{ user.name }", "user.name"),
    ("{user.name}", "user.name"),
    ("{ a.b.c }", "a.b.c"),
    // A word that Laros gives a meaning only elsewhere.
    ("{ key }", "key"),
    // Two pairs too many, as in Handlebars, are one error.
    ("{{ price }}", "price"),
];

/// The same with other values. A `:` or a `,` in a value's own brackets, or in a string, is no field's.
const VALUES: [(&str, &str); 18] = [
    ("{ price + 1 }", "price + 1"),
    ("{price + 1}", "price + 1"),
    ("{ format(price) }", "format(price)"),
    ("{ format(price, 2) }", "format(price, 2)"),
    ("{ f({ a: 1, b: 2 }) }", "f({ a: 1, b: 2 })"),
    ("{ user?.name }", "user?.name"),
    ("{ xs[0] }", "xs[0]"),
    ("{ m[\"a: b\"] }", "m[\"a: b\"]"),
    ("{ xs.map((T x) => x.name) }", "xs.map((T x) => x.name)"),
    ("{ price ?? 0 }", "price ?? 0"),
    ("{ a == b }", "a == b"),
    ("{ !open }", "!open"),
    ("{ (a + b) }", "(a + b)"),
    ("{ 5 }", "5"),
    ("{ \"a, b: c\" }", "\"a, b: c\""),
    // A hole within the hole.
    ("{ \"a @{b}\" }", "\"a @{b}\""),
    ("{ if (a) b else c }", "if (a) b else c"),
    ("{ if (a) \"b\" else \"c\" }", "if (a) \"b\" else \"c\""),
];

/// Every place for a text of a page, for a quoted value and for a string, and the texts with `¤` for a value
/// that can stand there.
fn places() -> Vec<(Entry, String)> {
    const ON_A_PAGE: [&str; 5] = ["¤", "Hello ¤!", "$¤", "@{a} ¤ @{b}", "<b>a</b>¤<b>b</b>"];
    const IN_QUOTES: [&str; 5] = [
        "\"¤\"",
        "\"Hello ¤!\"",
        "\"$¤\"",
        "\"@{a} ¤ @{b}\"",
        "\"\\{¤\\}\"",
    ];
    const IN_A_STRING: [&str; 7] = [
        "\"¤\"",
        "\"Hello ¤!\"",
        "\"$¤\"",
        "\"@{a} ¤ @{b}\"",
        "\"{¤}\"",
        "sql\"a = ¤\"",
        "\"\"\"\n  Hello ¤!\n  \"\"\"",
    ];
    let of = |places: &[(Entry, &str)], texts: &[&str]| -> Vec<(Entry, String)> {
        places
            .iter()
            .flat_map(|(entry, place)| {
                texts
                    .iter()
                    .map(|text| (*entry, place.replace('§', text)))
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    [
        of(&braces_in_text::PLACES, &ON_A_PAGE),
        of(&in_attributes::PLACES, &IN_QUOTES),
        of(&in_strings::PLACES, &IN_A_STRING),
    ]
    .concat()
}

/// Each place with each value in braces of its own that it's tried with: the names in all of its texts, and
/// the other values between two words.
fn texts() -> Vec<(Entry, String, &'static str, &'static str)> {
    let mut texts = Vec::new();
    for (entry, text) in places() {
        let values: &[(&str, &str)] = if text.contains("Hello ¤!") {
            &VALUES
        } else {
            &[]
        };
        for (braces, value) in NAMES.iter().chain(values) {
            texts.push((entry, text.clone(), *braces, *value));
        }
    }
    texts
}

/// What's wrong with a value written as `sign` and `{braces}` in the `¤` of `text`, if anything: its mistakes
/// aren't the one of the braces, with the sign's before it if that's wrong, or `laros fix`, which writes one
/// edit after the other, doesn't end with the text that has `@{value}` there.
fn differs((entry, text): (Entry, &str), sign: &str, braces: &str, value: &str) -> Option<String> {
    let start = text.find('¤').expect("a place for the value");
    let mut input = text.replace('¤', &format!("{sign}{{{braces}}}"));
    let mut expected = vec![own_braces(start + "@{".len(), braces, value)];
    if sign == "$" {
        expected.insert(0, Sentence::DollarSign.at(start));
    }
    let checked = check(entry, &input);
    let found = mistakes(&checked);
    if found != expected || checked.diags != one_for_each_line(&input, expected.clone()) {
        return Some(format!("{input:?}\n  {found:?}"));
    }
    for left in (0..expected.len()).rev() {
        input = edited(&input, &mistakes(&check(entry, &input))[0]);
        let found = mistakes(&check(entry, &input));
        if found.len() != left {
            return Some(format!("after an edit: {input:?}\n  {found:?}"));
        }
    }
    let right = text.replace('¤', &format!("@{{{value}}}"));
    let meant = check(entry, &right);
    assert_eq!(mistakes(&meant), [], "{right:?}");
    let whole = |input: &str| around(&check(entry, input).root(), &(0..0));
    (whole(&input) != whole(&right)).then(|| format!("after the edits: {input:?}"))
}

#[test]
fn a_value_in_braces_of_its_own_is_one_error_whose_edit_takes_them_off() {
    let texts = texts();
    let wrong: Vec<String> = texts
        .iter()
        .filter_map(|(entry, text, braces, value)| differs((*entry, text), "@", braces, value))
        .collect();
    assert_none(&wrong, texts.len());
}

/// What the edits write is right in every place. In a string and in page text, so are the braces that stand
/// around it as text.
#[test]
fn the_same_values_with_the_holes_own_braces_have_no_error() {
    let texts = texts();
    let mut wrong = Vec::new();
    for (entry, text, _, value) in &texts {
        let input = text.replace('¤', &format!("@{{{value}}}"));
        let found = check(*entry, &input).found;
        if !found.is_empty() {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, texts.len());
}

/// The sign's error comes first and says nothing about the braces, and the braces' own is there with either
/// sign.
#[test]
fn a_value_in_braces_of_its_own_behind_the_wrong_sign_is_right_after_two_edits() {
    let texts = texts();
    let wrong: Vec<String> = texts
        .iter()
        .filter_map(|(entry, text, braces, value)| differs((*entry, text), "$", braces, value))
        .collect();
    assert_none(&wrong, texts.len());
}

/// To the letter, what the forms that people write end as.
#[test]
fn the_edits_leave_no_space_and_no_brace_behind() {
    for (written, edits) in [
        ("@{{ price }}", &["@{price}"][..]),
        ("@{{price}}", &["@{price}"]),
        ("@{{ user.name }}", &["@{user.name}"]),
        ("${{ price }}", &["@{{ price }}", "@{price}"]),
        ("${{ user.name }}", &["@{{ user.name }}", "@{user.name}"]),
        ("$${{ price }}", &["$@{{ price }}", "$@{price}"]),
        ("@{{ price + 1 }}", &["@{price + 1}"]),
        (
            "${{ format(price) }}",
            &["@{{ format(price) }}", "@{format(price)}"],
        ),
        // What the text of an element holds separates no entries.
        ("@{{ <b>a, b: c</b> }}", &["@{<b>a, b: c</b>}"]),
        // The braces stand at the start of the hole here too, and what's around them stays.
        ("@{ { price } }", &["@{ price }"]),
    ] {
        for (entry, text) in [
            (Entry::Content, "<p>§</p>\n"),
            (Entry::Content, "<p title=\"§\">a</p>\n"),
            (Entry::Body, "x = \"§\"\n"),
        ] {
            // An element is a value only on a page.
            if written.contains("<b>") && !text.starts_with("<p>") {
                continue;
            }
            let mut input = text.replace('§', written);
            for right in edits {
                input = edited(&input, &mistakes(&check(entry, &input))[0]);
                assert_eq!(input, text.replace('§', right));
            }
            assert_eq!(mistakes(&check(entry, &input)), []);
        }
    }
}

#[test]
fn two_values_in_braces_of_their_own_are_an_error_each() {
    for (entry, input) in [
        (Entry::Content, "<p>@{{ a }} and @{{ b(c) }}</p>\n"),
        (
            Entry::Content,
            "<p title=\"@{{ a }} and @{{ b(c) }}\">d</p>\n",
        ),
        (Entry::Body, "x = \"@{{ a }} and @{{ b(c) }}\"\n"),
    ] {
        let error = |braces, value| own_braces(at(input, braces, 0).start, braces, value);
        let checked = check(entry, input);
        let each = [error("{ a }", "a"), error("{ b(c) }", "b(c)")];
        assert_eq!(mistakes(&checked), each);
        assert_eq!(checked.diags, each[..1]);
    }
}

/// What's wrong with the value itself is there with its braces and without them, and only they are shown.
#[test]
fn a_mistake_in_a_value_in_braces_of_its_own_comes_after_theirs() {
    let places = [
        (Entry::Content, "<p>a ¤ b</p>\n"),
        (Entry::Content, "<p title=\"a ¤ b\">c</p>\n"),
        (Entry::Body, "x = \"a ¤ b\"\n"),
        (Entry::Body, "x = \"\"\"\n  a ¤ b\n  \"\"\"\n"),
    ];
    let values = [
        // JavaScript's `? :`, whose `:` stands behind no key.
        "open ? \"c\" : \"d\"",
        // A filter of Vue and Angular.
        "price | currency",
        "\"c ${d}\"",
    ];
    for (entry, text) in places {
        let start = text.find('¤').expect("a place for the value") + "@{".len();
        for value in values {
            let without = text.replace('¤', &format!("@{{{value}}}"));
            let its_own = mistakes(&check(entry, &without));
            assert!(!its_own.is_empty(), "{without:?} is right");
            let braces = format!("{{ {value} }}");
            let mut expected = vec![own_braces(start, &braces, value)];
            expected.extend(its_own.into_iter().map(|error| moved(error, "{ ".len())));

            let input = text.replace('¤', &format!("@{{{braces}}}"));
            let checked = check(entry, &input);
            assert_eq!(mistakes(&checked), expected, "{input:?}");
            assert_eq!(checked.diags, expected[..1], "{input:?}");
        }
    }
}

/// The edit leaves the lines and the comments. JavaScript's `//` would take the `}` along on one line, and has
/// its own error with the braces and without them.
#[test]
fn a_value_in_braces_on_lines_of_its_own_keeps_the_lines() {
    for (inside, its_own) in [
        ("\n    price\n  ", 0),
        ("\n    price <!-- in euros -->\n  ", 0),
        ("\n    <!-- in euros -->\n    price\n  ", 0),
        ("\n    price // in euros\n  ", 1),
    ] {
        let input = format!("<p>\n  @{{{{{inside}}}}}\n</p>\n<i>below</i>\n");
        let start = at(&input, "@{", 0).end;
        let braces = Diag {
            not_safe: Some(inside.to_owned()),
            ..own_braces(start, &format!("{{{inside}}}"), "price")
        };
        let without = mistakes(&check(Entry::Content, &edited(&input, &braces)));
        assert_eq!(without.len(), its_own, "{input:?}: {without:?}");
        let mut expected = vec![braces];
        expected.extend(without.into_iter().map(|error| moved(error, "{".len())));
        assert_eq!(mistakes(&check(Entry::Content, &input)), expected);
    }
}

#[test]
fn the_tree_of_values_in_braces_of_their_own() {
    let input = concat!(
        "<p>Hello @{{ name }}</p>\n",
        "<p title=\"@{{ user.name }}\">a</p>\n",
        "<p title=@{\"b @{{ c }}\"}>d</p>\n",
        "<p>@{{ format(price, \"e\") }}</p>\n",
        "<p>\n",
        "  ${{ price }}\n",
        "</p>\n",
    );
    let error = |braces, value| own_braces(at(input, braces, 0).start, braces, value);
    assert_parse(
        "values_in_braces_of_their_own",
        Entry::Content,
        input,
        &[
            error("{ name }", "name"),
            error("{ user.name }", "user.name"),
            error("{ c }", "c"),
            error("{ format(price, \"e\") }", "format(price, \"e\")"),
            Sentence::DollarSign.at(at(input, "${", 0).start),
        ],
    );
}

#[test]
fn the_text_of_the_message() {
    let found = mistakes(&check(Entry::Content, "<p>It costs @{{ price }}</p>\n"));
    insta::with_settings!({ snapshot_path => "../../snapshots", prepend_module_to_snapshot => false }, {
        insta::assert_snapshot!("message_about_a_value_in_braces_of_its_own", format_diags(&found).join("\n"));
    });
}

/// Places for a value that no text shows: without quotes an attribute takes any value, so `data=@{{ id }}` may
/// be a record whose field has no value. So may the braces in an argument or in code, wherever these stand.
const IN_NO_TEXT: [(Entry, &str); 10] = [
    (Entry::Content, "<Card data=@{¤} />\n"),
    (Entry::Content, "<Card data=@{ ¤ } />\n"),
    (Entry::Content, "<Card data=@{f(¤)} />\n"),
    (Entry::Content, "<p>@{f(¤)}</p>\n"),
    (Entry::Content, "<p title=\"@{f(¤)}\">a</p>\n"),
    (Entry::Content, "<p title=@{\"@{f(¤)}\"}>a</p>\n"),
    (Entry::Body, "x = ¤\n"),
    (Entry::Body, "x = [¤]\n"),
    (Entry::Body, "x = \"a @{f(¤)}\"\n"),
    (Entry::Body, "x = \"a @{f([¤])}\"\n"),
];

#[test]
fn a_name_in_braces_that_can_be_a_record_is_told_how_to_write_one() {
    let mut wrong = Vec::new();
    for (entry, text) in IN_NO_TEXT {
        let input = text.replace('¤', "{ id }");
        let expected = diag(
            S020::WithAdvice {
                expected: NoteId::Quoted.with([":"]),
                found: NoteId::Quoted.with(["}"]),
                fix: NoteId::WriteInstead.with(["{ id: id }"]),
            },
            at(&input, "id", 0),
            "id",
        );
        let found = mistakes(&check(entry, &input));
        if found != [expected] {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, IN_NO_TEXT.len());
}

/// Nor is any other value there told to go without its braces.
#[test]
fn braces_around_a_value_that_no_text_shows_are_never_told_to_go() {
    let mut wrong = Vec::new();
    for (entry, text) in IN_NO_TEXT {
        for (braces, _) in NAMES.iter().chain(&VALUES) {
            let input = text.replace('¤', braces);
            let found = check(entry, &input).found;
            if found.is_empty() || found.iter().any(|error| error.code == Code::S191) {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, IN_NO_TEXT.len() * (NAMES.len() + VALUES.len()));
}

/// Two names in braces are no value of a text either way, so they stay JavaScript's `{ a, b }`.
#[test]
fn two_names_in_one_pair_of_braces_are_told_how_to_write_a_record() {
    for (entry, text) in [
        (Entry::Content, "<p>¤</p>\n"),
        (Entry::Content, "<p title=\"¤\">c</p>\n"),
        (Entry::Content, "<Card data=¤ />\n"),
        (Entry::Body, "x = \"¤\"\n"),
    ] {
        let input = text.replace('¤', "@{{ a, b }}");
        let expected = diag(
            S020::WithAdvice {
                expected: NoteId::Quoted.with([":"]),
                found: NoteId::Quoted.with([","]),
                fix: NoteId::WriteInstead.with(["{ a: a, b: b }"]),
            },
            at(&input, "{ a", 0).start + 2..at(&input, "{ a", 0).end,
            "a",
        );
        assert_eq!(mistakes(&check(entry, &input)), [expected], "{input:?}");
    }
}

/// Braces that hold something else, a block among them, and a name in no braces but the hole's.
#[test]
fn braces_that_belong_to_a_value_have_no_error() {
    let on_a_page = [
        "@{price}",
        "@{ price }",
        "@{(price)}",
        "@{{ id: 1 }}",
        "@{{ id: id }}",
        "@{{ \"id\": id }}",
        "@{ {} }",
        "@{{}}",
        "@{{ }}",
        "@{{ id: 1 }.id}",
        "@{f({ id: id })}",
        "@{f(() => { price })}",
        "@{f((T x) => { return x })}",
        "@{() => { save() }}",
        "@{if (a) { price } else { b }}",
        "@{match (a) { A => price; _ => b }}",
        "@{\"a @{b}\"}",
        "@{\"{ a } @{f({ id: b })}\"}",
        "@if (a) { price }",
        "\\@\\{\\{ price \\}\\}",
        "\\{@{price}\\}",
    ];
    let in_a_string = [
        "@{price}",
        "@{ price }",
        "@{(price)}",
        "@{{ id: 1 }}",
        "@{{ id: id }}",
        "@{ {} }",
        "@{{ id: 1 }.id}",
        "@{f({ id: id })}",
        "@{f(() => { price })}",
        "@{if (a) { price } else { b }}",
        "@{\"a @{b}\"}",
        "@{\"{ a } @{f({ id: b })}\"}",
        // Text, as every brace with no sign in front.
        "{{ price }}",
        "\\@{{ price }}",
        "$\\{\\{ price \\}\\}",
        "{@{price}}",
    ];
    let mut wrong = Vec::new();
    for (place, texts) in [
        ((Entry::Content, "<p>¤</p>\n<i>below</i>\n"), &on_a_page[..]),
        (
            (Entry::Content, "<p title=\"¤\">c</p>\n"),
            &in_a_string[..12],
        ),
        ((Entry::Content, "<p title=@{\"¤\"}>c</p>\n"), &in_a_string),
        ((Entry::Body, "x = \"¤\"\ny = \"a\"\n"), &in_a_string),
        (
            (Entry::Body, "x = \"\"\"\n  a ¤\n  \"\"\"\ny = \"a\"\n"),
            &in_a_string,
        ),
    ] {
        let (entry, text) = place;
        for value in texts {
            let input = text.replace('¤', value);
            let found = check(entry, &input).found;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    for value in [
        "@{{ id: 1 }}",
        "@{ {} }",
        "@{() => { price }}",
        "@{() => { open = true }}",
    ] {
        let input = format!("<Card data={value} />\n");
        let found = check(Entry::Content, &input).found;
        if !found.is_empty() {
            wrong.push(format!("{input:?}\n  {found:?}"));
        }
    }
    assert_none(&wrong, 21 + 12 + 3 * 16 + 4);
}
