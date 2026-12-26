//! A name in braces between the quotes of an attribute: `title="Hello {name}"` "was most likely meant for
//! the value, `title="Hello @{name}"`, and `value="{count}"` for `value=@{count}`" (Language specification →
//! Markup → Text, rule 1).

use laros_diagnostics::messages::S021;

use super::{TAGS, VALUES, code_in_quotes, differs, errors, name_in};
use crate::around::{self, assert_none};
use crate::recovery::{assert_the_first_is_shown, mistakes, one_for_each_line};
use crate::value_signs::Sentence;
use crate::{Entry, at, check, diag};

/// Asserts the errors, the quick fixes and the tree of each value in each tag (see [`differs`]).
#[track_caller]
fn assert_names(rows: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for tag in TAGS {
        for (marked, right) in rows {
            wrong.extend(differs(tag, marked, right));
        }
    }
    assert_none(&wrong, TAGS.len() * rows.len());
}

/// The quick fix drops the quotes, since "an attribute value in quotes is text", and "a value without
/// quotes is code" (Guide → Attributes): so the attribute gets the value itself, a number too.
#[test]
fn a_value_that_is_only_a_name_in_braces_is_one_error_whose_quick_fix_drops_the_quotes() {
    let rows = VALUES.map(|(_, braces, right)| (format!("\"«{braces}»\""), right));
    let rows: Vec<(&str, &str)> = rows
        .iter()
        .map(|(marked, right)| (&**marked, *right))
        .collect();
    assert_names(&rows);
}

#[test]
fn a_name_in_braces_with_other_text_beside_it_is_an_error_of_its_own_and_keeps_the_quotes() {
    let rows = [
        ("\"Hello «{name}»\"", "\"Hello @{name}\""),
        ("\"«{name}»!\"", "\"@{name}!\""),
        ("\"«{first}» «{last}»\"", "\"@{first} @{last}\""),
        ("\"«{first}»«{last}»\"", "\"@{first}@{last}\""),
        ("\"/users/«{id}»\"", "\"/users/@{id}\""),
        ("\"«{id}»/edit\"", "\"@{id}/edit\""),
        ("\" «{id}» \"", "\" @{id} \""),
        ("\"«{user.name}»'s page\"", "\"@{user.name}'s page\""),
        ("\"a «{ name }» b\"", "\"a @{name} b\""),
        ("\"a «{\tname }» b\"", "\"a @{name} b\""),
        ("\"a «{{name}}» b\"", "\"a @{name} b\""),
        ("\"«{{ user.name }}»!\"", "\"@{user.name}!\""),
        ("\"?a=«{a}»&amp;b=«{b_1}»\"", "\"?a=@{a}&amp;b=@{b_1}\""),
        ("\"ü «{b}» 😀\"", "\"ü @{b} 😀\""),
        ("\"a\n  «{b}»\n  c\"", "\"a\n  @{b}\n  c\""),
        // A word that only starts with one of the language is a name.
        ("\"«{iffy}» «{truest}»\"", "\"@{iffy} @{truest}\""),
        // Beside a value that's right.
        ("\"@{a} «{b}»\"", "\"@{a} @{b}\""),
        ("\"«{a}»@{b}\"", "\"@{a}@{b}\""),
        ("\"@{f({ c: 1 })}«{b}»\"", "\"@{f({ c: 1 })}@{b}\""),
        // Beside braces that are text.
        ("\"{0} «{a}» {}\"", "\"{0} @{a} {}\""),
        ("\"{ a: «{b}» }\"", "\"{ a: @{b} }\""),
        ("\"«{a}»}\"", "\"@{a}}\""),
        ("\"{«{a}»\"", "\"{@{a}\""),
        ("\"\\{«{a}»\\}\"", "\"\\{@{a}\\}\""),
        ("\"\\@{a} «{b}»\"", "\"\\@{a} @{b}\""),
        // Behind another sign, which is text.
        ("\"#«{a}»\"", "\"#@{a}\""),
        ("\"$ «{a}»\"", "\"$ @{a}\""),
        ("\"$\\{a\\} «{b}»\"", "\"$\\{a\\} @{b}\""),
    ];
    assert_names(&rows);
}

/// "A pattern writes `\p\{L\}`", and so does LaTeX's `\frac\{a\}\{b\}`: what a `\` and letters stand in
/// front of is most likely text. It's an error even so, and the second line of its message keeps the text.
#[test]
fn a_name_behind_a_backslash_and_letters_is_an_error_like_any_other() {
    let rows = [
        ("\"\\p«{L}»+\"", "\"\\p@{L}+\""),
        ("\"[\\p«{L}»\\p«{Nd}»]+\"", "\"[\\p@{L}\\p@{Nd}]+\""),
        ("\"a \\P«{Script}» b\"", "\"a \\P@{Script} b\""),
        ("\"\\frac«{a}»«{b}»\"", "\"\\frac@{a}@{b}\""),
        // The letters have no `\` right in front, or something stands between them and the braces.
        ("\"p«{L}»\"", "\"p@{L}\""),
        ("\"\\ p«{L}»\"", "\"\\ p@{L}\""),
        ("\"\\p «{L}»\"", "\"\\p @{L}\""),
        ("\"\\d+«{a}»\"", "\"\\d+@{a}\""),
    ];
    assert_names(&rows);
}

