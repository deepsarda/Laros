//! A name in braces between the quotes of an attribute: `title="Hello {name}"` "was most likely meant for
//! the value, `title="Hello @{name}"`, and `value="{count}"` for `value=@{count}`" (Language specification →
//! Markup → Text, rule 1).

use laros_diagnostics::Code;

use super::{Help, TAGS, VALUES, differs, errors};
use crate::around::assert_none;
use crate::recovery::{assert_the_first_is_shown, mistakes, one_for_each_line};
use crate::value_signs::Sentence;
use crate::{Entry, at, check, diag};

/// Asserts the errors, the quick fixes and the tree of each value in each tag (see [`differs`]).
#[track_caller]
fn assert_names(rows: &[(&str, &str)], help: Help) {
    let mut wrong = Vec::new();
    for tag in TAGS {
        for (marked, right) in rows {
            wrong.extend(differs(tag, marked, right, help));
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
    assert_names(&rows, Help::ValueFirst);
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
    assert_names(&rows, Help::ValueFirst);
}

/// "Two `\` in front of a sign write one, and the sign then does what it always does" (Modes → Back to code
/// with @, rule 8), so these braces are a name's.
#[test]
fn a_name_behind_an_even_row_of_backslashes_is_an_error() {
    let rows = [
        ("\"\\\\«{a}»\"", "\"\\\\@{a}\""),
        ("\"C:\\\\«{dir}»\"", "\"C:\\\\@{dir}\""),
        ("\"\\\\\\\\«{a}»\"", "\"\\\\\\\\@{a}\""),
    ];
    assert_names(&rows, Help::ValueFirst);
}

/// "A pattern writes `\p\{L\}`", and so does LaTeX's `\frac\{a\}\{b\}`: what a `\` and letters stand in
/// front of is most likely text. It's an error even so, and the line that keeps the text comes first.
#[test]
fn the_help_for_a_name_behind_a_backslash_and_letters_starts_with_how_to_keep_the_text() {
    let rows = [
        ("\"\\p«{L}»+\"", "\"\\p@{L}+\""),
        ("\"[\\p«{L}»\\p«{Nd}»]+\"", "\"[\\p@{L}\\p@{Nd}]+\""),
        ("\"a \\P«{Script}» b\"", "\"a \\P@{Script} b\""),
        ("\"\\frac«{a}»«{b}»\"", "\"\\frac@{a}@{b}\""),
    ];
    assert_names(&rows, Help::TextFirst);
    // The letters have no `\` right in front, or something stands between them and the braces.
    let rows = [
        ("\"p«{L}»\"", "\"p@{L}\""),
        ("\"\\ p«{L}»\"", "\"\\ p@{L}\""),
        ("\"\\p «{L}»\"", "\"\\p @{L}\""),
        ("\"\\d+«{a}»\"", "\"\\d+@{a}\""),
    ];
    assert_names(&rows, Help::ValueFirst);
}

/// An event, a binding and a `key` take code alone, so the help has no line for a text.
#[test]
fn an_attribute_that_takes_only_code_is_told_the_value_alone() {
    let mut wrong = Vec::new();
    let tags = [
        "<b on:click=§>x</b>\n",
        "<Card on:save=§ />\n",
        "<b class:done=§>x</b>\n",
        "<li key=§>x</li>\n",
        "<input field=§ />\n",
        "<div ref=§>x</div>\n",
    ];
    let rows = [
        ("\"«{save}»\"", "@{save}"),
        ("\"«{{ a.save }}»\"", "@{a.save}"),
        ("\"a «{b}»\"", "\"a @{b}\""),
    ];
    for tag in tags {
        for (marked, right) in rows {
            wrong.extend(differs(
                (Entry::Content, tag),
                marked,
                right,
                Help::ValueAlone,
            ));
        }
    }
    assert_none(&wrong, tags.len() * rows.len());
}

/// `"${count}"` is a value with a string's sign (Markup → Attributes), so the error is the sign's, and its
/// quick fix keeps the quotes.
#[test]
fn a_dollar_sign_right_before_the_braces_of_such_a_value_is_the_one_error() {
    let mut wrong = Vec::new();
    for tag in TAGS {
        wrong.extend(crate::around::differs(
            tag,
            "\"${count}\"",
            "\"@{count}\"",
            |start| Sentence::DollarSignInAnAttribute.at(start + 1),
        ));
    }
    assert_none(&wrong, TAGS.len());
}

/// An insertion that's never closed hides no name in front of it. What stands behind it may be the rest of
/// its code, so nothing is told of there. One with a string's sign has the sign's error too, which stands
/// before its own.
#[test]
fn a_name_before_an_insertion_that_is_left_open_is_an_error_beside_its_own() {
    let left_open = |input: &str, sign: &str| {
        diag(
            Code::S021,
            at(input, sign, 0),
            sign,
            &format!("this `{sign}` is never closed"),
            "Close it with `}` where its code ends.",
        )
    };
    for tag in ["<p title=§>a</p>\n", "<p title=§ class=\"b\">a</p>\n"] {
        let start = tag.find('§').expect("a place for the value");
        for (marked, has_strings_sign) in [
            ("\"«{name}»@{b\"", false),
            ("\"«{name}» @{b.c\"", false),
            ("\"«{first}» «{last}» @{f(b)\"", false),
            ("\"«{name}» ${b\"", true),
        ] {
            let input = tag.replace('§', &super::unmark(marked).0);
            let mut expected = errors("title", start, marked, Help::ValueFirst);
            if has_strings_sign {
                expected.push(Sentence::DollarSignInAnAttribute.at(at(&input, "${", 0).start));
                expected.push(left_open(&input, "${"));
            } else {
                expected.push(left_open(&input, "@{"));
            }
            let checked = check(Entry::Content, &input);
            assert_eq!(mistakes(&checked), expected, "{input:?}");
            let shown = one_for_each_line(&input, expected);
            assert_eq!(checked.diags, shown, "{input:?}");
        }
        for value in ["\"@{a {name}\"", "\"@{a b {name}\""] {
            let input = tag.replace('§', value);
            assert_eq!(
                check(Entry::Content, &input).diags,
                [left_open(&input, "@{")],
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
        errors(
            "href",
            at(&input, "\"/users", 0).start,
            first,
            Help::ValueFirst,
        ),
        errors(
            "title",
            at(&input, "\"C:", 0).start,
            second,
            Help::ValueFirst,
        ),
    ];
    assert_the_first_is_shown(
        "names_and_escapes_between_quotes",
        Entry::Content,
        &input,
        &expected.concat(),
    );
}
