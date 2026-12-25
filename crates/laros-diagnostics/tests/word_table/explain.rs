//! `laros explain`: "The rule behind a diagnostic, with an example …. For a word of another language,
//! like `useState`, what Laros has instead" (API reference → 20.1 Commands), and "`laros explain elif`
//! prints the row, with its topic's explanation" (`docs/errors.md`, What a row holds).

use laros_diagnostics::Code;
use laros_diagnostics::words::{Place, Topic, all, explain, row};

use super::said;

/// What a caller says of the settings. It's asked with the word as it's written.
fn settings(asked: &str) -> Option<String> {
    (asked == "timeZone").then(|| String::from("timeZone: the zone of the project's dates."))
}

#[track_caller]
fn page(asked: &str) -> String {
    explain(asked, settings).unwrap_or_else(|| panic!("nothing explains `{asked}`"))
}

/// `text` with one space for each stretch of them and for each line break: a long line is broken where it
/// reaches 100 columns, as `help_lines.rs` tests.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What the row of `word` at `place` says, as a page has it: what's wrong, and then what to do, each of
/// several things behind a dash.
fn part_of_row(word: &str, place: Place) -> String {
    let id = row(word, place).unwrap_or_else(|| panic!("`{word}` has no row"));
    let (wrong, help) = said(id, word);
    match &help[..] {
        [only] => format!("{wrong}. {only}"),
        lines => format!("{wrong}. - {}", lines.join(" - ")),
    }
}

/// The two parts of a page that a topic has, how Laros does it and an example.
fn parts_of_topic(topic: Topic) -> [String; 2] {
    let example = topic.example().replace('\n', "\n  ");
    [on_one_line(topic.explanation()), format!("  {example}")]
}

/// Asserts that the page for `asked` has `rows`, and below them the parts of each of `topics`, with an
/// empty line between two parts.
#[track_caller]
fn assert_page(asked: &str, rows: &str, topics: &[Topic]) {
    let page = page(asked);
    let mut left = page.as_str();
    let mut parts = Vec::new();
    // An example may have an empty line in it, so the parts are found one by one.
    for example in topics.iter().map(|&topic| parts_of_topic(topic)[1].clone()) {
        let (before, after) = left
            .split_once(&format!("\n\n{example}"))
            .unwrap_or_else(|| panic!("no {example:?} in {left}"));
        parts.extend(
            before
                .trim_start_matches('\n')
                .split("\n\n")
                .map(on_one_line),
        );
        parts.push(example);
        left = after;
    }
    assert_eq!(left, "", "more than the topics: {page}");
    let of_topics = topics.iter().flat_map(|&topic| parts_of_topic(topic));
    let expected: Vec<String> = [on_one_line(rows)].into_iter().chain(of_topics).collect();
    assert_eq!(parts, expected, "{page}");
}

/// A word with a row in one place: what the error says, and how Laros does it.
#[test]
fn a_word_with_one_place_has_what_its_error_says_and_its_topic() {
    for (word, topic) in [("useState", Topic::State), ("useRef", Topic::Elements)] {
        let id = row(word, Place::Name).expect("a row");
        assert_eq!(id.row().topic, topic);
        assert_page(word, &part_of_row(word, Place::Name), &[topic]);
    }
}

/// The layout, line by line, of what each part starts with.
#[test]
fn each_thing_to_do_and_each_part_starts_a_line() {
    let page = page("useRef");
    let (wrong, help) = said(row("useRef", Place::Name).expect("a row"), "useRef");
    let lines: Vec<&str> = page.lines().collect();
    assert_eq!(lines[0], format!("{wrong}."));
    let starts: Vec<&str> = lines[1..]
        .iter()
        .copied()
        .filter(|line| line.starts_with("- "))
        .collect();
    assert_eq!(starts.len(), help.len(), "{page}");
    for (start, line) in starts.iter().zip(&help) {
        assert!(
            format!("- {line}").starts_with(start),
            "{start:?} of {line:?}"
        );
    }
    // What goes on below stands under the text, and nothing but an example is wider than it may be.
    let (rows, _) = page.split_once("\n\n").expect("the topic below");
    for line in rows.lines().skip(1) {
        assert!(line.starts_with("- ") || line.starts_with("  "), "{line:?}");
        assert!(line.chars().count() <= 100, "{line:?}");
    }
    assert_eq!(page.trim_end(), page);
    assert!(!page.contains("\n\n\n"), "{page}");
}