/// The attributes that take only code: `class:done="…"` can't hold a text, so neither "keep the braces as
/// text" nor `"a @{b}"` would be right there. The message is the one for single quotes, and it's over the
/// whole value, since the quotes are the mistake.
const ONLY_CODE: [&str; 6] = [
    "<b on:click=§>x</b>\n",
    "<Card on:save=§ />\n",
    "<b class:done=§>x</b>\n",
    "<li key=§>x</li>\n",
    "<input field=§ />\n",
    "<div ref=§>x</div>\n",
];

#[test]
fn a_name_in_braces_in_the_quotes_of_an_attribute_that_takes_only_code_is_told_about_the_quotes() {
    let mut wrong = Vec::new();
    let rows = [
        ("\"{save}\"", "@{save}"),
        ("\"{{ a.save }}\"", "@{a.save}"),
        ("\"{ save }\"", "@{save}"),
    ];
    for tag in ONLY_CODE {
        for (value, right) in rows {
            wrong.extend(around::differs(
                (Entry::Content, tag),
                value,
                right,
                |start| {
                    code_in_quotes(name_in(tag), start..start + value.len(), value).not_safe(right)
                },
            ));
        }
    }
    assert_none(&wrong, ONLY_CODE.len() * rows.len());
}

#[test]
fn a_name_in_braces_beside_a_text_there_is_one_error_with_no_quick_fix() {
    let mut wrong = Vec::new();
    let values = ["\"a {b}\"", "\"{a} {b}\"", "\"{b};\"", "\"@{a} {b}\""];
    for tag in ONLY_CODE {
        for value in values {
            wrong.extend(around::differs(
                (Entry::Content, tag),
                value,
                "@{b}",
                |start| code_in_quotes(name_in(tag), start..start + value.len(), value),
            ));
        }
    }
    assert_none(&wrong, ONLY_CODE.len() * values.len());
}

/// `"${count}"` is a value with JavaScript's sign (Markup → Attributes), so the error is the sign's, and
/// its quick fix keeps the quotes.
#[test]
fn a_dollar_sign_right_before_the_braces_of_such_a_value_is_the_one_error() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        wrong.extend(around::differs(
            tag,
            "\"${count}\"",
            "\"@{count}\"",
            |start| Sentence::DollarSign.at(start + 1),
        ));
    }
    assert_none(&wrong, TAGS.len());
}

/// An insertion that's never closed hides no name in front of it. What stands behind it may be the rest of
/// its code, so nothing is told of there. One with a string's sign has the sign's error too, which stands
/// before its own.
#[test]
fn a_name_before_an_insertion_that_is_left_open_is_an_error_beside_its_own() {
    let left_open = |input: &str, sign: &str| diag(S021::Value {}, at(input, sign, 0), sign);
    for tag in ["<p title=§>a</p>\n", "<p title=§ class=\"b\">a</p>\n"] {
        let start = tag.find('§').expect("a place for the value");
        for (marked, has_strings_sign) in [
            ("\"«{name}»@{b\"", false),
            ("\"«{name}» @{b.c\"", false),
            ("\"«{first}» «{last}» @{f(b)\"", false),
            ("\"«{name}» ${b\"", true),
        ] {
            let input = tag.replace('§', &super::unmark(marked).0);
            let mut expected = errors(start, marked);
            if has_strings_sign {
                expected.push(Sentence::DollarSign.at(at(&input, "${", 0).start));
                expected.push(left_open(&input, "${"));
            } else {
                let hole = at(&input, "@{", 0).start;
                expected.push(left_open(&input, "@{").not_safe_over(hole..hole, "\\"));
            }
            let checked = check(Entry::Content, &input);
            assert_eq!(mistakes(&checked), expected, "{input:?}");
            let shown = one_for_each_line(&input, expected);
            assert_eq!(checked.diags, shown, "{input:?}");
        }
        for value in ["\"@{a {name}\"", "\"@{a b {name}\""] {
            let input = tag.replace('§', value);
            let hole = at(&input, "@{", 0).start;
            assert_eq!(
                check(Entry::Content, &input).diags,
                [left_open(&input, "@{").not_safe_over(hole..hole, "\\")],
                "{input:?}"
            );
        }
    }
}

#[test]
fn the_tree_of_names_and_escapes_between_quotes() {
    let (first, second) = (
        "\"/users/«{id}»?a=\\{b\\}\"",
        "\"C:\\\\@{c} \\@{d} «{{ e.f }}»\\d{2}\"",
    );
    let input = format!(
        "<a href={} title={}>g</a>\n",
        super::unmark(first).0,
        super::unmark(second).0
    );
    let expected = [
        errors(at(&input, "\"/users", 0).start, first),
        errors(at(&input, "\"C:", 0).start, second),
    ];
    assert_the_first_is_shown(
        "names_and_escapes_between_quotes",
        Entry::Content,
        &input,
        &expected.concat(),
    );
}
