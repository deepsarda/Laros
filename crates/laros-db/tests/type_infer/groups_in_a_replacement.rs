//! The lint `groupReferenceInText`: a `$1` or `$<name>` in the text that a replace puts in, which JavaScript reads as what
//! the pattern found, and Laros as plain text (API reference → 1.2 `string`; 20.3 Diagnostics, Lints).

use laros_db::shown_diagnostics;
use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T047};

use crate::withdrawn_currencies::assert_files;
use crate::{RenderedDiag, fp, make_db, render_diags};

const LR: &str = "lib/a.lr";

fn plain_text(group: &'static str) -> Vec<Message> {
    vec![T047 { group }.into()]
}

/// Checks functions that give back a row's value, made from the parameter `text`.
fn assert_values(rows: &[(&str, Vec<Message>)]) {
    let files: Vec<_> = rows
        .iter()
        .map(|(value, _)| {
            format!("function string changed(string text) {{\n  return {value}\n}}\n")
        })
        .collect();
    let rows = files.iter().zip(rows);
    let rows = rows.map(|(file, (_, says))| (LR, file.as_str(), says.clone()));
    assert_files(rows.collect());
}

#[test]
fn a_group_in_the_text_of_a_replace_has_a_warning() {
    assert_values(&[
        (
            r##"text.replaceAll(regex("(\\d+)"), with: «"#$1"»)"##,
            plain_text("$1"),
        ),
        (
            r#"text.replaceFirst(regex("(\\w+) (\\w+)"), with: «"$2 $1"»)"#,
            plain_text("$2"),
        ),
        (
            r#"text.replaceAll(regex("(?<year>\\d+)-\\d+"), with: «"$<year>"»)"#,
            plain_text("$<year>"),
        ),
        (
            r#"text.replaceFirst(regex("(?<year>\\d+)-\\d+"), with: «"in $<year>"»)"#,
            plain_text("$<year>"),
        ),
        // The text around a hole.
        (
            r#"text.replaceAll(regex("(\\d+)"), with: «"@{text.length} $1"»)"#,
            plain_text("$1"),
        ),
        // A plain dollar sign in front of the group.
        (
            r#"text.replaceAll(regex("(\\d+)"), with: «"$ $1"»)"#,
            plain_text("$1"),
        ),
    ]);
}

/// "`with` is plain text (`$` is a dollar sign)."
#[test]
fn a_dollar_sign_that_is_no_group_has_no_warning() {
    let texts = [
        "$0", "$$", "$ 5", "$", "US$", "5 $", "$name", "$<>", "$<year", "$&",
    ];
    let values = texts.map(|text| format!(r#"text.replaceAll(regex("(\\d+)"), with: "{text}")"#));
    let rows: Vec<_> = values.iter().map(|it| (it.as_str(), vec![])).collect();
    assert_values(&rows);
}

/// A plain text finds no groups, so nobody means one: `$5` is a price.
#[test]
fn a_price_in_place_of_a_plain_text_has_no_warning() {
    assert_values(&[
        (r#"text.replaceAll("PRICE", with: "$5")"#, vec![]),
        (r#"text.replaceFirst("PRICE", with: "$5")"#, vec![]),
    ]);
}

#[test]
fn a_function_of_the_match_has_no_warning() {
    assert_values(&[
        (
            r##"text.replaceAll(regex("(\\d+)"), with: (RegexMatch m) => "#@{m.groups[0] ?? ""}")"##,
            vec![],
        ),
        (
            r#"text.replaceFirst(regex("(?<year>\\d+)"), with: (RegexMatch m) => m.named["year"] ?? "")"#,
            vec![],
        ),
        // The function gives a price.
        (
            r#"text.replaceAll(regex("PRICE"), with: (RegexMatch m) => "$5")"#,
            vec![],
        ),
    ]);
}

/// `with:` is an option of other functions too, and a `$1` a text like any other.
#[test]
fn the_text_of_another_call_has_no_warning() {
    assert_values(&[
        (r#"text.padStart(8, with: "$1")"#, vec![]),
        (r#"text.replaceAll("$1", with: "one dollar")"#, vec![]),
        (r#""$1".replaceAll(regex("(\\d)"), with: "0")"#, vec![]),
    ]);
}

#[test]
fn an_allow_silences_the_warning_in_the_declaration_behind_it() {
    let rows = [
        r#"@allow(groupReferenceInText, "the price is one dollar")
function string priced(string text) { return text.replaceAll(regex("[Pp]rice"), with: "$1") }
"#,
        r#"function string priced(string text) {
  @allow(groupReferenceInText, "the price is one dollar")
  string shown = text.replaceAll(regex("[Pp]rice"), with: "$1")
  return shown
}
"#,
    ];
    assert_files(rows.map(|row| (LR, row, vec![])).into());
}

#[test]
fn an_allow_silences_no_other_text_and_no_other_lint() {
    assert_files(vec![
        (
            LR,
            r#"function string priced(string text) {
  @allow(groupReferenceInText, "the price is one dollar")
  string shown = text.replaceAll(regex("[Pp]rice"), with: "$1")
  return shown.replaceAll(regex("(\\d+) items"), with: «"$1"»)
}
"#,
            plain_text("$1"),
        ),
        (
            LR,
            r#"@allow(keyInSource, "the price is one dollar")
function string priced(string text) { return text.replaceAll(regex("[Pp]rice"), with: «"$1"») }
"#,
            plain_text("$1"),
        ),
    ]);
}

/// "A warning comes behind every error of its line", also behind one that starts further right.
#[test]
fn a_line_with_a_group_and_an_error_shows_the_error() {
    let source = r##"function List<string> tagged(string text) {
  return [text.replaceAll(regex("(\\d+)"), with: "#$1"), 7]
}
function string marked(string text) {
  return text.replaceAll(regex("(\\d+)"), with: "#$1")
}
"##;
    let db = make_db(&[(LR, source)]);
    let file = db.laros_file(&fp(LR)).expect("a Laros file");
    assert_eq!(
        render_diags(&db, &shown_diagnostics(&db, file)),
        [
            RenderedDiag::expected(T010::NumberForText {}, LR, source, "7", 0),
            RenderedDiag::expected(T047 { group: "$1" }, LR, source, "\"#$1\"", 1),
        ]
    );
}