/// An error at `React.useState` shows the word that way, so that's what people ask for.
#[test]
fn a_word_after_react_has_the_page_of_the_word_under_the_name_that_was_asked() {
    let page_after_react = page("React.useState");
    assert_eq!(
        on_one_line(&page_after_react),
        on_one_line(&page("useState")).replacen("`useState`", "`React.useState`", 1)
    );
    assert_eq!(explain("React.nothing", settings), None);
    assert_eq!(explain("Vue.useState", settings), None);
}

/// Each place says what's wrong there, and the topic that both share stands once.
#[test]
fn a_word_with_two_places_of_one_topic_has_a_part_for_each_place() {
    let rows = format!(
        "As a value: {}\nAs a type: {}",
        part_of_row("Date", Place::Name),
        part_of_row("Date", Place::Type)
    );
    assert_page("Date", &rows, &[Topic::Dates]);
}

#[test]
fn a_word_with_two_places_of_two_topics_has_both_topics() {
    let [value, ty] = [Place::Name, Place::Type].map(|place| {
        let id = row("Number", place).expect("a row");
        id.row().topic
    });
    assert_ne!(value, ty, "another word has two topics now");
    let rows = format!(
        "As a value: {}\nAs a type: {}",
        part_of_row("Number", Place::Name),
        part_of_row("Number", Place::Type)
    );
    assert_page("Number", &rows, &[value, ty]);
}

#[test]
fn a_code_has_its_meaning_and_its_page() {
    for code in [Code::F008, Code::S159] {
        let expected = format!("{code}: {}\n\n{}", code.meaning(), code.row().explain);
        assert_eq!(page(code.as_str()), expected);
        assert!(!code.row().explain.is_empty(), "{code} has no page");
    }
}

/// A lint is asked by the name that `@allow` takes, and by its code. Both give one page.
#[test]
fn a_lint_has_its_page_by_its_name_and_by_its_code() {
    let mut lints = 0;
    for &code in Code::ALL {
        let Some(lint) = code.row().lint else {
            continue;
        };
        lints += 1;
        let expected = format!(
            "{code} ({lint}): {}\n\n{}",
            code.meaning(),
            code.row().explain
        );
        assert_eq!(page(lint), expected);
        assert_eq!(page(code.as_str()), expected);
    }
    assert_ne!(lints, 0, "no code is a lint");
}

/// The settings live in another crate, whose caller hands them in.
#[test]
fn a_setting_has_the_text_that_the_caller_gives() {
    assert_eq!(
        page("timeZone"),
        "timeZone: the zone of the project's dates."
    );
}

/// `env` could be both, one day. Neither hides the other.
#[test]
fn a_word_that_is_a_setting_too_has_both_parts() {
    let both = explain("useState", |asked| Some(format!("{asked}: a setting.")));
    let expected = format!("{}\n\nuseState: a setting.", page("useState"));
    assert_eq!(both, Some(expected));
}

#[test]
fn what_nobody_knows_has_no_page() {
    for asked in [
        "",
        " ",
        "useStat",
        "usestate",
        "USESTATE",
        "F999",
        "f008",
        "Total",
        "`useState`",
    ] {
        assert_eq!(explain(asked, settings), None, "{asked:?}");
    }
}

/// So that no word of an error leads to an empty page: each has all that the rows of its places say, and
/// the explanation and the example of its topics.
#[test]
fn every_word_of_the_table_has_a_page_with_all_its_places() {
    for (_, of_word) in all() {
        for word in of_word.words {
            let page = page(word);
            let on_one_line = on_one_line(&page);
            // Two rows may say the same about it, each for its place.
            let said_there = part_of_row(word, of_word.place);
            assert!(
                on_one_line.contains(&said_there),
                "{word}: {said_there:?} in {page}"
            );
            let [explanation, example] = parts_of_topic(of_word.topic);
            let times = on_one_line.matches(&explanation).count();
            assert_eq!(times, 1, "{word}: {explanation:?} in {page}");
            assert!(page.contains(&example), "{word}: {example:?} in {page}");
            assert_eq!(page.trim_end(), page, "{word}");
        }
    }
}
